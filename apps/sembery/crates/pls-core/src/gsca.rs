//! Generalized structured component analysis (GSCA; Hwang & Takane, 2004).
//!
//! GSCA approximates latent variables by weighted composites and minimises a
//! single least-squares criterion over three sub-models: the weighted relation
//! (component = weighted sum of its standardised indicators), the measurement
//! model (indicator = loading * component + error) and the structural model
//! (endogenous component = sum of predecessor components + error). Block
//! weights, loadings and path coefficients are updated alternately
//! (alternating least squares) until convergence.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::algorithm::PlsOptions;
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::linalg;
use crate::metrics::{self, ConstructMetrics};
use crate::model::ResolvedModel;
use crate::resample::{BootstrapLoading, BootstrapOptions, IntervalSummary, summarize_with_cancel};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GscaOptions {
    pub max_iterations: usize,
    pub tolerance: f64,
}

impl Default for GscaOptions {
    fn default() -> Self {
        Self {
            max_iterations: 3000,
            tolerance: 1e-7,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GscaResult {
    pub construct_names: Vec<String>,
    pub indicator_names: Vec<String>,
    pub weights: Vec<Vec<f64>>,
    pub loadings: Vec<Vec<f64>>,
    pub path_matrix: Vec<Vec<f64>>,
    pub total_effects: Vec<Vec<f64>>,
    pub r2: Vec<f64>,
    pub scores: Vec<Vec<f64>>,
    /// Fit index: 1 - SS(measurement and structural residuals) / SS(all dependent variables).
    pub fit: f64,
    pub iterations: usize,
    pub converged: bool,
    pub metrics: Vec<ConstructMetrics>,
    pub htmt: Vec<Vec<f64>>,
}

fn predecessors(model: &ResolvedModel, target: usize) -> Vec<usize> {
    model
        .paths
        .iter()
        .filter(|(_, to)| *to == target)
        .map(|(from, _)| *from)
        .collect()
}

type GscaParameters = (Vec<Vec<f64>>, Vec<Vec<f64>>, Vec<f64>);

/// Optimal loadings and structural paths for given standardised components.
fn update_parameters(
    z: &[Vec<f64>],
    blocks: &[(usize, usize)],
    components: &[Vec<f64>],
    model: &ResolvedModel,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<GscaParameters> {
    crate::error::check_cancel(cancel)?;
    let n = z.first().map_or(0, Vec::len);
    let k = model.constructs.len();
    let mut loadings = Vec::with_capacity(k);
    for (t, &(start, len)) in blocks.iter().enumerate() {
        crate::error::check_cancel(cancel)?;
        let mut ss = 0.0;
        for (i, value) in components[t].iter().enumerate() {
            if i % 4096 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            ss += value * value;
        }
        let ss = ss.max(1e-12);
        let mut block_loadings = Vec::with_capacity(len);
        for m in 0..len {
            crate::error::check_cancel(cancel)?;
            let mut dot = 0.0;
            for i in 0..n {
                if i % 4096 == 0 {
                    crate::error::check_cancel(cancel)?;
                }
                dot += z[start + m][i] * components[t][i];
            }
            block_loadings.push(dot / ss);
        }
        loadings.push(block_loadings);
    }
    let mut path_matrix = vec![vec![0.0; k]; k];
    let mut r2 = vec![0.0; k];
    for target in 0..k {
        crate::error::check_cancel(cancel)?;
        let preds = predecessors(model, target);
        if preds.is_empty() {
            continue;
        }
        let predictors: Vec<Vec<f64>> = preds.iter().map(|&p| components[p].clone()).collect();
        if let Some(betas) = linalg::ols_with_cancel(&components[target], &predictors, cancel)? {
            for (m, &p) in preds.iter().enumerate() {
                path_matrix[p][target] = betas[m];
            }
            let mut predicted = Vec::with_capacity(n);
            for i in 0..n {
                if i % 4096 == 0 {
                    crate::error::check_cancel(cancel)?;
                }
                predicted.push(
                    preds
                        .iter()
                        .enumerate()
                        .map(|(m, &p)| betas[m] * components[p][i])
                        .sum(),
                );
            }
            r2[target] = linalg::r_squared_with_cancel(&components[target], &predicted, cancel)?;
        }
    }
    Ok((loadings, path_matrix, r2))
}

/// Estimates a GSCA model.
pub fn gsca(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    gsca: &GscaOptions,
) -> Result<GscaResult> {
    gsca_with_cancel(dataset, model, options, gsca, None)
}

pub fn gsca_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    _options: &PlsOptions,
    gsca: &GscaOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<GscaResult> {
    crate::error::check_cancel(cancel)?;
    let n = dataset.n_obs();
    if n < 3 {
        return Err(PlsError::Numerical(
            "GSCA needs at least three observations".into(),
        ));
    }
    if gsca.max_iterations == 0 {
        return Err(PlsError::Numerical("GSCA max_iterations is zero".into()));
    }
    let k = model.constructs.len();
    let mut z: Vec<Vec<f64>> = Vec::new();
    let mut blocks = Vec::with_capacity(k);
    for construct in &model.constructs {
        let start = z.len();
        for &column in &construct.indicators {
            let raw = dataset.column_with_cancel(column, cancel)?;
            let mean = linalg::mean_with_cancel(&raw, cancel)?;
            let sd = linalg::sd_with_cancel(&raw, cancel)?;
            z.push(
                raw.iter()
                    .map(|value| if sd > 0.0 { (value - mean) / sd } else { 0.0 })
                    .collect(),
            );
        }
        blocks.push((start, construct.indicators.len()));
    }
    let p = z.len();

    // Initial components: equal-weight composites standardised to unit variance.
    let mut weights: Vec<Vec<f64>> = Vec::with_capacity(k);
    let mut components: Vec<Vec<f64>> = Vec::with_capacity(k);
    for &(start, len) in &blocks {
        crate::error::check_cancel(cancel)?;
        let mut raw = Vec::with_capacity(n);
        for i in 0..n {
            if i % 4096 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            raw.push((0..len).map(|m| z[start + m][i]).sum());
        }
        let sd = linalg::sd_with_cancel(&raw, cancel)?;
        if sd > 0.0 {
            weights.push(vec![1.0 / sd; len]);
            components.push(raw.iter().map(|v| v / sd).collect());
        } else {
            weights.push(vec![0.0; len]);
            components.push(vec![0.0; n]);
        }
    }

    let mut iterations = 0usize;
    let mut converged = false;

    while iterations < gsca.max_iterations {
        crate::error::check_cancel(cancel)?;
        iterations += 1;
        let (loadings, path_matrix, _r2) =
            update_parameters(&z, &blocks, &components, model, cancel)?;
        let mut max_change: f64 = 0.0;
        for t in 0..k {
            crate::error::check_cancel(cancel)?;
            let (start, len) = blocks[t];
            // Gradient target for component t from measurement, own structural
            // equation and structural equations of its successors.
            let mut target = vec![0.0; n];
            for m in 0..len {
                let lambda = loadings[t][m];
                if lambda == 0.0 {
                    continue;
                }
                for i in 0..n {
                    if i % 4096 == 0 {
                        crate::error::check_cancel(cancel)?;
                    }
                    target[i] += lambda * z[start + m][i];
                }
            }
            let own_preds = predecessors(model, t);
            if !own_preds.is_empty() {
                for &p in &own_preds {
                    let beta = path_matrix[p][t];
                    for i in 0..n {
                        if i % 4096 == 0 {
                            crate::error::check_cancel(cancel)?;
                        }
                        target[i] += beta * components[p][i];
                    }
                }
            }
            for &(from, to) in &model.paths {
                if from != t {
                    continue;
                }
                let beta = path_matrix[t][to];
                if beta == 0.0 {
                    continue;
                }
                // Residual of successor `to` excluding component t.
                for i in 0..n {
                    if i % 4096 == 0 {
                        crate::error::check_cancel(cancel)?;
                    }
                    let mut residual = components[to][i];
                    for q in predecessors(model, to) {
                        if q != t {
                            residual -= path_matrix[q][to] * components[q][i];
                        }
                    }
                    target[i] += beta * residual;
                }
            }
            // Solve weighted least squares for the block weights: Z_t w ~ target.
            let mut gram = vec![vec![0.0; len]; len];
            let mut rhs = vec![0.0; len];
            for m in 0..len {
                crate::error::check_cancel(cancel)?;
                let mut dot = 0.0;
                for i in 0..n {
                    if i % 4096 == 0 {
                        crate::error::check_cancel(cancel)?;
                    }
                    dot += z[start + m][i] * target[i];
                }
                rhs[m] = dot;
                for q in 0..len {
                    let mut dot = 0.0;
                    for i in 0..n {
                        if i % 4096 == 0 {
                            crate::error::check_cancel(cancel)?;
                        }
                        dot += z[start + m][i] * z[start + q][i];
                    }
                    gram[m][q] = dot;
                }
            }
            for (m, row) in gram.iter_mut().enumerate() {
                row[m] += 1e-10;
            }
            let Some(mut new_w) = linalg::solve_with_cancel(gram, rhs, cancel)? else {
                continue;
            };
            let mut raw = Vec::with_capacity(n);
            for i in 0..n {
                if i % 4096 == 0 {
                    crate::error::check_cancel(cancel)?;
                }
                raw.push((0..len).map(|m| z[start + m][i] * new_w[m]).sum());
            }
            let sd = linalg::sd_with_cancel(&raw, cancel)?;
            if sd <= 1e-12 {
                continue;
            }
            for weight in new_w.iter_mut() {
                *weight /= sd;
            }
            let new_component: Vec<f64> = raw.iter().map(|v| v / sd).collect();
            for m in 0..len {
                max_change = max_change.max((new_w[m] - weights[t][m]).abs());
            }
            weights[t] = new_w;
            components[t] = new_component;
        }
        if max_change < gsca.tolerance {
            converged = true;
            break;
        }
    }
    // Parameters for the final components.
    let (loadings, path_matrix, r2) = update_parameters(&z, &blocks, &components, model, cancel)?;

    // Total effects.
    let mut system = linalg::identity(k);
    for i in 0..k {
        for j in 0..k {
            system[i][j] -= path_matrix[i][j];
        }
    }
    let mut total_effects = linalg::inverse_with_cancel(&system, cancel)?
        .ok_or_else(|| PlsError::Numerical("GSCA structural model is not invertible".into()))?;
    for i in 0..k {
        total_effects[i][i] -= 1.0;
    }

    // Fit index over measurement and structural residuals.
    let mut ss_res = 0.0;
    let mut ss_tot = 0.0;
    for (t, &(start, len)) in blocks.iter().enumerate() {
        crate::error::check_cancel(cancel)?;
        for m in 0..len {
            let lambda = loadings[t][m];
            for i in 0..n {
                if i % 4096 == 0 {
                    crate::error::check_cancel(cancel)?;
                }
                let residual = z[start + m][i] - lambda * components[t][i];
                ss_res += residual * residual;
                ss_tot += z[start + m][i] * z[start + m][i];
            }
        }
        let preds = predecessors(model, t);
        if !preds.is_empty() {
            for i in 0..n {
                if i % 4096 == 0 {
                    crate::error::check_cancel(cancel)?;
                }
                let predicted: f64 = preds
                    .iter()
                    .map(|&p| path_matrix[p][t] * components[p][i])
                    .sum();
                let residual = components[t][i] - predicted;
                ss_res += residual * residual;
                ss_tot += components[t][i] * components[t][i];
            }
        }
    }
    let fit = if ss_tot > 0.0 {
        1.0 - ss_res / ss_tot
    } else {
        0.0
    };

    let blocks_of_columns: Vec<Vec<Vec<f64>>> = blocks
        .iter()
        .map(|&(start, len)| (0..len).map(|m| z[start + m].clone()).collect())
        .collect();
    let mut construct_metrics: Vec<ConstructMetrics> = Vec::with_capacity(k);
    for (t, construct) in model.constructs.iter().enumerate() {
        crate::error::check_cancel(cancel)?;
        construct_metrics.push(metrics::construct_metrics_with_cancel(
            &construct.name,
            construct.mode,
            &blocks_of_columns[t],
            &weights[t],
            &loadings[t],
            cancel,
        )?);
    }
    let htmt = metrics::htmt_matrix_with_cancel(&blocks_of_columns, cancel)?;

    let indicator_names = model
        .constructs
        .iter()
        .flat_map(|construct| {
            construct
                .indicators
                .iter()
                .map(|&column| dataset.columns[column].clone())
        })
        .collect();

    let _ = p;
    Ok(GscaResult {
        construct_names: model
            .constructs
            .iter()
            .map(|construct| construct.name.clone())
            .collect(),
        indicator_names,
        weights,
        loadings,
        path_matrix,
        total_effects,
        r2,
        scores: components,
        fit,
        iterations,
        converged,
        metrics: construct_metrics,
        htmt,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GscaBootstrapPath {
    pub from: String,
    pub to: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GscaBootstrapWeight {
    pub construct: String,
    pub indicator: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GscaBootstrapResult {
    pub samples: usize,
    pub successful: usize,
    pub level: f64,
    pub paths: Vec<GscaBootstrapPath>,
    pub loadings: Vec<BootstrapLoading>,
    pub weights: Vec<GscaBootstrapWeight>,
}

/// Bootstraps a GSCA model (path coefficients, loadings and weights).
pub fn gsca_bootstrap(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    gsca_options: &GscaOptions,
    bootstrap: &BootstrapOptions,
) -> Result<GscaBootstrapResult> {
    gsca_bootstrap_with_cancel(dataset, model, options, gsca_options, bootstrap, None)
}

pub fn gsca_bootstrap_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    gsca_options: &GscaOptions,
    bootstrap: &BootstrapOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<GscaBootstrapResult> {
    crate::error::check_cancel(cancel)?;
    if bootstrap.samples == 0 {
        return Err(PlsError::Numerical(
            "bootstrap samples must be positive".into(),
        ));
    }
    let original = gsca_with_cancel(dataset, model, options, gsca_options, cancel)?;
    let n = dataset.n_obs();
    let k = model.constructs.len();
    let mut rng = ChaCha8Rng::seed_from_u64(bootstrap.seed);
    let mut path_samples: Vec<Vec<f64>> = vec![Vec::new(); model.paths.len()];
    let total_indicators = original.indicator_names.len();
    let mut loading_samples: Vec<Vec<f64>> = vec![Vec::new(); total_indicators];
    let mut weight_samples: Vec<Vec<f64>> = vec![Vec::new(); total_indicators];
    let mut successful = 0usize;
    for _ in 0..bootstrap.samples {
        crate::error::check_cancel(cancel)?;
        let indices: Vec<usize> = (0..n).map(|_| rng.random_range(0..n)).collect();
        let sample = dataset.subset_rows_with_cancel(&indices, cancel)?;
        let result = match gsca_with_cancel(&sample, model, options, gsca_options, cancel) {
            Ok(result) => result,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => continue,
        };
        if !result.converged {
            continue;
        }
        successful += 1;
        for (slot, &(from, to)) in model.paths.iter().enumerate() {
            path_samples[slot].push(result.path_matrix[from][to]);
        }
        let mut flat = 0usize;
        for j in 0..k {
            for (position, _) in model.constructs[j].indicators.iter().enumerate() {
                loading_samples[flat].push(result.loadings[j][position]);
                weight_samples[flat].push(result.weights[j][position]);
                flat += 1;
            }
        }
    }
    if successful == 0 {
        return Err(PlsError::Numerical(
            "every GSCA bootstrap sample failed".into(),
        ));
    }
    let mut paths = Vec::new();
    for (slot, &(from, to)) in model.paths.iter().enumerate() {
        paths.push(GscaBootstrapPath {
            from: model.constructs[from].name.clone(),
            to: model.constructs[to].name.clone(),
            summary: summarize_with_cancel(
                original.path_matrix[from][to],
                &path_samples[slot],
                bootstrap.level,
                bootstrap.bias_corrected,
                cancel,
            )?,
        });
    }
    let mut loadings = Vec::new();
    let mut weights = Vec::new();
    let mut flat = 0usize;
    for (j, construct) in model.constructs.iter().enumerate() {
        for (position, &column) in construct.indicators.iter().enumerate() {
            let indicator = dataset.columns[column].clone();
            loadings.push(BootstrapLoading {
                construct: construct.name.clone(),
                indicator: indicator.clone(),
                summary: summarize_with_cancel(
                    original.loadings[j][position],
                    &loading_samples[flat],
                    bootstrap.level,
                    bootstrap.bias_corrected,
                    cancel,
                )?,
            });
            weights.push(GscaBootstrapWeight {
                construct: construct.name.clone(),
                indicator,
                summary: summarize_with_cancel(
                    original.weights[j][position],
                    &weight_samples[flat],
                    bootstrap.level,
                    bootstrap.bias_corrected,
                    cancel,
                )?,
            });
            flat += 1;
        }
    }
    Ok(GscaBootstrapResult {
        samples: bootstrap.samples,
        successful,
        level: bootstrap.level,
        paths,
        loadings,
        weights,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, Mode, ModelSpec, PathSpec};

    fn synthetic() -> (Dataset, ResolvedModel) {
        let n = 200usize;
        let mut state = 55555u64;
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
        for _ in 0..n {
            let x = next();
            let m = 0.55 * x + 0.6 * next();
            let y = 0.6 * m + 0.4 * x + 0.5 * next();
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
            name: "gsca".into(),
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
    fn gsca_fits_synthetic_model() {
        let (dataset, model) = synthetic();
        let result = gsca(
            &dataset,
            &model,
            &PlsOptions::default(),
            &GscaOptions::default(),
        )
        .unwrap();
        assert!(result.converged, "iterations {}", result.iterations);
        assert!(result.fit > 0.6, "fit {}", result.fit);
        assert!(
            result.path_matrix[0][1] > 0.3,
            "paths {:?}",
            result.path_matrix
        );
        assert!(
            result.path_matrix[1][2] > 0.3,
            "paths {:?}",
            result.path_matrix
        );
        assert!(result.r2[2] > 0.3);
        assert!(
            result
                .loadings
                .iter()
                .flatten()
                .all(|loading| loading.is_finite())
        );
        assert!(result.metrics.iter().all(|m| m.ave > 0.3));
        for t in 0..3 {
            let mean = linalg::mean(&result.scores[t]);
            let sd = linalg::sd(&result.scores[t]);
            assert!(mean.abs() < 1e-9);
            assert!((sd - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn gsca_bootstrap_summarises_paths() {
        let (dataset, model) = synthetic();
        let result = gsca_bootstrap(
            &dataset,
            &model,
            &PlsOptions::default(),
            &GscaOptions::default(),
            &BootstrapOptions {
                samples: 30,
                seed: 4,
                level: 0.95,
                bias_corrected: false,
                confidence_method: crate::resample::ConfidenceMethod::Percentile,
                two_sided: true,
            },
        )
        .unwrap();
        assert!(
            result.successful >= 25,
            "only {} successful",
            result.successful
        );
        assert_eq!(result.paths.len(), 3);
        assert_eq!(result.loadings.len(), 9);
        assert_eq!(result.weights.len(), 9);
        let path = &result.paths[0];
        assert!((path.summary.estimate - path.summary.mean).abs() < 0.3);
        assert!(path.summary.ci_low < path.summary.ci_high);
        assert!(path.summary.se > 0.0);
    }
}
