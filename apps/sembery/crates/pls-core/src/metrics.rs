use serde::{Deserialize, Serialize};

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
    let k = block.len();
    if k < 2 {
        return 1.0;
    }
    let sum_variances: f64 = block.iter().map(|column| linalg::variance(column)).sum();
    let total: Vec<f64> = (0..block[0].len())
        .map(|row| block.iter().map(|column| column[row]).sum())
        .collect();
    let total_variance = linalg::variance(&total);
    if total_variance <= 0.0 {
        return 0.0;
    }
    (k as f64 / (k - 1) as f64) * (1.0 - sum_variances / total_variance)
}

/// Dijkstra-Henseler rho_A.
///
/// Weights must be scaled so that the composite has unit variance, which is the
/// scaling produced by the PLS algorithm in this crate.
pub fn rho_a(block: &[Vec<f64>], weights: &[f64]) -> f64 {
    let k = block.len();
    if k < 2 {
        return 1.0;
    }
    let correlation = linalg::correlation_matrix(block);
    let ww: f64 = weights.iter().map(|weight| weight * weight).sum();
    let w4: f64 = weights.iter().map(|weight| weight.powi(4)).sum();
    let mut numerator = 0.0;
    for i in 0..k {
        for j in 0..k {
            if i != j {
                numerator += weights[i] * correlation[i][j] * weights[j];
            }
        }
    }
    let denominator = ww * ww - w4;
    if denominator.abs() < 1e-12 {
        return 1.0;
    }
    let value = (ww * ww) * numerator / denominator;
    if value.is_finite() { value } else { 1.0 }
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
    ConstructMetrics {
        name: name.to_string(),
        mode,
        alpha: cronbach_alpha(block),
        rho_a: rho_a(block, weights),
        rho_c: composite_reliability(loadings),
        ave: average_variance_extracted(loadings),
    }
}

fn average_correlation_within(block: &[Vec<f64>]) -> f64 {
    let k = block.len();
    if k < 2 {
        return 0.0;
    }
    let mut sum = 0.0;
    let mut count = 0;
    for i in 0..k {
        for j in (i + 1)..k {
            sum += linalg::corr(&block[i], &block[j]);
            count += 1;
        }
    }
    if count == 0 { 0.0 } else { sum / count as f64 }
}

fn average_correlation_between(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let mut sum = 0.0;
    for left in a {
        for right in b {
            sum += linalg::corr(left, right);
        }
    }
    sum / (a.len() * b.len()) as f64
}

/// Heterotrait-monotrait ratio matrix.
pub fn htmt_matrix(blocks: &[Vec<Vec<f64>>]) -> Vec<Vec<f64>> {
    let k = blocks.len();
    let mut matrix = vec![vec![0.0; k]; k];
    for i in 0..k {
        matrix[i][i] = 1.0;
        for j in (i + 1)..k {
            let hetero = average_correlation_between(&blocks[i], &blocks[j]);
            let mono_i = average_correlation_within(&blocks[i]);
            let mono_j = average_correlation_within(&blocks[j]);
            let denominator = (mono_i * mono_j).max(0.0).sqrt();
            let value = if denominator <= 1e-12 {
                0.0
            } else {
                hetero / denominator
            };
            matrix[i][j] = value;
            matrix[j][i] = value;
        }
    }
    matrix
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
}
