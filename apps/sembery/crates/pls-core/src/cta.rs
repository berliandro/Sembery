//! Confirmatory tetrad analysis in PLS-SEM (CTA-PLS).
//!
//! For every reflective block with at least four indicators we form the three
//! non-redundant vanishing tetrads of each indicator quartet. Under a common
//! factor model every tetrad equals zero in the population. A bootstrap
//! distribution of each tetrad yields a confidence interval and a two-sided
//! p-value. When all tetrads of a construct are compatible with zero the
//! reflective measurement model is supported; otherwise a formative composite
//! is supported.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::algorithm::PlsOptions;
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::linalg;
use crate::model::ResolvedModel;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CtaOptions {
    pub samples: usize,
    pub seed: u64,
    /// Confidence level for the bootstrap interval of each tetrad (e.g. 0.95).
    pub level: f64,
    /// Significance level used for the reflective/formative verdict.
    pub alpha: f64,
}

impl Default for CtaOptions {
    fn default() -> Self {
        Self {
            samples: 5000,
            seed: 42,
            level: 0.95,
            alpha: 0.05,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TetradEstimate {
    pub construct: String,
    pub indicators: Vec<String>,
    /// Which products are compared, e.g. "12.34-13.24".
    pub pairing: String,
    pub estimate: f64,
    pub ci_low: f64,
    pub ci_high: f64,
    pub p_value: f64,
    /// True when the tetrad is not significantly different from zero.
    pub vanishes: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CtaConstructResult {
    pub construct: String,
    pub tetrads: Vec<TetradEstimate>,
    /// "reflective", "formative" or "inconclusive" (fewer than four indicators).
    pub verdict: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CtaResult {
    pub samples: usize,
    pub successful: usize,
    pub level: f64,
    pub alpha: f64,
    pub constructs: Vec<CtaConstructResult>,
}

fn combinations(k: usize) -> Vec<[usize; 4]> {
    let mut out = Vec::new();
    for a in 0..k {
        for b in (a + 1)..k {
            for c in (b + 1)..k {
                for d in (c + 1)..k {
                    out.push([a, b, c, d]);
                }
            }
        }
    }
    out
}

/// Computes the three non-redundant tetrads for one indicator quartet.
fn quartet_tetrads(r: &[Vec<f64>], q: [usize; 4]) -> [f64; 3] {
    let [a, b, c, d] = q;
    let ab_cd = r[a][b] * r[c][d];
    let ac_bd = r[a][c] * r[b][d];
    let ad_bc = r[a][d] * r[b][c];
    [ab_cd - ac_bd, ab_cd - ad_bc, ac_bd - ad_bc]
}

const PAIRINGS: [&str; 3] = ["ab.cd-ac.bd", "ab.cd-ad.bc", "ac.bd-ad.bc"];

/// Evaluates every construct's tetrads on a set of indicator columns.
fn construct_tetrads(
    columns: &[Vec<f64>],
    quartets: &[[usize; 4]],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<[f64; 3]>> {
    crate::error::check_cancel(cancel)?;
    let r = linalg::correlation_matrix_with_cancel(columns, cancel)?;
    let mut tetrads = Vec::with_capacity(quartets.len());
    for (index, &q) in quartets.iter().enumerate() {
        if index % 256 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        tetrads.push(quartet_tetrads(&r, q));
    }
    Ok(tetrads)
}

fn percentile(sorted: &[f64], probability: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let index = (probability * (sorted.len() as f64 - 1.0)).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

/// Confirmatory tetrad analysis for all constructs in the model.
///
/// Constructs with fewer than four indicators cannot be tested and receive the
/// verdict "inconclusive".
pub fn cta_pls(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    cta: &CtaOptions,
) -> Result<CtaResult> {
    cta_pls_with_cancel(dataset, model, options, cta, None)
}

pub fn cta_pls_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    _options: &PlsOptions,
    cta: &CtaOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<CtaResult> {
    crate::error::check_cancel(cancel)?;
    if cta.samples == 0 {
        return Err(PlsError::Numerical(
            "CTA bootstrap samples must be positive".into(),
        ));
    }
    if dataset.n_obs() < 3 {
        return Err(PlsError::Numerical(
            "CTA needs at least three observations".into(),
        ));
    }
    let n = dataset.n_obs();
    let mut rng = ChaCha8Rng::seed_from_u64(cta.seed);

    // Indicator columns and tetrad definitions per construct.
    let mut per_construct: Vec<ConstructCache> = Vec::new();
    for construct in &model.constructs {
        let quartets = if construct.indicators.len() >= 4 {
            combinations(construct.indicators.len())
        } else {
            Vec::new()
        };
        let mut columns = Vec::with_capacity(construct.indicators.len());
        for &column in &construct.indicators {
            crate::error::check_cancel(cancel)?;
            columns.push(dataset.column_with_cancel(column, cancel)?);
        }
        let observed = construct_tetrads(&columns, &quartets, cancel)?;
        per_construct.push((construct.indicators.clone(), quartets, observed));
    }

    let total_tetrads: usize = per_construct
        .iter()
        .map(|(_, quartets, _)| quartets.len() * 3)
        .sum();
    let mut boot: Vec<Vec<f64>> = vec![Vec::with_capacity(cta.samples); total_tetrads];
    let mut successful = 0usize;

    // Column cache per full dataset while resampling rows.
    let mut all_columns = Vec::with_capacity(dataset.n_vars());
    for j in 0..dataset.n_vars() {
        crate::error::check_cancel(cancel)?;
        all_columns.push(dataset.column_with_cancel(j, cancel)?);
    }
    let mut indices = vec![0usize; n];

    for sample_index in 0..cta.samples {
        if sample_index % 8 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        for index in indices.iter_mut() {
            *index = rng.random_range(0..n);
        }
        let mut failed = false;
        let mut sample_cache: Vec<Vec<[f64; 3]>> = Vec::with_capacity(per_construct.len());
        for (columns, quartets, _) in &per_construct {
            if quartets.is_empty() {
                sample_cache.push(Vec::new());
                continue;
            }
            let resampled: Vec<Vec<f64>> = columns
                .iter()
                .map(|&column| {
                    let source = &all_columns[column];
                    indices.iter().map(|&row| source[row]).collect()
                })
                .collect();
            let values = construct_tetrads(&resampled, quartets, cancel)?;
            if values.iter().flatten().any(|v| !v.is_finite()) {
                failed = true;
                break;
            }
            sample_cache.push(values);
        }
        if failed {
            continue;
        }
        for (slot, values) in sample_cache.iter().enumerate() {
            for (q_index, triple) in values.iter().enumerate() {
                for (t, value) in triple.iter().enumerate() {
                    let at = buf_index(&per_construct, slot, q_index, t);
                    boot[at].push(*value);
                }
            }
        }
        successful += 1;
    }

    if successful == 0 {
        return Err(PlsError::Numerical(
            "every CTA bootstrap sample failed".into(),
        ));
    }

    let alpha_ci = (1.0 - cta.level) / 2.0;
    let mut constructs = Vec::new();
    for (slot, construct) in model.constructs.iter().enumerate() {
        let (columns, quartets, observed) = &per_construct[slot];
        let mut tetrads = Vec::new();
        for (q_index, q) in quartets.iter().enumerate() {
            for (t, pairing) in PAIRINGS.iter().enumerate() {
                let at = buf_index(&per_construct, slot, q_index, t);
                let mut sorted = boot[at].clone();
                sorted.sort_by(|a, b| a.total_cmp(b));
                let estimate = observed[q_index][t];
                let ci_low = percentile(&sorted, alpha_ci);
                let ci_high = percentile(&sorted, 1.0 - alpha_ci);
                let below = sorted.iter().filter(|&&v| v <= 0.0).count();
                let above = sorted.iter().filter(|&&v| v >= 0.0).count();
                let total = sorted.len() as f64;
                let p_value = (2.0 * ((below.min(above) + 1) as f64 / (total + 1.0))).min(1.0);
                let vanishes = p_value > cta.alpha;
                tetrads.push(TetradEstimate {
                    construct: construct.name.clone(),
                    indicators: q
                        .iter()
                        .map(|&i| dataset.columns[columns[i]].clone())
                        .collect(),
                    pairing: pairing.to_string(),
                    estimate,
                    ci_low,
                    ci_high,
                    p_value,
                    vanishes,
                });
            }
        }
        let verdict = if tetrads.is_empty() {
            "inconclusive".to_string()
        } else if tetrads.iter().all(|t| t.vanishes) {
            "reflective".to_string()
        } else {
            "formative".to_string()
        };
        constructs.push(CtaConstructResult {
            construct: construct.name.clone(),
            tetrads,
            verdict,
        });
    }

    Ok(CtaResult {
        samples: cta.samples,
        successful,
        level: cta.level,
        alpha: cta.alpha,
        constructs,
    })
}

/// Maps (construct slot, quartet index, tetrad in quartet) to a flat offset.
type ConstructCache = (Vec<usize>, Vec<[usize; 4]>, Vec<[f64; 3]>);

fn buf_index(per_construct: &[ConstructCache], slot: usize, q_index: usize, t: usize) -> usize {
    let mut offset = 0usize;
    for (index, (_, quartets, _)) in per_construct.iter().enumerate() {
        if index == slot {
            return offset + q_index * 3 + t;
        }
        offset += quartets.len() * 3;
    }
    offset
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, Mode, ModelSpec, PathSpec};

    fn synthetic(formative: bool) -> (Dataset, ResolvedModel) {
        let n = 400usize;
        let mut state = 987654321u64;
        let mut next = || {
            // Sum of uniforms approximates a normal variate.
            let mut value = 0.0;
            for _ in 0..6 {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                value += ((state >> 11) as f64 / (1u64 << 53) as f64) - 0.5;
            }
            value
        };
        let mut rows = Vec::new();
        for _ in 0..n {
            let f = next();
            let row = if formative {
                // Two unrelated factors: a single common factor cannot explain
                // all four indicators, so a tetrad is expected to be non-zero.
                let f1 = next();
                let f2 = next();
                vec![
                    f1 + 0.2 * next(),
                    f1 + 0.2 * next(),
                    f2 + 0.2 * next(),
                    0.7 * f2 + 0.2 * next(),
                    next(),
                ]
            } else {
                vec![
                    f + 0.25 * next(),
                    f + 0.25 * next(),
                    f + 0.25 * next(),
                    f + 0.25 * next(),
                    f + 0.25 * next(),
                ]
            };
            rows.push(row);
        }
        let dataset = Dataset::new(
            vec![
                "i1".into(),
                "i2".into(),
                "i3".into(),
                "i4".into(),
                "o1".into(),
            ],
            rows,
        )
        .unwrap();
        let spec = ModelSpec {
            name: "cta".into(),
            constructs: vec![
                ConstructSpec {
                    name: "F".into(),
                    indicators: vec!["i1".into(), "i2".into(), "i3".into(), "i4".into()],
                    mode: if formative { Mode::B } else { Mode::A },
                },
                ConstructSpec {
                    name: "O".into(),
                    indicators: vec!["o1".into()],
                    mode: Mode::A,
                },
            ],
            paths: vec![PathSpec {
                from: "F".into(),
                to: "O".into(),
            }],
        };
        let model = spec.resolve(&dataset).unwrap();
        (dataset, model)
    }

    #[test]
    fn reflective_indicators_pass_tetrad_test() {
        let (dataset, model) = synthetic(false);
        let result = cta_pls(
            &dataset,
            &model,
            &PlsOptions::default(),
            &CtaOptions {
                samples: 250,
                seed: 7,
                level: 0.95,
                alpha: 0.01,
            },
        )
        .unwrap();
        let f = &result.constructs[0];
        assert_eq!(f.tetrads.len(), 3); // one quartet of four indicators * 3 tetrads
        assert_eq!(f.verdict, "reflective");
        assert_eq!(result.constructs[1].verdict, "inconclusive");
    }

    #[test]
    fn independent_indicators_reject_reflective_model() {
        let (dataset, model) = synthetic(true);
        let result = cta_pls(
            &dataset,
            &model,
            &PlsOptions::default(),
            &CtaOptions {
                samples: 250,
                seed: 7,
                level: 0.95,
                alpha: 0.05,
            },
        )
        .unwrap();
        assert_eq!(result.constructs[0].verdict, "formative");
    }
}
