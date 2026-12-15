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
use crate::resample::{BootstrapLoading, BootstrapOptions, IntervalSummary, summarize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GscaOptions {
    pub max_iterations: usize,
    pub tolerance: f64,
}

impl Default for GscaOptions {
    fn default() -> Self {
        Self {
            max_iterations: 300,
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

/// Optimal loadings and structural paths for given standardised components.
fn update_parameters(
    z: &[Vec<f64>],
    blocks: &[(usize, usize)],
    components: &[Vec<f64>],
    model: &ResolvedModel,
) -> (Vec<Vec<f64>>, Vec<Vec<f64>>, Vec<f64>) {
    let n = z.first().map_or(0, Vec::len);
    let k = model.constructs.len();
    let mut loadings = Vec::with_capacity(k);
    for (t, &(start, len)) in blocks.iter().enumerate() {
        let ss: f64 = components[t].iter().map(|v| v * v).sum::<f64>().max(1e-12);
        let block_loadings = (0..len)
            .map(|m| {
                let dot: f64 = (0..n).map(|i| z[start + m][i] * components[t][i]).sum();
                dot / ss
            })
            .collect();
        loadings.push(block_loadings);
    }
    let mut path_matrix = vec![vec![0.0; k]; k];
    let mut r2 = vec![0.0; k];
    for target in 0..k {
        let preds = predecessors(model, target);
        if preds.is_empty() {
            continue;
        }
        let predictors: Vec<Vec<f64>> = preds.iter().map(|&p| components[p].clone()).collect();
        if let Some(betas) = linalg::ols(&components[target], &predictors) {
            for (m, &p) in preds.iter().enumerate() {
                path_matrix[p][target] = betas[m];
            }
            let predicted: Vec<f64> = (0..n)
                .map(|i| {
                    preds
                        .iter()
                        .enumerate()
                        .map(|(m, &p)| betas[m] * components[p][i])
                        .sum()
                })
                .collect();
            r2[target] = linalg::r_squared(&components[target], &predicted);
        }
    }
    (loadings, path_matrix, r2)
}

/// Estimates a GSCA model.
pub fn gsca(
    dataset: &Dataset,
    model: &ResolvedModel,
    _options: &PlsOptions,
    gsca: &GscaOptions,
) -> Result<GscaResult> {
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
            let raw = dataset.column(column);
            let mean = linalg::mean(&raw);
            let sd = linalg::sd(&raw);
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
        let raw: Vec<f64> = (0..n)
            .map(|i| (0..len).map(|m| z[start + m][i]).sum())
            .collect();
        let sd = linalg::sd(&raw);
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
        iterations += 1;
        let (loadings, path_matrix, _r2) = update_parameters(&z, &blocks, &components, model);
        let mut max_change: f64 = 0.0;
        for t in 0..k {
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
                    target[i] += lambda * z[start + m][i];
                }
            }
            let own_preds = predecessors(model, t);
            if !own_preds.is_empty() {
                for &p in &own_preds {
                    let beta = path_matrix[p][t];
                    for i in 0..n {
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
                rhs[m] = (0..n).map(|i| z[start + m][i] * target[i]).sum();
                for q in 0..len {
                    gram[m][q] = (0..n).map(|i| z[start + m][i] * z[start + q][i]).sum();
                }
            }
            for (m, row) in gram.iter_mut().enumerate() {
                row[m] += 1e-10;
            }
            let Some(mut new_w) = linalg::solve(gram, rhs) else {
                continue;
            };
            let raw: Vec<f64> = (0..n)
                .map(|i| (0..len).map(|m| z[start + m][i] * new_w[m]).sum())
                .collect();
            let sd = linalg::sd(&raw);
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
    let (loadings, path_matrix, r2) = update_parameters(&z, &blocks, &components, model);

    // Total effects.
    let mut system = linalg::identity(k);
    for i in 0..k {
        for j in 0..k {
            system[i][j] -= path_matrix[i][j];
        }
    }
    let mut total_effects = linalg::inverse(&system)
        .ok_or_else(|| PlsError::Numerical("GSCA structural model is not invertible".into()))?;
    for i in 0..k {
        total_effects[i][i] -= 1.0;
    }

    // Fit index over measurement and structural residuals.
    let mut ss_res = 0.0;
    let mut ss_tot = 0.0;
    for (t, &(start, len)) in blocks.iter().enumerate() {
        for m in 0..len {
            let lambda = loadings[t][m];
            for i in 0..n {
                let residual = z[start + m][i] - lambda * components[t][i];
                ss_res += residual * residual;
                ss_tot += z[start + m][i] * z[start + m][i];
            }
        }
        let preds = predecessors(model, t);
        if !preds.is_empty() {
            for i in 0..n {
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
    let construct_metrics: Vec<ConstructMetrics> = model
        .constructs
        .iter()
        .enumerate()
        .map(|(t, construct)| {
            metrics::construct_metrics(
                &construct.name,
                construct.mode,
                &blocks_of_columns[t],
                &weights[t],
                &loadings[t],
            )
        })
        .collect();
    let htmt = metrics::htmt_matrix(&blocks_of_columns);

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
    if bootstrap.samples == 0 {
        return Err(PlsError::Numerical(
            "bootstrap samples must be positive".into(),
        ));
    }
    let original = gsca(dataset, model, options, gsca_options)?;
    let n = dataset.n_obs();
    let k = model.constructs.len();
    let mut rng = ChaCha8Rng::seed_from_u64(bootstrap.seed);
    let mut path_samples: Vec<Vec<f64>> = vec![Vec::new(); model.paths.len()];
    let total_indicators = original.indicator_names.len();
    let mut loading_samples: Vec<Vec<f64>> = vec![Vec::new(); total_indicators];
    let mut weight_samples: Vec<Vec<f64>> = vec![Vec::new(); total_indicators];
    let mut successful = 0usize;
    for _ in 0..bootstrap.samples {
        let indices: Vec<usize> = (0..n).map(|_| rng.random_range(0..n)).collect();
        let sample = dataset.subset_rows(&indices);
        let Ok(result) = gsca(&sample, model, options, gsca_options) else {
            continue;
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
            summary: summarize(
                original.path_matrix[from][to],
                &path_samples[slot],
                bootstrap.level,
                bootstrap.bias_corrected,
            ),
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
                summary: summarize(
                    original.loadings[j][position],
                    &loading_samples[flat],
                    bootstrap.level,
                    bootstrap.bias_corrected,
                ),
            });
            weights.push(GscaBootstrapWeight {
                construct: construct.name.clone(),
                indicator,
                summary: summarize(
                    original.weights[j][position],
                    &weight_samples[flat],
                    bootstrap.level,
                    bootstrap.bias_corrected,
                ),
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
