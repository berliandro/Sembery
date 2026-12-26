//! Binary logistic regression estimated with Newton-Raphson (IRLS).

use serde::{Deserialize, Serialize};
use statrs::distribution::{ContinuousCDF, Normal};

use crate::error::{PlsError, Result};
use crate::linalg;

/// Smallest probability used when evaluating log likelihoods.
const PROBABILITY_EPSILON: f64 = 1e-12;

/// Smallest binomial weight, which keeps the information matrix invertible
/// when fitted probabilities saturate.
const WEIGHT_FLOOR: f64 = 1e-10;

/// Tuning knobs for the Newton-Raphson solver.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogisticOptions {
    /// Maximum number of Newton-Raphson iterations.
    pub max_iterations: usize,
    /// Convergence threshold on the largest coefficient change.
    pub tolerance: f64,
}

impl Default for LogisticOptions {
    fn default() -> Self {
        Self {
            max_iterations: 1000,
            tolerance: 1e-5,
        }
    }
}

/// One estimated predictor with asymptotic inference.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogisticCoefficient {
    /// Predictor name.
    pub name: String,
    /// Log-odds coefficient.
    pub estimate: f64,
    /// Asymptotic standard error.
    pub std_error: f64,
    /// Wald statistic: the estimate divided by its standard error.
    pub z: f64,
    /// Two-sided p value from the standard normal distribution.
    pub p: f64,
}

/// Fit of a binary logistic regression.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogisticResult {
    /// Predictor coefficients, in input order.
    pub coefficients: Vec<LogisticCoefficient>,
    /// Intercept on the log-odds scale.
    pub intercept: f64,
    /// Maximised log likelihood.
    pub log_likelihood: f64,
    /// Log likelihood of the intercept-only model.
    pub null_log_likelihood: f64,
    /// McFadden pseudo R squared.
    pub mcfadden_r2: f64,
    /// Share of correctly classified rows using a 0.5 cut-off.
    pub accuracy: f64,
    /// Area under the ROC curve; 0.5 when only one class is present.
    pub auc: f64,
    /// Number of Newton-Raphson iterations performed.
    pub iterations: usize,
    /// Whether the solver stopped because the tolerance was met.
    pub converged: bool,
}

/// Logistic link evaluated without overflow.
fn inverse_link(eta: f64) -> f64 {
    if eta >= 0.0 {
        1.0 / (1.0 + (-eta).exp())
    } else {
        let exponential = eta.exp();
        exponential / (1.0 + exponential)
    }
}

/// Clips a fitted probability away from 0 and 1 before taking logarithms.
fn clip(probability: f64) -> f64 {
    probability.clamp(PROBABILITY_EPSILON, 1.0 - PROBABILITY_EPSILON)
}

/// Fitted probabilities and their binomial weights for one coefficient vector.
fn fitted(design: &[Vec<f64>], beta: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let mut probabilities = Vec::with_capacity(design.len());
    let mut weights = Vec::with_capacity(design.len());
    for row in design {
        let probability = inverse_link(linalg::dot(row, beta));
        probabilities.push(probability);
        weights.push((probability * (1.0 - probability)).max(WEIGHT_FLOOR));
    }
    (probabilities, weights)
}

/// Observed information matrix X' W X at the given weights.
fn information_matrix(design: &[Vec<f64>], weights: &[f64]) -> Vec<Vec<f64>> {
    let size = design.first().map_or(0, Vec::len);
    let mut information = vec![vec![0.0; size]; size];
    for (row, &weight) in design.iter().zip(weights) {
        for (a, left) in row.iter().enumerate() {
            for (b, right) in row.iter().enumerate() {
                information[a][b] += left * right * weight;
            }
        }
    }
    information
}

/// Binary log likelihood with clipped probabilities.
fn binary_log_likelihood(y: &[f64], probabilities: &[f64]) -> f64 {
    y.iter()
        .zip(probabilities)
        .map(|(&outcome, &probability)| {
            let p = clip(probability);
            outcome * p.ln() + (1.0 - outcome) * (1.0 - p).ln()
        })
        .sum()
}

/// AUC from Mann-Whitney ranks with ties averaged.
fn roc_auc(y: &[f64], probabilities: &[f64]) -> f64 {
    let positives = y.iter().filter(|&&outcome| outcome == 1.0).count();
    let negatives = y.len() - positives;
    if positives == 0 || negatives == 0 {
        return 0.5;
    }
    let mut order: Vec<usize> = (0..y.len()).collect();
    order.sort_by(|&left, &right| probabilities[left].total_cmp(&probabilities[right]));
    let mut ranks = vec![0.0; y.len()];
    let mut start = 0;
    while start < order.len() {
        let mut end = start + 1;
        while end < order.len() && probabilities[order[end]] == probabilities[order[start]] {
            end += 1;
        }
        let average = (start as f64 + 1.0 + end as f64) / 2.0;
        for &index in &order[start..end] {
            ranks[index] = average;
        }
        start = end;
    }
    let positive_ranks: f64 = y
        .iter()
        .zip(&ranks)
        .filter(|(outcome, _)| **outcome == 1.0)
        .map(|(_, rank)| rank)
        .sum();
    let n_pos = positives as f64;
    let n_neg = negatives as f64;
    (positive_ranks - n_pos * (n_pos + 1.0) / 2.0) / (n_pos * n_neg)
}

/// Fits a binary logistic regression by Newton-Raphson (IRLS).
///
/// `y` must contain only 0 and 1. `predictors` holds one column per predictor
/// without an intercept, and `names` labels the columns in the same order.
///
/// # Errors
///
/// Returns [`PlsError::Data`] for a non-binary outcome, mismatched predictor
/// lengths or a missing predictor name, and [`PlsError::Numerical`] when the
/// information matrix is singular.
pub fn logistic_regression(
    y: &[f64],
    predictors: &[Vec<f64>],
    names: &[String],
    options: &LogisticOptions,
) -> Result<LogisticResult> {
    logistic_regression_with_cancel(y, predictors, names, options, None)
}

pub fn logistic_regression_with_cancel(
    y: &[f64],
    predictors: &[Vec<f64>],
    names: &[String],
    options: &LogisticOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<LogisticResult> {
    crate::error::check_cancel(cancel)?;
    if y.is_empty() {
        return Err(PlsError::EmptyDataset);
    }
    for (position, predictor) in predictors.iter().enumerate() {
        if predictor.len() != y.len() {
            return Err(PlsError::Data(format!(
                "predictor {position} has {} values, expected {}",
                predictor.len(),
                y.len()
            )));
        }
    }
    if y.iter().any(|&outcome| outcome != 0.0 && outcome != 1.0) {
        return Err(PlsError::Data(
            "logistic regression needs a binary dependent variable (0/1)".into(),
        ));
    }
    if names.len() != predictors.len() {
        return Err(PlsError::Data("each predictor needs a name".into()));
    }

    let n = y.len();
    let k = predictors.len();
    let mut design = vec![vec![0.0; k + 1]; n];
    for (row, design_row) in design.iter_mut().enumerate() {
        design_row[0] = 1.0;
        for (position, predictor) in predictors.iter().enumerate() {
            design_row[position + 1] = predictor[row];
        }
    }

    let mut beta = vec![0.0; k + 1];
    let mut iterations = 0;
    let mut converged = false;
    while iterations < options.max_iterations {
        crate::error::check_cancel(cancel)?;
        iterations += 1;
        let (probabilities, weights) = fitted(&design, &beta);
        let mut gradient = vec![0.0; k + 1];
        for (index, row) in design.iter().enumerate() {
            let residual = y[index] - probabilities[index];
            for (position, value) in row.iter().enumerate() {
                gradient[position] += value * residual;
            }
        }
        let delta = linalg::solve(information_matrix(&design, &weights), gradient)
            .ok_or_else(|| PlsError::Numerical("logistic information matrix is singular".into()))?;
        let mut largest_change = 0.0f64;
        for (coefficient, change) in beta.iter_mut().zip(&delta) {
            *coefficient += change;
            largest_change = largest_change.max(change.abs());
        }
        if largest_change < options.tolerance {
            converged = true;
            break;
        }
    }

    let (probabilities, weights) = fitted(&design, &beta);
    let log_likelihood = binary_log_likelihood(y, &probabilities);
    let null_log_likelihood = binary_log_likelihood(y, &vec![linalg::mean(y); n]);
    let mcfadden_r2 = if null_log_likelihood == 0.0 {
        0.0
    } else {
        1.0 - log_likelihood / null_log_likelihood
    };
    let correct = y
        .iter()
        .zip(&probabilities)
        .filter(|(outcome, probability)| (**outcome == 1.0) == (**probability >= 0.5))
        .count();
    let accuracy = correct as f64 / n as f64;
    let auc = roc_auc(y, &probabilities);

    let inverse = linalg::inverse(&information_matrix(&design, &weights))
        .ok_or_else(|| PlsError::Numerical("logistic information matrix is singular".into()))?;
    let normal = Normal::new(0.0, 1.0)
        .map_err(|error| PlsError::Numerical(format!("standard normal distribution: {error}")))?;
    let intercept = beta[0];
    let mut coefficients = Vec::with_capacity(k);
    for (position, name) in names.iter().enumerate() {
        let estimate = beta[position + 1];
        let std_error = inverse[position + 1][position + 1].max(0.0).sqrt();
        let z = if std_error > 0.0 {
            estimate / std_error
        } else {
            0.0
        };
        let p = 2.0 * (1.0 - normal.cdf(z.abs()));
        coefficients.push(LogisticCoefficient {
            name: name.clone(),
            estimate,
            std_error,
            z,
            p,
        });
    }

    Ok(LogisticResult {
        coefficients,
        intercept,
        log_likelihood,
        null_log_likelihood,
        mcfadden_r2,
        accuracy,
        auc,
        iterations,
        converged,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perfect_separation_is_ranked_correctly() {
        let y = [0.0, 0.0, 1.0, 1.0];
        let x = vec![0.0, 1.0, 2.0, 3.0];
        let result =
            logistic_regression(&y, &[x], &["x".to_string()], &LogisticOptions::default()).unwrap();
        // Perfect separation has no finite maximum likelihood estimate, so the
        // tolerance stop cannot trigger; the weight floor keeps the fit finite.
        assert!(!result.converged);
        assert_eq!(result.iterations, LogisticOptions::default().max_iterations);
        assert_eq!(result.accuracy, 1.0);
        assert!(result.coefficients[0].estimate > 0.0);
        assert!(result.mcfadden_r2 > 0.8);
        assert_eq!(result.auc, 1.0);
    }

    #[test]
    fn intercept_only_recovers_observed_log_odds() {
        let y = [0.0, 0.0, 0.0, 1.0, 1.0];
        let result = logistic_regression(&y, &[], &[], &LogisticOptions::default()).unwrap();
        assert!((result.intercept - (2.0f64 / 3.0).ln()).abs() < 1e-6);
        assert!((result.accuracy - 0.6).abs() < 1e-12);
        assert!(result.coefficients.is_empty());
        assert_eq!(result.auc, 0.5);
    }

    #[test]
    fn rejects_non_binary_outcome() {
        let y = [0.0, 2.0, 1.0];
        let x = vec![0.0, 1.0, 2.0];
        let result = logistic_regression(&y, &[x], &["x".to_string()], &LogisticOptions::default());
        assert!(matches!(result, Err(PlsError::Data(_))));
    }

    #[test]
    fn noise_predictor_runs_and_reports_valid_p_values() {
        let y = [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0, 0.0];
        let signal = vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0];
        let noise = vec![
            1.0, -1.0, 0.5, -0.5, 1.0, -1.0, 0.5, -0.5, 1.0, -1.0, 0.5, -0.5,
        ];
        let result = logistic_regression(
            &y,
            &[signal, noise],
            &["signal".to_string(), "noise".to_string()],
            &LogisticOptions::default(),
        )
        .unwrap();
        assert_eq!(result.coefficients.len(), 2);
        assert!(
            result
                .coefficients
                .iter()
                .all(|coefficient| (0.0..=1.0).contains(&coefficient.p))
        );
    }
}
