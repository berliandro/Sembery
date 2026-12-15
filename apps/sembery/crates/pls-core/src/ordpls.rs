//! Ordinal PLS-SEM (OrdPLS; Schuberth, Henseler & Dijkstra, 2018).
//!
//! Ordinal indicators are summarised by polychoric correlations and mixed
//! ordinal-metric pairs by polyserial correlations instead of Pearson
//! correlations. The resulting correlation matrix is used as input for the
//! PLS algorithm via a deterministic synthetic sample that reproduces it
//! (Cholesky factor times standard normal draws standardised to the matrix).
//! OrdPLS bootstrapping resamples the original observations, recomputes the
//! ordinal correlations and re-estimates the model.

#![allow(clippy::excessive_precision)]

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use statrs::distribution::{ContinuousCDF, Normal};

use crate::algorithm::{PlsOptions, PlsResult, estimate};
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::model::ResolvedModel;
use crate::resample::{BootstrapLoading, BootstrapOptions, BootstrapPath, summarize};

/// Classification of a column for ordinal correlation estimation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColumnKind {
    Metric,
    Ordinal,
}

fn standard_normal() -> Normal {
    Normal::new(0.0, 1.0).expect("standard normal")
}

fn normal_pdf(x: f64) -> f64 {
    (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt()
}

fn normal_cdf(x: f64) -> f64 {
    standard_normal().cdf(x)
}

fn standard_normal_quantile(p: f64) -> f64 {
    standard_normal().inverse_cdf(p)
}

// 8 positive Gauss-Legendre nodes on [-1, 1]; the 16-point rule uses +-nodes.
const GL_NODES: [f64; 8] = [
    0.09501250983763744,
    0.2816035507792589,
    0.4580167776572274,
    0.6178762444026438,
    0.7554044083550030,
    0.8656312023878318,
    0.9445750230732326,
    0.9894009349916499,
];
const GL_WEIGHTS: [f64; 8] = [
    0.1894506104550685,
    0.1826034150449236,
    0.16915651939500254,
    0.14959598881657673,
    0.12462897125553387,
    0.09515851168249278,
    0.06225352393864789,
    0.027152459411754095,
];

/// Bivariate standard normal CDF `P(X <= h, Y <= k)` with correlation `rho`.
pub fn bivariate_normal_cdf(h: f64, k: f64, rho: f64) -> f64 {
    if rho.abs() < 1e-12 {
        return normal_cdf(h) * normal_cdf(k);
    }
    if h <= -8.5 || k <= -8.5 {
        return 0.0;
    }
    if h > 8.5 && k > 8.5 {
        return 1.0;
    }
    let rho = rho.clamp(-0.999_999, 0.999_999);
    let upper = h.min(8.5);
    let lower = -8.5;
    if upper <= lower {
        return 0.0;
    }
    let mid = 0.5 * (upper + lower);
    let half = 0.5 * (upper - lower);
    let s = (1.0 - rho * rho).sqrt();
    let mut sum = 0.0;
    for (node, weight) in GL_NODES.iter().zip(GL_WEIGHTS.iter()) {
        let xp = mid + half * node;
        let xm = mid - half * node;
        let upper_term = (k - rho * xp) / s;
        let lower_term = (k - rho * xm) / s;
        sum += weight
            * (normal_pdf(xp) * normal_cdf(upper_term) + normal_pdf(xm) * normal_cdf(lower_term));
    }
    (half * sum).clamp(0.0, 1.0)
}

fn golden_max<F: Fn(f64) -> f64>(f: F, mut a: f64, mut b: f64, tol: f64) -> (f64, f64) {
    let phi = (5.0_f64.sqrt() - 1.0) / 2.0;
    let mut c = b - phi * (b - a);
    let mut d = a + phi * (b - a);
    let mut fc = f(c);
    let mut fd = f(d);
    for _ in 0..120 {
        if (b - a).abs() < tol {
            break;
        }
        if fc > fd {
            b = d;
            d = c;
            fd = fc;
            c = b - phi * (b - a);
            fc = f(c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + phi * (b - a);
            fd = f(d);
        }
    }
    let best = 0.5 * (a + b);
    (best, f(best))
}

/// An ordinal column is detected as integer-valued with 2 to 10 distinct values.
pub fn detect_column_kind(values: &[f64]) -> ColumnKind {
    if values.is_empty() {
        return ColumnKind::Metric;
    }
    let mut distinct: Vec<f64> = Vec::new();
    for &value in values {
        if (value - value.round()).abs() > 1e-9 || !value.is_finite() {
            return ColumnKind::Metric;
        }
        if !distinct.iter().any(|d| (d - value).abs() < 1e-9) {
            distinct.push(value);
        }
        if distinct.len() > 10 {
            return ColumnKind::Metric;
        }
    }
    if distinct.len() >= 2 {
        ColumnKind::Ordinal
    } else {
        ColumnKind::Metric
    }
}

pub fn detect_columns(dataset: &Dataset) -> Vec<ColumnKind> {
    (0..dataset.n_vars())
        .map(|j| detect_column_kind(&dataset.column(j)))
        .collect()
}

fn unique_sorted(values: &[f64]) -> Vec<f64> {
    let mut categories: Vec<f64> = Vec::new();
    for &value in values {
        if !categories.iter().any(|c| (c - value).abs() < 1e-9) {
            categories.push(value);
        }
    }
    categories.sort_by(|a, b| a.total_cmp(b));
    categories
}

fn category_index(categories: &[f64], value: f64) -> usize {
    categories
        .iter()
        .position(|c| (c - value).abs() < 1e-9)
        .unwrap_or(0)
}

/// Thresholds of the latent normal for the observed ordinal categories.
fn thresholds(values: &[f64], categories: &[f64]) -> Vec<f64> {
    let n = values.len();
    let mut thresholds = Vec::with_capacity(categories.len().saturating_sub(1));
    let mut cumulative = 0usize;
    for category in categories.iter().take(categories.len().saturating_sub(1)) {
        let count = values
            .iter()
            .filter(|value| (**value - *category).abs() < 1e-9)
            .count();
        cumulative += count;
        let proportion = (cumulative as f64 / n as f64).clamp(1e-6, 1.0 - 1e-6);
        thresholds.push(standard_normal_quantile(proportion));
    }
    thresholds
}

/// Polychoric correlation between two ordinal variables.
pub fn polychoric(x: &[f64], y: &[f64]) -> f64 {
    if x.len() != y.len() || x.is_empty() {
        return 0.0;
    }
    let n = x.len();
    let cx = unique_sorted(x);
    let cy = unique_sorted(y);
    if cx.len() < 2 || cy.len() < 2 {
        return 0.0;
    }
    let mut counts = vec![vec![0.0; cy.len()]; cx.len()];
    for (&a, &b) in x.iter().zip(y) {
        counts[category_index(&cx, a)][category_index(&cy, b)] += 1.0;
    }
    let tx_full: Vec<f64> = std::iter::once(-10.0)
        .chain(thresholds(x, &cx))
        .chain(std::iter::once(10.0))
        .collect();
    let ty_full: Vec<f64> = std::iter::once(-10.0)
        .chain(thresholds(y, &cy))
        .chain(std::iter::once(10.0))
        .collect();
    let log_likelihood = |rho: f64| -> f64 {
        let mut total = 0.0;
        for i in 0..cx.len() {
            for j in 0..cy.len() {
                let count = counts[i][j];
                if count <= 0.0 {
                    continue;
                }
                let probability = bivariate_normal_cdf(tx_full[i + 1], ty_full[j + 1], rho)
                    - bivariate_normal_cdf(tx_full[i], ty_full[j + 1], rho)
                    - bivariate_normal_cdf(tx_full[i + 1], ty_full[j], rho)
                    + bivariate_normal_cdf(tx_full[i], ty_full[j], rho);
                total += count * probability.clamp(1e-300, 1.0).ln();
            }
        }
        total
    };
    let _ = n;
    let (rho, ll) = golden_max(log_likelihood, -0.999, 0.999, 1e-6);
    let _ = ll;
    rho
}

/// Polyserial correlation between an ordinal variable and a metric variable.
/// The argument order follows `polyserial_correlation(ordinal, metric)`.
pub fn polyserial(ordinal: &[f64], metric: &[f64]) -> f64 {
    if ordinal.len() != metric.len() || ordinal.is_empty() {
        return 0.0;
    }
    let n = ordinal.len();
    let categories = unique_sorted(ordinal);
    if categories.len() < 2 {
        return 0.0;
    }
    let mean = crate::linalg::mean(metric);
    let sd = crate::linalg::sd(metric);
    if sd <= 1e-15 {
        return 0.0;
    }
    let z: Vec<f64> = metric.iter().map(|v| (v - mean) / sd).collect();
    let orda: Vec<usize> = ordinal
        .iter()
        .map(|&v| category_index(&categories, v))
        .collect();
    let tau = thresholds(ordinal, &categories);
    let mut bounds = Vec::with_capacity(categories.len() + 1);
    bounds.push(-10.0);
    bounds.extend(tau.iter().copied());
    bounds.push(10.0);
    let log_likelihood = |rho: f64| -> f64 {
        let s = (1.0 - rho * rho).sqrt();
        let mut total = 0.0;
        for i in 0..n {
            let c = orda[i];
            let upper = normal_cdf((bounds[c + 1] - rho * z[i]) / s);
            let lower = normal_cdf((bounds[c] - rho * z[i]) / s);
            let probability = (upper - lower).clamp(1e-300, 1.0);
            total += probability.ln();
        }
        total
    };
    let (rho, _) = golden_max(log_likelihood, -0.999, 0.999, 1e-6);
    rho
}

/// Correlation matrix that uses polychoric, polyserial and Pearson
/// correlations according to the detected column kinds.
pub fn ordinal_correlation_matrix(dataset: &Dataset) -> Vec<Vec<f64>> {
    ordinal_correlation_matrix_with(&detect_columns(dataset), dataset)
}

fn ordinal_correlation_matrix_with(kinds: &[ColumnKind], dataset: &Dataset) -> Vec<Vec<f64>> {
    let p = dataset.n_vars();
    let columns: Vec<Vec<f64>> = (0..p).map(|j| dataset.column(j)).collect();
    let mut r = vec![vec![0.0; p]; p];
    for i in 0..p {
        r[i][i] = 1.0;
        for j in (i + 1)..p {
            let value = match (kinds[i], kinds[j]) {
                (ColumnKind::Ordinal, ColumnKind::Ordinal) => polychoric(&columns[i], &columns[j]),
                (ColumnKind::Ordinal, ColumnKind::Metric) => polyserial(&columns[i], &columns[j]),
                (ColumnKind::Metric, ColumnKind::Ordinal) => polyserial(&columns[j], &columns[i]),
                (ColumnKind::Metric, ColumnKind::Metric) => {
                    crate::linalg::corr(&columns[i], &columns[j])
                }
            };
            let value = if value.is_finite() {
                value.clamp(-0.999, 0.999)
            } else {
                0.0
            };
            r[i][j] = value;
            r[j][i] = value;
        }
    }
    r
}

fn cholesky(matrix: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = matrix.len();
    let mut lower = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let mut sum = matrix[i][j];
            for k in 0..j {
                sum -= lower[i][k] * lower[j][k];
            }
            if i == j {
                if sum <= 1e-12 {
                    return None;
                }
                lower[i][j] = sum.sqrt();
            } else {
                lower[i][j] = sum / lower[j][j];
            }
        }
    }
    Some(lower)
}

/// Builds a synthetic sample whose correlation matrix approximates `r` and
/// estimates the PLS model on it.
fn estimate_from_correlation(
    r: &[Vec<f64>],
    n_sim: usize,
    columns: &[String],
    model: &ResolvedModel,
    options: &PlsOptions,
    seed: u64,
) -> Result<PlsResult> {
    let p = r.len();
    let mut factor = None;
    for ridge in [0.0, 1e-8, 1e-6, 1e-4, 1e-3, 1e-2, 5e-2] {
        let mut adjusted = r.to_vec();
        if ridge > 0.0 {
            let mut trace = 0.0;
            for i in 0..p {
                trace += adjusted[i][i];
            }
            for i in 0..p {
                adjusted[i][i] += ridge * trace / p as f64;
            }
        }
        if let Some(l) = cholesky(&adjusted) {
            factor = Some(l);
            break;
        }
    }
    let lower = factor.ok_or_else(|| {
        PlsError::Numerical("ordinal correlation matrix is not positive definite".into())
    })?;
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut rows: Vec<Vec<f64>> = Vec::with_capacity(n_sim);
    for _ in 0..n_sim {
        let mut normal_draws = vec![0.0; p];
        for value in normal_draws.iter_mut() {
            // Box-Muller with a guard against log(0).
            let u1: f64 = rng.random::<f64>().max(1e-12);
            let u2: f64 = rng.random::<f64>();
            *value = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
        }
        let mut row = vec![0.0; p];
        for i in 0..p {
            for j in 0..=i {
                row[i] += lower[i][j] * normal_draws[j];
            }
        }
        rows.push(row);
    }
    let synthetic = Dataset::new(columns.to_vec(), rows)?;
    estimate(&synthetic, model, options)
}

/// Reduces the dataset and model to the indicator columns used by the model,
/// re-indexing the model accordingly. Ordinal correlations are only computed
/// for these columns.
fn model_columns(dataset: &Dataset, model: &ResolvedModel) -> (Dataset, ResolvedModel) {
    let mut used: Vec<usize> = Vec::new();
    for construct in &model.constructs {
        for &column in &construct.indicators {
            if !used.contains(&column) {
                used.push(column);
            }
        }
    }
    let subset = dataset.subset_columns(&used);
    let mut mapped = model.clone();
    for construct in &mut mapped.constructs {
        for indicator in construct.indicators.iter_mut() {
            *indicator = used
                .iter()
                .position(|column| *column == *indicator)
                .unwrap_or(0);
        }
    }
    (subset, mapped)
}

/// Ordinal PLS-SEM estimation. Ordinal columns are detected automatically
/// (integer-valued with 2-10 distinct categories); all other columns are
/// treated as metric.
pub fn ordpls(dataset: &Dataset, model: &ResolvedModel, options: &PlsOptions) -> Result<PlsResult> {
    let (subset, mapped) = model_columns(dataset, model);
    let r = ordinal_correlation_matrix(&subset);
    let n_sim = dataset.n_obs().max(1000);
    // Deterministic seed so repeated runs on the same data are identical.
    let seed = 0x00DD_BA11_u64 ^ (dataset.n_obs() as u64).wrapping_mul(0x9E37_79B9);
    estimate_from_correlation(&r, n_sim, &subset.columns, &mapped, options, seed)
}

fn ordpls_with_seed(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    seed: u64,
) -> Result<PlsResult> {
    let (subset, mapped) = model_columns(dataset, model);
    let r = ordinal_correlation_matrix(&subset);
    let n_sim = dataset.n_obs().max(1000);
    estimate_from_correlation(&r, n_sim, &subset.columns, &mapped, options, seed)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OrdPlsBootstrapResult {
    pub samples: usize,
    pub successful: usize,
    pub level: f64,
    pub paths: Vec<BootstrapPath>,
    pub loadings: Vec<BootstrapLoading>,
}

/// Bootstrap for OrdPLS-SEM (ordinal bootstrap).
pub fn ordpls_bootstrap(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    bootstrap: &BootstrapOptions,
) -> Result<OrdPlsBootstrapResult> {
    if bootstrap.samples == 0 {
        return Err(PlsError::Numerical(
            "bootstrap samples must be positive".into(),
        ));
    }
    let original = ordpls(dataset, model, options)?;
    let n = dataset.n_obs();
    let k = model.constructs.len();
    let mut rng = ChaCha8Rng::seed_from_u64(bootstrap.seed);
    let mut direct_samples: Vec<Vec<f64>> = vec![Vec::new(); k * k];
    let mut total_samples: Vec<Vec<f64>> = vec![Vec::new(); k * k];
    let mut loading_samples: Vec<Vec<f64>> = vec![Vec::new(); original.indicator_names.len()];
    let mut successful = 0usize;
    for sample_index in 0..bootstrap.samples {
        let indices: Vec<usize> = (0..n).map(|_| rng.random_range(0..n)).collect();
        let sample = dataset.subset_rows(&indices);
        let result = match ordpls_with_seed(
            &sample,
            model,
            options,
            bootstrap.seed ^ (sample_index as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15),
        ) {
            Ok(result) if result.converged => result,
            _ => continue,
        };
        successful += 1;
        for i in 0..k {
            for j in 0..k {
                direct_samples[i * k + j].push(result.path_matrix[i][j]);
                total_samples[i * k + j].push(result.total_effects[i][j]);
            }
        }
        let mut flat = 0usize;
        for j in 0..k {
            for loading in &result.loadings[j] {
                loading_samples[flat].push(*loading);
                flat += 1;
            }
        }
    }
    if successful == 0 {
        return Err(PlsError::Numerical(
            "every ordinal bootstrap sample failed".into(),
        ));
    }
    let mut paths = Vec::new();
    for &(from, to) in &model.paths {
        let slot = from * k + to;
        let direct = summarize(
            original.path_matrix[from][to],
            &direct_samples[slot],
            bootstrap.level,
            bootstrap.bias_corrected,
        );
        let total = summarize(
            original.total_effects[from][to],
            &total_samples[slot],
            bootstrap.level,
            bootstrap.bias_corrected,
        );
        let indirect_samples: Vec<f64> = direct_samples[slot]
            .iter()
            .zip(total_samples[slot].iter())
            .map(|(direct, total)| total - direct)
            .collect();
        let indirect = summarize(
            original.total_effects[from][to] - original.path_matrix[from][to],
            &indirect_samples,
            bootstrap.level,
            bootstrap.bias_corrected,
        );
        paths.push(BootstrapPath {
            from: model.constructs[from].name.clone(),
            to: model.constructs[to].name.clone(),
            direct,
            indirect,
            total,
        });
    }
    let mut loadings = Vec::new();
    let mut flat = 0usize;
    for (j, construct) in model.constructs.iter().enumerate() {
        for (position, &column) in construct.indicators.iter().enumerate() {
            loadings.push(BootstrapLoading {
                construct: construct.name.clone(),
                indicator: dataset.columns[column].clone(),
                summary: summarize(
                    original.loadings[j][position],
                    &loading_samples[flat],
                    bootstrap.level,
                    bootstrap.bias_corrected,
                ),
            });
            flat += 1;
        }
    }
    Ok(OrdPlsBootstrapResult {
        samples: bootstrap.samples,
        successful,
        level: bootstrap.level,
        paths,
        loadings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, Mode, ModelSpec, PathSpec};

    fn bivar_normal_pair(state: &mut u64, rho: f64) -> (f64, f64) {
        let mut uniform = || {
            *state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((*state >> 11) as f64 / (1u64 << 53) as f64).max(1e-12)
        };
        let z1 = (-2.0 * uniform().ln()).sqrt() * (2.0 * std::f64::consts::PI * uniform()).cos();
        let z2 = (-2.0 * uniform().ln()).sqrt() * (2.0 * std::f64::consts::PI * uniform()).cos();
        (z1, rho * z1 + (1.0 - rho * rho).sqrt() * z2)
    }

    #[test]
    fn polychoric_recovers_latent_correlation() {
        let mut state = 1234567u64;
        let n = 900usize;
        let mut x = Vec::with_capacity(n);
        let mut y = Vec::with_capacity(n);
        for _ in 0..n {
            let (a, b) = bivar_normal_pair(&mut state, 0.6);
            // Discretise into three categories.
            x.push(if a < -0.5 {
                1.0
            } else if a < 0.5 {
                2.0
            } else {
                3.0
            });
            y.push(if b < -0.4 {
                1.0
            } else if b < 0.6 {
                2.0
            } else {
                3.0
            });
        }
        let estimate = polychoric(&x, &y);
        assert!((estimate - 0.6).abs() < 0.1, "polychoric {estimate}");
        assert!((bivariate_normal_cdf(0.0, 0.0, 0.5) - 0.3333333333).abs() < 1e-5);
        assert!((bivariate_normal_cdf(1.0, 1.0, 0.0) - normal_cdf(1.0).powi(2)).abs() < 1e-9);
    }

    #[test]
    fn polyserial_recovers_latent_correlation() {
        let mut state = 7654321u64;
        let n = 900usize;
        let mut ordinal = Vec::with_capacity(n);
        let mut metric = Vec::with_capacity(n);
        for _ in 0..n {
            let (a, b) = bivar_normal_pair(&mut state, 0.55);
            ordinal.push(if a < -0.4 {
                1.0
            } else if a < 0.4 {
                2.0
            } else {
                3.0
            });
            metric.push(0.3 + 0.5 * b);
        }
        let estimate = polyserial(&ordinal, &metric);
        assert!((estimate - 0.55).abs() < 0.1, "polyserial {estimate}");
        assert_eq!(detect_column_kind(&ordinal), ColumnKind::Ordinal);
        assert_eq!(detect_column_kind(&metric), ColumnKind::Metric);
    }

    fn ordinal_model() -> (Dataset, ResolvedModel) {
        let mut state = 998877u64;
        let n = 260usize;
        let mut rows = Vec::new();
        for _ in 0..n {
            let (x, e) = bivar_normal_pair(&mut state, 0.0);
            let (m, e2) = bivar_normal_pair(&mut state, 0.0);
            let (y, e3) = bivar_normal_pair(&mut state, 0.0);
            let _ = (e, e2, e3);
            let m_latent = 0.55 * x + 0.6 * m;
            let y_latent = 0.55 * m_latent + 0.45 * x + 0.5 * y;
            let mut row = Vec::new();
            for value in [x + 0.25 * m, x - 0.2 * y, x + 0.2 * y] {
                row.push(if value < -0.5 {
                    1.0
                } else if value < 0.5 {
                    2.0
                } else {
                    3.0
                });
            }
            for value in [m_latent + 0.3 * y, m_latent - 0.25 * y, m_latent + 0.25 * x] {
                row.push(if value < -0.5 {
                    1.0
                } else if value < 0.5 {
                    2.0
                } else {
                    3.0
                });
            }
            for value in [y_latent + 0.3 * m, y_latent - 0.25 * m, y_latent + 0.25 * x] {
                row.push(if value < -0.5 {
                    1.0
                } else if value < 0.5 {
                    2.0
                } else {
                    3.0
                });
            }
            rows.push(row);
        }
        let dataset = Dataset::new((0..9).map(|i| format!("o{i}")).collect(), rows).unwrap();
        let spec = ModelSpec {
            name: "ordpls".into(),
            constructs: vec![
                ConstructSpec {
                    name: "X".into(),
                    indicators: vec!["o0".into(), "o1".into(), "o2".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "M".into(),
                    indicators: vec!["o3".into(), "o4".into(), "o5".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "Y".into(),
                    indicators: vec!["o6".into(), "o7".into(), "o8".into()],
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
        };
        let model = spec.resolve(&dataset).unwrap();
        (dataset, model)
    }

    #[test]
    fn ordpls_estimates_and_bootstraps() {
        let (dataset, model) = ordinal_model();
        let result = ordpls(&dataset, &model, &PlsOptions::default()).unwrap();
        assert!(result.converged);
        assert!(
            result.path_matrix[0][1] > 0.25,
            "path X->M {}",
            result.path_matrix[0][1]
        );
        assert!(
            result.path_matrix[1][2] > 0.2,
            "path M->Y {}",
            result.path_matrix[1][2]
        );
        assert_eq!(result.construct_names, vec!["X", "M", "Y"]);
        let bootstrap = ordpls_bootstrap(
            &dataset,
            &model,
            &PlsOptions::default(),
            &BootstrapOptions {
                samples: 12,
                seed: 3,
                level: 0.95,
                bias_corrected: false,
            },
        )
        .unwrap();
        assert!(
            bootstrap.successful >= 8,
            "successful {}",
            bootstrap.successful
        );
        assert_eq!(bootstrap.paths.len(), 3);
        let path = &bootstrap.paths[0];
        assert!(path.direct.se > 0.0);
        assert!(path.direct.ci_low < path.direct.ci_high);
        assert_eq!(bootstrap.loadings.len(), 9);
    }
}
