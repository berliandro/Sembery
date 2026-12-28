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

/// How construct scores and structural score regressions treat missing
/// indicator cells when the dataset uses pairwise deletion (NaN cells).
///
/// `ZeroFilledMeans` is the legacy Sembery/Wave 4 behaviour: a missing
/// standardised cell contributes its standardised mean (0) when forming
/// construct scores, while outer covariances/correlations, Mode B normal
/// equations, loadings, HTMT, VIF and fit use available-case inputs.
/// `AvailableCaseScores` additionally restricts each construct score to rows
/// where all indicators of that block are observed (NaN otherwise), uses
/// pairwise-complete inner correlations/path regressions and pairwise-complete
/// structural score regressions; this is the explicit full score-level
/// available-case semantics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PairwiseScoreHandling {
    #[default]
    ZeroFilledMeans,
    AvailableCaseScores,
}

impl PairwiseScoreHandling {
    pub fn parse(text: &str) -> Option<Self> {
        let normalized = text.trim().to_lowercase().replace(['-', '_', ' '], "");
        match normalized.as_str() {
            "zerofilled" | "zerofilledmeans" | "zerofill" | "legacy" => Some(Self::ZeroFilledMeans),
            "availablecase" | "availablecasescores" | "available" | "pairwise" => {
                Some(Self::AvailableCaseScores)
            }
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ZeroFilledMeans => "Zero-filled standardized means (legacy)",
            Self::AvailableCaseScores => "Available-case scores (pairwise)",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlsOptions {
    pub weighting: WeightingScheme,
    pub tolerance: f64,
    pub max_iterations: usize,
    /// Standardise indicators before estimation.
    pub standardize: bool,
    /// Missing-score semantics for pairwise data; serde default keeps legacy
    /// project JSON and existing results unchanged.
    #[serde(default)]
    pub pairwise_scores: PairwiseScoreHandling,
}

impl Default for PlsOptions {
    fn default() -> Self {
        Self {
            weighting: WeightingScheme::Path,
            tolerance: 1e-7,
            max_iterations: 3000,
            standardize: true,
            pairwise_scores: PairwiseScoreHandling::ZeroFilledMeans,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EffectSize {
    pub from: String,
    pub to: String,
    pub f2: f64,
}

/// Additional approximate and exact fit indices for the PLS path model.
///
/// `srmr_saturated` uses the observed construct score correlations, while
/// `srmr` uses the model-implied construct correlations (estimated model).
/// `d_uls` is the squared Euclidean distance, `d_g` the geodesic distance
/// between the observed and implied correlation matrices, and `nfi` compares
/// the model chi-square with the independence (identity correlation) benchmark.
/// The `*_saturated` variants report the corresponding saturated-model values
/// alongside the estimated-model values, matching SmartPLS 4's two model-fit
/// columns. Mode B within-block indicator correlations are empirical composite
/// correlations (not common-factor loadings products) and are kept from the
/// observed matrix, and SRMR uses the SmartPLS/cSEM `p*(p+1)/2` denominator.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ModelFitIndices {
    #[serde(default)]
    pub srmr: f64,
    #[serde(default)]
    pub srmr_saturated: f64,
    #[serde(default)]
    pub d_uls: f64,
    #[serde(default)]
    pub d_g: f64,
    #[serde(default)]
    pub chi_square: f64,
    #[serde(default)]
    pub df: usize,
    #[serde(default)]
    pub nfi: f64,
    #[serde(default)]
    pub d_uls_saturated: f64,
    #[serde(default)]
    pub d_g_saturated: f64,
    #[serde(default)]
    pub chi_square_saturated: f64,
    #[serde(default)]
    pub df_saturated: usize,
    #[serde(default)]
    pub nfi_saturated: f64,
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
    /// Adjusted R2 for endogenous constructs (0 for exogenous constructs).
    #[serde(default)]
    pub r2_adjusted: Vec<f64>,
    pub iterations: usize,
    pub converged: bool,
    pub outer_vif: Vec<Vec<f64>>,
    pub inner_vif: Vec<Vec<f64>>,
    /// Predictor names aligned with each row of `inner_vif`.
    #[serde(default)]
    pub inner_vif_predictors: Vec<Vec<String>>,
    pub metrics: Vec<ConstructMetrics>,
    pub htmt: Vec<Vec<f64>>,
    pub fornell_larcker: Vec<Vec<f64>>,
    pub cross_loadings: Vec<Vec<f64>>,
    pub f2: Vec<EffectSize>,
    pub srmr: f64,
    #[serde(default)]
    pub model_fit: ModelFitIndices,
}

fn raw_scores(
    indicators: &[Vec<f64>],
    blocks: &[(usize, usize)],
    weights: &[Vec<f64>],
    n: usize,
    drop_incomplete_rows: bool,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<Vec<f64>>> {
    let k = blocks.len();
    let mut scores = vec![vec![0.0; n]; k];
    for (j, &(start, len)) in blocks.iter().enumerate() {
        crate::error::check_cancel(cancel)?;
        for row in 0..n {
            if row % 4096 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            let mut value = 0.0;
            let mut complete = true;
            for m in 0..len {
                let indicator = indicators[start + m][row];
                if indicator.is_finite() {
                    value += indicator * weights[j][m];
                } else {
                    complete = false;
                }
            }
            scores[j][row] = if drop_incomplete_rows && !complete {
                f64::NAN
            } else {
                value
            };
        }
    }
    Ok(scores)
}

fn normalize_scores(
    scores: &mut [Vec<f64>],
    weights: &mut [Vec<f64>],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<()> {
    for (j, score) in scores.iter_mut().enumerate() {
        crate::error::check_cancel(cancel)?;
        let mean = linalg::mean_with_cancel(score, cancel)?;
        let sd = linalg::sd_with_cancel(score, cancel)?;
        if sd > 0.0 {
            for (index, value) in score.iter_mut().enumerate() {
                if index % 4096 == 0 {
                    crate::error::check_cancel(cancel)?;
                }
                if value.is_finite() {
                    *value = (*value - mean) / sd;
                }
            }
            for weight in weights[j].iter_mut() {
                *weight /= sd;
            }
        } else {
            for value in score.iter_mut() {
                if value.is_finite() {
                    *value = 0.0;
                }
            }
        }
    }
    Ok(())
}

fn inner_weights(
    scores: &[Vec<f64>],
    paths: &[(usize, usize)],
    scheme: WeightingScheme,
    k: usize,
    n: usize,
    pairwise_scores: bool,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<Vec<f64>>> {
    let mut weights = vec![vec![0.0; k]; k];
    for j in 0..k {
        crate::error::check_cancel(cancel)?;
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
                    let fit = if pairwise_scores {
                        linalg::ols_pairwise_with_cancel(&scores[j], &predictors, cancel)?
                    } else {
                        linalg::ols_with_cancel(&scores[j], &predictors, cancel)?
                    };
                    if let Some(betas) = fit {
                        for (position, &index) in predecessors.iter().enumerate() {
                            weights[j][index] = betas[position];
                        }
                    }
                }
                for &index in &successors {
                    weights[j][index] =
                        linalg::corr_with_cancel(&scores[j], &scores[index], cancel)?;
                }
            }
            WeightingScheme::Factor => {
                for &index in predecessors.iter().chain(successors.iter()) {
                    weights[j][index] =
                        linalg::corr_with_cancel(&scores[j], &scores[index], cancel)?;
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
                    weights[j][index] =
                        linalg::corr_with_cancel(&scores[j], &scores[index], cancel)?;
                } else if neighbours.len() > 1 {
                    let neighbour_scores: Vec<Vec<f64>> = neighbours
                        .iter()
                        .map(|&index| scores[index].clone())
                        .collect();
                    let pc = pca_proxy_weights(&neighbour_scores, n, cancel)?;
                    for (position, &index) in neighbours.iter().enumerate() {
                        weights[j][index] = pc[position];
                    }
                }
            }
        }
    }
    Ok(weights)
}

fn pca_proxy_weights(
    neighbour_scores: &[Vec<f64>],
    n: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<f64>> {
    let k = neighbour_scores.len();
    let mut r = vec![vec![0.0; k]; k];
    for i in 0..k {
        r[i][i] = 1.0;
        for j in (i + 1)..k {
            let value =
                linalg::corr_with_cancel(&neighbour_scores[i], &neighbour_scores[j], cancel)?;
            r[i][j] = value;
            r[j][i] = value;
        }
    }
    // Power iteration on R + I for the leading eigenvector (non-negative).
    let mut v = vec![1.0 / (k as f64).sqrt(); k];
    for _ in 0..500 {
        crate::error::check_cancel(cancel)?;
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
        crate::error::check_cancel(cancel)?;
        for row in 0..n {
            if row % 4096 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            proxy[row] += v[i] * score[row];
        }
    }
    let sd = linalg::sd_with_cancel(&proxy, cancel)?;
    Ok(if sd > 1e-15 {
        v.iter().map(|x| x / sd).collect()
    } else {
        vec![0.0; k]
    })
}

fn inner_proxies(
    inner_weights: &[Vec<f64>],
    scores: &[Vec<f64>],
    n: usize,
    k: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<Vec<f64>>> {
    let mut proxies = vec![vec![0.0; n]; k];
    for j in 0..k {
        crate::error::check_cancel(cancel)?;
        for i in 0..k {
            let weight = inner_weights[j][i];
            if weight != 0.0 {
                for row in 0..n {
                    if row % 4096 == 0 {
                        crate::error::check_cancel(cancel)?;
                    }
                    proxies[j][row] += weight * scores[i][row];
                }
            }
        }
    }
    Ok(proxies)
}

fn predecessor_indices(paths: &[(usize, usize)], target: usize) -> Vec<usize> {
    paths
        .iter()
        .filter(|(_, to)| *to == target)
        .map(|(from, _)| *from)
        .collect()
}

#[cfg(test)]
fn compute_paths(
    scores: &[Vec<f64>],
    model: &ResolvedModel,
    n: usize,
    pairwise_scores: bool,
) -> Result<(Vec<Vec<f64>>, Vec<f64>)> {
    compute_paths_with_cancel(scores, model, n, pairwise_scores, None)
}

fn compute_paths_with_cancel(
    scores: &[Vec<f64>],
    model: &ResolvedModel,
    n: usize,
    pairwise_scores: bool,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<(Vec<Vec<f64>>, Vec<f64>)> {
    let k = model.constructs.len();
    let mut path_matrix = vec![vec![0.0; k]; k];
    let mut r2 = vec![0.0; k];

    for target in 0..k {
        crate::error::check_cancel(cancel)?;
        let predecessors = predecessor_indices(&model.paths, target);
        if predecessors.is_empty() {
            continue;
        }
        let predictors: Vec<Vec<f64>> = predecessors
            .iter()
            .map(|&index| scores[index].clone())
            .collect();
        let betas = if pairwise_scores {
            linalg::ols_pairwise_with_cancel(&scores[target], &predictors, cancel)?
        } else {
            linalg::ols_with_cancel(&scores[target], &predictors, cancel)?
        };
        let betas = betas.ok_or_else(|| {
            PlsError::Numerical(format!(
                "could not regress {} on its predecessors",
                model.constructs[target].name
            ))
        })?;
        for (position, &index) in predecessors.iter().enumerate() {
            path_matrix[index][target] = betas[position];
        }
        let mut predicted = Vec::with_capacity(n);
        for row in 0..n {
            if row % 4096 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            predicted.push(
                if predecessors
                    .iter()
                    .any(|&index| !scores[index][row].is_finite())
                {
                    f64::NAN
                } else {
                    predecessors
                        .iter()
                        .enumerate()
                        .map(|(position, &index)| betas[position] * scores[index][row])
                        .sum()
                },
            );
        }
        r2[target] = linalg::r_squared_with_cancel(&scores[target], &predicted, cancel)?;
    }

    Ok((path_matrix, r2))
}

fn total_effects(
    path_matrix: &[Vec<f64>],
    k: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<Vec<f64>>> {
    let mut system = linalg::identity(k);
    for i in 0..k {
        for j in 0..k {
            system[i][j] -= path_matrix[i][j];
        }
    }
    let mut total = linalg::inverse_with_cancel(&system, cancel)?
        .ok_or_else(|| PlsError::Numerical("structural model is not invertible".into()))?;
    for i in 0..k {
        total[i][i] -= 1.0;
    }
    Ok(total)
}

fn gram_matrix(columns: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let k = columns.len();
    let mut gram = vec![vec![0.0; k]; k];
    for i in 0..k {
        for j in i..k {
            let dot: f64 = columns[i]
                .iter()
                .zip(&columns[j])
                .map(|(left, right)| left * right)
                .sum();
            gram[i][j] = dot;
            gram[j][i] = dot;
        }
    }
    gram
}

/// Least-squares R² on the span of `predictors`, dropping predictors that are
/// redundant so a rank-deficient predictor set (for example two identical
/// indicators plus an independent third one) still yields the correct R² for
/// the remaining variable. A variable fully explained by the others gives
/// R² = 1, which the caller maps to an infinite VIF.
fn regression_r2_rank_safe_with_cancel(
    y: &[f64],
    predictors: &[Vec<f64>],
    n: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<f64> {
    crate::error::check_cancel(cancel)?;
    if predictors.is_empty() {
        return Ok(0.0);
    }
    let mut complete = Vec::new();
    for row in 0..n {
        if row % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        if y.get(row).is_some_and(|value| value.is_finite())
            && predictors
                .iter()
                .all(|column| column.get(row).is_some_and(|value| value.is_finite()))
        {
            complete.push(row);
        }
    }
    if complete.is_empty() {
        return Ok(0.0);
    }
    let y_complete: Vec<f64> = complete.iter().map(|&row| y[row]).collect();
    let mut basis: Vec<Vec<f64>> = Vec::new();
    for candidate in predictors {
        crate::error::check_cancel(cancel)?;
        let values: Vec<f64> = complete.iter().map(|&row| candidate[row]).collect();
        let norm = values.iter().map(|value| value * value).sum::<f64>().sqrt();
        if norm <= 1e-12 {
            continue;
        }
        let scaled: Vec<f64> = values.iter().map(|value| value / norm).collect();
        let mut trial = basis.clone();
        trial.push(scaled);
        let gram = gram_matrix(&trial);
        if linalg::inverse_with_cancel(&gram, cancel)?.is_some() {
            basis = trial;
        }
    }
    if basis.is_empty() {
        return Ok(0.0);
    }
    let Some(betas) = linalg::ols_with_cancel(&y_complete, &basis, cancel)? else {
        return Ok(0.0);
    };
    let mut predicted = Vec::with_capacity(y_complete.len());
    for row in 0..y_complete.len() {
        if row % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        predicted.push(
            basis
                .iter()
                .enumerate()
                .map(|(slot, column)| betas[slot] * column[row])
                .sum(),
        );
    }
    linalg::r_squared_with_cancel(&y_complete, &predicted, cancel)
}

fn vif_from_predictors_with_cancel(
    y: &[f64],
    predictors: &[Vec<f64>],
    n: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<f64> {
    if predictors.is_empty() {
        return Ok(1.0);
    }
    let r2 = regression_r2_rank_safe_with_cancel(y, predictors, n, cancel)?;
    Ok(if !r2.is_finite() {
        f64::NAN
    } else if r2 < 1.0 {
        1.0 / (1.0 - r2)
    } else {
        f64::INFINITY
    })
}

#[cfg(test)]
fn outer_vif(indicators: &[Vec<f64>], blocks: &[(usize, usize)], n: usize) -> Vec<Vec<f64>> {
    outer_vif_with_cancel(indicators, blocks, n, None).unwrap_or_default()
}

fn outer_vif_with_cancel(
    indicators: &[Vec<f64>],
    blocks: &[(usize, usize)],
    n: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<Vec<f64>>> {
    let mut result = Vec::with_capacity(blocks.len());
    for &(start, len) in blocks {
        crate::error::check_cancel(cancel)?;
        let mut block_vif = Vec::with_capacity(len);
        for m in 0..len {
            crate::error::check_cancel(cancel)?;
            let y = &indicators[start + m];
            let predictors: Vec<Vec<f64>> = (0..len)
                .filter(|&q| q != m)
                .map(|q| indicators[start + q].clone())
                .collect();
            block_vif.push(vif_from_predictors_with_cancel(y, &predictors, n, cancel)?);
        }
        result.push(block_vif);
    }
    Ok(result)
}

fn inner_vif_predictor_names(model: &ResolvedModel) -> Vec<Vec<String>> {
    (0..model.constructs.len())
        .map(|target| {
            predecessor_indices(&model.paths, target)
                .into_iter()
                .map(|index| model.constructs[index].name.clone())
                .collect()
        })
        .collect()
}

fn adjusted_r2(r2: &[f64], model: &ResolvedModel, n: usize) -> Vec<f64> {
    (0..model.constructs.len())
        .map(|target| {
            let predictors = predecessor_indices(&model.paths, target).len();
            if predictors == 0 {
                return 0.0;
            }
            if n <= predictors + 1 {
                return r2.get(target).copied().unwrap_or(0.0);
            }
            let value = r2.get(target).copied().unwrap_or(0.0);
            1.0 - (1.0 - value) * (n as f64 - 1.0) / (n as f64 - predictors as f64 - 1.0)
        })
        .collect()
}

#[cfg(test)]
fn inner_vif(scores: &[Vec<f64>], model: &ResolvedModel, n: usize) -> Vec<Vec<f64>> {
    inner_vif_with_cancel(scores, model, n, None).unwrap_or_default()
}

fn inner_vif_with_cancel(
    scores: &[Vec<f64>],
    model: &ResolvedModel,
    n: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<Vec<f64>>> {
    let k = model.constructs.len();
    let mut result = vec![Vec::new(); k];
    for target in 0..k {
        crate::error::check_cancel(cancel)?;
        let predecessors = predecessor_indices(&model.paths, target);
        let mut values = Vec::with_capacity(predecessors.len());
        for &predictor in &predecessors {
            crate::error::check_cancel(cancel)?;
            let others: Vec<Vec<f64>> = predecessors
                .iter()
                .filter(|&&index| index != predictor)
                .map(|&index| scores[index].clone())
                .collect();
            values.push(vif_from_predictors_with_cancel(
                &scores[predictor],
                &others,
                n,
                cancel,
            )?);
        }
        result[target] = values;
    }
    Ok(result)
}

fn effect_sizes(
    scores: &[Vec<f64>],
    model: &ResolvedModel,
    r2: &[f64],
    n: usize,
) -> Vec<EffectSize> {
    effect_sizes_with_cancel(scores, model, r2, n, None).unwrap_or_default()
}

fn effect_sizes_with_cancel(
    scores: &[Vec<f64>],
    model: &ResolvedModel,
    r2: &[f64],
    n: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<EffectSize>> {
    let mut effects = Vec::new();
    for target in 0..model.constructs.len() {
        crate::error::check_cancel(cancel)?;
        let predecessors = predecessor_indices(&model.paths, target);
        if predecessors.is_empty() {
            continue;
        }
        let full = r2[target];
        for &predictor in &predecessors {
            crate::error::check_cancel(cancel)?;
            let others: Vec<Vec<f64>> = predecessors
                .iter()
                .filter(|&&index| index != predictor)
                .map(|&index| scores[index].clone())
                .collect();
            let reduced = regression_r2_rank_safe_with_cancel(&scores[target], &others, n, cancel)?;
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
    Ok(effects)
}

fn normalized_correlations(matrix: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let k = matrix.len();
    let mut result = vec![vec![0.0; k]; k];
    for i in 0..k {
        result[i][i] = 1.0;
        for j in (i + 1)..k {
            let denom = matrix[i][i].max(0.0).sqrt() * matrix[j][j].max(0.0).sqrt();
            let value = if denom > 1e-12 {
                matrix[i][j] / denom
            } else {
                0.0
            };
            result[i][j] = value;
            result[j][i] = value;
        }
    }
    result
}

fn model_implied_construct_correlations(
    path_matrix: &[Vec<f64>],
    r2: &[f64],
    model: &ResolvedModel,
    observed_construct: &[Vec<f64>],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<Vec<f64>>> {
    let k = path_matrix.len();
    let mut system = linalg::identity(k);
    for from in 0..k {
        for to in 0..k {
            system[to][from] -= path_matrix[from][to];
        }
    }
    let Some(inverse) = linalg::inverse_with_cancel(&system, cancel)? else {
        return Ok(linalg::identity(k));
    };
    let exogenous = |index: usize| predecessor_indices(&model.paths, index).is_empty();
    // Structural disturbances: exogenous constructs keep their observed
    // correlations (freely correlated exogenous composites); endogenous
    // residuals have variance 1 - R2 and are uncorrelated with other
    // disturbances. Implied covariance is A Psi A^T with A = (I-B)^-1.
    let mut psi = vec![vec![0.0; k]; k];
    for i in 0..k {
        for j in 0..k {
            if i == j {
                psi[i][i] = if exogenous(i) {
                    1.0
                } else {
                    (1.0 - r2.get(i).copied().unwrap_or(0.0)).max(0.0)
                };
            } else if exogenous(i) && exogenous(j) {
                psi[i][j] = observed_construct
                    .get(i)
                    .and_then(|row| row.get(j))
                    .copied()
                    .unwrap_or(0.0);
            }
        }
    }
    let mut covariance = vec![vec![0.0; k]; k];
    for i in 0..k {
        crate::error::check_cancel(cancel)?;
        for j in 0..k {
            let mut sum = 0.0;
            for a in 0..k {
                for b in 0..k {
                    sum += inverse[i][a] * psi[a][b] * inverse[j][b];
                }
            }
            covariance[i][j] = sum;
        }
    }
    Ok(normalized_correlations(&covariance))
}

type CorrelationMatrices = (Vec<Vec<f64>>, Vec<Vec<f64>>);

fn correlation_residuals(
    indicators: &[Vec<f64>],
    loadings: &[Vec<f64>],
    construct_correlations: &[Vec<f64>],
    construct_of: &[usize],
    position_in_construct: &[usize],
    construct_modes: &[Mode],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<CorrelationMatrices> {
    crate::error::check_cancel(cancel)?;
    let p = indicators.len();
    let mut observed = vec![vec![0.0; p]; p];
    let mut implied = vec![vec![0.0; p]; p];
    for a in 0..p {
        observed[a][a] = 1.0;
        implied[a][a] = 1.0;
        for b in (a + 1)..p {
            let ca = construct_of[a];
            let cb = construct_of[b];
            let loading_a = loadings[ca][position_in_construct[a]];
            let loading_b = loadings[cb][position_in_construct[b]];
            let o = linalg::corr_with_cancel(&indicators[a], &indicators[b], cancel)?;
            observed[a][b] = o;
            observed[b][a] = o;
            let value = if ca == cb {
                if construct_modes.get(ca).copied() == Some(Mode::B) {
                    // Formative indicators are exogenous causes of a composite;
                    // their within-block inter-correlation is empirical, not a
                    // common-factor loading product (Henseler et al. 2014 §5.3).
                    o
                } else {
                    loading_a * loading_b
                }
            } else {
                loading_a * loading_b * construct_correlations[ca][cb]
            };
            implied[a][b] = value;
            implied[b][a] = value;
        }
    }
    Ok((observed, implied))
}

struct FitDistances {
    srmr: f64,
    d_uls: f64,
    d_g: f64,
    chi_square: f64,
    nfi: f64,
}

fn fit_distances(
    observed: &[Vec<f64>],
    implied: &[Vec<f64>],
    n: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<FitDistances> {
    crate::error::check_cancel(cancel)?;
    let p = observed.len();
    let mut d_uls = 0.0;
    for a in 0..p {
        crate::error::check_cancel(cancel)?;
        for b in (a + 1)..p {
            d_uls += (observed[a][b] - implied[a][b]).powi(2);
        }
    }
    // SmartPLS/cSEM normalize SRMR by the full p*(p+1)/2 non-redundant
    // correlation elements (the diagonal contributes zero residual).
    let denom = (p * (p + 1)) as f64 / 2.0;
    let srmr = if denom > 0.0 {
        (d_uls / denom).sqrt()
    } else {
        0.0
    };

    // Geodesic distance: 0.5 * sum(log10(lambda)^2), lambda eigenvalues of
    // S^{-1} Sigma. Cholesky of S yields a symmetric similarity transform.
    crate::error::check_cancel(cancel)?;
    let mut d_g = 0.0;
    if let Some(l) = linalg::cholesky_with_cancel(observed, cancel)? {
        let linv = linalg::inverse_with_cancel(&l, cancel)?.unwrap_or_else(|| linalg::identity(p));
        let mut transformed = vec![vec![0.0; p]; p];
        for i in 0..p {
            for j in 0..p {
                let mut sum = 0.0;
                for a in 0..p {
                    for b in 0..p {
                        sum += linv[i][a] * implied[a][b] * linv[j][b];
                    }
                }
                transformed[i][j] = sum;
            }
        }
        if let Some(values) = linalg::symmetric_eigenvalues_with_cancel(&transformed, cancel)? {
            d_g = 0.5
                * values
                    .iter()
                    .filter(|value| **value > 0.0)
                    .map(|value| value.log10().powi(2))
                    .sum::<f64>();
        }
    }

    // Model chi-square discrepancy, independence benchmark and NFI.
    crate::error::check_cancel(cancel)?;
    let mut chi_square = 0.0;
    let mut nfi = f64::NAN;
    if let (Some(det_s), Some(det_implied), Some(inv_implied)) = (
        linalg::determinant_with_cancel(observed, cancel)?,
        linalg::determinant_with_cancel(implied, cancel)?,
        linalg::inverse_with_cancel(implied, cancel)?,
    ) {
        if det_s > 0.0 && det_implied > 0.0 {
            let mut trace_term = 0.0;
            for i in 0..p {
                for j in 0..p {
                    trace_term += observed[i][j] * inv_implied[j][i];
                }
            }
            let discrepancy = (det_implied.ln() - det_s.ln() + trace_term - p as f64).max(0.0);
            chi_square = (n as f64 - 1.0) * discrepancy;
            let null_discrepancy = (-det_s.ln() + trace(observed) - p as f64).max(0.0);
            let null_chi = (n as f64 - 1.0) * null_discrepancy;
            if null_chi > 1e-12 {
                nfi = 1.0 - chi_square / null_chi;
            } else {
                nfi = 1.0;
            }
        }
    }
    Ok(FitDistances {
        srmr,
        d_uls,
        d_g,
        chi_square,
        nfi,
    })
}

#[allow(clippy::too_many_arguments)]
fn fit_indices(
    indicators: &[Vec<f64>],
    loadings: &[Vec<f64>],
    scores: &[Vec<f64>],
    construct_of: &[usize],
    position_in_construct: &[usize],
    path_matrix: &[Vec<f64>],
    r2: &[f64],
    n: usize,
    model: &ResolvedModel,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<ModelFitIndices> {
    crate::error::check_cancel(cancel)?;
    let k = scores.len();
    let mut observed_construct = vec![vec![0.0; k]; k];
    for i in 0..k {
        crate::error::check_cancel(cancel)?;
        observed_construct[i][i] = 1.0;
        for j in (i + 1)..k {
            let value = linalg::corr_with_cancel(&scores[i], &scores[j], cancel)?;
            observed_construct[i][j] = value;
            observed_construct[j][i] = value;
        }
    }
    let implied_construct =
        model_implied_construct_correlations(path_matrix, r2, model, &observed_construct, cancel)?;
    let construct_modes: Vec<Mode> = model.constructs.iter().map(|c| c.mode).collect();
    let (observed, implied_saturated) = correlation_residuals(
        indicators,
        loadings,
        &observed_construct,
        construct_of,
        position_in_construct,
        &construct_modes,
        cancel,
    )?;
    let (_, implied_estimated) = correlation_residuals(
        indicators,
        loadings,
        &implied_construct,
        construct_of,
        position_in_construct,
        &construct_modes,
        cancel,
    )?;
    crate::error::check_cancel(cancel)?;
    let saturated = fit_distances(&observed, &implied_saturated, n, cancel)?;
    let estimated = fit_distances(&observed, &implied_estimated, n, cancel)?;
    let p = indicators.len();
    let params = p
        + path_matrix
            .iter()
            .map(|row| row.iter().filter(|v| **v != 0.0).count())
            .sum::<usize>()
        + k;
    let max_df = p * (p + 1) / 2;
    let df = max_df.saturating_sub(params);

    Ok(ModelFitIndices {
        srmr: estimated.srmr,
        srmr_saturated: saturated.srmr,
        d_uls: estimated.d_uls,
        d_g: estimated.d_g,
        chi_square: estimated.chi_square,
        df,
        nfi: estimated.nfi,
        d_uls_saturated: saturated.d_uls,
        d_g_saturated: saturated.d_g,
        chi_square_saturated: saturated.chi_square,
        df_saturated: df,
        nfi_saturated: saturated.nfi,
    })
}

fn trace(matrix: &[Vec<f64>]) -> f64 {
    (0..matrix.len())
        .map(|i| {
            matrix
                .get(i)
                .and_then(|row| row.get(i))
                .copied()
                .unwrap_or(0.0)
        })
        .sum()
}

/// Recomputes f² effect sizes for an existing PLS result (used by bootstrap
/// replicates without duplicating the internal score/regression helper).
pub fn effect_sizes_for_result(
    result: &PlsResult,
    model: &ResolvedModel,
    n: usize,
) -> Vec<EffectSize> {
    effect_sizes(&result.scores, model, &result.r2, n)
}

/// Estimates a PLS path model.
pub fn estimate(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
) -> Result<PlsResult> {
    estimate_with_cancel(dataset, model, options, None)
}

/// Estimates a PLS path model with cooperative cancellation checked at every
/// power iteration of the PLS convergence loop.
pub fn estimate_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<PlsResult> {
    crate::error::check_cancel(cancel)?;
    let n = dataset.n_obs();
    if n == 0 {
        return Err(PlsError::EmptyDataset);
    }
    let k = model.constructs.len();
    let mut indicators: Vec<Vec<f64>> = Vec::new();
    let mut blocks: Vec<(usize, usize)> = Vec::with_capacity(k);

    for construct in &model.constructs {
        crate::error::check_cancel(cancel)?;
        let start = indicators.len();
        for &column in &construct.indicators {
            let raw = dataset.column_with_cancel(column, cancel)?;
            let mean = linalg::mean_with_cancel(&raw, cancel)?;
            let sd = linalg::sd_with_cancel(&raw, cancel)?;
            // Keep missing indicator cells as NaN here so every downstream
            // covariance/correlation/OLS input can use the available cases for
            // each pair (pairwise deletion). Construct scores are formed below
            // from the filled copy, where a missing standardised cell acts as
            // its available-case standardised mean (0). Complete datasets
            // (mean replacement / casewise deletion) are unaffected.
            let column_values = if options.standardize {
                raw.iter()
                    .map(|value| {
                        if !value.is_finite() {
                            f64::NAN
                        } else if sd > 0.0 {
                            (value - mean) / sd
                        } else {
                            0.0
                        }
                    })
                    .collect()
            } else {
                raw.iter()
                    .map(|value| {
                        if value.is_finite() {
                            value - mean
                        } else {
                            f64::NAN
                        }
                    })
                    .collect()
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

    let pairwise_scores = options.pairwise_scores == PairwiseScoreHandling::AvailableCaseScores;
    let filled_indicators: Vec<Vec<f64>> = indicators
        .iter()
        .map(|column| {
            column
                .iter()
                .map(|value| if value.is_finite() { *value } else { 0.0 })
                .collect()
        })
        .collect();
    let score_inputs: &[Vec<f64>] = if pairwise_scores {
        &indicators
    } else {
        &filled_indicators
    };
    let mut scores = raw_scores(score_inputs, &blocks, &weights, n, pairwise_scores, cancel)?;
    normalize_scores(&mut scores, &mut weights, cancel)?;

    let mut iterations = 0;
    let mut converged = false;
    while iterations < options.max_iterations {
        crate::error::check_cancel(cancel)?;
        iterations += 1;
        let inner = inner_weights(
            &scores,
            &model.paths,
            options.weighting,
            k,
            n,
            pairwise_scores,
            cancel,
        )?;
        let proxies = inner_proxies(&inner, &scores, n, k, cancel)?;

        let mut next_weights = Vec::with_capacity(k);
        for (j, construct) in model.constructs.iter().enumerate() {
            crate::error::check_cancel(cancel)?;
            let (start, len) = blocks[j];
            let mut block_weights = if construct.mode == Mode::A {
                let mut values = Vec::with_capacity(len);
                for m in 0..len {
                    values.push(linalg::cov_with_cancel(
                        &indicators[start + m],
                        &proxies[j],
                        cancel,
                    )?);
                }
                values
            } else {
                let predictors: Vec<Vec<f64>> =
                    (0..len).map(|m| indicators[start + m].clone()).collect();
                linalg::ols_pairwise_with_cancel(&proxies[j], &predictors, cancel)?.ok_or_else(
                    || {
                        PlsError::Numerical(format!(
                            "Mode B regression failed for {}",
                            construct.name
                        ))
                    },
                )?
            };
            let mut raw = vec![0.0; n];
            for row in 0..n {
                if row % 4096 == 0 {
                    crate::error::check_cancel(cancel)?;
                }
                let mut complete = true;
                for m in 0..len {
                    let value = score_inputs[start + m][row];
                    if value.is_finite() {
                        raw[row] += value * block_weights[m];
                    } else {
                        complete = false;
                    }
                }
                if pairwise_scores && !complete {
                    raw[row] = f64::NAN;
                }
            }
            let sd = linalg::sd_with_cancel(&raw, cancel)?;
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
        scores = raw_scores(score_inputs, &blocks, &weights, n, pairwise_scores, cancel)?;
        normalize_scores(&mut scores, &mut weights, cancel)?;

        if max_change < options.tolerance {
            converged = true;
            break;
        }
    }

    let mut loadings: Vec<Vec<f64>> = Vec::with_capacity(k);
    for (j, &(start, len)) in blocks.iter().enumerate() {
        crate::error::check_cancel(cancel)?;
        let mut block_loadings = Vec::with_capacity(len);
        for m in 0..len {
            block_loadings.push(linalg::corr_with_cancel(
                &indicators[start + m],
                &scores[j],
                cancel,
            )?);
        }
        loadings.push(block_loadings);
    }

    let (path_matrix, r2) = compute_paths_with_cancel(&scores, model, n, pairwise_scores, cancel)?;
    crate::error::check_cancel(cancel)?;
    let total = total_effects(&path_matrix, k, cancel)?;
    crate::error::check_cancel(cancel)?;
    let outer_vif = outer_vif_with_cancel(&indicators, &blocks, n, cancel)?;
    let inner_vif = inner_vif_with_cancel(&scores, model, n, cancel)?;
    let f2 = effect_sizes_with_cancel(&scores, model, &r2, n, cancel)?;
    crate::error::check_cancel(cancel)?;
    let mut metrics: Vec<ConstructMetrics> = Vec::with_capacity(k);
    for (j, construct) in model.constructs.iter().enumerate() {
        crate::error::check_cancel(cancel)?;
        let (start, len) = blocks[j];
        let block: Vec<Vec<f64>> = (0..len).map(|m| indicators[start + m].clone()).collect();
        metrics.push(metrics::construct_metrics_with_cancel(
            &construct.name,
            construct.mode,
            &block,
            &weights[j],
            &loadings[j],
            cancel,
        )?);
    }

    let blocks_of_columns: Vec<Vec<Vec<f64>>> = blocks
        .iter()
        .map(|&(start, len)| (0..len).map(|m| indicators[start + m].clone()).collect())
        .collect();
    crate::error::check_cancel(cancel)?;
    let htmt = metrics::htmt_matrix_with_cancel(&blocks_of_columns, cancel)?;
    crate::error::check_cancel(cancel)?;

    let mut fornell_larcker = vec![vec![0.0; k]; k];
    for i in 0..k {
        crate::error::check_cancel(cancel)?;
        for j in 0..k {
            if i == j {
                fornell_larcker[i][j] = metrics[i].ave.max(0.0).sqrt();
            } else {
                fornell_larcker[i][j] = linalg::corr_with_cancel(&scores[i], &scores[j], cancel)?;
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
        crate::error::check_cancel(cancel)?;
        for target in 0..k {
            cross_loadings[row][target] =
                linalg::corr_with_cancel(&indicators[row], &scores[target], cancel)?;
        }
        let _ = construct_index;
    }

    let fit = fit_indices(
        &indicators,
        &loadings,
        &scores,
        &construct_of,
        &position_in_construct,
        &path_matrix,
        &r2,
        n,
        model,
        cancel,
    )?;
    let srmr_value = fit.srmr_saturated;
    let r2_adjusted = adjusted_r2(&r2, model, n);
    let inner_vif_predictors = inner_vif_predictor_names(model);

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
        r2_adjusted,
        iterations,
        converged,
        outer_vif,
        inner_vif,
        inner_vif_predictors,
        metrics,
        htmt,
        fornell_larcker,
        cross_loadings,
        f2,
        srmr: srmr_value,
        model_fit: fit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, ModelSpec, PathSpec, ResolvedConstruct};

    fn orthogonal_vectors() -> [Vec<f64>; 4] {
        [
            vec![1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0],
            vec![1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0],
            vec![1.0, 1.0, 1.0, 1.0, -1.0, -1.0, -1.0, -1.0],
            vec![1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0],
        ]
    }

    fn construct(name: &str) -> ResolvedConstruct {
        ResolvedConstruct {
            name: name.to_string(),
            indicators: vec![0],
            mode: Mode::A,
        }
    }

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
    fn single_indicator_path_model_has_zero_model_fit_discrepancy() {
        let rows: Vec<Vec<f64>> = (0..40)
            .map(|index| {
                let x = (index as f64 - 19.5) / 12.0;
                let y = 0.7 * x + 0.15 * ((index * 7 % 11) as f64 - 5.0) / 8.0;
                vec![x, y]
            })
            .collect();
        let dataset = Dataset::new(vec!["x".into(), "y".into()], rows).unwrap();
        let spec = ModelSpec {
            name: "single-indicator".into(),
            constructs: vec![
                ConstructSpec {
                    name: "X".into(),
                    indicators: vec!["x".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "Y".into(),
                    indicators: vec!["y".into()],
                    mode: Mode::A,
                },
            ],
            paths: vec![PathSpec {
                from: "X".into(),
                to: "Y".into(),
            }],
        };
        let model = spec.resolve(&dataset).unwrap();
        let result = estimate(&dataset, &model, &PlsOptions::default()).unwrap();
        assert!(result.model_fit.srmr < 1e-9);
        assert!(result.model_fit.srmr_saturated < 1e-9);
        assert!(result.model_fit.d_uls < 1e-9);
        assert!(result.model_fit.d_g < 1e-9);
        assert!(result.model_fit.chi_square < 1e-6);
        assert!((result.model_fit.nfi - 1.0).abs() < 1e-9);
    }

    #[test]
    fn pairwise_missing_values_still_estimate_finite_model() {
        let (mut dataset, spec) = synthetic();
        dataset.rows[0][0] = f64::NAN;
        dataset.rows[5][4] = f64::NAN;
        dataset.rows[9][8] = f64::NAN;
        let model = spec.resolve(&dataset).unwrap();
        let result = estimate(&dataset, &model, &PlsOptions::default()).unwrap();
        assert!(
            result.converged,
            "iterations={} paths={:?}",
            result.iterations, result.path_matrix
        );
        assert!(
            result
                .path_matrix
                .iter()
                .flatten()
                .all(|value| value.is_finite())
        );
        assert!(result.r2.iter().all(|value| value.is_finite()));
        assert!(result.metrics.iter().all(|metric| metric.ave.is_finite()));
    }

    #[test]
    fn quality_criteria_and_fit_indices_are_computed() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let result = estimate(&dataset, &model, &PlsOptions::default()).unwrap();
        assert_eq!(result.inner_vif_predictors[2], vec!["M", "X"]);
        assert_eq!(result.inner_vif[0].len(), 0);
        assert_eq!(result.inner_vif[1], vec![1.0]);
        assert_eq!(result.inner_vif[2].len(), 2);
        assert!(
            result.inner_vif[2]
                .iter()
                .all(|vif| vif.is_finite() && *vif >= 1.0)
        );
        assert!(
            result
                .outer_vif
                .iter()
                .all(|block| block.iter().all(|vif| vif.is_finite() && *vif >= 1.0))
        );
        assert_eq!(result.f2.len(), 3);
        assert!(result.f2.iter().all(|effect| effect.f2.is_finite()));
        assert_eq!(result.r2_adjusted.len(), 3);
        assert_eq!(result.r2_adjusted[0], 0.0);
        assert!(result.r2_adjusted[2] <= result.r2[2]);
        assert!(result.model_fit.srmr.is_finite() && result.model_fit.srmr >= 0.0);
        assert!(result.model_fit.srmr_saturated.is_finite());
        assert!(result.model_fit.d_uls.is_finite() && result.model_fit.d_uls >= 0.0);
        assert!(result.model_fit.d_g.is_finite() && result.model_fit.d_g >= 0.0);
        assert!(result.model_fit.chi_square.is_finite());
        assert!(result.model_fit.nfi.is_finite());
    }

    #[test]
    fn outer_vif_matches_known_values_and_perfect_collinearity() {
        // x1 = [-2,-1,0,1,2], x2 = x1 + orthogonal noise => corr(x1,x2)^2 = 0.5
        // so both outer VIFs are exactly 1 / (1 - 0.5) = 2.0. The z block has
        // two identical indicators (perfect collinearity => infinite VIF) and
        // the single-indicator block must stay at 1.0.
        let x1 = vec![-2.0, -1.0, 0.0, 1.0, 2.0];
        let noise = vec![1.0, -2.0, 0.0, 2.0, -1.0];
        let x2: Vec<f64> = x1
            .iter()
            .zip(&noise)
            .map(|(left, right)| left + right)
            .collect();
        let z = vec![1.0, 3.0, -2.0, 5.0, -7.0];
        let z_duplicate = z.clone();
        let single = vec![2.0, -3.0, 4.0, -1.0, 5.0];
        let indicators = vec![x1, x2, z, z_duplicate, single];
        let blocks = vec![(0, 2), (2, 2), (4, 1)];
        let vif = outer_vif(&indicators, &blocks, 5);
        assert!((vif[0][0] - 2.0).abs() < 1e-9, "outer vif 0: {:?}", vif[0]);
        assert!((vif[0][1] - 2.0).abs() < 1e-9, "outer vif 1: {:?}", vif[0]);
        assert!(
            vif[1][0].is_infinite() && vif[1][0] > 0.0,
            "perfect collinearity must give infinite VIF: {:?}",
            vif[1]
        );
        assert!(vif[1][1].is_infinite() && vif[1][1] > 0.0);
        assert_eq!(vif[2], vec![1.0]);
    }

    #[test]
    fn inner_vif_matches_three_predictor_and_single_predictor_fixtures() {
        // Three predictor scores with pairwise correlation 0.5 each:
        // R^2 for each predictor on the other two is 1/3, so VIF = 1.5.
        let [c1, c2, c3, c4] = orthogonal_vectors();
        let x1 = c1.clone();
        let sqrt3_2 = 3.0_f64.sqrt() / 2.0;
        let x2: Vec<f64> = c1
            .iter()
            .zip(&c2)
            .map(|(a, b)| 0.5 * a + sqrt3_2 * b)
            .collect();
        let x3: Vec<f64> = (0..8)
            .map(|row| {
                0.5 * c1[row]
                    + (1.0 / (2.0 * 3.0_f64.sqrt())) * c2[row]
                    + (2.0_f64 / 3.0).sqrt() * c3[row]
            })
            .collect();
        let y = c4.clone();
        let scores = vec![x1, x2, x3, y];
        let model = ResolvedModel {
            name: "three-predictors".into(),
            constructs: vec![
                construct("X1"),
                construct("X2"),
                construct("X3"),
                construct("Y"),
            ],
            paths: vec![(0, 3), (1, 3), (2, 3)],
        };
        let vif = inner_vif(&scores, &model, 8);
        assert!(vif[0].is_empty());
        assert!(vif[1].is_empty());
        assert!(vif[2].is_empty());
        for (position, value) in vif[3].iter().enumerate() {
            assert!(
                (value - 1.5).abs() < 1e-9,
                "predictor {position}: expected 1.5, got {value}"
            );
        }

        // A single predictor has VIF 1.0.
        let single_model = ResolvedModel {
            name: "single-predictor".into(),
            constructs: vec![construct("X"), construct("Y")],
            paths: vec![(0, 1)],
        };
        let single_vif = inner_vif(&[c1, c4], &single_model, 8);
        assert!(single_vif[0].is_empty());
        assert_eq!(single_vif[1], vec![1.0]);
    }

    #[test]
    fn inner_vif_handles_rank_deficient_predictor_sets() {
        // X2 duplicates X1, while X3 correlates 0.5 with X1. Regressing X1 or
        // X2 on the remaining predictors is a perfect fit (infinite VIF), while
        // regressing X3 on the duplicated pair is still a simple regression on
        // X1 (R^2 = 0.25, VIF = 4/3) rather than falling back to 1.0.
        let [c1, c2, c3, _] = orthogonal_vectors();
        let x1 = c1.clone();
        let x2 = c1.clone();
        let x3: Vec<f64> = c1
            .iter()
            .zip(&c2)
            .map(|(a, b)| 0.5 * a + (3.0_f64.sqrt() / 2.0) * b)
            .collect();
        let scores = vec![x1, x2, x3, c3];
        let model = ResolvedModel {
            name: "collinear-predictors".into(),
            constructs: vec![
                construct("X1"),
                construct("X2"),
                construct("X3"),
                construct("Y"),
            ],
            paths: vec![(0, 3), (1, 3), (2, 3)],
        };
        let vif = inner_vif(&scores, &model, 8);
        assert!(vif[3][0].is_infinite() && vif[3][0] > 0.0, "{:?}", vif[3]);
        assert!(vif[3][1].is_infinite() && vif[3][1] > 0.0, "{:?}", vif[3]);
        assert!(
            (vif[3][2] - 4.0 / 3.0).abs() < 1e-9,
            "expected 4/3, got {}",
            vif[3][2]
        );
    }

    #[test]
    fn f_square_matches_r2_difference_formula() {
        // Orthogonal unit-variance Walsh vectors: y = 0.5 c1 + 1.0 c2 + 1.5 c3.
        // Full R^2 = 1.25/3.5 = 5/14.
        // Excluding X1: R^2 = 1/3.5 = 2/7  => f^2(X1) = (5/14-2/7)/(1-5/14) = 1/9.
        // Excluding X2: R^2 = 0.25/3.5 = 1/14 => f^2(X2) = (5/14-1/14)/(9/14) = 4/9.
        let [c1, c2, c3, _] = orthogonal_vectors();
        let x1 = c1.clone();
        let x2 = c2.clone();
        let y: Vec<f64> = (0..8)
            .map(|row| 0.5 * c1[row] + c2[row] + 1.5 * c3[row])
            .collect();
        let scores = vec![x1, x2, y];
        let model = ResolvedModel {
            name: "effects".into(),
            constructs: vec![construct("X1"), construct("X2"), construct("Y")],
            paths: vec![(0, 2), (1, 2)],
        };
        let (path_matrix, r2) = compute_paths(&scores, &model, 8, false).unwrap();
        assert!((path_matrix[0][2] - 0.5).abs() < 1e-9);
        assert!((path_matrix[1][2] - 1.0).abs() < 1e-9);
        assert!((r2[2] - 5.0 / 14.0).abs() < 1e-9, "full R2 = {}", r2[2]);
        let effects = effect_sizes(&scores, &model, &r2, 8);
        assert_eq!(effects.len(), 2);
        assert_eq!(effects[0].from, "X1");
        assert_eq!(effects[0].to, "Y");
        assert!(
            (effects[0].f2 - 1.0 / 9.0).abs() < 1e-9,
            "f2(X1) = {}",
            effects[0].f2
        );
        assert_eq!(effects[1].from, "X2");
        assert!(
            (effects[1].f2 - 4.0 / 9.0).abs() < 1e-9,
            "f2(X2) = {}",
            effects[1].f2
        );
        let full = r2[2];
        let reduced_x1 = 2.0 / 7.0;
        let reduced_x2 = 1.0 / 14.0;
        assert!((effects[0].f2 - (full - reduced_x1) / (1.0 - full)).abs() < 1e-12);
        assert!((effects[1].f2 - (full - reduced_x2) / (1.0 - full)).abs() < 1e-12);

        // Single predictor: reduced R^2 is zero, so f^2 = R^2 / (1 - R^2).
        // y = c1 + c2 on orthogonal c1, c2 has R^2 = 0.5 and f^2 = 1.0.
        let single_y: Vec<f64> = c1.iter().zip(&c2).map(|(a, b)| a + b).collect();
        let single_scores = vec![c1, single_y];
        let single_model = ResolvedModel {
            name: "single-effect".into(),
            constructs: vec![construct("X"), construct("Y")],
            paths: vec![(0, 1)],
        };
        let (_, single_r2) = compute_paths(&single_scores, &single_model, 8, false).unwrap();
        let single_effects = effect_sizes(&single_scores, &single_model, &single_r2, 8);
        assert!((single_r2[1] - 0.5).abs() < 1e-9);
        assert!((single_effects[0].f2 - 1.0).abs() < 1e-9);
        assert!((single_effects[0].f2 - single_r2[1] / (1.0 - single_r2[1])).abs() < 1e-12);
    }

    #[test]
    fn estimate_exposes_vif_and_f_square_fixtures_end_to_end() {
        let [c1, c2, c3, _] = orthogonal_vectors();
        let y: Vec<f64> = (0..8)
            .map(|row| 0.5 * c1[row] + c2[row] + 1.5 * c3[row])
            .collect();
        let rows: Vec<Vec<f64>> = (0..8).map(|row| vec![c1[row], c2[row], y[row]]).collect();
        let dataset = Dataset::new(vec!["x1".into(), "x2".into(), "y".into()], rows).unwrap();
        let spec = ModelSpec {
            name: "fixture".into(),
            constructs: vec![
                ConstructSpec {
                    name: "X1".into(),
                    indicators: vec!["x1".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "X2".into(),
                    indicators: vec!["x2".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "Y".into(),
                    indicators: vec!["y".into()],
                    mode: Mode::A,
                },
            ],
            paths: vec![
                PathSpec {
                    from: "X1".into(),
                    to: "Y".into(),
                },
                PathSpec {
                    from: "X2".into(),
                    to: "Y".into(),
                },
            ],
        };
        let model = spec.resolve(&dataset).unwrap();
        let result = estimate(&dataset, &model, &PlsOptions::default()).unwrap();
        assert!(result.converged);
        assert_eq!(result.outer_vif, vec![vec![1.0], vec![1.0], vec![1.0]]);
        assert_eq!(result.inner_vif[0], Vec::<f64>::new());
        assert_eq!(result.inner_vif[1], Vec::<f64>::new());
        assert_eq!(result.inner_vif[2].len(), 2);
        assert!((result.inner_vif[2][0] - 1.0).abs() < 1e-6);
        assert!((result.inner_vif[2][1] - 1.0).abs() < 1e-6);
        assert_eq!(result.inner_vif_predictors[2], vec!["X1", "X2"]);
        assert_eq!(result.f2.len(), 2);
        let f2_x1 = result
            .f2
            .iter()
            .find(|effect| effect.from == "X1" && effect.to == "Y")
            .unwrap()
            .f2;
        let f2_x2 = result
            .f2
            .iter()
            .find(|effect| effect.from == "X2" && effect.to == "Y")
            .unwrap()
            .f2;
        assert!((f2_x1 - 1.0 / 9.0).abs() < 1e-6, "f2 X1 = {f2_x1}");
        assert!((f2_x2 - 4.0 / 9.0).abs() < 1e-6, "f2 X2 = {f2_x2}");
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

    #[test]
    fn pairwise_missing_values_use_available_case_inputs_in_pls() {
        let (clean, spec) = synthetic();
        let mut rows = clean.rows.clone();
        for (index, row) in rows.iter_mut().enumerate() {
            if index % 5 == 0 {
                row[0] = f64::NAN;
            }
            if index % 7 == 1 {
                row[3] = f64::NAN;
            }
            if index % 11 == 2 {
                row[6] = f64::NAN;
            }
        }
        let dataset = Dataset::new(clean.columns.clone(), rows).unwrap();
        let model = spec.resolve(&dataset).unwrap();
        let result = estimate(&dataset, &model, &PlsOptions::default()).unwrap();
        assert!(result.converged);
        assert!(result.path_matrix[0][1] > 0.25);
        assert!(result.r2[2] > 0.15);
        assert!(
            result
                .loadings
                .iter()
                .flatten()
                .all(|value| value.is_finite())
        );
        // Loading of x0 must equal the available-case correlation between the
        // available-case standardized x0 and the construct score, NOT a
        // zero-filled correlation that treats missing rows as observed zeros.
        let raw_x0 = dataset.column(0);
        let mean = linalg::mean(&raw_x0);
        let sd = linalg::sd(&raw_x0);
        let standardized: Vec<f64> = raw_x0
            .iter()
            .map(|value| {
                if value.is_finite() {
                    (value - mean) / sd
                } else {
                    f64::NAN
                }
            })
            .collect();
        let available_case = linalg::corr(&standardized, &result.scores[0]);
        assert!(
            (result.loadings[0][0] - available_case).abs() < 1e-9,
            "loading {} vs available-case {}",
            result.loadings[0][0],
            available_case
        );
        let zero_filled: Vec<f64> = standardized
            .iter()
            .map(|value| if value.is_finite() { *value } else { 0.0 })
            .collect();
        let zero_corr = linalg::corr(&zero_filled, &result.scores[0]);
        assert!(
            (zero_corr - available_case).abs() > 1e-4,
            "fixture must distinguish pairwise from zero-filled correlation"
        );

        // Same fixture as finite mean-replaced data: estimator must reproduce
        // its own consistent result rather than error on missing cells.
        let mean_replaced = {
            let mut replaced = clean.rows.clone();
            for (index, row) in replaced.iter_mut().enumerate() {
                if index % 5 == 0 {
                    row[0] = mean;
                }
                if index % 7 == 1 {
                    let c = clean.column(3);
                    row[3] = linalg::mean(&c);
                }
                if index % 11 == 2 {
                    let c = clean.column(6);
                    row[6] = linalg::mean(&c);
                }
            }
            Dataset::new(clean.columns.clone(), replaced).unwrap()
        };
        let replaced_result = estimate(&mean_replaced, &model, &PlsOptions::default()).unwrap();
        assert!(replaced_result.converged);
        for (pair, value) in [
            ((0, 1), result.path_matrix[0][1]),
            ((1, 2), result.path_matrix[1][2]),
        ] {
            let reference = replaced_result.path_matrix[pair.0][pair.1];
            assert!(
                (value - reference).abs() < 0.08,
                "pairwise path {} vs mean-replaced reference {}",
                value,
                reference
            );
        }
    }

    #[test]
    fn available_case_score_strategy_uses_pairwise_score_regressions() {
        let (clean, spec) = synthetic();
        let mut rows = clean.rows.clone();
        for (index, row) in rows.iter_mut().enumerate() {
            if index % 5 == 0 {
                row[0] = f64::NAN;
            }
            if index % 7 == 1 {
                row[3] = f64::NAN;
            }
            if index % 11 == 2 {
                row[6] = f64::NAN;
            }
        }
        let dataset = Dataset::new(clean.columns.clone(), rows).unwrap();
        let model = spec.resolve(&dataset).unwrap();
        let zero_filled = estimate(&dataset, &model, &PlsOptions::default()).unwrap();
        let available = estimate(
            &dataset,
            &model,
            &PlsOptions {
                pairwise_scores: PairwiseScoreHandling::AvailableCaseScores,
                ..PlsOptions::default()
            },
        )
        .unwrap();
        assert!(available.converged);
        assert_eq!(
            PairwiseScoreHandling::parse("available-case"),
            Some(PairwiseScoreHandling::AvailableCaseScores)
        );
        // Legacy mode keeps every score finite; available-case mode marks the
        // construct score missing whenever any indicator of its block is missing.
        assert!(
            zero_filled
                .scores
                .iter()
                .flatten()
                .all(|value| value.is_finite())
        );
        for (j, construct) in model.constructs.iter().enumerate() {
            for row in 0..dataset.n_obs() {
                let complete = construct
                    .indicators
                    .iter()
                    .all(|&column| dataset.rows[row][column].is_finite());
                assert_eq!(
                    available.scores[j][row].is_finite(),
                    complete,
                    "construct {} row {} completeness mismatch",
                    construct.name,
                    row
                );
            }
        }
        assert!(
            available
                .scores
                .iter()
                .flatten()
                .any(|value| !value.is_finite())
        );
        assert!(
            available
                .weights
                .iter()
                .flatten()
                .all(|value| value.is_finite())
        );
        assert!(
            available
                .path_matrix
                .iter()
                .flatten()
                .all(|value| value.is_finite())
        );

        // Independent pairwise reference: path betas are the pairwise-complete
        // normal equations on the estimated score vectors, and R2 is computed
        // on the rows where the target and all predecessor scores are available.
        for target in 0..model.constructs.len() {
            let predecessors = predecessor_indices(&model.paths, target);
            if predecessors.is_empty() {
                continue;
            }
            let predictors: Vec<Vec<f64>> = predecessors
                .iter()
                .map(|&index| available.scores[index].clone())
                .collect();
            let beta = linalg::ols_pairwise(&available.scores[target], &predictors).unwrap();
            for (position, &index) in predecessors.iter().enumerate() {
                assert!(
                    (available.path_matrix[index][target] - beta[position]).abs() < 1e-9,
                    "pairwise path reference mismatch {index}->{target}"
                );
            }
            let predicted: Vec<f64> = (0..dataset.n_obs())
                .map(|row| {
                    if predecessors
                        .iter()
                        .any(|&index| !available.scores[index][row].is_finite())
                    {
                        f64::NAN
                    } else {
                        predecessors
                            .iter()
                            .enumerate()
                            .map(|(position, &index)| beta[position] * available.scores[index][row])
                            .sum()
                    }
                })
                .collect();
            let reference_r2 = linalg::r_squared(&available.scores[target], &predicted);
            assert!((available.r2[target] - reference_r2).abs() < 1e-9);
        }
        let difference: f64 = (0..model.constructs.len())
            .flat_map(|i| (0..model.constructs.len()).map(move |j| (i, j)))
            .map(|(i, j)| (available.path_matrix[i][j] - zero_filled.path_matrix[i][j]).abs())
            .fold(0.0, f64::max);
        assert!(
            difference > 1e-4,
            "available-case score strategy must differ from legacy zero-filled mode"
        );
    }

    #[test]
    fn pairwise_mode_b_uses_pairwise_normal_equations() {
        let (clean, spec) = synthetic();
        let mut rows = clean.rows.clone();
        for (index, row) in rows.iter_mut().enumerate() {
            if index % 4 == 0 {
                row[0] = f64::NAN;
            }
            if index % 6 == 1 {
                row[1] = f64::NAN;
            }
            if index % 5 == 2 {
                row[2] = f64::NAN;
            }
        }
        let dataset = Dataset::new(clean.columns.clone(), rows).unwrap();
        let spec = ModelSpec {
            constructs: spec
                .constructs
                .iter()
                .map(|construct| ConstructSpec {
                    name: construct.name.clone(),
                    indicators: construct.indicators.clone(),
                    mode: if construct.name == "X" {
                        Mode::B
                    } else {
                        Mode::A
                    },
                })
                .collect(),
            ..spec
        };
        let model = spec.resolve(&dataset).unwrap();
        let result = estimate(&dataset, &model, &PlsOptions::default()).unwrap();
        assert!(result.converged);
        assert_eq!(result.metrics[0].mode, Mode::B);
        assert!(result.weights[0].iter().all(|weight| weight.is_finite()));
        assert!(result.path_matrix[0][1] > 0.2);
    }
}
