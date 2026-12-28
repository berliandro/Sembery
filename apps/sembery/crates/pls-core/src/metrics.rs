use std::sync::atomic::AtomicBool;

use serde::{Deserialize, Serialize};

use crate::error::{Result, check_cancel};
use crate::linalg;
use crate::model::Mode;

/// Reliability and convergent-validity statistics for one construct.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConstructMetrics {
    pub name: String,
    pub mode: Mode,
    pub alpha: f64,
    pub rho_a: f64,
    pub rho_c: f64,
    pub ave: f64,
}

/// Cronbach's alpha for a block of standardised indicators.
pub fn cronbach_alpha(block: &[Vec<f64>]) -> f64 {
    cronbach_alpha_with_cancel(block, None).unwrap_or(0.0)
}

fn cronbach_alpha_with_cancel(block: &[Vec<f64>], cancel: Option<&AtomicBool>) -> Result<f64> {
    crate::error::check_cancel(cancel)?;
    let k = block.len();
    if k < 2 {
        return Ok(1.0);
    }
    let mut sum_variances = 0.0;
    for column in block {
        crate::error::check_cancel(cancel)?;
        sum_variances += linalg::variance_with_cancel(column, cancel)?;
    }
    let mut total = Vec::with_capacity(block[0].len());
    for row in 0..block[0].len() {
        if row % 4096 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        let finite: Vec<f64> = block
            .iter()
            .map(|column| column[row])
            .filter(|value| value.is_finite())
            .collect();
        total.push(if finite.is_empty() {
            f64::NAN
        } else {
            finite.iter().sum()
        });
    }
    crate::error::check_cancel(cancel)?;
    let total_variance = linalg::variance_with_cancel(&total, cancel)?;
    if total_variance <= 0.0 {
        return Ok(0.0);
    }
    Ok((k as f64 / (k - 1) as f64) * (1.0 - sum_variances / total_variance))
}

/// Dijkstra-Henseler rho_A.
///
/// Weights must be scaled so that the composite has unit variance, which is the
/// scaling produced by the PLS algorithm in this crate.
pub fn rho_a(block: &[Vec<f64>], weights: &[f64]) -> f64 {
    rho_a_with_cancel(block, weights, None).unwrap_or(1.0)
}

fn rho_a_with_cancel(
    block: &[Vec<f64>],
    weights: &[f64],
    cancel: Option<&AtomicBool>,
) -> Result<f64> {
    crate::error::check_cancel(cancel)?;
    let k = block.len();
    if k < 2 {
        return Ok(1.0);
    }
    let correlation = linalg::correlation_matrix_with_cancel(block, cancel)?;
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
        return Ok(1.0);
    }
    let value = (ww * ww) * numerator / denominator;
    Ok(if value.is_finite() { value } else { 1.0 })
}

/// Composite reliability from standardised loadings.
pub fn composite_reliability(loadings: &[f64]) -> f64 {
    if loadings.len() < 2 {
        return 1.0;
    }
    let sum = loadings.iter().sum::<f64>();
    let sum_squares = loadings
        .iter()
        .map(|loading| loading * loading)
        .sum::<f64>();
    let denominator = sum * sum + (loadings.len() as f64 - sum_squares);
    if denominator <= 0.0 {
        0.0
    } else {
        sum * sum / denominator
    }
}

/// Average variance extracted.
pub fn average_variance_extracted(loadings: &[f64]) -> f64 {
    if loadings.is_empty() {
        return 0.0;
    }
    loadings
        .iter()
        .map(|loading| loading * loading)
        .sum::<f64>()
        / loadings.len() as f64
}

pub fn construct_metrics(
    name: &str,
    mode: Mode,
    block: &[Vec<f64>],
    weights: &[f64],
    loadings: &[f64],
) -> ConstructMetrics {
    construct_metrics_with_cancel(name, mode, block, weights, loadings, None).unwrap_or_else(|_| {
        ConstructMetrics {
            name: name.to_string(),
            mode,
            alpha: f64::NAN,
            rho_a: f64::NAN,
            rho_c: f64::NAN,
            ave: f64::NAN,
        }
    })
}

/// Cancellable construct reliability/validity metrics.
pub(crate) fn construct_metrics_with_cancel(
    name: &str,
    mode: Mode,
    block: &[Vec<f64>],
    weights: &[f64],
    loadings: &[f64],
    cancel: Option<&AtomicBool>,
) -> Result<ConstructMetrics> {
    check_cancel(cancel)?;
    Ok(ConstructMetrics {
        name: name.to_string(),
        mode,
        alpha: cronbach_alpha_with_cancel(block, cancel)?,
        rho_a: rho_a_with_cancel(block, weights, cancel)?,
        rho_c: composite_reliability(loadings),
        ave: average_variance_extracted(loadings),
    })
}

fn average_correlation_within(block: &[Vec<f64>], cancel: Option<&AtomicBool>) -> Result<f64> {
    let k = block.len();
    if k < 2 {
        // SmartPLS uses a monotrait average of 1 for a single-indicator block.
        return Ok(1.0);
    }
    let mut sum = 0.0;
    let mut count = 0;
    for i in 0..k {
        check_cancel(cancel)?;
        for j in (i + 1)..k {
            sum += linalg::corr_with_cancel(&block[i], &block[j], cancel)?.abs();
            count += 1;
        }
    }
    Ok(if count == 0 { 1.0 } else { sum / count as f64 })
}

fn average_correlation_between(
    a: &[Vec<f64>],
    b: &[Vec<f64>],
    cancel: Option<&AtomicBool>,
) -> Result<f64> {
    if a.is_empty() || b.is_empty() {
        return Ok(0.0);
    }
    let mut sum = 0.0;
    for left in a {
        check_cancel(cancel)?;
        for right in b {
            sum += linalg::corr_with_cancel(left, right, cancel)?.abs();
        }
    }
    Ok(sum / (a.len() * b.len()) as f64)
}

/// Heterotrait-monotrait ratio matrix.
pub fn htmt_matrix(blocks: &[Vec<Vec<f64>>]) -> Vec<Vec<f64>> {
    htmt_matrix_with_cancel(blocks, None).unwrap_or_default()
}

/// Cancellable heterotrait-monotrait ratio matrix.
pub(crate) fn htmt_matrix_with_cancel(
    blocks: &[Vec<Vec<f64>>],
    cancel: Option<&AtomicBool>,
) -> Result<Vec<Vec<f64>>> {
    let k = blocks.len();
    let mut matrix = vec![vec![0.0; k]; k];
    for i in 0..k {
        check_cancel(cancel)?;
        matrix[i][i] = 1.0;
        for j in (i + 1)..k {
            let hetero = average_correlation_between(&blocks[i], &blocks[j], cancel)?;
            let mono_i = average_correlation_within(&blocks[i], cancel)?;
            let mono_j = average_correlation_within(&blocks[j], cancel)?;
            let denominator = (mono_i * mono_j).max(0.0).sqrt();
            let value = if denominator <= 1e-12 {
                f64::NAN
            } else {
                (hetero / denominator).abs()
            };
            matrix[i][j] = value;
            matrix[j][i] = value;
        }
    }
    Ok(matrix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_is_one_for_perfectly_correlated_block() {
        let block = vec![
            vec![-1.0, 0.0, 1.0],
            vec![-1.0, 0.0, 1.0],
            vec![-1.0, 0.0, 1.0],
        ];
        assert!((cronbach_alpha(&block) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn ave_is_mean_squared_loading() {
        assert!((average_variance_extracted(&[0.9, 0.8, 0.7]) - 0.6466666667).abs() < 1e-9);
    }

    #[test]
    fn composite_reliability_is_one_for_single_item() {
        assert_eq!(composite_reliability(&[1.0]), 1.0);
    }

    #[test]
    fn htmt_treats_single_indicator_monotrait_as_one_and_uses_absolute_values() {
        let a = vec![vec![1.0, 2.0, 3.0, 4.0]];
        let b = vec![vec![-1.0, -2.0, -3.0, -4.0]];
        let matrix = htmt_matrix(&[a, b]);
        assert!((matrix[0][1] - 1.0).abs() < 1e-9, "HTMT = {}", matrix[0][1]);
        assert!((matrix[1][0] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn htmt_averages_absolute_heterotrait_and_monotrait_correlations() {
        let x = vec![-2.0, -1.0, 0.0, 1.0, 2.0];
        let z = vec![-2.1, -1.0, 0.1, 1.0, 2.0];
        let neg_z: Vec<f64> = z.iter().map(|value| -value).collect();
        let matrix = htmt_matrix(&[vec![x.clone(), x], vec![z, neg_z]]);
        // Within-block corr(z, -z) = -1 has absolute value 1, and cross-block
        // correlations use absolute values too, so HTMT stays positive.
        assert!(matrix[0][1] > 0.0 && matrix[0][1] <= 1.0);
    }
}
