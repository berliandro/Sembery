use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use statrs::distribution::{ContinuousCDF, StudentsT};

use crate::algorithm::{PlsOptions, PlsResult};
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::linalg;
use crate::model::{Mode, ResolvedModel};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IpmaPoint {
    pub construct: String,
    pub importance: f64,
    pub performance: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IpmaIndicatorPoint {
    pub construct: String,
    pub indicator: String,
    pub importance: f64,
    pub performance: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IpmaOuterWeight {
    pub construct: String,
    pub indicator: String,
    pub standardized_weight: f64,
    /// Unstandardised weight (standardised weight / indicator SD) normalised
    /// per construct to sum to one, matching SmartPLS IPMA rescaled weights.
    pub rescaled_weight: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IpmaResult {
    pub target: String,
    pub points: Vec<IpmaPoint>,
    /// Indicator-level IPMA (importance = standardised outer weight times the
    /// construct total effect on the target, performance = rescaled indicator mean).
    #[serde(default)]
    pub indicators: Vec<IpmaIndicatorPoint>,
    #[serde(default)]
    pub performance_scale: String,
    /// Rescaled outer weights for every indicator of every construct (IPMA
    /// model overlay: weights on indicator arrows).
    #[serde(default)]
    pub outer_weights: Vec<IpmaOuterWeight>,
    /// LV performance (0-100) of the target construct itself.
    #[serde(default)]
    pub target_performance: f64,
}

/// Importance-performance map analysis for one target construct.
///
/// Importance is the total effect on the target. Performance is the observed
/// construct score rescaled to 0..100; SmartPLS rescales from the indicators'
/// theoretical scale, which is a documented difference.
pub fn ipma(result: &PlsResult, model: &ResolvedModel, target: usize) -> Result<IpmaResult> {
    ipma_with_cancel(result, model, target, None)
}

/// Importance-performance map with cooperative cancellation checked before
/// computing and per construct.
pub fn ipma_with_cancel(
    result: &PlsResult,
    model: &ResolvedModel,
    target: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<IpmaResult> {
    crate::error::check_cancel(cancel)?;
    if target >= model.constructs.len() {
        return Err(PlsError::UnknownConstruct(target.to_string()));
    }
    let mut points = Vec::new();
    for (index, construct) in model.constructs.iter().enumerate() {
        crate::error::check_cancel(cancel)?;
        if index == target {
            continue;
        }
        let scores = &result.scores[index];
        let min = scores.iter().copied().fold(f64::INFINITY, f64::min);
        let max = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mean = linalg::mean_with_cancel(scores, cancel)?;
        let performance = if max > min {
            (mean - min) / (max - min) * 100.0
        } else {
            50.0
        };
        points.push(IpmaPoint {
            construct: construct.name.clone(),
            importance: result.total_effects[index][target],
            performance,
        });
    }
    Ok(IpmaResult {
        target: model.constructs[target].name.clone(),
        points,
        indicators: Vec::new(),
        performance_scale: "construct score min-max (0-100)".to_string(),
        outer_weights: Vec::new(),
        target_performance: 50.0,
    })
}

/// Importance-performance map with the theoretical (or observed) indicator
/// scale, as in SmartPLS.
///
/// When `scale` is `Some((min, max))` the performance of each indicator is
/// `(mean - min) / (max - min) * 100` using the theoretical scale. Without a
/// theoretical scale the observed indicator minimum and maximum are used.
/// Construct performance is the average of its indicators' performance.
pub fn ipma_with_scales(
    dataset: &Dataset,
    result: &PlsResult,
    model: &ResolvedModel,
    target: usize,
    scale: Option<(f64, f64)>,
) -> Result<IpmaResult> {
    ipma_with_scales_with_cancel(dataset, result, model, target, scale, None)
}

/// IPMA with a theoretical scale and cooperative cancellation.
pub fn ipma_with_scales_with_cancel(
    dataset: &Dataset,
    result: &PlsResult,
    model: &ResolvedModel,
    target: usize,
    scale: Option<(f64, f64)>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<IpmaResult> {
    ipma_with_indicator_scales_with_cancel(
        dataset,
        result,
        model,
        target,
        &std::collections::BTreeMap::new(),
        scale,
        cancel,
    )
}

/// IPMA with per-indicator theoretical scales (from `Project.indicator_settings`)
/// falling back to the global theoretical scale or the observed range.
pub fn ipma_with_indicator_scales(
    dataset: &Dataset,
    result: &PlsResult,
    model: &ResolvedModel,
    target: usize,
    indicator_scales: &std::collections::BTreeMap<String, (f64, f64)>,
    default_scale: Option<(f64, f64)>,
) -> Result<IpmaResult> {
    ipma_with_indicator_scales_with_cancel(
        dataset,
        result,
        model,
        target,
        indicator_scales,
        default_scale,
        None,
    )
}

/// IPMA with per-indicator scales and cooperative cancellation checked at the
/// start, per construct and inside the indicator and row loops.
pub fn ipma_with_indicator_scales_with_cancel(
    dataset: &Dataset,
    result: &PlsResult,
    model: &ResolvedModel,
    target: usize,
    indicator_scales: &std::collections::BTreeMap<String, (f64, f64)>,
    default_scale: Option<(f64, f64)>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<IpmaResult> {
    crate::error::check_cancel(cancel)?;
    if target >= model.constructs.len() {
        return Err(PlsError::UnknownConstruct(target.to_string()));
    }
    if let Some((min, max)) = default_scale {
        if !min.is_finite() || !max.is_finite() || max <= min {
            return Err(PlsError::Numerical(
                "IPMA scale maximum must be larger than the minimum".into(),
            ));
        }
    }
    for (name, (min, max)) in indicator_scales {
        if !min.is_finite() || !max.is_finite() || max <= min {
            return Err(PlsError::Numerical(format!(
                "IPMA scale for {name} must have a finite maximum larger than the minimum"
            )));
        }
    }
    let target_index = target;
    let n = dataset.n_obs();
    let mut points = Vec::new();
    let mut indicators = Vec::new();
    let mut outer_weights = Vec::new();
    let mut target_performance = 50.0;
    for (index, construct) in model.constructs.iter().enumerate() {
        crate::error::check_cancel(cancel)?;
        let importance = result.total_effects[index][target_index];
        let len = construct.indicators.len();
        // Indicator bounds, performances and unstandardised weights.
        let mut bounds: Vec<(f64, f64)> = Vec::with_capacity(len);
        let mut rescaled_raw: Vec<f64> = Vec::with_capacity(len);
        for (position, &column) in construct.indicators.iter().enumerate() {
            crate::error::check_cancel(cancel)?;
            let values = dataset.column_with_cancel(column, cancel)?;
            let mean = linalg::mean_with_cancel(&values, cancel)?;
            let indicator_name = &dataset.columns[column];
            let (min, max) = match indicator_scales
                .get(indicator_name)
                .copied()
                .or(default_scale)
            {
                Some(bounds) => bounds,
                None => (
                    values.iter().copied().fold(f64::INFINITY, f64::min),
                    values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                ),
            };
            let performance = if max > min {
                ((mean - min) / (max - min) * 100.0).clamp(0.0, 100.0)
            } else {
                50.0
            };
            if index != target_index {
                let weight = result
                    .weights
                    .get(index)
                    .and_then(|block| block.get(position))
                    .copied()
                    .unwrap_or(0.0);
                indicators.push(IpmaIndicatorPoint {
                    construct: construct.name.clone(),
                    indicator: indicator_name.clone(),
                    importance: weight * importance,
                    performance,
                });
            }
            let sd = linalg::sd_with_cancel(&values, cancel)?;
            let raw = if sd > 1e-12 {
                result.weights[index][position] / sd
            } else {
                0.0
            };
            rescaled_raw.push(raw);
            bounds.push((min, max));
        }
        let raw_sum: f64 = rescaled_raw.iter().sum();
        let rescaled_weights: Vec<f64> = if raw_sum.abs() > 1e-12 {
            rescaled_raw.iter().map(|value| value / raw_sum).collect()
        } else if len > 0 {
            vec![1.0 / len as f64; len]
        } else {
            Vec::new()
        };
        for (position, &column) in construct.indicators.iter().enumerate() {
            outer_weights.push(IpmaOuterWeight {
                construct: construct.name.clone(),
                indicator: dataset.columns[column].clone(),
                standardized_weight: result.weights[index][position],
                rescaled_weight: rescaled_weights[position],
            });
        }
        // LV performance = mean over rows of the rescaled outer weights times
        // rescaled indicator values (0-100).
        let mut row_means = Vec::with_capacity(n);
        for (row_index, row) in dataset.rows.iter().enumerate() {
            if row_index % 1024 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            let mut weighted = 0.0;
            let mut available_weight = 0.0;
            for (position, &column) in construct.indicators.iter().enumerate() {
                let value = row[column];
                if !value.is_finite() {
                    continue;
                }
                let (min, max) = bounds[position];
                let rescaled_value = if max > min {
                    ((value - min) / (max - min) * 100.0).clamp(0.0, 100.0)
                } else {
                    50.0
                };
                weighted += rescaled_weights[position] * rescaled_value;
                available_weight += rescaled_weights[position].abs();
            }
            if available_weight > 1e-12 {
                row_means.push((weighted / available_weight).clamp(0.0, 100.0));
            }
        }
        let performance = if row_means.is_empty() {
            50.0
        } else {
            row_means.iter().sum::<f64>() / row_means.len() as f64
        };
        if index == target_index {
            target_performance = performance;
        } else {
            points.push(IpmaPoint {
                construct: construct.name.clone(),
                importance,
                performance,
            });
        }
    }
    Ok(IpmaResult {
        target: model.constructs[target_index].name.clone(),
        points,
        indicators,
        performance_scale: match default_scale {
            Some((min, max)) => format!("theoretical scale [{min}, {max}] (0-100)"),
            None if !indicator_scales.is_empty() => {
                "indicator theoretical scales (0-100)".to_string()
            }
            None => "observed indicator min-max (0-100)".to_string(),
        },
        outer_weights,
        target_performance,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlsScResult {
    pub construct_names: Vec<String>,
    pub reliabilities: Vec<f64>,
    pub correlations: Vec<Vec<f64>>,
    pub path_matrix: Vec<Vec<f64>>,
    pub r2: Vec<f64>,
    pub loadings: Vec<Vec<f64>>,
    pub admissible: bool,
}

/// Consistent PLS (PLSc): correct construct correlations and loadings for
/// measurement error using rho_A, then re-estimate the structural paths.
pub fn plsc(dataset: &Dataset, model: &ResolvedModel, options: &PlsOptions) -> Result<PlsScResult> {
    plsc_with_cancel(dataset, model, options, None)
}

pub fn plsc_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<PlsScResult> {
    let base = crate::algorithm::estimate_with_cancel(dataset, model, options, cancel)?;
    let k = model.constructs.len();
    let mut admissible = true;
    let reliabilities: Vec<f64> = base
        .metrics
        .iter()
        .map(|metric| {
            if metric.mode == Mode::A && metric.rho_a > 0.0 && metric.rho_a <= 1.0 {
                metric.rho_a
            } else {
                if metric.mode == Mode::A {
                    admissible = false;
                }
                1.0
            }
        })
        .collect();

    let mut correlations = vec![vec![0.0; k]; k];
    for i in 0..k {
        crate::error::check_cancel(cancel)?;
        correlations[i][i] = 1.0;
        for j in (i + 1)..k {
            let denominator = (reliabilities[i] * reliabilities[j]).max(1e-12).sqrt();
            let value = (linalg::corr_with_cancel(&base.scores[i], &base.scores[j], cancel)?
                / denominator)
                .clamp(-1.0, 1.0);
            correlations[i][j] = value;
            correlations[j][i] = value;
        }
    }

    let mut loadings = base.loadings.clone();
    for (j, construct) in model.constructs.iter().enumerate() {
        if construct.mode != Mode::A {
            continue;
        }
        let ww: f64 = base.weights[j].iter().map(|weight| weight * weight).sum();
        if ww > 0.0 {
            for (position, loading) in loadings[j].iter_mut().enumerate() {
                *loading = reliabilities[j] * base.weights[j][position] / ww;
            }
        }
    }

    let mut path_matrix = vec![vec![0.0; k]; k];
    let mut r2 = vec![0.0; k];
    for target in 0..k {
        crate::error::check_cancel(cancel)?;
        let predecessors: Vec<usize> = model
            .paths
            .iter()
            .filter(|(_, to)| *to == target)
            .map(|(from, _)| *from)
            .collect();
        if predecessors.is_empty() {
            continue;
        }
        let system: Vec<Vec<f64>> = predecessors
            .iter()
            .map(|&row| {
                predecessors
                    .iter()
                    .map(|&column| correlations[row][column])
                    .collect()
            })
            .collect();
        let rhs: Vec<f64> = predecessors
            .iter()
            .map(|&row| correlations[row][target])
            .collect();
        let betas = linalg::solve_with_cancel(system, rhs, cancel)?
            .ok_or_else(|| PlsError::Numerical("PLSc structural system is singular".into()))?;
        for (position, &predecessor) in predecessors.iter().enumerate() {
            path_matrix[predecessor][target] = betas[position];
        }
        r2[target] = betas
            .iter()
            .enumerate()
            .map(|(row, &beta_row)| {
                betas
                    .iter()
                    .enumerate()
                    .map(|(column, &beta_column)| {
                        beta_row
                            * correlations[predecessors[row]][predecessors[column]]
                            * beta_column
                    })
                    .sum::<f64>()
            })
            .sum::<f64>();
    }

    Ok(PlsScResult {
        construct_names: base.construct_names,
        reliabilities,
        correlations,
        path_matrix,
        r2,
        loadings,
        admissible,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MgaOptions {
    pub group_column: String,
    pub group_a: f64,
    pub group_b: f64,
    /// Zero disables the permutation test.
    pub permutations: usize,
    pub seed: u64,
}

impl Default for MgaOptions {
    fn default() -> Self {
        Self {
            group_column: String::new(),
            group_a: 0.0,
            group_b: 1.0,
            permutations: 1000,
            seed: 42,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MgaPath {
    pub from: String,
    pub to: String,
    pub coefficient_a: f64,
    pub coefficient_b: f64,
    pub difference: f64,
    pub se_pooled: f64,
    pub t: f64,
    pub p_parametric: f64,
    pub p_permutation: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MgaResult {
    pub group_a: String,
    pub group_b: String,
    pub n_a: usize,
    pub n_b: usize,
    pub paths: Vec<MgaPath>,
}

fn coefficient_se(
    result: &PlsResult,
    model: &ResolvedModel,
    from: usize,
    to: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<f64> {
    crate::error::check_cancel(cancel)?;
    let predecessors: Vec<usize> = model
        .paths
        .iter()
        .filter(|(_, target)| *target == to)
        .map(|(source, _)| *source)
        .collect();
    if predecessors.len() <= 1 {
        return Ok(f64::NAN);
    }
    let n = result.scores[to].len();
    let y = &result.scores[to];

    let betas: Vec<f64> = predecessors
        .iter()
        .map(|&index| result.path_matrix[index][to])
        .collect();
    let mut residuals = Vec::with_capacity(n);
    for row in 0..n {
        if row % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        residuals.push(
            y[row]
                - predecessors
                    .iter()
                    .enumerate()
                    .map(|(position, _)| {
                        betas[position] * result.scores[predecessors[position]][row]
                    })
                    .sum::<f64>(),
        );
    }
    let ss_res: f64 = residuals.iter().map(|value| value * value).sum();
    let df = n as f64 - predecessors.len() as f64;
    if df <= 0.0 {
        return Ok(f64::NAN);
    }
    let sigma2 = ss_res / df;
    let mut xtx = vec![vec![0.0; predecessors.len()]; predecessors.len()];
    for row in 0..n {
        if row % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        for a in 0..predecessors.len() {
            for b in 0..predecessors.len() {
                xtx[a][b] +=
                    result.scores[predecessors[a]][row] * result.scores[predecessors[b]][row];
            }
        }
    }
    let inverse = match linalg::inverse_with_cancel(&xtx, cancel)? {
        Some(inverse) => inverse,
        None => return Ok(f64::NAN),
    };
    let position = predecessors.iter().position(|&index| index == from);
    Ok(match position {
        Some(position) => (sigma2 * inverse[position][position]).max(0.0).sqrt(),
        None => f64::NAN,
    })
}

fn path_values(result: &PlsResult, model: &ResolvedModel) -> Vec<f64> {
    model
        .paths
        .iter()
        .map(|&(from, to)| result.path_matrix[from][to])
        .collect()
}

/// Multigroup analysis with a parametric test and an optional permutation test.
pub fn mga(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    mga: &MgaOptions,
) -> Result<MgaResult> {
    mga_with_cancel(dataset, model, options, mga, None)
}

pub fn mga_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    mga: &MgaOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<MgaResult> {
    crate::error::check_cancel(cancel)?;
    let group_column = dataset
        .column_index(&mga.group_column)
        .ok_or_else(|| PlsError::UnknownColumn(mga.group_column.clone()))?;
    let group_a_rows: Vec<usize> = dataset
        .rows
        .iter()
        .enumerate()
        .filter(|(_, row)| (row[group_column] - mga.group_a).abs() < 1e-9)
        .map(|(index, _)| index)
        .collect();
    let group_b_rows: Vec<usize> = dataset
        .rows
        .iter()
        .enumerate()
        .filter(|(_, row)| (row[group_column] - mga.group_b).abs() < 1e-9)
        .map(|(index, _)| index)
        .collect();
    if group_a_rows.is_empty() || group_b_rows.is_empty() {
        return Err(PlsError::Numerical(
            "one of the MGA groups has no observations".into(),
        ));
    }

    let dataset_a = dataset.subset_rows_with_cancel(&group_a_rows, cancel)?;
    let dataset_b = dataset.subset_rows_with_cancel(&group_b_rows, cancel)?;
    let result_a = crate::algorithm::estimate_with_cancel(&dataset_a, model, options, cancel)?;
    let result_b = crate::algorithm::estimate_with_cancel(&dataset_b, model, options, cancel)?;

    let observed_a = path_values(&result_a, model);
    let observed_b = path_values(&result_b, model);
    let mut permutation_counts = vec![0usize; model.paths.len()];
    let mut permutation_total = 0usize;

    if mga.permutations > 0 {
        let mut rng = ChaCha8Rng::seed_from_u64(mga.seed);
        let mut labels: Vec<bool> = (0..dataset.n_obs())
            .map(|index| group_a_rows.contains(&index))
            .collect();
        for _ in 0..mga.permutations {
            crate::error::check_cancel(cancel)?;
            labels.shuffle(&mut rng);
            let rows_a: Vec<usize> = labels
                .iter()
                .enumerate()
                .filter(|(_, in_a)| **in_a)
                .map(|(index, _)| index)
                .collect();
            let rows_b: Vec<usize> = labels
                .iter()
                .enumerate()
                .filter(|(_, in_a)| !**in_a)
                .map(|(index, _)| index)
                .collect();
            let permuted_a = match crate::algorithm::estimate_with_cancel(
                &dataset.subset_rows_with_cancel(&rows_a, cancel)?,
                model,
                options,
                cancel,
            ) {
                Ok(result) => result,
                Err(crate::error::PlsError::Cancelled) => {
                    return Err(crate::error::PlsError::Cancelled);
                }
                Err(_) => continue,
            };
            let permuted_b = match crate::algorithm::estimate_with_cancel(
                &dataset.subset_rows_with_cancel(&rows_b, cancel)?,
                model,
                options,
                cancel,
            ) {
                Ok(result) => result,
                Err(crate::error::PlsError::Cancelled) => {
                    return Err(crate::error::PlsError::Cancelled);
                }
                Err(_) => continue,
            };
            let values_a = path_values(&permuted_a, model);
            let values_b = path_values(&permuted_b, model);
            for index in 0..model.paths.len() {
                if (values_a[index] - values_b[index]).abs()
                    >= (observed_a[index] - observed_b[index]).abs()
                {
                    permutation_counts[index] += 1;
                }
            }
            permutation_total += 1;
        }
    }

    let mut paths = Vec::new();
    for (index, &(from, to)) in model.paths.iter().enumerate() {
        let difference = observed_a[index] - observed_b[index];
        let se_a = coefficient_se(&result_a, model, from, to, cancel)?;
        let se_b = coefficient_se(&result_b, model, from, to, cancel)?;
        let se_pooled = if se_a.is_finite() && se_b.is_finite() {
            (se_a * se_a + se_b * se_b).sqrt()
        } else {
            f64::NAN
        };
        let (t, p_parametric) = if se_pooled.is_finite() && se_pooled > 0.0 {
            let t = difference / se_pooled;
            let numerator = (se_a * se_a + se_b * se_b).powi(2);
            let denominator = se_a.powi(4) / (dataset_a.n_obs() as f64 - 1.0)
                + se_b.powi(4) / (dataset_b.n_obs() as f64 - 1.0);
            let df = if denominator > 0.0 {
                numerator / denominator
            } else {
                1.0
            };
            let distribution = StudentsT::new(0.0, 1.0, df.max(1.0)).expect("student t");
            (t, 2.0 * (1.0 - distribution.cdf(t.abs())))
        } else {
            (f64::NAN, f64::NAN)
        };
        let p_permutation = if permutation_total > 0 {
            Some((permutation_counts[index] + 1) as f64 / (permutation_total + 1) as f64)
        } else {
            None
        };
        paths.push(MgaPath {
            from: model.constructs[from].name.clone(),
            to: model.constructs[to].name.clone(),
            coefficient_a: observed_a[index],
            coefficient_b: observed_b[index],
            difference,
            se_pooled,
            t,
            p_parametric,
            p_permutation,
        });
    }

    Ok(MgaResult {
        group_a: mga.group_a.to_string(),
        group_b: mga.group_b.to_string(),
        n_a: dataset_a.n_obs(),
        n_b: dataset_b.n_obs(),
        paths,
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NcaCeiling {
    /// Ceiling envelopment with free disposal hull (step function).
    #[default]
    CeFdh,
    /// Ceiling regression through the upper-left corner points of CE-FDH.
    CrFdh,
    /// Linear-programming style supporting ceiling line (maximises the empty
    /// area above a non-decreasing line that stays above all observations).
    CrLp,
}

impl NcaCeiling {
    pub fn label(self) -> &'static str {
        match self {
            NcaCeiling::CeFdh => "CE-FDH",
            NcaCeiling::CrFdh => "CR-FDH",
            NcaCeiling::CrLp => "CR-LP",
        }
    }
}

fn default_bottleneck_steps() -> usize {
    10
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NcaOptions {
    /// Numerical ceiling-search resolution (legacy Sembery field; unchanged
    /// default 100 so existing numerical results stay intact).
    pub steps: usize,
    /// Number of steps for the bottleneck table (SmartPLS default 10, i.e.
    /// 0%, 10%, ..., 100% of the outcome range).
    #[serde(default = "default_bottleneck_steps")]
    pub bottleneck_steps: usize,
    pub permutations: usize,
    pub seed: u64,
    #[serde(default)]
    pub ceiling: NcaCeiling,
}

impl Default for NcaOptions {
    fn default() -> Self {
        Self {
            steps: 100,
            bottleneck_steps: default_bottleneck_steps(),
            permutations: 5000,
            seed: 42,
            ceiling: NcaCeiling::CeFdh,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NcaPoint {
    pub x: f64,
    pub ceiling: f64,
}

/// One row of the NCA bottleneck table for the requested outcome level.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NcaBottleneckRow {
    /// Outcome level in percent of its observed range (0..=100).
    pub outcome_percent: f64,
    /// Outcome value at this level on its original scale.
    pub outcome_value: f64,
    /// Required condition level on its original scale; `None` displays NN
    /// (not necessary) as documented by SmartPLS, or when the ceiling line does
    /// not constrain this outcome level.
    pub required: Option<f64>,
    /// Number of observations that do not reach the required condition level.
    pub count: usize,
    /// Percentage of observations below the required condition level.
    pub percentile: f64,
}

fn nan_value() -> f64 {
    f64::NAN
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NcaResult {
    pub cause: String,
    pub outcome: String,
    #[serde(default)]
    pub ceiling_type: NcaCeiling,
    pub effect_size: f64,
    pub p_value: Option<f64>,
    pub ceiling: Vec<NcaPoint>,
    /// Bottleneck table with `bottleneck_steps + 1` rows (SmartPLS default 10
    /// steps => 0%, 10%, ..., 100%).
    #[serde(default)]
    pub bottleneck: Vec<NcaBottleneckRow>,
    /// Number of observations strictly above the selected ceiling line.
    /// `None` for legacy JSON files written before Wave 8 and for degenerate
    /// data with a constant condition or outcome.
    #[serde(default)]
    pub observations_above_ceiling: Option<usize>,
    /// Percentage (0..=100) of observations on or below the selected ceiling
    /// line (SmartPLS "Accuracy"); NaN in legacy JSON or degenerate data.
    #[serde(default = "nan_value")]
    pub accuracy: f64,
    /// Slope of the CR-FDH line in the normalised unit scope (0..=1) used by
    /// `ceiling` points; NaN in legacy JSON or degenerate data.
    #[serde(default = "nan_value")]
    pub cr_fdh_slope: f64,
    /// Intercept of the CR-FDH line in the normalised unit scope (0..=1);
    /// NaN in legacy JSON or degenerate data.
    #[serde(default = "nan_value")]
    pub cr_fdh_intercept: f64,
    /// Percentage (0..=100) of the condition range in which the condition does
    /// not constrain the outcome under the selected ceiling line; NaN in
    /// legacy JSON or degenerate data.
    #[serde(default = "nan_value")]
    pub condition_inefficiency: f64,
    /// Percentage (0..=100) of the outcome range that is not constrained by the
    /// condition under the selected ceiling line; NaN in legacy JSON or
    /// degenerate data.
    #[serde(default = "nan_value")]
    pub outcome_inefficiency: f64,
}

fn ceiling_groups(x: &[f64], y: &[f64]) -> Vec<(f64, f64)> {
    let mut points: Vec<(f64, f64)> = x.iter().copied().zip(y.iter().copied()).collect();
    points.sort_by(|left, right| left.0.total_cmp(&right.0));
    let mut groups: Vec<(f64, f64)> = Vec::new();
    for (x_value, y_value) in points {
        if let Some(last) = groups.last_mut() {
            if (last.0 - x_value).abs() < 1e-9 {
                if y_value > last.1 {
                    last.1 = y_value;
                }
                continue;
            }
        }
        groups.push((x_value, y_value));
    }
    let mut running = f64::NEG_INFINITY;
    for group in groups.iter_mut() {
        running = running.max(group.1);
        group.1 = running;
    }
    groups
}

/// Normalises x and y to [0, 1]; returns None when either variable is constant.
fn normalize_pair(x: &[f64], y: &[f64]) -> Option<(Vec<f64>, Vec<f64>)> {
    if x.is_empty() || x.len() != y.len() {
        return None;
    }
    let x_min = x.iter().copied().fold(f64::INFINITY, f64::min);
    let x_max = x.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let y_min = y.iter().copied().fold(f64::INFINITY, f64::min);
    let y_max = y.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if x_max <= x_min || y_max <= y_min {
        return None;
    }
    let nx = x.iter().map(|v| (v - x_min) / (x_max - x_min)).collect();
    let ny = y.iter().map(|v| (v - y_min) / (y_max - y_min)).collect();
    Some((nx, ny))
}

/// Area of the unit square above the line y = a + b x:
/// exact integral over [0, 1] of clamp(1 - a - b x, 0, 1).
fn area_above_line(a: f64, b: f64) -> f64 {
    if b.abs() < 1e-12 {
        return if a >= 1.0 {
            0.0
        } else if a <= 0.0 {
            1.0
        } else {
            1.0 - a
        };
    }
    let mut breaks = vec![0.0, 1.0];
    for boundary in [0.0, 1.0] {
        let x = (boundary - a) / b;
        if x > 0.0 && x < 1.0 {
            breaks.push(x);
        }
    }
    breaks.sort_by(|left, right| left.total_cmp(right));
    breaks.dedup_by(|left, right| (*left - *right).abs() < 1e-12);
    let mut total = 0.0;
    for pair in breaks.windows(2) {
        let xl = pair[0];
        let xr = pair[1];
        let mid = 0.5 * (xl + xr);
        let line = a + b * mid;
        if line >= 1.0 {
            continue;
        }
        if line <= 0.0 {
            total += xr - xl;
        } else {
            total += (1.0 - a) * (xr - xl) - 0.5 * b * (xr * xr - xl * xl);
        }
    }
    total.clamp(0.0, 1.0)
}

fn line_ceiling_points(a: f64, b: f64) -> Vec<NcaPoint> {
    (0..=20)
        .map(|i| {
            let x = i as f64 / 20.0;
            NcaPoint {
                x,
                ceiling: (a + b * x).clamp(0.0, 1.0),
            }
        })
        .collect()
}

/// CR-FDH: OLS regression line through the upper-left edges (CE-FDH peers)
/// of the CE-FDH step function. Flat step segments do not create peers.
/// Dul (2016): CR-FDH regresses on the points where the vertical part of the
/// CE-FDH ceiling occurs (the envelope's increasing corner points).
fn cr_fdh_line(nx: &[f64], ny: &[f64]) -> (f64, f64) {
    let groups = ceiling_groups(nx, ny);
    if groups.is_empty() {
        return (0.0, 0.0);
    }
    let peers: Vec<(f64, f64)> = groups
        .iter()
        .enumerate()
        .filter(|(index, (_, y))| *index == 0 || *y > groups[*index - 1].1 + 1e-12)
        .map(|(_, point)| *point)
        .collect();
    if peers.len() < 2 {
        return (peers.first().map(|point| point.1).unwrap_or(0.0), 0.0);
    }
    let m = peers.len() as f64;
    let mean_x = peers.iter().map(|g| g.0).sum::<f64>() / m;
    let mean_y = peers.iter().map(|g| g.1).sum::<f64>() / m;
    let mut sxx = 0.0;
    let mut sxy = 0.0;
    for &(x, y) in &peers {
        sxx += (x - mean_x).powi(2);
        sxy += (x - mean_x) * (y - mean_y);
    }
    let slope = if sxx > 1e-15 { sxy / sxx } else { 0.0 };
    let intercept = mean_y - slope * mean_x;
    (intercept, slope)
}

/// CR-LP: line y = a + b x (b >= 0) above all observations that maximises the
/// empty area above it in the unit scope. For a given slope the smallest valid
/// intercept is a(b) = max_i(y_i - b x_i); the slope is found by a grid search
/// with golden-section refinement.
fn cr_lp_line(nx: &[f64], ny: &[f64]) -> (f64, f64) {
    let intercept_for = |b: f64| -> f64 {
        let mut a = f64::NEG_INFINITY;
        for (&x, &y) in nx.iter().zip(ny) {
            a = a.max(y - b * x);
        }
        a
    };
    let effect_for = |b: f64| -> f64 { area_above_line(intercept_for(b), b) };
    let mut best_b = 0.0;
    let mut best_d = effect_for(0.0);
    let steps = 100usize;
    let max_b = 5.0;
    for i in 1..=steps {
        let b = max_b * i as f64 / steps as f64;
        let d = effect_for(b);
        if d > best_d {
            best_d = d;
            best_b = b;
        }
    }
    let mut low = (best_b - max_b / steps as f64).max(0.0);
    let mut high = best_b + max_b / steps as f64;
    let phi = (5.0_f64.sqrt() - 1.0) / 2.0;
    let mut c = high - phi * (high - low);
    let mut d = low + phi * (high - low);
    let mut fc = effect_for(c);
    let mut fd = effect_for(d);
    for _ in 0..60 {
        if fc > fd {
            high = d;
            d = c;
            fd = fc;
            c = high - phi * (high - low);
            fc = effect_for(c);
        } else {
            low = c;
            c = d;
            fc = fd;
            d = low + phi * (high - low);
            fd = effect_for(d);
        }
    }
    let b = 0.5 * (low + high);
    let a = intercept_for(b);
    if area_above_line(a, b) >= best_d {
        (a, b)
    } else {
        let a = intercept_for(best_b);
        (a, best_b)
    }
}

/// Diagnostics for the full NCA results table: ceiling accuracy, CR-FDH line
/// equation and condition/outcome inefficiency (SmartPLS results docs).
#[derive(Clone, Debug)]
struct NcaDiagnostics {
    observations_above_ceiling: Option<usize>,
    accuracy: f64,
    cr_fdh_slope: f64,
    cr_fdh_intercept: f64,
    condition_inefficiency: f64,
    outcome_inefficiency: f64,
}

/// Percentages of the condition and outcome ranges not constrained by a linear
/// ceiling line y = intercept + slope * x in the unit scope [0, 1]^2.
fn linear_ceiling_inefficiencies(intercept: f64, slope: f64) -> (f64, f64) {
    // Outcome range below the ceiling at the minimum condition level (x = 0)
    // is not constrained by the condition.
    let outcome = intercept.clamp(0.0, 1.0) * 100.0;
    // Condition levels beyond the point where the line reaches the maximum
    // outcome (y = 1) do not constrain the outcome.
    let condition = if slope > 1e-12 {
        let x_max = ((1.0 - intercept) / slope).clamp(0.0, 1.0);
        (1.0 - x_max) * 100.0
    } else if intercept >= 1.0 {
        100.0
    } else {
        0.0
    };
    (condition, outcome)
}

/// Percentages of the condition and outcome ranges not constrained by the
/// CE-FDH step ceiling.
fn ce_fdh_inefficiencies(groups: &[(f64, f64)]) -> (f64, f64) {
    let Some(&(_, first_step)) = groups.first() else {
        return (f64::NAN, f64::NAN);
    };
    let outcome = first_step.clamp(0.0, 1.0) * 100.0;
    let x_at_max = groups
        .iter()
        .find(|(_, y)| *y >= 1.0 - 1e-12)
        .map(|(x, _)| *x)
        .unwrap_or(1.0)
        .clamp(0.0, 1.0);
    let condition = (1.0 - x_at_max) * 100.0;
    (condition, outcome)
}

fn observations_above_ceiling(
    nx: &[f64],
    ny: &[f64],
    line_at: impl Fn(f64) -> f64,
) -> (usize, f64) {
    let above = nx
        .iter()
        .zip(ny.iter())
        .filter(|(x, y)| **y > line_at(**x) + 1e-9)
        .count();
    let accuracy = 100.0 * (nx.len() - above) as f64 / nx.len().max(1) as f64;
    (above, accuracy)
}

fn nca_diagnostics(x: &[f64], y: &[f64], ceiling: NcaCeiling) -> NcaDiagnostics {
    let unavailable = NcaDiagnostics {
        observations_above_ceiling: None,
        accuracy: f64::NAN,
        cr_fdh_slope: f64::NAN,
        cr_fdh_intercept: f64::NAN,
        condition_inefficiency: f64::NAN,
        outcome_inefficiency: f64::NAN,
    };
    let Some((nx, ny)) = normalize_pair(x, y) else {
        return unavailable;
    };
    let (cr_intercept, cr_slope) = cr_fdh_line(&nx, &ny);
    let groups = ceiling_groups(&nx, &ny);
    let (above, accuracy, condition_inefficiency, outcome_inefficiency) = match ceiling {
        NcaCeiling::CeFdh => {
            // By definition the CE-FDH step ceiling envelopes every observation
            // (no observation lies above it); compute the count explicitly.
            let (above, accuracy) = observations_above_ceiling(&nx, &ny, |x_value| {
                groups
                    .iter()
                    .rev()
                    .find(|(group_x, _)| *group_x <= x_value + 1e-9)
                    .map(|(_, step)| *step)
                    .unwrap_or(f64::NEG_INFINITY)
            });
            let (condition, outcome) = ce_fdh_inefficiencies(&groups);
            (above, accuracy, condition, outcome)
        }
        NcaCeiling::CrFdh => {
            let (above, accuracy) =
                observations_above_ceiling(&nx, &ny, |x_value| cr_intercept + cr_slope * x_value);
            let (condition, outcome) = linear_ceiling_inefficiencies(cr_intercept, cr_slope);
            (above, accuracy, condition, outcome)
        }
        NcaCeiling::CrLp => {
            let (intercept, slope) = cr_lp_line(&nx, &ny);
            let (above, accuracy) =
                observations_above_ceiling(&nx, &ny, |x_value| intercept + slope * x_value);
            let (condition, outcome) = linear_ceiling_inefficiencies(intercept, slope);
            (above, accuracy, condition, outcome)
        }
    };
    NcaDiagnostics {
        observations_above_ceiling: Some(above),
        accuracy,
        cr_fdh_slope: cr_slope,
        cr_fdh_intercept: cr_intercept,
        condition_inefficiency,
        outcome_inefficiency,
    }
}

/// Effect size and ceiling points for the chosen ceiling technique on raw data.
fn nca_ceiling(x: &[f64], y: &[f64], ceiling: NcaCeiling, _steps: usize) -> (f64, Vec<NcaPoint>) {
    let Some((nx, ny)) = normalize_pair(x, y) else {
        return (0.0, Vec::new());
    };
    match ceiling {
        NcaCeiling::CeFdh => {
            let groups = ceiling_groups(&nx, &ny);
            let mut area = 0.0;
            for index in 0..groups.len().saturating_sub(1) {
                let width = groups[index + 1].0 - groups[index].0;
                area += (1.0 - groups[index].1.clamp(0.0, 1.0)) * width;
            }
            let points = groups
                .into_iter()
                .map(|(x, y)| NcaPoint {
                    x,
                    ceiling: y.clamp(0.0, 1.0),
                })
                .collect();
            (area.clamp(0.0, 1.0), points)
        }
        NcaCeiling::CrFdh => {
            let (a, b) = cr_fdh_line(&nx, &ny);
            let d = area_above_line(a, b);
            (d, line_ceiling_points(a, b))
        }
        NcaCeiling::CrLp => {
            let (a, b) = cr_lp_line(&nx, &ny);
            let d = area_above_line(a, b);
            (d, line_ceiling_points(a, b))
        }
    }
}

fn nca_effect(x: &[f64], y: &[f64], steps: usize, ceiling: NcaCeiling) -> f64 {
    nca_ceiling(x, y, ceiling, steps).0
}

/// Inverts the ceiling line: minimum condition level in [0, 1] required to
/// reach normalized outcome level `y0`. `None` is NN (not necessary).
fn nca_required_level(nx: &[f64], ny: &[f64], ceiling: NcaCeiling, y0: f64) -> Option<f64> {
    match ceiling {
        NcaCeiling::CeFdh => {
            let groups = ceiling_groups(nx, ny);
            if groups.is_empty() || y0 <= groups[0].1 + 1e-12 {
                return None;
            }
            groups
                .iter()
                .find(|(_, y)| *y >= y0 - 1e-12)
                .map(|(x, _)| *x)
        }
        NcaCeiling::CrFdh => {
            let (a, b) = cr_fdh_line(nx, ny);
            if y0 <= a + 1e-12 || b <= 1e-12 {
                return None;
            }
            let x = (y0 - a) / b;
            if x <= 1.0 + 1e-9 {
                Some(x.clamp(0.0, 1.0))
            } else {
                None
            }
        }
        NcaCeiling::CrLp => {
            let (a, b) = cr_lp_line(nx, ny);
            if y0 <= a + 1e-12 || b <= 1e-12 {
                return None;
            }
            let x = (y0 - a) / b;
            if x <= 1.0 + 1e-9 {
                Some(x.clamp(0.0, 1.0))
            } else {
                None
            }
        }
    }
}

/// Builds the NCA bottleneck table for outcome levels 0%, ..., 100% of the
/// observed outcome range (SmartPLS steps default 10).
fn nca_bottleneck_table(
    x: &[f64],
    y: &[f64],
    ceiling: NcaCeiling,
    steps: usize,
) -> Vec<NcaBottleneckRow> {
    let steps = steps.max(1);
    let Some((nx, ny)) = normalize_pair(x, y) else {
        return Vec::new();
    };
    let x_min = x.iter().copied().fold(f64::INFINITY, f64::min);
    let x_max = x.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let y_min = y.iter().copied().fold(f64::INFINITY, f64::min);
    let y_max = y.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let x_range = x_max - x_min;
    let y_range = y_max - y_min;
    let n = x.len();
    (0..=steps)
        .map(|index| {
            let percent = 100.0 * index as f64 / steps as f64;
            let y0 = index as f64 / steps as f64;
            let outcome_value = y_min + y_range * y0;
            let required =
                nca_required_level(&nx, &ny, ceiling, y0).map(|x_level| x_min + x_range * x_level);
            let (required_value, count, percentile) = match required {
                Some(value) => {
                    let count = x
                        .iter()
                        .filter(|observation| **observation + 1e-9 < value)
                        .count();
                    (Some(value), count, 100.0 * count as f64 / n.max(1) as f64)
                }
                None => (None, 0, 0.0),
            };
            NcaBottleneckRow {
                outcome_percent: percent,
                outcome_value,
                required: required_value,
                count,
                percentile,
            }
        })
        .collect()
}

/// Necessary condition analysis with a permutation test and bottleneck table.
///
/// Supported ceiling lines are CE-FDH (default), CR-FDH and CR-LP.
pub fn nca(
    dataset: &Dataset,
    cause: &str,
    outcome: &str,
    options: &NcaOptions,
) -> Result<NcaResult> {
    nca_with_cancel(dataset, cause, outcome, options, None)
}

pub fn nca_with_cancel(
    dataset: &Dataset,
    cause: &str,
    outcome: &str,
    options: &NcaOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<NcaResult> {
    crate::error::check_cancel(cancel)?;
    let cause_column = dataset
        .column_index(cause)
        .ok_or_else(|| PlsError::UnknownColumn(cause.into()))?;
    let outcome_column = dataset
        .column_index(outcome)
        .ok_or_else(|| PlsError::UnknownColumn(outcome.into()))?;
    let x = dataset.column_with_cancel(cause_column, cancel)?;
    let y = dataset.column_with_cancel(outcome_column, cancel)?;
    let (observed, ceiling) = nca_ceiling(&x, &y, options.ceiling, options.steps);
    let diagnostics = nca_diagnostics(&x, &y, options.ceiling);
    let bottleneck = nca_bottleneck_table(&x, &y, options.ceiling, options.bottleneck_steps);

    // Docs (NCA_PERMUTATION): the permutation p value is the share of shuffled
    // datasets with an effect size at least as large as the original one, and
    // no p value is shown if the original effect size is zero.
    let mut p_value = None;
    if observed > 0.0 && options.permutations > 0 {
        let mut rng = ChaCha8Rng::seed_from_u64(options.seed);
        let mut shuffled = y.clone();
        let mut count = 0usize;
        for permutation in 0..options.permutations {
            if permutation % 64 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            shuffled.shuffle(&mut rng);
            if nca_effect(&x, &shuffled, options.steps, options.ceiling) >= observed {
                count += 1;
            }
        }
        p_value = Some(count as f64 / options.permutations as f64);
    }

    Ok(NcaResult {
        cause: cause.to_string(),
        outcome: outcome.to_string(),
        ceiling_type: options.ceiling,
        effect_size: observed,
        p_value,
        ceiling,
        bottleneck,
        observations_above_ceiling: diagnostics.observations_above_ceiling,
        accuracy: diagnostics.accuracy,
        cr_fdh_slope: diagnostics.cr_fdh_slope,
        cr_fdh_intercept: diagnostics.cr_fdh_intercept,
        condition_inefficiency: diagnostics.condition_inefficiency,
        outcome_inefficiency: diagnostics.outcome_inefficiency,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Coefficient {
    pub name: String,
    pub estimate: f64,
    pub se: f64,
    pub t: f64,
    pub p: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RegressionResult {
    pub outcome: String,
    pub coefficients: Vec<Coefficient>,
    pub r2: f64,
    pub adjusted_r2: f64,
    pub n: usize,
}

/// Ordinary least squares with an intercept and classical standard errors.
pub fn linear_regression(
    dataset: &Dataset,
    outcome: &str,
    predictors: &[String],
) -> Result<RegressionResult> {
    linear_regression_with_cancel(dataset, outcome, predictors, None)
}

/// Ordinary least squares with cooperative cancellation checked before
/// computing and inside the cross-product loop.
pub fn linear_regression_with_cancel(
    dataset: &Dataset,
    outcome: &str,
    predictors: &[String],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<RegressionResult> {
    crate::error::check_cancel(cancel)?;
    if predictors.is_empty() {
        return Err(PlsError::Numerical(
            "regression needs at least one predictor".into(),
        ));
    }
    let outcome_column = dataset
        .column_index(outcome)
        .ok_or_else(|| PlsError::UnknownColumn(outcome.into()))?;
    let predictor_columns: Vec<usize> = predictors
        .iter()
        .map(|name| {
            dataset
                .column_index(name)
                .ok_or_else(|| PlsError::UnknownColumn(name.clone()))
        })
        .collect::<Result<Vec<_>>>()?;
    let n = dataset.n_obs();
    let p = predictor_columns.len();
    if n <= p + 1 {
        return Err(PlsError::Numerical(
            "not enough observations for the regression".into(),
        ));
    }

    let y = dataset.column_with_cancel(outcome_column, cancel)?;
    let mean_y = linalg::mean_with_cancel(&y, cancel)?;
    let mut y_centered = Vec::with_capacity(n);
    for (index, value) in y.iter().enumerate() {
        if index % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        y_centered.push(value - mean_y);
    }
    let mut x_centered: Vec<Vec<f64>> = Vec::with_capacity(p);
    for &column in &predictor_columns {
        crate::error::check_cancel(cancel)?;
        let values = dataset.column_with_cancel(column, cancel)?;
        let mean = linalg::mean_with_cancel(&values, cancel)?;
        let mut centered = Vec::with_capacity(values.len());
        for (index, value) in values.iter().enumerate() {
            if index % 4096 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            centered.push(value - mean);
        }
        x_centered.push(centered);
    }

    let betas = linalg::ols_with_cancel(&y_centered, &x_centered, cancel)?
        .ok_or_else(|| PlsError::Numerical("regression design is singular".into()))?;
    let mut predicted: Vec<f64> = Vec::with_capacity(n);
    for row in 0..n {
        if row % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        predicted.push(
            x_centered
                .iter()
                .enumerate()
                .map(|(position, column)| betas[position] * column[row])
                .sum(),
        );
    }
    let mut ss_res: f64 = 0.0;
    let mut ss_tot: f64 = 0.0;
    for (index, (actual, fitted)) in y_centered.iter().zip(&predicted).enumerate() {
        if index % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        ss_res += (actual - fitted).powi(2);
        ss_tot += actual * actual;
    }
    let r2 = if ss_tot > 0.0 {
        1.0 - ss_res / ss_tot
    } else {
        0.0
    };
    let adjusted_r2 = 1.0 - (1.0 - r2) * (n as f64 - 1.0) / (n as f64 - p as f64 - 1.0);

    let df = n as f64 - p as f64 - 1.0;
    let sigma2 = ss_res / df;
    let mut xtx = vec![vec![0.0; p]; p];
    for row in 0..n {
        if row % 1024 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        for a in 0..p {
            for b in 0..p {
                xtx[a][b] += x_centered[a][row] * x_centered[b][row];
            }
        }
    }
    let inverse = linalg::inverse_with_cancel(&xtx, cancel)?
        .ok_or_else(|| PlsError::Numerical("regression design is singular".into()))?;
    let distribution = StudentsT::new(0.0, 1.0, df.max(1.0)).expect("student t");

    let mut coefficients = Vec::new();
    let mut x_means = Vec::with_capacity(p);
    for &column in &predictor_columns {
        crate::error::check_cancel(cancel)?;
        let column_values = dataset.column_with_cancel(column, cancel)?;
        x_means.push(linalg::mean_with_cancel(&column_values, cancel)?);
    }
    let intercept = mean_y
        - predictor_columns
            .iter()
            .enumerate()
            .map(|(position, _)| betas[position] * x_means[position])
            .sum::<f64>();
    let mut intercept_factor = 1.0 / n as f64;
    for a in 0..p {
        for b in 0..p {
            intercept_factor += x_means[a] * inverse[a][b] * x_means[b];
        }
    }
    let intercept_se = (sigma2 * intercept_factor).max(0.0).sqrt();
    let intercept_t = if intercept_se > 0.0 {
        intercept / intercept_se
    } else {
        f64::NAN
    };
    let intercept_p = if intercept_t.is_finite() {
        2.0 * (1.0 - distribution.cdf(intercept_t.abs()))
    } else {
        f64::NAN
    };
    coefficients.push(Coefficient {
        name: "(Intercept)".into(),
        estimate: intercept,
        se: intercept_se,
        t: intercept_t,
        p: intercept_p,
    });
    for (position, name) in predictors.iter().enumerate() {
        let se = (sigma2 * inverse[position][position]).max(0.0).sqrt();
        let t = if se > 0.0 {
            betas[position] / se
        } else {
            f64::NAN
        };
        let p = if t.is_finite() {
            2.0 * (1.0 - distribution.cdf(t.abs()))
        } else {
            f64::NAN
        };
        coefficients.push(Coefficient {
            name: name.clone(),
            estimate: betas[position],
            se,
            t,
            p,
        });
    }

    Ok(RegressionResult {
        outcome: outcome.to_string(),
        coefficients,
        r2,
        adjusted_r2,
        n,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithm::estimate;
    use crate::model::{ConstructSpec, ModelSpec, PathSpec};

    fn data() -> Dataset {
        let mut rows = Vec::new();
        let mut state = 12345u64;
        let mut next = || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((state >> 33) as f64 / (u32::MAX as f64)) - 0.5
        };
        for _ in 0..150 {
            let x = next();
            let m = 0.7 * x + 0.5 * next();
            let y = 0.6 * m + 0.5 * next();
            rows.push(vec![
                x + 0.1 * next(),
                x + 0.1 * next(),
                m + 0.1 * next(),
                m + 0.1 * next(),
                y + 0.1 * next(),
                y + 0.1 * next(),
                if x > 0.0 { 1.0 } else { 0.0 },
            ]);
        }
        Dataset::new(
            vec![
                "x1".into(),
                "x2".into(),
                "m1".into(),
                "m2".into(),
                "y1".into(),
                "y2".into(),
                "g".into(),
            ],
            rows,
        )
        .unwrap()
    }

    fn model() -> ModelSpec {
        ModelSpec {
            name: "test".into(),
            constructs: vec![
                ConstructSpec {
                    name: "X".into(),
                    indicators: vec!["x1".into(), "x2".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "M".into(),
                    indicators: vec!["m1".into(), "m2".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "Y".into(),
                    indicators: vec!["y1".into(), "y2".into()],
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
                PathSpec {
                    from: "X".into(),
                    to: "Y".into(),
                },
            ],
        }
    }

    #[test]
    fn ipma_has_finite_points() {
        let dataset = data();
        let spec = model();
        let resolved = spec.resolve(&dataset).unwrap();
        let result = estimate(&dataset, &resolved, &PlsOptions::default()).unwrap();
        let ipma = ipma(&result, &resolved, 2).unwrap();
        assert!(ipma.points.iter().all(|point| point.importance.is_finite()));
        assert!(
            ipma.points
                .iter()
                .all(|point| (0.0..=100.0).contains(&point.performance))
        );
    }

    #[test]
    fn plsc_returns_admissible_correlations() {
        let dataset = data();
        let spec = model();
        let resolved = spec.resolve(&dataset).unwrap();
        let result = plsc(&dataset, &resolved, &PlsOptions::default()).unwrap();
        assert!(
            result
                .correlations
                .iter()
                .flatten()
                .all(|value| value.abs() <= 1.0)
        );
    }

    #[test]
    fn regression_recovers_positive_slope() {
        let dataset = data();
        let result = linear_regression(&dataset, "y1", &["x1".into()]).unwrap();
        assert!(result.coefficients[1].estimate > 0.0);
        assert!(result.r2 > 0.0);
    }

    #[test]
    fn nca_effect_is_bounded() {
        let dataset = data();
        let result = nca(
            &dataset,
            "x1",
            "y1",
            &NcaOptions {
                permutations: 10,
                ..Default::default()
            },
        )
        .unwrap();
        assert!((0.0..=1.0).contains(&result.effect_size));
    }

    #[test]
    fn nca_bottleneck_table_has_documented_steps_and_ce_fdh_levels() {
        let rows = vec![
            vec![1.0, 1.0],
            vec![2.0, 2.0],
            vec![3.0, 2.0],
            vec![4.0, 4.0],
            vec![5.0, 5.0],
        ];
        let dataset = Dataset::new(vec!["cause".into(), "outcome".into()], rows).unwrap();
        let options = NcaOptions {
            permutations: 0,
            ..Default::default()
        };
        assert_eq!(options.bottleneck_steps, 10);
        let result = nca(&dataset, "cause", "outcome", &options).unwrap();
        assert_eq!(result.bottleneck.len(), 11);
        assert!((result.bottleneck[0].outcome_percent - 0.0).abs() < 1e-12);
        assert!((result.bottleneck[10].outcome_percent - 100.0).abs() < 1e-12);
        // 0% outcome level is not constrained by the ceiling (NN).
        assert!(result.bottleneck[0].required.is_none());
        assert_eq!(result.bottleneck[0].count, 0);
        // Normalized CE-FDH ceiling jumps at x=0.25 (y=0.25): 10% and 20%
        // outcome levels require condition value 2.0 (x=1 below => 20%).
        let row10 = &result.bottleneck[1];
        assert!((row10.outcome_value - 1.4).abs() < 1e-9);
        assert!((row10.required.unwrap() - 2.0).abs() < 1e-9);
        assert_eq!(row10.count, 1);
        assert!((row10.percentile - 20.0).abs() < 1e-9);
        // 30%..50% outcome levels require x=4.0 (three observations below).
        let row40 = &result.bottleneck[4];
        assert!((row40.outcome_value - 2.6).abs() < 1e-9);
        assert!((row40.required.unwrap() - 4.0).abs() < 1e-9);
        assert_eq!(row40.count, 3);
        assert!((row40.percentile - 60.0).abs() < 1e-9);
        // 100% outcome level requires the maximum condition value 5.0.
        let last = &result.bottleneck[10];
        assert!((last.outcome_value - 5.0).abs() < 1e-9);
        assert!((last.required.unwrap() - 5.0).abs() < 1e-9);
        assert_eq!(last.count, 4);
        // SmartPLS bottleneck granularity is independent of the numerical
        // ceiling-search resolution field.
        let twenty = NcaOptions {
            bottleneck_steps: 20,
            permutations: 0,
            ..Default::default()
        };
        let result20 = nca(&dataset, "cause", "outcome", &twenty).unwrap();
        assert_eq!(result20.bottleneck.len(), 21);
        assert!((result20.bottleneck[2].outcome_percent - 10.0).abs() < 1e-12);
        assert_eq!(result20.effect_size, result.effect_size);
    }

    #[test]
    fn nca_supports_cr_fdh_and_cr_lp_ceilings() {
        let rows: Vec<Vec<f64>> = (0..=100)
            .map(|i| {
                let value = i as f64 / 100.0;
                vec![value, value]
            })
            .collect();
        let dataset = Dataset::new(vec!["cause".into(), "outcome".into()], rows).unwrap();
        for ceiling in [NcaCeiling::CeFdh, NcaCeiling::CrFdh, NcaCeiling::CrLp] {
            let result = nca(
                &dataset,
                "cause",
                "outcome",
                &NcaOptions {
                    permutations: 0,
                    ceiling,
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(result.ceiling_type, ceiling);
            assert!(
                (result.effect_size - 0.5).abs() < 0.03,
                "{ceiling:?} effect {}",
                result.effect_size
            );
            assert!(!result.ceiling.is_empty());
        }
    }

    #[test]
    fn nca_cr_fdh_regresses_only_on_envelope_peers() {
        let rows = vec![
            vec![1.0, 1.0],
            vec![2.0, 4.0],
            vec![3.0, 4.0],
            vec![4.0, 4.0],
            vec![5.0, 5.0],
        ];
        let dataset = Dataset::new(vec!["cause".into(), "outcome".into()], rows).unwrap();
        let cr = nca(
            &dataset,
            "cause",
            "outcome",
            &NcaOptions {
                permutations: 0,
                ceiling: NcaCeiling::CrFdh,
                ..Default::default()
            },
        )
        .unwrap();
        // Peers are (0,0), (0.25,0.75), (1,1): OLS line intercept 3/13,
        // slope 11/13; at x=0.5 the ceiling is 17/26.
        let point = cr
            .ceiling
            .iter()
            .min_by(|left, right| (left.x - 0.5).abs().total_cmp(&(right.x - 0.5).abs()))
            .unwrap();
        assert!(
            (point.ceiling - 17.0 / 26.0).abs() < 1e-9,
            "{}",
            point.ceiling
        );
    }

    #[test]
    fn nca_permutation_p_value_is_documented_share_and_zero_effect_is_none() {
        let rows = vec![
            vec![1.0, 1.0],
            vec![2.0, 2.0],
            vec![3.0, 2.0],
            vec![4.0, 4.0],
            vec![4.5, 3.0],
            vec![5.0, 5.0],
        ];
        let dataset = Dataset::new(vec!["cause".into(), "outcome".into()], rows.clone()).unwrap();
        let options = NcaOptions {
            permutations: 120,
            seed: 11,
            ceiling: NcaCeiling::CeFdh,
            ..Default::default()
        };
        let result = nca(&dataset, "cause", "outcome", &options).unwrap();
        assert!(result.effect_size > 0.0);
        let x = dataset.column(0);
        let y = dataset.column(1);
        let mut rng = ChaCha8Rng::seed_from_u64(options.seed);
        let mut shuffled = y.clone();
        let mut count = 0usize;
        for _ in 0..options.permutations {
            shuffled.shuffle(&mut rng);
            if nca_effect(&x, &shuffled, options.steps, options.ceiling) >= result.effect_size {
                count += 1;
            }
        }
        let expected = count as f64 / options.permutations as f64;
        assert!((result.p_value.unwrap() - expected).abs() < 1e-12);

        // A flat outcome has zero effect size; docs state no p value is shown.
        let flat_rows = (1..=6).map(|i| vec![i as f64, 2.0]).collect();
        let flat = Dataset::new(vec!["cause".into(), "outcome".into()], flat_rows).unwrap();
        let zero = nca(
            &flat,
            "cause",
            "outcome",
            &NcaOptions {
                permutations: 50,
                seed: 11,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(zero.effect_size, 0.0);
        assert!(zero.p_value.is_none());
    }

    #[test]
    fn nca_cr_fdh_is_linear_regression_through_ce_fdh_ceiling_points() {
        // Official docs: CR-FDH is a simple linear regression line through the
        // data points that constitute the CE-FDH line.
        let rows: Vec<Vec<f64>> = (0..=100)
            .map(|i| {
                let value = i as f64 / 100.0;
                vec![value, value]
            })
            .collect();
        let dataset = Dataset::new(vec!["cause".into(), "outcome".into()], rows).unwrap();
        let ce = nca(
            &dataset,
            "cause",
            "outcome",
            &NcaOptions {
                permutations: 0,
                ceiling: NcaCeiling::CeFdh,
                ..Default::default()
            },
        )
        .unwrap();
        let m = ce.ceiling.len() as f64;
        let mean_x = ce.ceiling.iter().map(|point| point.x).sum::<f64>() / m;
        let mean_y = ce.ceiling.iter().map(|point| point.ceiling).sum::<f64>() / m;
        let sxx = ce
            .ceiling
            .iter()
            .map(|point| (point.x - mean_x).powi(2))
            .sum::<f64>();
        let sxy = ce
            .ceiling
            .iter()
            .map(|point| (point.x - mean_x) * (point.ceiling - mean_y))
            .sum::<f64>();
        let slope = sxy / sxx;
        let intercept = mean_y - slope * mean_x;
        let cr = nca(
            &dataset,
            "cause",
            "outcome",
            &NcaOptions {
                permutations: 0,
                ceiling: NcaCeiling::CrFdh,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(!cr.ceiling.is_empty());
        for point in &cr.ceiling {
            let expected = (intercept + slope * point.x).clamp(0.0, 1.0);
            assert!(
                (point.ceiling - expected).abs() < 1e-9,
                "CR-FDH point {} does not lie on the CE-FDH OLS line (expected {expected}, got {})",
                point.x,
                point.ceiling
            );
        }
    }

    #[test]
    fn nca_results_table_exposes_accuracy_cr_fdh_line_and_inefficiencies() {
        // Normalised fixture (cause in [0, 1], outcome in [0, 1]):
        // CE-FDH step groups: (0,0.2),(0.1,0.4),(0.2,0.6),(0.3,0.8),(0.4,1.0),
        // then 1.0 at x=0.6, 0.8 and 1.0. CE-FDH reaches the maximum outcome at
        // x=0.4 -> condition inefficiency 60%; first step 0.2 -> outcome
        // inefficiency 20%; no observation lies above the step ceiling.
        // CR-FDH OLS through the CE-FDH peers (the rising corner points
        // (0,0.2)..(0.4,1.0), excluding the flat top segment): line
        // y = 0.2 + 2x; no observation lies above it (accuracy 100%);
        // condition inefficiency = (1-0.4)*100 = 60%, outcome
        // inefficiency = 0.2*100 = 20%, effect size = 0.5*0.4*0.8 = 0.16.
        let rows = vec![
            vec![0.0, 0.2],
            vec![0.1, 0.4],
            vec![0.2, 0.6],
            vec![0.3, 0.8],
            vec![0.4, 1.0],
            vec![0.6, 0.5],
            vec![0.8, 0.2],
            vec![1.0, 0.0],
        ];
        let dataset = Dataset::new(vec!["cause".into(), "outcome".into()], rows).unwrap();
        let ce = nca(
            &dataset,
            "cause",
            "outcome",
            &NcaOptions {
                permutations: 0,
                ceiling: NcaCeiling::CeFdh,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(ce.observations_above_ceiling, Some(0));
        assert!((ce.accuracy - 100.0).abs() < 1e-9);
        assert!((ce.condition_inefficiency - 60.0).abs() < 1e-9);
        assert!((ce.outcome_inefficiency - 20.0).abs() < 1e-9);
        assert!((ce.cr_fdh_slope - 2.0).abs() < 1e-9);
        assert!((ce.cr_fdh_intercept - 0.2).abs() < 1e-9);
        assert!((ce.effect_size - 0.20).abs() < 1e-9);

        let cr = nca(
            &dataset,
            "cause",
            "outcome",
            &NcaOptions {
                permutations: 0,
                ceiling: NcaCeiling::CrFdh,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(cr.observations_above_ceiling, Some(0));
        assert!((cr.accuracy - 100.0).abs() < 1e-9);
        assert!((cr.condition_inefficiency - 60.0).abs() < 1e-9);
        assert!((cr.outcome_inefficiency - 20.0).abs() < 1e-9);
        assert!((cr.cr_fdh_slope - 2.0).abs() < 1e-9);
        assert!((cr.cr_fdh_intercept - 0.2).abs() < 1e-9);
        // Straight CR-FDH line: effect size = 1/2 (1 - CI) (1 - OI) when the
        // line crosses y=1 inside the scope and intercept is non-negative.
        let expected_d = 0.5
            * (1.0 - cr.condition_inefficiency / 100.0)
            * (1.0 - cr.outcome_inefficiency / 100.0);
        assert!(
            (cr.effect_size - expected_d).abs() < 1e-3,
            "CR-FDH effect {} vs documented inefficiency relation {expected_d}",
            cr.effect_size
        );

        // CR-LP envelopes all observations (accuracy 100%) and reports the
        // same CR-FDH line diagnostics.
        let lp = nca(
            &dataset,
            "cause",
            "outcome",
            &NcaOptions {
                permutations: 0,
                ceiling: NcaCeiling::CrLp,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(lp.observations_above_ceiling, Some(0));
        assert!((lp.accuracy - 100.0).abs() < 1e-9);
        assert!((lp.cr_fdh_slope - 2.0).abs() < 1e-9);
        assert!((lp.cr_fdh_intercept - 0.2).abs() < 1e-9);

        // Degenerate data (constant outcome) has no ceiling line diagnostics.
        let flat_rows = vec![vec![0.0, 5.0], vec![0.5, 5.0], vec![1.0, 5.0]];
        let flat = Dataset::new(vec!["cause".into(), "outcome".into()], flat_rows).unwrap();
        let zero = nca(
            &flat,
            "cause",
            "outcome",
            &NcaOptions {
                permutations: 0,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(zero.observations_above_ceiling, None);
        assert!(zero.accuracy.is_nan());
        assert!(zero.cr_fdh_slope.is_nan());
        assert!(zero.cr_fdh_intercept.is_nan());
        assert!(zero.condition_inefficiency.is_nan());
        assert!(zero.outcome_inefficiency.is_nan());
    }

    #[test]
    fn nca_ce_fdh_envelopes_observations_and_bottleneck_counts_match_docs() {
        let rows = vec![
            vec![1.0, 1.0],
            vec![2.0, 2.0],
            vec![3.0, 2.0],
            vec![4.0, 4.0],
            vec![4.5, 3.0],
            vec![5.0, 5.0],
        ];
        let dataset = Dataset::new(vec!["cause".into(), "outcome".into()], rows.clone()).unwrap();
        let options = NcaOptions {
            permutations: 40,
            ceiling: NcaCeiling::CeFdh,
            ..Default::default()
        };
        let result = nca(&dataset, "cause", "outcome", &options).unwrap();
        assert!(result.effect_size > 0.0);
        assert!(matches!(result.p_value, Some(p) if (0.0..=1.0).contains(&p)));
        // Documented CE-FDH: step-shaped outermost observations, no observation above.
        assert!(result.ceiling.len() >= 2);
        assert!(
            result
                .ceiling
                .windows(2)
                .all(|pair| pair[0].x <= pair[1].x + 1e-12)
        );
        assert!(
            result
                .ceiling
                .windows(2)
                .all(|pair| pair[0].ceiling <= pair[1].ceiling + 1e-12)
        );
        let x_min = 1.0;
        let x_max = 5.0;
        let y_min = 1.0;
        let y_max = 5.0;
        for row in &rows {
            let nx = (row[0] - x_min) / (x_max - x_min);
            let ny = (row[1] - y_min) / (y_max - y_min);
            let step = result
                .ceiling
                .iter()
                .rev()
                .find(|point| point.x <= nx + 1e-9)
                .expect("ceiling has a point at or before every observation");
            assert!(
                ny <= step.ceiling + 1e-9,
                "observation ({nx}, {ny}) above ceiling {}",
                step.ceiling
            );
        }
        // Bottled neck counts/percentiles follow the documented definitions and
        // required condition levels do not decrease as the outcome level rises.
        let mut previous_required = f64::NEG_INFINITY;
        for (index, row) in result.bottleneck.iter().enumerate() {
            assert!((row.outcome_percent - index as f64 * 10.0).abs() < 1e-9);
            match row.required {
                Some(required) => {
                    let count = rows
                        .iter()
                        .filter(|observation| observation[0] + 1e-9 < required)
                        .count();
                    assert_eq!(row.count, count);
                    assert!(
                        (row.percentile - 100.0 * count as f64 / rows.len() as f64).abs() < 1e-9
                    );
                    assert!(required + 1e-9 >= previous_required);
                    previous_required = required;
                }
                None => {
                    assert_eq!(row.count, 0);
                    assert_eq!(row.percentile, 0.0);
                }
            }
        }
    }

    #[test]
    fn ipma_with_scales_reports_indicator_performance() {
        let dataset = data();
        let resolved = model().resolve(&dataset).unwrap();
        let result = estimate(&dataset, &resolved, &PlsOptions::default()).unwrap();
        let scaled = ipma_with_scales(&dataset, &result, &resolved, 2, Some((-1.0, 1.0))).unwrap();
        assert!(!scaled.indicators.is_empty());
        assert!(scaled.performance_scale.contains("theoretical"));
        assert!(
            scaled
                .indicators
                .iter()
                .all(|point| (0.0..=100.0).contains(&point.performance))
        );
        assert!(
            scaled
                .points
                .iter()
                .all(|point| (0.0..=100.0).contains(&point.performance))
        );
        let observed = ipma_with_scales(&dataset, &result, &resolved, 2, None).unwrap();
        assert!(observed.performance_scale.contains("observed"));

        // Per-indicator theoretical scales override the global/observed range.
        let mut indicator_scales = std::collections::BTreeMap::new();
        for name in &dataset.columns {
            indicator_scales.insert(name.clone(), (1.0_f64, 5.0_f64));
        }
        let per_indicator =
            ipma_with_indicator_scales(&dataset, &result, &resolved, 2, &indicator_scales, None)
                .unwrap();
        assert_eq!(
            per_indicator.performance_scale,
            "indicator theoretical scales (0-100)"
        );
        assert!(
            per_indicator
                .indicators
                .iter()
                .all(|point| (0.0..=100.0).contains(&point.performance))
        );
        // A different theoretical range changes performance accordingly.
        let centered =
            ipma_with_scales(&dataset, &result, &resolved, 2, Some((-2.0, 2.0))).unwrap();
        let mut narrow = std::collections::BTreeMap::new();
        narrow.insert(dataset.columns[0].clone(), (-2.0_f64, 2.0_f64));
        let narrow_result =
            ipma_with_indicator_scales(&dataset, &result, &resolved, 2, &narrow, None).unwrap();
        assert!(
            narrow_result.indicators[0].performance > per_indicator.indicators[0].performance,
            "centered indicator scale should raise performance above the [1, 5] clamp"
        );
        assert!(
            (narrow_result.indicators[0].performance - centered.indicators[0].performance).abs()
                < 1e-9
        );
        let invalid = ipma_with_indicator_scales(
            &dataset,
            &result,
            &resolved,
            2,
            &narrow
                .keys()
                .map(|name| (name.clone(), (5.0_f64, 1.0_f64)))
                .collect(),
            None,
        );
        assert!(invalid.is_err());
        // Rescaled outer weights sum to 1 per construct and LV performance is
        // weighted by those rescaled weights rather than a plain item average.
        assert!(!per_indicator.outer_weights.is_empty());
        for name in dataset.columns.iter().take(3) {
            // Constructs X, M, Y each have 3 indicators; check the active ones.
            let _ = name;
        }
        for construct_name in ["X", "M", "Y"] {
            let sum: f64 = per_indicator
                .outer_weights
                .iter()
                .filter(|weight| weight.construct == construct_name)
                .map(|weight| weight.rescaled_weight)
                .sum();
            assert!(
                (sum - 1.0).abs() < 1e-9,
                "{construct_name} weights sum {sum}"
            );
        }
        assert!(per_indicator.target_performance.is_finite());
        assert!(per_indicator.target_performance >= 0.0);
        let _ = scaled;
        // Indicator importance is the outer weight times construct importance.
        let x_point = per_indicator
            .points
            .iter()
            .find(|point| point.construct == "X")
            .unwrap();
        let x_first = per_indicator
            .indicators
            .iter()
            .find(|point| point.construct == "X")
            .unwrap();
        let x_weight = per_indicator
            .outer_weights
            .iter()
            .find(|weight| weight.construct == "X")
            .unwrap();
        assert!(
            (x_first.importance - x_weight.standardized_weight * x_point.importance).abs() < 1e-9
        );
    }
}
