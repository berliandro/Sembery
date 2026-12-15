use serde::{Deserialize, Serialize};

use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::linalg;
use crate::metrics::{self, ConstructMetrics};
use crate::model::{Mode, ResolvedModel};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WeightingScheme {
    #[default]
    Path,
    Factor,
    Pca,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlsOptions {
    pub weighting: WeightingScheme,
    pub tolerance: f64,
    pub max_iterations: usize,
    /// Standardise indicators before estimation.
    pub standardize: bool,
}

impl Default for PlsOptions {
    fn default() -> Self {
        Self {
            weighting: WeightingScheme::Path,
            tolerance: 1e-7,
            max_iterations: 3000,
            standardize: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EffectSize {
    pub from: String,
    pub to: String,
    pub f2: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlsResult {
    pub construct_names: Vec<String>,
    pub indicator_names: Vec<String>,
    pub weights: Vec<Vec<f64>>,
    pub loadings: Vec<Vec<f64>>,
    pub scores: Vec<Vec<f64>>,
    pub path_matrix: Vec<Vec<f64>>,
    pub total_effects: Vec<Vec<f64>>,
    pub r2: Vec<f64>,
    pub iterations: usize,
    pub converged: bool,
    pub outer_vif: Vec<Vec<f64>>,
    pub inner_vif: Vec<Vec<f64>>,
    pub metrics: Vec<ConstructMetrics>,
    pub htmt: Vec<Vec<f64>>,
    pub fornell_larcker: Vec<Vec<f64>>,
    pub cross_loadings: Vec<Vec<f64>>,
    pub f2: Vec<EffectSize>,
    pub srmr: f64,
}

fn raw_scores(
    indicators: &[Vec<f64>],
    blocks: &[(usize, usize)],
    weights: &[Vec<f64>],
    n: usize,
) -> Vec<Vec<f64>> {
    let k = blocks.len();
    let mut scores = vec![vec![0.0; n]; k];
    for (j, &(start, len)) in blocks.iter().enumerate() {
        for row in 0..n {
            let mut value = 0.0;
            for m in 0..len {
                value += indicators[start + m][row] * weights[j][m];
            }
            scores[j][row] = value;
        }
    }
    scores
}

fn normalize_scores(scores: &mut [Vec<f64>], weights: &mut [Vec<f64>]) {
    for (j, score) in scores.iter_mut().enumerate() {
        let mean = linalg::mean(score);
        let sd = linalg::sd(score);
        if sd > 0.0 {
            for value in score.iter_mut() {
                *value = (*value - mean) / sd;
            }
            for weight in weights[j].iter_mut() {
                *weight /= sd;
            }
        } else {
            for value in score.iter_mut() {
                *value = 0.0;
            }
        }
    }
}

fn inner_weights(
    scores: &[Vec<f64>],
    paths: &[(usize, usize)],
    scheme: WeightingScheme,
    k: usize,
    n: usize,
) -> Vec<Vec<f64>> {
    let mut weights = vec![vec![0.0; k]; k];
    for j in 0..k {
        let predecessors: Vec<usize> = paths
            .iter()
            .filter(|(_, to)| *to == j)
            .map(|(from, _)| *from)
            .collect();
        let successors: Vec<usize> = paths
            .iter()
            .filter(|(from, _)| *from == j)
            .map(|(_, to)| *to)
            .collect();

        match scheme {
            WeightingScheme::Path => {
                if !predecessors.is_empty() {
                    let predictors: Vec<Vec<f64>> = predecessors
                        .iter()
                        .map(|&index| scores[index].clone())
                        .collect();
                    if let Some(betas) = linalg::ols(&scores[j], &predictors) {
                        for (position, &index) in predecessors.iter().enumerate() {
                            weights[j][index] = betas[position];
                        }
                    }
                }
                for &index in &successors {
                    weights[j][index] = linalg::corr(&scores[j], &scores[index]);
                }
            }
            WeightingScheme::Factor => {
                for &index in predecessors.iter().chain(successors.iter()) {
                    weights[j][index] = linalg::corr(&scores[j], &scores[index]);
                }
            }
            WeightingScheme::Pca => {
                // Principal-component inner weighting: the inner proxy of
                // construct j is the first principal component of its adjacent
                // construct scores (predecessors and successors), rescaled to
                // unit variance. In a block of one neighbour this reduces to
                // factor weighting.
                let mut neighbours: Vec<usize> = predecessors.clone();
                for &index in &successors {
                    if !neighbours.contains(&index) {
                        neighbours.push(index);
                    }
                }
                if neighbours.len() == 1 {
                    let index = neighbours[0];
                    weights[j][index] = linalg::corr(&scores[j], &scores[index]);
                } else if neighbours.len() > 1 {
                    let neighbour_scores: Vec<Vec<f64>> = neighbours
                        .iter()
                        .map(|&index| scores[index].clone())
                        .collect();
                    let pc = pca_proxy_weights(&neighbour_scores, n);
                    for (position, &index) in neighbours.iter().enumerate() {
                        weights[j][index] = pc[position];
                    }
                }
            }
        }
    }
    weights
}

fn pca_proxy_weights(neighbour_scores: &[Vec<f64>], n: usize) -> Vec<f64> {
    let k = neighbour_scores.len();
    let mut r = vec![vec![0.0; k]; k];
    for i in 0..k {
        r[i][i] = 1.0;
        for j in (i + 1)..k {
            let value = linalg::corr(&neighbour_scores[i], &neighbour_scores[j]);
            r[i][j] = value;
            r[j][i] = value;
        }
    }
    // Power iteration on R + I for the leading eigenvector (non-negative).
    let mut v = vec![1.0 / (k as f64).sqrt(); k];
    for _ in 0..500 {
        let mut next = vec![0.0; k];
        for i in 0..k {
            for j in 0..k {
                let entry = if i == j { r[i][j] + 1.0 } else { r[i][j] };
                next[i] += entry * v[j];
            }
        }
        let norm = next.iter().map(|x| x * x).sum::<f64>().sqrt();
        if norm <= 1e-15 {
            break;
        }
        for value in next.iter_mut() {
            *value /= norm;
        }
        let change: f64 = next
            .iter()
            .zip(&v)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        v = next;
        if change < 1e-12 {
            break;
        }
    }
    let mut proxy = vec![0.0; n];
    for (i, score) in neighbour_scores.iter().enumerate() {
        for row in 0..n {
            proxy[row] += v[i] * score[row];
        }
    }
    let sd = linalg::sd(&proxy);
    if sd > 1e-15 {
        v.iter().map(|x| x / sd).collect()
    } else {
        vec![0.0; k]
    }
}

fn inner_proxies(
    inner_weights: &[Vec<f64>],
    scores: &[Vec<f64>],
    n: usize,
    k: usize,
) -> Vec<Vec<f64>> {
    let mut proxies = vec![vec![0.0; n]; k];
    for j in 0..k {
        for i in 0..k {
            let weight = inner_weights[j][i];
            if weight != 0.0 {
                for row in 0..n {
                    proxies[j][row] += weight * scores[i][row];
                }
            }
        }
    }
    proxies
}

fn predecessor_indices(paths: &[(usize, usize)], target: usize) -> Vec<usize> {
    paths
        .iter()
        .filter(|(_, to)| *to == target)
        .map(|(from, _)| *from)
        .collect()
}

fn compute_paths(
    scores: &[Vec<f64>],
    model: &ResolvedModel,
    n: usize,
) -> Result<(Vec<Vec<f64>>, Vec<f64>)> {
    let k = model.constructs.len();
    let mut path_matrix = vec![vec![0.0; k]; k];
    let mut r2 = vec![0.0; k];

    for target in 0..k {
        let predecessors = predecessor_indices(&model.paths, target);
        if predecessors.is_empty() {
            continue;
        }
        let predictors: Vec<Vec<f64>> = predecessors
            .iter()
            .map(|&index| scores[index].clone())
            .collect();
        let betas = linalg::ols(&scores[target], &predictors).ok_or_else(|| {
            PlsError::Numerical(format!(
                "could not regress {} on its predecessors",
                model.constructs[target].name
            ))
        })?;
        for (position, &index) in predecessors.iter().enumerate() {
            path_matrix[index][target] = betas[position];
        }
        let predicted: Vec<f64> = (0..n)
            .map(|row| {
                predecessors
                    .iter()
                    .enumerate()
                    .map(|(position, &index)| betas[position] * scores[index][row])
                    .sum()
            })
            .collect();
        r2[target] = linalg::r_squared(&scores[target], &predicted);
    }

    Ok((path_matrix, r2))
}

fn total_effects(path_matrix: &[Vec<f64>], k: usize) -> Result<Vec<Vec<f64>>> {
    let mut system = linalg::identity(k);
    for i in 0..k {
        for j in 0..k {
            system[i][j] -= path_matrix[i][j];
        }
    }
    let mut total = linalg::inverse(&system)
        .ok_or_else(|| PlsError::Numerical("structural model is not invertible".into()))?;
    for i in 0..k {
        total[i][i] -= 1.0;
    }
    Ok(total)
}

fn outer_vif(indicators: &[Vec<f64>], blocks: &[(usize, usize)], n: usize) -> Vec<Vec<f64>> {
    let mut result = Vec::with_capacity(blocks.len());
    for &(start, len) in blocks {
        let mut block_vif = vec![1.0; len];
        if len > 1 {
            for m in 0..len {
                let y = &indicators[start + m];
                let predictors: Vec<Vec<f64>> = (0..len)
                    .filter(|&q| q != m)
                    .map(|q| indicators[start + q].clone())
                    .collect();
                if let Some(betas) = linalg::ols(y, &predictors) {
                    let predicted: Vec<f64> = (0..n)
                        .map(|row| {
                            predictors
                                .iter()
                                .enumerate()
                                .map(|(position, column)| betas[position] * column[row])
                                .sum()
                        })
                        .collect();
                    let r2 = linalg::r_squared(y, &predicted);
                    block_vif[m] = if r2 < 1.0 {
                        1.0 / (1.0 - r2)
                    } else {
                        f64::INFINITY
                    };
                }
            }
        }
        result.push(block_vif);
    }
    result
}

fn inner_vif(scores: &[Vec<f64>], model: &ResolvedModel, n: usize) -> Vec<Vec<f64>> {
    let k = model.constructs.len();
    let mut result = vec![Vec::new(); k];
    for target in 0..k {
        let predecessors = predecessor_indices(&model.paths, target);
        let mut values = vec![1.0; predecessors.len()];
        if predecessors.len() > 1 {
            for (position, &predictor) in predecessors.iter().enumerate() {
                let y = &scores[predictor];
                let others: Vec<Vec<f64>> = predecessors
                    .iter()
                    .filter(|&&index| index != predictor)
                    .map(|&index| scores[index].clone())
                    .collect();
                if let Some(betas) = linalg::ols(y, &others) {
                    let predicted: Vec<f64> = (0..n)
                        .map(|row| {
                            others
                                .iter()
                                .enumerate()
                                .map(|(slot, column)| betas[slot] * column[row])
                                .sum()
                        })
                        .collect();
                    let r2 = linalg::r_squared(y, &predicted);
                    values[position] = if r2 < 1.0 {
                        1.0 / (1.0 - r2)
                    } else {
                        f64::INFINITY
                    };
                }
            }
        }
        result[target] = values;
    }
    result
}

fn effect_sizes(
    scores: &[Vec<f64>],
    model: &ResolvedModel,
    r2: &[f64],
    n: usize,
) -> Vec<EffectSize> {
    let mut effects = Vec::new();
    for target in 0..model.constructs.len() {
        let predecessors = predecessor_indices(&model.paths, target);
        if predecessors.is_empty() {
            continue;
        }
        let full = r2[target];
        for &predictor in &predecessors {
            let others: Vec<Vec<f64>> = predecessors
                .iter()
                .filter(|&&index| index != predictor)
                .map(|&index| scores[index].clone())
                .collect();
            let reduced = if others.is_empty() {
                0.0
            } else if let Some(betas) = linalg::ols(&scores[target], &others) {
                let predicted: Vec<f64> = (0..n)
                    .map(|row| {
                        others
                            .iter()
                            .enumerate()
                            .map(|(slot, column)| betas[slot] * column[row])
                            .sum()
                    })
                    .collect();
                linalg::r_squared(&scores[target], &predicted)
            } else {
                0.0
            };
            let value = if full < 1.0 {
                (full - reduced) / (1.0 - full)
            } else {
                0.0
            };
            effects.push(EffectSize {
                from: model.constructs[predictor].name.clone(),
                to: model.constructs[target].name.clone(),
                f2: value,
            });
        }
    }
    effects
}

fn srmr(
    indicators: &[Vec<f64>],
    loadings: &[Vec<f64>],
    scores: &[Vec<f64>],
    construct_of: &[usize],
    position_in_construct: &[usize],
) -> f64 {
    let p = indicators.len();
    let mut sum = 0.0;
    let mut count = 0;
    for a in 0..p {
        for b in a..p {
            let construct_a = construct_of[a];
            let construct_b = construct_of[b];
            let loading_a = loadings[construct_a][position_in_construct[a]];
            let loading_b = loadings[construct_b][position_in_construct[b]];
            let implied = if a == b {
                1.0
            } else if construct_a == construct_b {
                loading_a * loading_b
            } else {
                loading_a * loading_b * linalg::corr(&scores[construct_a], &scores[construct_b])
            };
            let observed = if a == b {
                1.0
            } else {
                linalg::corr(&indicators[a], &indicators[b])
            };
            sum += (observed - implied).powi(2);
            count += 1;
        }
    }
    if count == 0 {
        0.0
    } else {
        (sum / count as f64).sqrt()
    }
}

/// Estimates a PLS path model.
pub fn estimate(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
) -> Result<PlsResult> {
    let n = dataset.n_obs();
    if n == 0 {
        return Err(PlsError::EmptyDataset);
    }
    let k = model.constructs.len();
    let mut indicators: Vec<Vec<f64>> = Vec::new();
    let mut blocks: Vec<(usize, usize)> = Vec::with_capacity(k);

    for construct in &model.constructs {
        let start = indicators.len();
        for &column in &construct.indicators {
            let raw = dataset.column(column);
            let mean = linalg::mean(&raw);
            let sd = linalg::sd(&raw);
            let column_values = if options.standardize {
                raw.iter()
                    .map(|value| if sd > 0.0 { (value - mean) / sd } else { 0.0 })
                    .collect()
            } else {
                raw.iter().map(|value| value - mean).collect()
            };
            indicators.push(column_values);
        }
        blocks.push((start, construct.indicators.len()));
    }

    let mut weights: Vec<Vec<f64>> = model
        .constructs
        .iter()
        .map(|construct| vec![1.0; construct.indicators.len()])
        .collect();

    let mut scores = raw_scores(&indicators, &blocks, &weights, n);
    normalize_scores(&mut scores, &mut weights);

    let mut iterations = 0;
    let mut converged = false;
    while iterations < options.max_iterations {
        iterations += 1;
        let inner = inner_weights(&scores, &model.paths, options.weighting, k, n);
        let proxies = inner_proxies(&inner, &scores, n, k);

        let mut next_weights = Vec::with_capacity(k);
        for (j, construct) in model.constructs.iter().enumerate() {
            let (start, len) = blocks[j];
            let mut block_weights = if construct.mode == Mode::A {
                (0..len)
                    .map(|m| linalg::cov(&indicators[start + m], &proxies[j]))
                    .collect::<Vec<f64>>()
            } else {
                let predictors: Vec<Vec<f64>> =
                    (0..len).map(|m| indicators[start + m].clone()).collect();
                linalg::ols(&proxies[j], &predictors).ok_or_else(|| {
                    PlsError::Numerical(format!("Mode B regression failed for {}", construct.name))
                })?
            };
            let mut raw = vec![0.0; n];
            for m in 0..len {
                for row in 0..n {
                    raw[row] += indicators[start + m][row] * block_weights[m];
                }
            }
            let sd = linalg::sd(&raw);
            if sd > 0.0 {
                for weight in block_weights.iter_mut() {
                    *weight /= sd;
                }
            }
            next_weights.push(block_weights);
        }

        let mut max_change: f64 = 0.0;
        for j in 0..k {
            for m in 0..weights[j].len() {
                max_change = max_change.max((next_weights[j][m] - weights[j][m]).abs());
            }
        }
        weights = next_weights;
        scores = raw_scores(&indicators, &blocks, &weights, n);
        normalize_scores(&mut scores, &mut weights);

        if max_change < options.tolerance {
            converged = true;
            break;
        }
    }

    let mut loadings: Vec<Vec<f64>> = Vec::with_capacity(k);
    for (j, &(start, len)) in blocks.iter().enumerate() {
        let mut block_loadings = Vec::with_capacity(len);
        for m in 0..len {
            block_loadings.push(linalg::corr(&indicators[start + m], &scores[j]));
        }
        loadings.push(block_loadings);
    }

    let (path_matrix, r2) = compute_paths(&scores, model, n)?;
    let total = total_effects(&path_matrix, k)?;
    let outer_vif = outer_vif(&indicators, &blocks, n);
    let inner_vif = inner_vif(&scores, model, n);
    let f2 = effect_sizes(&scores, model, &r2, n);
    let metrics: Vec<ConstructMetrics> = model
        .constructs
        .iter()
        .enumerate()
        .map(|(j, construct)| {
            let (start, len) = blocks[j];
            let block: Vec<Vec<f64>> = (0..len).map(|m| indicators[start + m].clone()).collect();
            metrics::construct_metrics(
                &construct.name,
                construct.mode,
                &block,
                &weights[j],
                &loadings[j],
            )
        })
        .collect();

    let blocks_of_columns: Vec<Vec<Vec<f64>>> = blocks
        .iter()
        .map(|&(start, len)| (0..len).map(|m| indicators[start + m].clone()).collect())
        .collect();
    let htmt = metrics::htmt_matrix(&blocks_of_columns);

    let mut fornell_larcker = vec![vec![0.0; k]; k];
    for i in 0..k {
        for j in 0..k {
            if i == j {
                fornell_larcker[i][j] = metrics[i].ave.max(0.0).sqrt();
            } else {
                fornell_larcker[i][j] = linalg::corr(&scores[i], &scores[j]);
            }
        }
    }

    let mut indicator_names = Vec::new();
    let mut construct_of = Vec::new();
    let mut position_in_construct = Vec::new();
    for (j, construct) in model.constructs.iter().enumerate() {
        for (position, &column) in construct.indicators.iter().enumerate() {
            indicator_names.push(dataset.columns[column].clone());
            construct_of.push(j);
            position_in_construct.push(position);
        }
    }

    let mut cross_loadings = vec![vec![0.0; k]; indicator_names.len()];
    for (row, &construct_index) in construct_of.iter().enumerate() {
        for target in 0..k {
            cross_loadings[row][target] = linalg::corr(&indicators[row], &scores[target]);
        }
        let _ = construct_index;
    }

    let srmr_value = srmr(
        &indicators,
        &loadings,
        &scores,
        &construct_of,
        &position_in_construct,
    );

    Ok(PlsResult {
        construct_names: model
            .constructs
            .iter()
            .map(|construct| construct.name.clone())
            .collect(),
        indicator_names,
        weights,
        loadings,
        scores,
        path_matrix,
        total_effects: total,
        r2,
        iterations,
        converged,
        outer_vif,
        inner_vif,
        metrics,
        htmt,
        fornell_larcker,
        cross_loadings,
        f2,
        srmr: srmr_value,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, ModelSpec, PathSpec};

    fn synthetic() -> (Dataset, ModelSpec) {
        // Three reflective blocks with a known recursive structure.
        let n = 200usize;
        let mut rows = Vec::new();
        let mut state = 123456789u64;
        let mut next = || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((state >> 33) as f64 / (u32::MAX as f64)) - 0.5
        };
        for _ in 0..n {
            let x = next();
            let m = 0.6 * x + 0.8 * next();
            let y = 0.5 * m + 0.6 * next();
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
            name: "synthetic".into(),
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
        (dataset, spec)
    }

    #[test]
    fn recovers_direction_of_effects() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let result = estimate(&dataset, &model, &PlsOptions::default()).unwrap();
        assert!(result.converged);
        assert!(result.path_matrix[0][1] > 0.3);
        assert!(result.path_matrix[1][2] > 0.2);
        assert!(result.r2[2] > 0.2);
        assert!(result.metrics.iter().all(|metric| metric.ave > 0.5));
    }

    #[test]
    fn pca_weighting_uses_principal_component_proxies() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let pca = estimate(
            &dataset,
            &model,
            &PlsOptions {
                weighting: WeightingScheme::Pca,
                ..PlsOptions::default()
            },
        )
        .unwrap();
        let factor = estimate(
            &dataset,
            &model,
            &PlsOptions {
                weighting: WeightingScheme::Factor,
                ..PlsOptions::default()
            },
        )
        .unwrap();
        assert!(pca.converged);
        assert!(pca.path_matrix[0][1] > 0.3);
        assert!(pca.path_matrix[1][2] > 0.2);
        let difference: f64 = (0..3)
            .flat_map(|i| (0..3).map(move |j| (i, j)))
            .map(|(i, j)| (pca.path_matrix[i][j] - factor.path_matrix[i][j]).abs())
            .fold(0.0, f64::max);
        assert!(difference > 1e-6, "PCA weighting matched factor weighting");
    }
}
