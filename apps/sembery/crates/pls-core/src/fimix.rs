//! FIMIX-PLS: finite mixture segmentation of the structural model.
//!
//! The construct scores of the PLS model are treated as observed variables.
//! For each latent class the structural equations are estimated by weighted
//! least squares and each observation receives a probability of belonging to
//! every class (EM algorithm). Information criteria (AIC, BIC, CAIC, HQ) and
//! a normalised entropy measure support the choice of the number of segments.

use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::algorithm::PlsOptions;
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::linalg;
use crate::model::ResolvedModel;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FimixOptions {
    /// Number of latent segments (classes) to estimate.
    pub segments: usize,
    /// Number of random starts (EM runs); the best log-likelihood is kept.
    pub repetitions: usize,
    pub max_iterations: usize,
    /// Relative log-likelihood convergence threshold (SmartPLS uses 1e-7).
    pub tolerance: f64,
    pub seed: u64,
}

impl Default for FimixOptions {
    fn default() -> Self {
        Self {
            segments: 2,
            repetitions: 10,
            max_iterations: 5000,
            tolerance: 1e-7,
            seed: 42,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FimixClass {
    /// One-based segment number.
    pub class: usize,
    pub proportion: f64,
    pub size: f64,
    pub path_matrix: Vec<Vec<f64>>,
    pub r2: Vec<f64>,
    /// Residual variance of each construct (zero for exogenous constructs).
    pub residual_variances: Vec<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FimixResult {
    pub segments: usize,
    pub construct_names: Vec<String>,
    pub endogenous: Vec<String>,
    pub log_likelihood: f64,
    pub aic: f64,
    pub bic: f64,
    pub caic: f64,
    pub hq: f64,
    /// Normalised entropy (1 = perfectly separated classes).
    pub entropy: f64,
    pub parameters: usize,
    pub iterations: usize,
    pub converged: bool,
    pub best_repetition: usize,
    pub repetitions: usize,
    pub classes: Vec<FimixClass>,
    /// Posterior segment-membership probabilities per observation and class.
    #[serde(default)]
    pub responsibilities: Vec<Vec<f64>>,
    /// Hard final partition (argmax responsibility; zero-based class index).
    #[serde(default)]
    pub assignment: Vec<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FimixSelection {
    pub candidates: Vec<FimixResult>,
    pub best_bic_segments: usize,
    pub best_aic_segments: usize,
}

struct Equation {
    target: usize,
    y: Vec<f64>,
    x: Vec<Vec<f64>>,
}

struct Params {
    intercepts: Vec<Vec<f64>>,
    slopes: Vec<Vec<Vec<f64>>>,
    variances: Vec<Vec<f64>>,
}

struct Candidate {
    log_likelihood: f64,
    responsibilities: Vec<Vec<f64>>,
    proportions: Vec<f64>,
    params: Params,
    iterations: usize,
    converged: bool,
}

fn build_equations(scores: &[Vec<f64>], model: &ResolvedModel) -> Vec<Equation> {
    let k = model.constructs.len();
    let n = scores.first().map_or(0, Vec::len);
    let mut equations = Vec::new();
    for target in 0..k {
        let preds: Vec<usize> = model
            .paths
            .iter()
            .filter(|(_, to)| *to == target)
            .map(|(from, _)| *from)
            .collect();
        if preds.is_empty() {
            continue;
        }
        let x = preds.iter().map(|&p| scores[p].clone()).collect();
        equations.push(Equation {
            target,
            y: scores[target].clone(),
            x,
        });
    }
    let _ = n;
    equations
}

fn log_sum_exp(values: &[f64]) -> f64 {
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if !max.is_finite() {
        return f64::NEG_INFINITY;
    }
    let sum: f64 = values.iter().map(|v| (v - max).exp()).sum();
    max + sum.ln()
}

fn m_step(
    responsibilities: &[Vec<f64>],
    equations: &[Equation],
    c: usize,
    n: usize,
) -> Option<(Vec<f64>, Params)> {
    let mut proportions = vec![0.0; c];
    for class in 0..c {
        proportions[class] = responsibilities.iter().map(|r| r[class]).sum::<f64>() / n as f64;
        if proportions[class] <= 1e-8 {
            return None;
        }
    }
    let e = equations.len();
    let mut intercepts = vec![vec![0.0; e]; c];
    let mut slopes = vec![vec![Vec::new(); e]; c];
    let mut variances = vec![vec![0.0; e]; c];
    for class in 0..c {
        for (eq_index, equation) in equations.iter().enumerate() {
            let p = equation.x.len();
            let dim = p + 1;
            let mut xtx = vec![vec![0.0; dim]; dim];
            let mut xty = vec![0.0; dim];
            let mut weight_sum = 0.0;
            for i in 0..n {
                let w = responsibilities[i][class];
                if w <= 1e-12 {
                    continue;
                }
                weight_sum += w;
                let mut design = Vec::with_capacity(dim);
                design.push(1.0);
                for column in &equation.x {
                    design.push(column[i]);
                }
                for a in 0..dim {
                    xty[a] += w * design[a] * equation.y[i];
                    for b in a..dim {
                        xtx[a][b] += w * design[a] * design[b];
                    }
                }
            }
            if weight_sum < 1e-8 {
                return None;
            }
            for a in 0..dim {
                for b in 0..a {
                    xtx[a][b] = xtx[b][a];
                }
            }
            // Tiny ridge keeps collinear class-specific equations solvable.
            for a in 0..dim {
                xtx[a][a] += 1e-9;
            }
            let coef = linalg::solve(xtx, xty)?;
            let intercept = coef[0];
            let beta = coef[1..].to_vec();
            let mut ss = 0.0;
            for i in 0..n {
                let w = responsibilities[i][class];
                if w <= 1e-12 {
                    continue;
                }
                let mut fitted = intercept;
                for (m, column) in equation.x.iter().enumerate() {
                    fitted += beta[m] * column[i];
                }
                ss += w * (equation.y[i] - fitted).powi(2);
            }
            let variance = (ss / weight_sum).max(1e-8);
            intercepts[class][eq_index] = intercept;
            slopes[class][eq_index] = beta;
            variances[class][eq_index] = variance;
        }
    }
    Some((
        proportions,
        Params {
            intercepts,
            slopes,
            variances,
        },
    ))
}

fn class_log_density(
    equations: &[Equation],
    params: &Params,
    class: usize,
    observation: usize,
) -> f64 {
    let mut total = 0.0;
    for (eq_index, equation) in equations.iter().enumerate() {
        let variance = params.variances[class][eq_index];
        let mut fitted = params.intercepts[class][eq_index];
        for (m, column) in equation.x.iter().enumerate() {
            fitted += params.slopes[class][eq_index][m] * column[observation];
        }
        let residual = equation.y[observation] - fitted;
        total += -0.5 * ((2.0 * std::f64::consts::PI).ln() + variance.ln())
            - residual * residual / (2.0 * variance);
    }
    total
}

fn e_step(
    equations: &[Equation],
    params: &Params,
    proportions: &[f64],
    n: usize,
    c: usize,
) -> (Vec<Vec<f64>>, f64) {
    let mut responsibilities = vec![vec![0.0; c]; n];
    let mut total = 0.0;
    let mut log_terms = vec![0.0; c];
    for i in 0..n {
        for class in 0..c {
            log_terms[class] =
                proportions[class].ln() + class_log_density(equations, params, class, i);
        }
        let normalizer = log_sum_exp(&log_terms);
        total += normalizer;
        for class in 0..c {
            responsibilities[i][class] = (log_terms[class] - normalizer).exp();
        }
    }
    (responsibilities, total)
}

fn run_em(
    equations: &[Equation],
    n: usize,
    c: usize,
    max_iterations: usize,
    tolerance: f64,
    rng: &mut ChaCha8Rng,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Option<Candidate>> {
    crate::error::check_cancel(cancel)?;
    // Random balanced hard start, then immediately update parameters.
    let mut labels: Vec<usize> = (0..n).map(|i| i % c).collect();
    labels.shuffle(rng);
    let mut responsibilities = vec![vec![0.0; c]; n];
    for (i, &label) in labels.iter().enumerate() {
        responsibilities[i][label] = 1.0;
    }
    let Some((mut proportions, mut params)) = m_step(&responsibilities, equations, c, n) else {
        return Ok(None);
    };
    let mut log_likelihood = f64::NEG_INFINITY;
    let mut iterations = 0usize;
    let mut converged = false;
    while iterations < max_iterations {
        crate::error::check_cancel(cancel)?;
        iterations += 1;
        let (next_responsibilities, next_ll) = e_step(equations, &params, &proportions, n, c);
        if !next_ll.is_finite() {
            return Ok(None);
        }
        let improvement = next_ll - log_likelihood;
        log_likelihood = next_ll;
        responsibilities = next_responsibilities;
        let Some((next_proportions, next_params)) = m_step(&responsibilities, equations, c, n)
        else {
            return Ok(None);
        };
        proportions = next_proportions;
        params = next_params;
        if improvement.abs() < tolerance * (1.0 + log_likelihood.abs()) {
            converged = true;
            break;
        }
        // Guard against parameter collapse producing NaN densities.
        if !log_likelihood.is_finite() {
            return Ok(None);
        }
    }
    // Final E-step so the reported log-likelihood and responsibilities match
    // the final parameters.
    let (final_resp, final_ll) = e_step(equations, &params, &proportions, n, c);
    let _ = responsibilities;
    Ok(Some(Candidate {
        log_likelihood: final_ll,
        responsibilities: final_resp,
        proportions,
        params,
        iterations,
        converged,
    }))
}

fn entropy(responsibilities: &[Vec<f64>], n: usize, c: usize) -> f64 {
    if c <= 1 {
        return 1.0;
    }
    let mut total = 0.0;
    for row in responsibilities {
        for &r in row {
            if r > 1e-12 {
                total -= r * r.ln();
            }
        }
    }
    let max_entropy = n as f64 * (c as f64).ln();
    if max_entropy <= 0.0 {
        0.0
    } else {
        (1.0 - total / max_entropy).clamp(0.0, 1.0)
    }
}

/// Estimates a FIMIX-PLS mixture with the requested number of segments.
pub fn fimix(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    fimix: &FimixOptions,
) -> Result<FimixResult> {
    fimix_with_cancel(dataset, model, options, fimix, None)
}

pub fn fimix_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    fimix: &FimixOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<FimixResult> {
    crate::error::check_cancel(cancel)?;
    let c = fimix.segments;
    let n = dataset.n_obs();
    if c == 0 {
        return Err(PlsError::Numerical(
            "FIMIX-PLS needs at least one segment".into(),
        ));
    }
    if c > n {
        return Err(PlsError::Numerical(
            "more segments than observations".into(),
        ));
    }
    if fimix.repetitions == 0 {
        return Err(PlsError::Numerical(
            "FIMIX-PLS needs at least one repetition".into(),
        ));
    }
    let base = crate::algorithm::estimate_with_cancel(dataset, model, options, cancel)?;
    let equations = build_equations(&base.scores, model);
    if equations.is_empty() {
        return Err(PlsError::Numerical(
            "FIMIX-PLS needs at least one endogenous construct".into(),
        ));
    }
    let k = model.constructs.len();

    let mut best: Option<(usize, Candidate)> = None;
    for repetition in 0..fimix.repetitions {
        crate::error::check_cancel(cancel)?;
        let mut rng = ChaCha8Rng::seed_from_u64(
            fimix
                .seed
                .wrapping_add((repetition as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)),
        );
        if let Some(candidate) = run_em(
            &equations,
            n,
            c,
            fimix.max_iterations,
            fimix.tolerance,
            &mut rng,
            cancel,
        )? {
            let better = best
                .as_ref()
                .is_none_or(|(_, current)| candidate.log_likelihood > current.log_likelihood);
            if better {
                best = Some((repetition + 1, candidate));
            }
        }
    }
    let (best_repetition, candidate) = best.ok_or_else(|| {
        PlsError::Numerical("every FIMIX-PLS repetition failed to converge".into())
    })?;

    let mut classes = Vec::with_capacity(c);
    for class in 0..c {
        let mut path_matrix = vec![vec![0.0; k]; k];
        let mut r2 = vec![0.0; k];
        let mut residual_variances = vec![0.0; k];
        for (eq_index, equation) in equations.iter().enumerate() {
            let target = equation.target;
            let preds: Vec<usize> = model
                .paths
                .iter()
                .filter(|(_, to)| *to == target)
                .map(|(from, _)| *from)
                .collect();
            let beta = &candidate.params.slopes[class][eq_index];
            for (m, &from) in preds.iter().enumerate() {
                path_matrix[from][target] = beta[m];
            }
            let intercept = candidate.params.intercepts[class][eq_index];
            let mut ss_res = 0.0;
            let mut weight_sum = 0.0;
            let mut weighted_mean = 0.0;
            for i in 0..n {
                let w = candidate.responsibilities[i][class];
                let mut fitted = intercept;
                for (m, column) in equation.x.iter().enumerate() {
                    fitted += beta[m] * column[i];
                }
                ss_res += w * (equation.y[i] - fitted).powi(2);
                weight_sum += w;
                weighted_mean += w * equation.y[i];
            }
            let mean = if weight_sum > 0.0 {
                weighted_mean / weight_sum
            } else {
                0.0
            };
            let mut ss_tot = 0.0;
            for i in 0..n {
                let w = candidate.responsibilities[i][class];
                ss_tot += w * (equation.y[i] - mean).powi(2);
            }
            r2[target] = if ss_tot > 0.0 {
                1.0 - ss_res / ss_tot
            } else {
                0.0
            };
            residual_variances[target] = candidate.params.variances[class][eq_index];
        }
        classes.push(FimixClass {
            class: class + 1,
            proportion: candidate.proportions[class],
            size: candidate.proportions[class] * n as f64,
            path_matrix,
            r2,
            residual_variances,
        });
    }

    let parameters: usize = (c - 1)
        + c * equations
            .iter()
            .map(|equation| equation.x.len() + 2)
            .sum::<usize>();
    let ll = candidate.log_likelihood;
    let q = parameters as f64;
    let nf = n as f64;
    let aic = -2.0 * ll + 2.0 * q;
    let bic = -2.0 * ll + q * nf.ln();
    let caic = -2.0 * ll + q * (nf.ln() + 1.0);
    let hq = if nf > 1.0 {
        -2.0 * ll + 2.0 * q * nf.ln().ln()
    } else {
        -2.0 * ll + 2.0 * q
    };
    let endogenous: Vec<String> = equations
        .iter()
        .map(|equation| model.constructs[equation.target].name.clone())
        .collect();

    Ok(FimixResult {
        segments: c,
        construct_names: base.construct_names,
        endogenous,
        log_likelihood: ll,
        aic,
        bic,
        caic,
        hq,
        entropy: entropy(&candidate.responsibilities, n, c),
        parameters,
        iterations: candidate.iterations,
        converged: candidate.converged,
        best_repetition,
        repetitions: fimix.repetitions,
        classes,
        responsibilities: candidate.responsibilities.clone(),
        assignment: candidate
            .responsibilities
            .iter()
            .map(|row| {
                row.iter()
                    .enumerate()
                    .max_by(|(_, a), (_, b)| a.total_cmp(b))
                    .map(|(class, _)| class)
                    .unwrap_or(0)
            })
            .collect(),
    })
}

/// Estimates FIMIX-PLS for every candidate number of segments and reports the
/// BIC- and AIC-optimal solutions.
pub fn fimix_select(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    segments: &[usize],
    repetitions: usize,
    max_iterations: usize,
    seed: u64,
) -> Result<FimixSelection> {
    fimix_select_with_cancel(
        dataset,
        model,
        options,
        segments,
        repetitions,
        max_iterations,
        seed,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn fimix_select_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    segments: &[usize],
    repetitions: usize,
    max_iterations: usize,
    seed: u64,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<FimixSelection> {
    if segments.is_empty() {
        return Err(PlsError::Numerical(
            "FIMIX selection needs at least one candidate segment count".into(),
        ));
    }
    let mut candidates = Vec::new();
    for &c in segments {
        crate::error::check_cancel(cancel)?;
        let settings = FimixOptions {
            segments: c,
            repetitions,
            max_iterations,
            seed,
            ..FimixOptions::default()
        };
        candidates.push(fimix_with_cancel(
            dataset, model, options, &settings, cancel,
        )?);
    }
    let best_bic = candidates
        .iter()
        .min_by(|a, b| a.bic.total_cmp(&b.bic))
        .map(|r| r.segments)
        .unwrap_or(1);
    let best_aic = candidates
        .iter()
        .min_by(|a, b| a.aic.total_cmp(&b.aic))
        .map(|r| r.segments)
        .unwrap_or(1);
    Ok(FimixSelection {
        candidates,
        best_bic_segments: best_bic,
        best_aic_segments: best_aic,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, Mode, ModelSpec, PathSpec};

    fn two_class_data() -> (Dataset, ResolvedModel) {
        let n = 300usize;
        let mut state = 424242u64;
        let mut next = || {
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
        for i in 0..n {
            let high = i % 2 == 0;
            let x = next();
            let (a, b) = if high { (0.9, 0.8) } else { (-0.7, -0.6) };
            let m = a * x + 0.55 * next();
            let y = b * m + 0.55 * next();
            rows.push(vec![
                x + 0.2 * next(),
                x + 0.2 * next(),
                x + 0.2 * next(),
                m + 0.2 * next(),
                m + 0.2 * next(),
                m + 0.2 * next(),
                y + 0.2 * next(),
                y + 0.2 * next(),
                y + 0.2 * next(),
            ]);
        }
        let columns = (0..9).map(|i| format!("x{i}")).collect();
        let dataset = Dataset::new(columns, rows).unwrap();
        let spec = ModelSpec {
            name: "fimix".into(),
            constructs: vec![
                ConstructSpec {
                    name: "X".into(),
                    indicators: vec!["x0".into(), "x1".into(), "x2".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "M".into(),
                    indicators: vec!["x3".into(), "x4".into(), "x5".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "Y".into(),
                    indicators: vec!["x6".into(), "x7".into(), "x8".into()],
                    mode: Mode::A,
                },
            ],
            paths: vec![
                PathSpec {
                    from: "X".into(),
                    to: "M".into(),
                },
                PathSpec {
                    from: "M".into(),
                    to: "Y".into(),
                },
            ],
        };
        let model = spec.resolve(&dataset).unwrap();
        (dataset, model)
    }

    #[test]
    fn detects_two_segments_with_different_paths() {
        let (dataset, model) = two_class_data();
        let result = fimix(
            &dataset,
            &model,
            &PlsOptions::default(),
            &FimixOptions {
                segments: 2,
                repetitions: 4,
                max_iterations: 400,
                tolerance: 1e-6,
                seed: 3,
            },
        )
        .unwrap();
        assert_eq!(result.classes.len(), 2);
        assert!(result.entropy > 0.4, "entropy {}", result.entropy);
        assert!(result.classes.iter().all(|c| c.proportion > 0.2));
        let x_to_m: Vec<f64> = result.classes.iter().map(|c| c.path_matrix[0][1]).collect();
        assert!(
            (x_to_m[0] - x_to_m[1]).abs() > 0.6,
            "class paths {x_to_m:?}"
        );
        assert!(result.bic.is_finite());
        let single = fimix(
            &dataset,
            &model,
            &PlsOptions::default(),
            &FimixOptions {
                segments: 1,
                repetitions: 1,
                max_iterations: 100,
                tolerance: 1e-6,
                seed: 3,
            },
        )
        .unwrap();
        assert!(
            result.bic < single.bic,
            "two segments BIC {} should beat one segment BIC {}",
            result.bic,
            single.bic
        );
    }
}
