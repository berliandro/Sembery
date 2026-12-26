//! Weighted PLS (WPLS; Becker & Ismail, 2016).
//!
//! Sampling weights enter every step of the PLS algorithm: weighted
//! standardisation of indicators, weighted covariances and weighted least
//! squares regressions in the inner and outer models, weighted R-squared,
//! VIF, effect sizes and weighted reliability coefficients. Weighting every
//! observation with the same value reproduces standard PLS results.

use crate::algorithm::{EffectSize, PlsOptions, PlsResult, WeightingScheme};
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::linalg;
use crate::metrics::{ConstructMetrics, average_variance_extracted, composite_reliability};
use crate::model::{Mode, ResolvedModel};

/// Extracts and validates a non-negative observation-weight vector from a
/// dataset column.
pub fn weights_from_column(dataset: &Dataset, column: &str) -> Result<Vec<f64>> {
    weights_from_column_with_cancel(dataset, column, None)
}

/// Cancellable observation-weight extraction from a dataset column.
pub fn weights_from_column_with_cancel(
    dataset: &Dataset,
    column: &str,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<f64>> {
    crate::error::check_cancel(cancel)?;
    let index = dataset
        .column_index(column)
        .ok_or_else(|| PlsError::UnknownColumn(column.to_string()))?;
    let weights = dataset.column_with_cancel(index, cancel)?;
    validate_weights(&weights, dataset.n_obs())?;
    Ok(weights)
}

fn validate_weights(weights: &[f64], n: usize) -> Result<()> {
    if weights.len() != n {
        return Err(PlsError::Numerical(format!(
            "expected {n} observation weights, got {}",
            weights.len()
        )));
    }
    if weights.iter().any(|w| !w.is_finite() || *w < 0.0) {
        return Err(PlsError::Numerical(
            "observation weights must be finite and non-negative".into(),
        ));
    }
    let positive = weights.iter().filter(|w| **w > 0.0).count();
    if positive < 3 {
        return Err(PlsError::Numerical(
            "at least three observations need a positive weight".into(),
        ));
    }
    Ok(())
}

fn wsum(weights: &[f64], cancel: Option<&std::sync::atomic::AtomicBool>) -> Result<f64> {
    crate::error::check_cancel(cancel)?;
    let mut sum = 0.0;
    for (index, weight) in weights.iter().enumerate() {
        if index % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        sum += weight;
    }
    Ok(sum)
}

fn wmean(x: &[f64], w: &[f64], cancel: Option<&std::sync::atomic::AtomicBool>) -> Result<f64> {
    crate::error::check_cancel(cancel)?;
    let total = wsum(w, cancel)?;
    if total <= 0.0 {
        return Ok(0.0);
    }
    let mut sum = 0.0;
    for (index, (a, b)) in x.iter().zip(w).enumerate() {
        if index % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        sum += a * b;
    }
    Ok(sum / total)
}

fn wvariance(x: &[f64], w: &[f64], cancel: Option<&std::sync::atomic::AtomicBool>) -> Result<f64> {
    crate::error::check_cancel(cancel)?;
    let total = wsum(w, cancel)?;
    if total <= 0.0 {
        return Ok(0.0);
    }
    let mean = wmean(x, w, cancel)?;
    let mut sum = 0.0;
    for (index, (a, b)) in x.iter().zip(w).enumerate() {
        if index % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        sum += b * (a - mean).powi(2);
    }
    Ok(sum / total)
}

fn wcov(
    x: &[f64],
    y: &[f64],
    w: &[f64],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<f64> {
    crate::error::check_cancel(cancel)?;
    let total = wsum(w, cancel)?;
    if total <= 0.0 {
        return Ok(0.0);
    }
    let mx = wmean(x, w, cancel)?;
    let my = wmean(y, w, cancel)?;
    let mut sum = 0.0;
    for (index, ((a, b), weight)) in x.iter().zip(y).zip(w).enumerate() {
        if index % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        sum += weight * (a - mx) * (b - my);
    }
    Ok(sum / total)
}

fn wcorr(
    x: &[f64],
    y: &[f64],
    w: &[f64],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<f64> {
    let denominator = (wvariance(x, w, cancel)? * wvariance(y, w, cancel)?).sqrt();
    if denominator <= 1e-15 {
        Ok(0.0)
    } else {
        Ok(wcov(x, y, w, cancel)? / denominator)
    }
}

/// Weighted least squares without intercept (scores are centred).
fn wols(
    y: &[f64],
    predictors: &[Vec<f64>],
    w: &[f64],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Option<Vec<f64>>> {
    crate::error::check_cancel(cancel)?;
    let k = predictors.len();
    if k == 0 {
        return Ok(Some(Vec::new()));
    }
    let n = y.len();
    if predictors.iter().any(|column| column.len() != n) || w.len() != n {
        return Ok(None);
    }
    let mut xtx = vec![vec![0.0; k]; k];
    let mut xty = vec![0.0; k];
    for row in 0..n {
        if row % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        let weight = w[row];
        for a in 0..k {
            xty[a] += weight * predictors[a][row] * y[row];
            for b in a..k {
                xtx[a][b] += weight * predictors[a][row] * predictors[b][row];
            }
        }
    }
    for a in 0..k {
        for b in 0..a {
            xtx[a][b] = xtx[b][a];
        }
    }
    linalg::solve_with_cancel(xtx, xty, cancel)
}

fn wr2(
    y: &[f64],
    predictors: &[Vec<f64>],
    betas: &[f64],
    w: &[f64],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<f64> {
    crate::error::check_cancel(cancel)?;
    let y_mean = wmean(y, w, cancel)?;
    let mut ss_res = 0.0;
    let mut ss_tot = 0.0;
    for (row, &weight) in w.iter().enumerate() {
        if row % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        let fitted: f64 = predictors
            .iter()
            .enumerate()
            .map(|(j, column)| betas[j] * column[row])
            .sum();
        ss_res += weight * (y[row] - fitted).powi(2);
        ss_tot += weight * (y[row] - y_mean).powi(2);
    }
    Ok(if ss_tot <= 0.0 {
        0.0
    } else {
        1.0 - ss_res / ss_tot
    })
}

fn weighted_r2_no_intercept(
    y: &[f64],
    predictors: &[Vec<f64>],
    w: &[f64],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Option<f64>> {
    if predictors.is_empty() {
        return Ok(Some(0.0));
    }
    let Some(betas) = wols(y, predictors, w, cancel)? else {
        return Ok(None);
    };
    // For centred standardised scores the weighted mean is zero; use centred
    // total sum of squares so the result stays in [0, 1].
    Ok(Some(wr2(y, predictors, &betas, w, cancel)?))
}

fn weighted_metrics(
    name: &str,
    mode: Mode,
    block: &[Vec<f64>],
    weights: &[f64],
    loadings: &[f64],
    w: &[f64],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<ConstructMetrics> {
    crate::error::check_cancel(cancel)?;
    let k = block.len();
    let alpha = if k < 2 {
        1.0
    } else {
        let mut total = Vec::with_capacity(block[0].len());
        for (row, _) in block[0].iter().enumerate() {
            if row % 4096 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            total.push(block.iter().map(|column| column[row]).sum());
        }
        let total_var = wvariance(&total, w, cancel)?;
        let mut sum_var = 0.0;
        for column in block {
            sum_var += wvariance(column, w, cancel)?;
        }
        if total_var <= 0.0 {
            0.0
        } else {
            (k as f64 / (k - 1) as f64) * (1.0 - sum_var / total_var)
        }
    };
    let rho_a_value = if k < 2 {
        1.0
    } else {
        let mut correlation = vec![vec![0.0; k]; k];
        for i in 0..k {
            crate::error::check_cancel(cancel)?;
            correlation[i][i] = 1.0;
            for j in (i + 1)..k {
                let value = wcorr(&block[i], &block[j], w, cancel)?;
                correlation[i][j] = value;
                correlation[j][i] = value;
            }
        }
        let ww: f64 = weights.iter().map(|weight| weight * weight).sum();
        let w4: f64 = weights.iter().map(|weight| weight.powi(4)).sum();
        let mut numerator = 0.0;
        for i in 0..k {
            crate::error::check_cancel(cancel)?;
            for j in 0..k {
                if i != j {
                    numerator += weights[i] * correlation[i][j] * weights[j];
                }
            }
        }
        let denominator = ww * ww - w4;
        if denominator.abs() < 1e-12 {
            1.0
        } else {
            let value = (ww * ww) * numerator / denominator;
            if value.is_finite() { value } else { 1.0 }
        }
    };
    Ok(ConstructMetrics {
        name: name.to_string(),
        mode,
        alpha,
        rho_a: rho_a_value,
        rho_c: composite_reliability(loadings),
        ave: average_variance_extracted(loadings),
    })
}

fn pca_leading_weights(
    neighbor_scores: &[Vec<f64>],
    w: &[f64],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<f64>> {
    crate::error::check_cancel(cancel)?;
    let k = neighbor_scores.len();
    if k == 0 {
        return Ok(Vec::new());
    }
    if k == 1 {
        return Ok(vec![1.0]);
    }
    let n = neighbor_scores[0].len();
    // Weighted correlation matrix among neighbouring construct scores.
    let mut r = vec![vec![0.0; k]; k];
    for i in 0..k {
        crate::error::check_cancel(cancel)?;
        r[i][i] = 1.0;
        for j in (i + 1)..k {
            let value = wcorr(&neighbor_scores[i], &neighbor_scores[j], w, cancel)?;
            r[i][j] = value;
            r[j][i] = value;
        }
    }
    // Power iteration on (R + I) to obtain the leading eigenvector with
    // non-negative entries (Perron-Frobenius after shifting the spectrum).
    let mut v = vec![1.0 / (k as f64).sqrt(); k];
    for _ in 0..500 {
        crate::error::check_cancel(cancel)?;
        let mut next = vec![0.0; k];
        for i in 0..k {
            let mut value = 0.0;
            for j in 0..k {
                let entry = if i == j { r[i][j] + 1.0 } else { r[i][j] };
                value += entry * v[j];
            }
            next[i] = value;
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
    // Variance of sum v_i * score_i under the weights.
    let mut proxy = vec![0.0; n];
    for (i, score) in neighbor_scores.iter().enumerate() {
        crate::error::check_cancel(cancel)?;
        for row in 0..n {
            if row % 4096 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            proxy[row] += v[i] * score[row];
        }
    }
    let sd = wvariance(&proxy, w, cancel)?.sqrt();
    Ok(if sd > 1e-15 {
        v.iter().map(|x| x / sd).collect()
    } else {
        Vec::new()
    })
}

/// Estimates a PLS model with observation weights (WPLS).
pub fn weighted_pls(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    observation_weights: &[f64],
) -> Result<PlsResult> {
    weighted_pls_with_cancel(dataset, model, options, observation_weights, None)
}

/// Estimates a weighted PLS model with cooperative cancellation checked at
/// every power iteration and per construct block inside an iteration.
pub fn weighted_pls_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    observation_weights: &[f64],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<PlsResult> {
    crate::error::check_cancel(cancel)?;
    let n = dataset.n_obs();
    if n == 0 {
        return Err(PlsError::EmptyDataset);
    }
    validate_weights(observation_weights, n)?;
    let k = model.constructs.len();
    let total_weight = wsum(observation_weights, cancel)?;
    // Normalise weights to sum to n for numerical comparability.
    let w: Vec<f64> = observation_weights
        .iter()
        .map(|weight| weight * n as f64 / total_weight)
        .collect();

    let mut indicators: Vec<Vec<f64>> = Vec::new();
    let mut blocks: Vec<(usize, usize)> = Vec::with_capacity(k);
    for construct in &model.constructs {
        let start = indicators.len();
        for &column in &construct.indicators {
            let raw = dataset.column_with_cancel(column, cancel)?;
            let mean = wmean(&raw, &w, cancel)?;
            let sd = wvariance(&raw, &w, cancel)?.sqrt();
            let values = if options.standardize {
                raw.iter()
                    .map(|value| if sd > 0.0 { (value - mean) / sd } else { 0.0 })
                    .collect()
            } else {
                raw.iter().map(|value| value - mean).collect()
            };
            indicators.push(values);
        }
        blocks.push((start, construct.indicators.len()));
    }

    let raw_scores = |weights: &[Vec<f64>]| -> Result<Vec<Vec<f64>>> {
        let mut scores = vec![vec![0.0; n]; k];
        for (j, &(start, len)) in blocks.iter().enumerate() {
            crate::error::check_cancel(cancel)?;
            for row in 0..n {
                if row % 4096 == 0 {
                    crate::error::check_cancel(cancel)?;
                }
                let mut value = 0.0;
                for m in 0..len {
                    value += indicators[start + m][row] * weights[j][m];
                }
                scores[j][row] = value;
            }
        }
        Ok(scores)
    };
    let normalize = |scores: &mut [Vec<f64>], weights: &mut [Vec<f64>]| -> Result<()> {
        for (j, score) in scores.iter_mut().enumerate() {
            crate::error::check_cancel(cancel)?;
            let mean = wmean(score, &w, cancel)?;
            let sd = wvariance(score, &w, cancel)?.sqrt();
            if sd > 0.0 {
                for (index, value) in score.iter_mut().enumerate() {
                    if index % 4096 == 0 {
                        crate::error::check_cancel(cancel)?;
                    }
                    *value = (*value - mean) / sd;
                }
                for weight in weights[j].iter_mut() {
                    *weight /= sd;
                }
            } else {
                score.iter_mut().for_each(|value| *value = 0.0);
            }
        }
        Ok(())
    };

    let mut weights: Vec<Vec<f64>> = model
        .constructs
        .iter()
        .map(|construct| vec![1.0; construct.indicators.len()])
        .collect();
    let mut scores = raw_scores(&weights)?;
    normalize(&mut scores, &mut weights)?;

    let mut iterations = 0usize;
    let mut converged = false;
    while iterations < options.max_iterations {
        crate::error::check_cancel(cancel)?;
        iterations += 1;
        let mut inner = vec![vec![0.0; k]; k];
        for j in 0..k {
            crate::error::check_cancel(cancel)?;
            let predecessors: Vec<usize> = model
                .paths
                .iter()
                .filter(|(_, to)| *to == j)
                .map(|(from, _)| *from)
                .collect();
            let successors: Vec<usize> = model
                .paths
                .iter()
                .filter(|(from, _)| *from == j)
                .map(|(_, to)| *to)
                .collect();
            match options.weighting {
                WeightingScheme::Path => {
                    if !predecessors.is_empty() {
                        let predictors: Vec<Vec<f64>> = predecessors
                            .iter()
                            .map(|&index| scores[index].clone())
                            .collect();
                        if let Some(betas) = wols(&scores[j], &predictors, &w, cancel)? {
                            for (position, &index) in predecessors.iter().enumerate() {
                                inner[j][index] = betas[position];
                            }
                        }
                    }
                    for &index in &successors {
                        inner[j][index] = wcorr(&scores[j], &scores[index], &w, cancel)?;
                    }
                }
                WeightingScheme::Factor => {
                    for &index in predecessors.iter().chain(successors.iter()) {
                        inner[j][index] = wcorr(&scores[j], &scores[index], &w, cancel)?;
                    }
                }
                WeightingScheme::Pca => {
                    let mut neighbors: Vec<usize> = predecessors.clone();
                    for &index in &successors {
                        if !neighbors.contains(&index) {
                            neighbors.push(index);
                        }
                    }
                    let neighbor_scores: Vec<Vec<f64>> = neighbors
                        .iter()
                        .map(|&index| scores[index].clone())
                        .collect();
                    let pc_weights = pca_leading_weights(&neighbor_scores, &w, cancel)?;
                    for (position, &index) in neighbors.iter().enumerate() {
                        if position < pc_weights.len() {
                            inner[j][index] = pc_weights[position];
                        }
                    }
                }
            }
        }
        let mut proxies = vec![vec![0.0; n]; k];
        for j in 0..k {
            crate::error::check_cancel(cancel)?;
            for i in 0..k {
                let coefficient = inner[j][i];
                if coefficient != 0.0 {
                    for row in 0..n {
                        if row % 4096 == 0 {
                            crate::error::check_cancel(cancel)?;
                        }
                        proxies[j][row] += coefficient * scores[i][row];
                    }
                }
            }
        }

        let mut next_weights = Vec::with_capacity(k);
        for (j, construct) in model.constructs.iter().enumerate() {
            crate::error::check_cancel(cancel)?;
            let (start, len) = blocks[j];
            let mut block_weights: Vec<f64> = if construct.mode == Mode::A {
                let mut values = Vec::with_capacity(len);
                for m in 0..len {
                    values.push(wcov(&indicators[start + m], &proxies[j], &w, cancel)?);
                }
                values
            } else {
                let predictors: Vec<Vec<f64>> =
                    (0..len).map(|m| indicators[start + m].clone()).collect();
                wols(&proxies[j], &predictors, &w, cancel)?.ok_or_else(|| {
                    PlsError::Numerical(format!("Mode B regression failed for {}", construct.name))
                })?
            };
            let mut raw = vec![0.0; n];
            for (m, &weight) in block_weights.iter().enumerate() {
                for row in 0..n {
                    if row % 4096 == 0 {
                        crate::error::check_cancel(cancel)?;
                    }
                    raw[row] += indicators[start + m][row] * weight;
                }
            }
            let sd = wvariance(&raw, &w, cancel)?.sqrt();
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
        scores = raw_scores(&weights)?;
        normalize(&mut scores, &mut weights)?;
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
            block_loadings.push(wcorr(&indicators[start + m], &scores[j], &w, cancel)?);
        }
        loadings.push(block_loadings);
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
        let predictors: Vec<Vec<f64>> = predecessors
            .iter()
            .map(|&index| scores[index].clone())
            .collect();
        let betas = wols(&scores[target], &predictors, &w, cancel)?.ok_or_else(|| {
            PlsError::Numerical(format!(
                "could not regress {} on its predecessors",
                model.constructs[target].name
            ))
        })?;
        for (position, &index) in predecessors.iter().enumerate() {
            path_matrix[index][target] = betas[position];
        }
        r2[target] = wr2(&scores[target], &predictors, &betas, &w, cancel)?;
    }

    let mut system = linalg::identity(k);
    for i in 0..k {
        for j in 0..k {
            system[i][j] -= path_matrix[i][j];
        }
    }
    let mut total_effects = linalg::inverse_with_cancel(&system, cancel)?
        .ok_or_else(|| PlsError::Numerical("structural model is not invertible".into()))?;
    for i in 0..k {
        total_effects[i][i] -= 1.0;
    }

    // Weighted outer and inner VIF.
    let mut outer_vif: Vec<Vec<f64>> = Vec::with_capacity(blocks.len());
    for &(start, len) in blocks.iter() {
        crate::error::check_cancel(cancel)?;
        let mut values = vec![1.0; len];
        if len > 1 {
            for m in 0..len {
                crate::error::check_cancel(cancel)?;
                let others: Vec<Vec<f64>> = (0..len)
                    .filter(|&q| q != m)
                    .map(|q| indicators[start + q].clone())
                    .collect();
                if let Some(r) =
                    weighted_r2_no_intercept(&indicators[start + m], &others, &w, cancel)?
                {
                    values[m] = if r < 1.0 {
                        1.0 / (1.0 - r)
                    } else {
                        f64::INFINITY
                    };
                }
            }
        }
        outer_vif.push(values);
    }
    let mut inner_vif: Vec<Vec<f64>> = Vec::with_capacity(k);
    for target in 0..k {
        crate::error::check_cancel(cancel)?;
        let predecessors: Vec<usize> = model
            .paths
            .iter()
            .filter(|(_, to)| *to == target)
            .map(|(from, _)| *from)
            .collect();
        let mut values = vec![1.0; predecessors.len()];
        if predecessors.len() > 1 {
            for (position, &predictor) in predecessors.iter().enumerate() {
                crate::error::check_cancel(cancel)?;
                let others: Vec<Vec<f64>> = predecessors
                    .iter()
                    .filter(|&&index| index != predictor)
                    .map(|&index| scores[index].clone())
                    .collect();
                if let Some(r) = weighted_r2_no_intercept(&scores[predictor], &others, &w, cancel)?
                {
                    values[position] = if r < 1.0 {
                        1.0 / (1.0 - r)
                    } else {
                        f64::INFINITY
                    };
                }
            }
        }
        inner_vif.push(values);
    }

    let mut f2 = Vec::new();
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
        let full = r2[target];
        for &predictor in &predecessors {
            crate::error::check_cancel(cancel)?;
            let others: Vec<Vec<f64>> = predecessors
                .iter()
                .filter(|&&index| index != predictor)
                .map(|&index| scores[index].clone())
                .collect();
            let reduced =
                weighted_r2_no_intercept(&scores[target], &others, &w, cancel)?.unwrap_or(0.0);
            let value = if full < 1.0 {
                (full - reduced) / (1.0 - full)
            } else {
                0.0
            };
            f2.push(EffectSize {
                from: model.constructs[predictor].name.clone(),
                to: model.constructs[target].name.clone(),
                f2: value,
            });
        }
    }

    let blocks_of_columns: Vec<Vec<Vec<f64>>> = blocks
        .iter()
        .map(|&(start, len)| (0..len).map(|m| indicators[start + m].clone()).collect())
        .collect();
    let mut metrics: Vec<ConstructMetrics> = Vec::with_capacity(k);
    for (j, construct) in model.constructs.iter().enumerate() {
        crate::error::check_cancel(cancel)?;
        metrics.push(weighted_metrics(
            &construct.name,
            construct.mode,
            &blocks_of_columns[j],
            &weights[j],
            &loadings[j],
            &w,
            cancel,
        )?);
    }

    // Weighted HTMT.
    let mut htmt = vec![vec![0.0; k]; k];
    let average_weighted = |left: &[Vec<f64>], right: &[Vec<f64>]| -> Result<f64> {
        if left.is_empty() || right.is_empty() {
            return Ok(0.0);
        }
        let mut sum = 0.0;
        let mut count = 0.0;
        for a in left {
            crate::error::check_cancel(cancel)?;
            for b in right {
                sum += wcorr(a, b, &w, cancel)?;
                count += 1.0;
            }
        }
        Ok(sum / count)
    };
    for i in 0..k {
        crate::error::check_cancel(cancel)?;
        htmt[i][i] = 1.0;
        for j in (i + 1)..k {
            let hetero = average_weighted(&blocks_of_columns[i], &blocks_of_columns[j])?;
            let mono_i = average_weighted(&blocks_of_columns[i], &blocks_of_columns[i])?;
            let mono_j = average_weighted(&blocks_of_columns[j], &blocks_of_columns[j])?;
            let denominator = (mono_i * mono_j).max(0.0).sqrt();
            let value = if denominator <= 1e-12 {
                0.0
            } else {
                hetero / denominator
            };
            htmt[i][j] = value;
            htmt[j][i] = value;
        }
    }

    let mut fornell_larcker = vec![vec![0.0; k]; k];
    for i in 0..k {
        crate::error::check_cancel(cancel)?;
        for j in 0..k {
            if i == j {
                fornell_larcker[i][j] = metrics[i].ave.max(0.0).sqrt();
            } else {
                fornell_larcker[i][j] = wcorr(&scores[i], &scores[j], &w, cancel)?;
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
    for row in 0..indicator_names.len() {
        crate::error::check_cancel(cancel)?;
        for target in 0..k {
            cross_loadings[row][target] = wcorr(&indicators[row], &scores[target], &w, cancel)?;
        }
    }

    // Weighted SRMR.
    let p = indicators.len();
    let mut sum = 0.0;
    let mut count = 0usize;
    for a in 0..p {
        crate::error::check_cancel(cancel)?;
        for b in a..p {
            let ca = construct_of[a];
            let cb = construct_of[b];
            let implied = if a == b {
                1.0
            } else if ca == cb {
                loadings[ca][position_in_construct[a]] * loadings[cb][position_in_construct[b]]
            } else {
                loadings[ca][position_in_construct[a]]
                    * loadings[cb][position_in_construct[b]]
                    * wcorr(&scores[ca], &scores[cb], &w, cancel)?
            };
            let observed = if a == b {
                1.0
            } else {
                wcorr(&indicators[a], &indicators[b], &w, cancel)?
            };
            sum += (observed - implied).powi(2);
            count += 1;
        }
    }
    let srmr = if count == 0 {
        0.0
    } else {
        (sum / count as f64).sqrt()
    };

    let r2_adjusted: Vec<f64> = (0..k)
        .map(|target| {
            let predictors = model.paths.iter().filter(|(_, to)| *to == target).count();
            if predictors == 0 {
                return 0.0;
            }
            let n = dataset.n_obs();
            if n <= predictors + 1 {
                return r2[target];
            }
            1.0 - (1.0 - r2[target]) * (n as f64 - 1.0) / (n as f64 - predictors as f64 - 1.0)
        })
        .collect();
    let inner_vif_predictors: Vec<Vec<String>> = (0..k)
        .map(|target| {
            model
                .paths
                .iter()
                .filter(|(_, to)| *to == target)
                .map(|(from, _)| model.constructs[*from].name.clone())
                .collect()
        })
        .collect();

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
        total_effects,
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
        srmr,
        model_fit: crate::algorithm::ModelFitIndices {
            srmr,
            srmr_saturated: srmr,
            ..Default::default()
        },
    })
}

/// Convenience wrapper selecting the weighting variable by column name.
pub fn weighted_pls_by_column(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    weight_column_name: &str,
) -> Result<PlsResult> {
    weighted_pls_by_column_with_cancel(dataset, model, options, weight_column_name, None)
}

/// Weighted PLS by weight-column name with cooperative cancellation.
pub fn weighted_pls_by_column_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    weight_column_name: &str,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<PlsResult> {
    crate::error::check_cancel(cancel)?;
    let weights = weights_from_column_with_cancel(dataset, weight_column_name, cancel)?;
    weighted_pls_with_cancel(dataset, model, options, &weights, cancel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithm::estimate;
    use crate::model::{ConstructSpec, ModelSpec, PathSpec};

    fn synthetic() -> (Dataset, ResolvedModel) {
        let n = 160usize;
        let mut state = 11223344u64;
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
            let x = next();
            let m = 0.5 * x + 0.6 * next();
            let y = 0.6 * m + 0.5 * next();
            let weight = if i % 3 == 0 { 2.5 } else { 0.5 };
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
                weight,
            ]);
        }
        let columns = (0..10).map(|i| format!("x{i}")).collect();
        let dataset = Dataset::new(columns, rows).unwrap();
        let spec = ModelSpec {
            name: "wpls".into(),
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
    fn equal_weights_match_standard_pls() {
        let (dataset, model) = synthetic();
        let options = PlsOptions::default();
        let base = estimate(&dataset, &model, &options).unwrap();
        let weights = vec![1.0; dataset.n_obs()];
        let weighted = weighted_pls(&dataset, &model, &options, &weights).unwrap();
        assert!(weighted.converged);
        for i in 0..3 {
            for j in 0..3 {
                assert!(
                    (base.path_matrix[i][j] - weighted.path_matrix[i][j]).abs() < 1e-4,
                    "path {i}->{j}: {} vs {}",
                    base.path_matrix[i][j],
                    weighted.path_matrix[i][j]
                );
            }
            for j in 0..3 {
                assert!((base.loadings[i][j] - weighted.loadings[i][j]).abs() < 1e-4);
            }
            assert!((base.r2[i] - weighted.r2[i]).abs() < 1e-4);
            assert!((base.metrics[i].alpha - weighted.metrics[i].alpha).abs() < 1e-4);
        }
    }

    #[test]
    fn sampling_weights_change_estimates() {
        let (dataset, model) = synthetic();
        let options = PlsOptions::default();
        let base = estimate(&dataset, &model, &options).unwrap();
        let weighted = weighted_pls_by_column(&dataset, &model, &options, "x9").unwrap();
        assert!(weighted.f2.iter().all(|effect| effect.f2.is_finite()));
        assert!(weighted.htmt.iter().flatten().all(|v| v.is_finite()));
        assert!(weighted.srmr.is_finite());
        let difference: f64 = (0..3)
            .flat_map(|i| (0..3).map(move |j| (i, j)))
            .map(|(i, j)| (base.path_matrix[i][j] - weighted.path_matrix[i][j]).abs())
            .fold(0.0, f64::max);
        assert!(difference > 1e-4, "weights had no effect ({difference})");
        assert!(weighted_pls(&dataset, &model, &options, &vec![-1.0; dataset.n_obs()]).is_err());
    }

    #[test]
    fn cancellable_weights_from_column_matches_wrapper_and_propagates_cancel() {
        let (dataset, _) = synthetic();
        let legacy = weights_from_column(&dataset, "x9").unwrap();
        assert_eq!(
            weights_from_column_with_cancel(&dataset, "x9", None).unwrap(),
            legacy
        );
        let cancel = std::sync::atomic::AtomicBool::new(true);
        assert!(matches!(
            weights_from_column_with_cancel(&dataset, "x9", Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        let active = std::sync::atomic::AtomicBool::new(false);
        assert_eq!(
            weights_from_column_with_cancel(&dataset, "x9", Some(&active)).unwrap(),
            legacy
        );
    }
}
