use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use statrs::distribution::{ContinuousCDF, StudentsT};

use crate::algorithm::{PlsOptions, PlsResult, estimate};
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
pub struct IpmaResult {
    pub target: String,
    pub points: Vec<IpmaPoint>,
    /// Indicator-level IPMA (importance = total effect of the construct on the
    /// target, performance = rescaled indicator mean).
    #[serde(default)]
    pub indicators: Vec<IpmaIndicatorPoint>,
    #[serde(default)]
    pub performance_scale: String,
}

/// Importance-performance map analysis for one target construct.
///
/// Importance is the total effect on the target. Performance is the observed
/// construct score rescaled to 0..100; SmartPLS rescales from the indicators'
/// theoretical scale, which is a documented difference.
pub fn ipma(result: &PlsResult, model: &ResolvedModel, target: usize) -> Result<IpmaResult> {
    if target >= model.constructs.len() {
        return Err(PlsError::UnknownConstruct(target.to_string()));
    }
    let mut points = Vec::new();
    for (index, construct) in model.constructs.iter().enumerate() {
        if index == target {
            continue;
        }
        let scores = &result.scores[index];
        let min = scores.iter().copied().fold(f64::INFINITY, f64::min);
        let max = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mean = linalg::mean(scores);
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
    if target >= model.constructs.len() {
        return Err(PlsError::UnknownConstruct(target.to_string()));
    }
    if let Some((min, max)) = scale {
        if !min.is_finite() || !max.is_finite() || max <= min {
            return Err(PlsError::Numerical(
                "IPMA scale maximum must be larger than the minimum".into(),
            ));
        }
    }
    let mut points = Vec::new();
    let mut indicators = Vec::new();
    for (index, construct) in model.constructs.iter().enumerate() {
        if index == target {
            continue;
        }
        let importance = result.total_effects[index][target];
        let mut performance_sum = 0.0;
        let mut performance_count = 0usize;
        for &column in &construct.indicators {
            let values = dataset.column(column);
            let mean = linalg::mean(&values);
            let (min, max) = match scale {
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
            performance_sum += performance;
            performance_count += 1;
            indicators.push(IpmaIndicatorPoint {
                construct: construct.name.clone(),
                indicator: dataset.columns[column].clone(),
                importance,
                performance,
            });
        }
        points.push(IpmaPoint {
            construct: construct.name.clone(),
            importance,
            performance: if performance_count > 0 {
                performance_sum / performance_count as f64
            } else {
                50.0
            },
        });
    }
    Ok(IpmaResult {
        target: model.constructs[target].name.clone(),
        points,
        indicators,
        performance_scale: match scale {
            Some((min, max)) => format!("theoretical scale [{min}, {max}] (0-100)"),
            None => "observed indicator min-max (0-100)".to_string(),
        },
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
    let base = estimate(dataset, model, options)?;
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
        correlations[i][i] = 1.0;
        for j in (i + 1)..k {
            let denominator = (reliabilities[i] * reliabilities[j]).max(1e-12).sqrt();
            let value =
                (linalg::corr(&base.scores[i], &base.scores[j]) / denominator).clamp(-1.0, 1.0);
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
        let betas = linalg::solve(system, rhs)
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
            permutations: 500,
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

fn coefficient_se(result: &PlsResult, model: &ResolvedModel, from: usize, to: usize) -> f64 {
    let predecessors: Vec<usize> = model
        .paths
        .iter()
        .filter(|(_, target)| *target == to)
        .map(|(source, _)| *source)
        .collect();
    if predecessors.len() <= 1 {
        return f64::NAN;
    }
    let n = result.scores[to].len();
    let y = &result.scores[to];

    let betas: Vec<f64> = predecessors
        .iter()
        .map(|&index| result.path_matrix[index][to])
        .collect();
    let residuals: Vec<f64> = (0..n)
        .map(|row| {
            y[row]
                - predecessors
                    .iter()
                    .enumerate()
                    .map(|(position, _)| {
                        betas[position] * result.scores[predecessors[position]][row]
                    })
                    .sum::<f64>()
        })
        .collect();
    let ss_res: f64 = residuals.iter().map(|value| value * value).sum();
    let df = n as f64 - predecessors.len() as f64;
    if df <= 0.0 {
        return f64::NAN;
    }
    let sigma2 = ss_res / df;
    let mut xtx = vec![vec![0.0; predecessors.len()]; predecessors.len()];
    for row in 0..n {
        for a in 0..predecessors.len() {
            for b in 0..predecessors.len() {
                xtx[a][b] +=
                    result.scores[predecessors[a]][row] * result.scores[predecessors[b]][row];
            }
        }
    }
    let inverse = match linalg::inverse(&xtx) {
        Some(inverse) => inverse,
        None => return f64::NAN,
    };
    let position = predecessors.iter().position(|&index| index == from);
    match position {
        Some(position) => (sigma2 * inverse[position][position]).max(0.0).sqrt(),
        None => f64::NAN,
    }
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

    let dataset_a = dataset.subset_rows(&group_a_rows);
    let dataset_b = dataset.subset_rows(&group_b_rows);
    let result_a = estimate(&dataset_a, model, options)?;
    let result_b = estimate(&dataset_b, model, options)?;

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
            let permuted_a = match estimate(&dataset.subset_rows(&rows_a), model, options) {
                Ok(result) => result,
                Err(_) => continue,
            };
            let permuted_b = match estimate(&dataset.subset_rows(&rows_b), model, options) {
                Ok(result) => result,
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
        let se_a = coefficient_se(&result_a, model, from, to);
        let se_b = coefficient_se(&result_b, model, from, to);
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NcaOptions {
    pub steps: usize,
    pub permutations: usize,
    pub seed: u64,
    #[serde(default)]
    pub ceiling: NcaCeiling,
}

impl Default for NcaOptions {
    fn default() -> Self {
        Self {
            steps: 100,
            permutations: 500,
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NcaResult {
    pub cause: String,
    pub outcome: String,
    #[serde(default)]
    pub ceiling_type: NcaCeiling,
    pub effect_size: f64,
    pub p_value: Option<f64>,
    pub ceiling: Vec<NcaPoint>,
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
/// integral over [0, 1] of clamp(1 - a - b x, 0, 1).
fn area_above_line(a: f64, b: f64) -> f64 {
    let intervals = 64usize;
    let mut sum = 0.0;
    for i in 0..intervals {
        let x = (i as f64 + 0.5) / intervals as f64;
        sum += (1.0 - a - b * x).clamp(0.0, 1.0);
    }
    (sum / intervals as f64).clamp(0.0, 1.0)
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

/// CR-FDH: OLS regression line through the corner points of the CE-FDH step
/// function.
fn cr_fdh_line(nx: &[f64], ny: &[f64]) -> (f64, f64) {
    let groups = ceiling_groups(nx, ny);
    if groups.is_empty() {
        return (0.0, 0.0);
    }
    if groups.len() == 1 {
        return (groups[0].1, 0.0);
    }
    let m = groups.len() as f64;
    let mean_x = groups.iter().map(|g| g.0).sum::<f64>() / m;
    let mean_y = groups.iter().map(|g| g.1).sum::<f64>() / m;
    let mut sxx = 0.0;
    let mut sxy = 0.0;
    for &(x, y) in &groups {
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

/// Necessary condition analysis with a permutation test.
///
/// Supported ceiling lines are CE-FDH (default), CR-FDH and CR-LP.
pub fn nca(
    dataset: &Dataset,
    cause: &str,
    outcome: &str,
    options: &NcaOptions,
) -> Result<NcaResult> {
    let cause_column = dataset
        .column_index(cause)
        .ok_or_else(|| PlsError::UnknownColumn(cause.into()))?;
    let outcome_column = dataset
        .column_index(outcome)
        .ok_or_else(|| PlsError::UnknownColumn(outcome.into()))?;
    let x = dataset.column(cause_column);
    let y = dataset.column(outcome_column);
    let (observed, ceiling) = nca_ceiling(&x, &y, options.ceiling, options.steps);

    let mut p_value = None;
    if options.permutations > 0 {
        let mut rng = ChaCha8Rng::seed_from_u64(options.seed);
        let mut shuffled = y.clone();
        let mut count = 0usize;
        for _ in 0..options.permutations {
            shuffled.shuffle(&mut rng);
            if nca_effect(&x, &shuffled, options.steps, options.ceiling) >= observed {
                count += 1;
            }
        }
        p_value = Some((count + 1) as f64 / (options.permutations + 1) as f64);
    }

    Ok(NcaResult {
        cause: cause.to_string(),
        outcome: outcome.to_string(),
        ceiling_type: options.ceiling,
        effect_size: observed,
        p_value,
        ceiling,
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

    let y = dataset.column(outcome_column);
    let mean_y = linalg::mean(&y);
    let y_centered: Vec<f64> = y.iter().map(|value| value - mean_y).collect();
    let x_centered: Vec<Vec<f64>> = predictor_columns
        .iter()
        .map(|&column| {
            let values = dataset.column(column);
            let mean = linalg::mean(&values);
            values.iter().map(|value| value - mean).collect()
        })
        .collect();

    let betas = linalg::ols(&y_centered, &x_centered)
        .ok_or_else(|| PlsError::Numerical("regression design is singular".into()))?;
    let predicted: Vec<f64> = (0..n)
        .map(|row| {
            x_centered
                .iter()
                .enumerate()
                .map(|(position, column)| betas[position] * column[row])
                .sum()
        })
        .collect();
    let ss_res: f64 = y_centered
        .iter()
        .zip(&predicted)
        .map(|(actual, fitted)| (actual - fitted).powi(2))
        .sum();
    let ss_tot: f64 = y_centered.iter().map(|value| value * value).sum();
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
        for a in 0..p {
            for b in 0..p {
                xtx[a][b] += x_centered[a][row] * x_centered[b][row];
            }
        }
    }
    let inverse = linalg::inverse(&xtx)
        .ok_or_else(|| PlsError::Numerical("regression design is singular".into()))?;
    let distribution = StudentsT::new(0.0, 1.0, df.max(1.0)).expect("student t");

    let mut coefficients = Vec::new();
    let intercept = mean_y
        - predictor_columns
            .iter()
            .enumerate()
            .map(|(position, &column)| betas[position] * linalg::mean(&dataset.column(column)))
            .sum::<f64>();
    let x_means: Vec<f64> = predictor_columns
        .iter()
        .map(|&column| linalg::mean(&dataset.column(column)))
        .collect();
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
    }
}
