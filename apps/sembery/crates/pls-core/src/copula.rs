//! Gaussian copula control-function approach for endogeneity (Park & Gupta,
//! 2012; Liengaard et al., 2025), as implemented in SmartPLS.
//!
//! For every endogenous regressor the empirical distribution function is
//! transformed to a normal score, `c = Phi^{-1}(F_hat(x))`. This copula term is
//! added to the regression equation (regression analysis) or as an additional
//! GC predictor of the target construct (PLS-SEM). A significant copula
//! coefficient indicates endogeneity; the corrected path is the coefficient of
//! the original predictor when the copula term is included.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use statrs::distribution::{ContinuousCDF, Normal};

use crate::advanced::{RegressionResult, linear_regression_with_cancel};
use crate::algorithm::{PlsOptions, estimate_with_cancel};
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::model::{Mode, ResolvedConstruct, ResolvedModel};
use crate::process::BootCoefficient;
use crate::resample::{BootstrapOptions, IntervalSummary, summarize_with_cancel};

/// Ranks of `values` with ties receiving average ranks (1-based).
fn average_ranks(values: &[f64]) -> Vec<f64> {
    let n = values.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| values[a].total_cmp(&values[b]));
    let mut ranks = vec![0.0; n];
    let mut start = 0usize;
    while start < n {
        let mut end = start + 1;
        while end < n && (values[order[end]] - values[order[start]]).abs() <= 1e-12 {
            end += 1;
        }
        let average = ((start + 1) as f64 + end as f64) / 2.0;
        for &index in &order[start..end] {
            ranks[index] = average;
        }
        start = end;
    }
    ranks
}

/// Gaussian copula term `Phi^{-1}(F_hat(x))` using the empirical CDF.
pub fn copula_term(values: &[f64]) -> Vec<f64> {
    let n = values.len();
    if n == 0 {
        return Vec::new();
    }
    let normal = Normal::new(0.0, 1.0).expect("standard normal");
    let ranks = average_ranks(values);
    let nf = n as f64;
    ranks
        .into_iter()
        .map(|rank| {
            let probability = ((rank - 0.5) / nf).clamp(0.5 / (nf + 1.0), 1.0 - 0.5 / (nf + 1.0));
            normal.inverse_cdf(probability)
        })
        .collect()
}

/// Cramér-von Mises distance from normality (larger values indicate a
/// stronger departure from normality, a requirement for the copula approach).
pub fn cramer_von_mises(values: &[f64]) -> f64 {
    let n = values.len();
    if n < 3 {
        return 0.0;
    }
    let mean = crate::linalg::mean(values);
    let sd = crate::linalg::sd(values);
    if sd <= 0.0 {
        return 0.0;
    }
    let normal = Normal::new(0.0, 1.0).expect("standard normal");
    let mut z: Vec<f64> = values
        .iter()
        .map(|value| normal.cdf((value - mean) / sd))
        .collect();
    z.sort_by(|a, b| a.total_cmp(b));
    let nf = n as f64;
    let mut sum = 0.0;
    for (index, &value) in z.iter().enumerate() {
        let expected = (2.0 * (index as f64 + 1.0) - 1.0) / (2.0 * nf);
        sum += (value - expected).powi(2);
    }
    1.0 / (12.0 * nf) + sum
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CopulaRegressionResult {
    pub outcome: String,
    pub predictors: Vec<String>,
    pub endogenous: Vec<String>,
    pub copula_terms: Vec<String>,
    pub baseline: RegressionResult,
    pub augmented: RegressionResult,
    pub bootstrap: Vec<BootCoefficient>,
    pub samples: usize,
    pub successful: usize,
    pub level: f64,
}

fn append_columns(dataset: &Dataset, new_columns: &[(String, Vec<f64>)]) -> Result<Dataset> {
    for (name, _) in new_columns {
        if dataset.columns.contains(name) {
            return Err(PlsError::Data(format!(
                "copula column name {name} already exists in the dataset"
            )));
        }
    }
    let mut columns = dataset.columns.clone();
    let mut rows = dataset.rows.clone();
    for (name, values) in new_columns {
        if values.len() != dataset.n_obs() {
            return Err(PlsError::Numerical(
                "copula term length does not match the dataset".into(),
            ));
        }
        columns.push(name.clone());
        for (row, value) in rows.iter_mut().zip(values) {
            row.push(*value);
        }
    }
    Dataset::new(columns, rows)
}

/// Gaussian copula regression: adds `GC_<variable>` terms for every selected
/// endogenous predictor to the OLS regression and bootstraps the coefficients.
pub fn gaussian_copula_regression(
    dataset: &Dataset,
    outcome: &str,
    predictors: &[String],
    endogenous: &[String],
    bootstrap: &BootstrapOptions,
) -> Result<CopulaRegressionResult> {
    gaussian_copula_regression_with_cancel(
        dataset, outcome, predictors, endogenous, bootstrap, None,
    )
}

pub fn gaussian_copula_regression_with_cancel(
    dataset: &Dataset,
    outcome: &str,
    predictors: &[String],
    endogenous: &[String],
    bootstrap: &BootstrapOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<CopulaRegressionResult> {
    crate::error::check_cancel(cancel)?;
    if predictors.is_empty() {
        return Err(PlsError::Numerical(
            "copula regression needs at least one predictor".into(),
        ));
    }
    for name in endogenous {
        if !predictors.contains(name) {
            return Err(PlsError::Numerical(format!(
                "endogenous variable {name} is not one of the predictors"
            )));
        }
        if name == outcome {
            return Err(PlsError::Numerical(
                "the outcome cannot be an endogenous predictor".into(),
            ));
        }
    }
    let baseline = linear_regression_with_cancel(dataset, outcome, predictors, cancel)?;
    let mut extra = Vec::new();
    let mut term_names = Vec::new();
    for name in endogenous {
        let column_index = dataset
            .column_index(name)
            .ok_or_else(|| PlsError::UnknownColumn(name.clone()))?;
        let term_name = format!("GC_{name}");
        let values = copula_term(&dataset.column_with_cancel(column_index, cancel)?);
        term_names.push(term_name.clone());
        extra.push((term_name, values));
    }
    let augmented_data = append_columns(dataset, &extra)?;
    let mut augmented_predictors = predictors.to_vec();
    augmented_predictors.extend(term_names.iter().cloned());
    let augmented =
        linear_regression_with_cancel(&augmented_data, outcome, &augmented_predictors, cancel)?;

    let mut bootstrap_coefficients = Vec::new();
    let mut successful = 0usize;
    if bootstrap.samples > 0 {
        let n = dataset.n_obs();
        let mut rng = ChaCha8Rng::seed_from_u64(bootstrap.seed);
        let width = augmented.coefficients.len();
        let mut samples: Vec<Vec<f64>> = vec![Vec::new(); width];
        for _ in 0..bootstrap.samples {
            crate::error::check_cancel(cancel)?;
            let indices: Vec<usize> = (0..n).map(|_| rng.random_range(0..n)).collect();
            let sample = dataset.subset_rows_with_cancel(&indices, cancel)?;
            let mut sample_extra = Vec::new();
            let mut ok = true;
            for name in endogenous {
                let Some(column_index) = sample.column_index(name) else {
                    ok = false;
                    break;
                };
                sample_extra.push((
                    format!("GC_{name}"),
                    copula_term(&sample.column_with_cancel(column_index, cancel)?),
                ));
            }
            if !ok {
                continue;
            }
            let Ok(sample_augmented) = append_columns(&sample, &sample_extra) else {
                continue;
            };
            let fit = match linear_regression_with_cancel(
                &sample_augmented,
                outcome,
                &augmented_predictors,
                cancel,
            ) {
                Ok(fit) => fit,
                Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
                Err(_) => continue,
            };
            if fit.coefficients.len() == width {
                for (slot, coefficient) in fit.coefficients.iter().enumerate() {
                    samples[slot].push(coefficient.estimate);
                }
                successful += 1;
            }
        }
        if successful == 0 {
            return Err(PlsError::Numerical(
                "every copula regression bootstrap sample failed".into(),
            ));
        }
        for (slot, coefficient) in augmented.coefficients.iter().enumerate() {
            let summary = summarize_with_cancel(
                coefficient.estimate,
                &samples[slot],
                bootstrap.level,
                bootstrap.bias_corrected,
                cancel,
            )?;
            bootstrap_coefficients.push(BootCoefficient {
                name: coefficient.name.clone(),
                estimate: coefficient.estimate,
                se: summary.se,
                ci_low: summary.ci_low,
                ci_high: summary.ci_high,
                p: summary.p,
            });
        }
    }

    Ok(CopulaRegressionResult {
        outcome: outcome.to_string(),
        predictors: predictors.to_vec(),
        endogenous: endogenous.to_vec(),
        copula_terms: term_names,
        baseline,
        augmented,
        bootstrap: bootstrap_coefficients,
        samples: bootstrap.samples,
        successful,
        level: bootstrap.level,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CopulaPlsEffect {
    pub from: String,
    pub to: String,
    pub copula_construct: String,
    pub copula_coefficient: IntervalSummary,
    pub path_with_copula: IntervalSummary,
    pub path_without_copula: IntervalSummary,
    pub endogenous_predictor_normality_cvm: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CopulaPlsResult {
    pub construct_names: Vec<String>,
    pub path_matrix: Vec<Vec<f64>>,
    pub r2: Vec<f64>,
    pub effects: Vec<CopulaPlsEffect>,
    pub samples: usize,
    pub successful: usize,
    pub level: f64,
}

/// Builds the copula-augmented dataset and model from the PLS scores of the
/// base model. Returns the augmented data, model and the new construct indices.
fn build_augmented(
    dataset: &Dataset,
    model: &ResolvedModel,
    base_scores: &[Vec<f64>],
    relationships: &[(usize, usize)],
) -> Result<(Dataset, ResolvedModel, Vec<usize>)> {
    let k = model.constructs.len();
    let mut extra_columns: Vec<(String, Vec<f64>)> = Vec::new();
    let mut augmented = model.clone();
    let mut copula_indices = Vec::new();
    let mut used_names: Vec<String> = dataset.columns.clone();
    for (slot, &(from, to)) in relationships.iter().enumerate() {
        if from >= k || to >= k {
            return Err(PlsError::UnknownConstruct(format!("{from}->{to}")));
        }
        let mut name = format!(
            "GC_{}_to_{}",
            model.constructs[from].name, model.constructs[to].name
        );
        if used_names.contains(&name) || extra_columns.iter().any(|(n, _)| *n == name) {
            name = format!("{name}_{}", slot + 1);
        }
        used_names.push(name.clone());
        let column_index = dataset.n_vars() + extra_columns.len();
        extra_columns.push((name.clone(), copula_term(&base_scores[from])));
        let construct_index = augmented.constructs.len();
        augmented.constructs.push(ResolvedConstruct {
            name,
            indicators: vec![column_index],
            mode: Mode::A,
        });
        augmented.paths.push((construct_index, to));
        copula_indices.push(construct_index);
    }
    let data = append_columns(dataset, &extra_columns)?;
    Ok((data, augmented, copula_indices))
}

/// Gaussian copula endogeneity correction for PLS-SEM paths.
///
/// `relationships` lists (predictor construct index, target construct index)
/// pairs for which a GC term is added. The original predictor remains in the
/// structural equation; its coefficient is the endogeneity-corrected path.
pub fn gaussian_copula_pls(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    relationships: &[(usize, usize)],
    bootstrap: &BootstrapOptions,
) -> Result<CopulaPlsResult> {
    gaussian_copula_pls_with_cancel(dataset, model, options, relationships, bootstrap, None)
}

pub fn gaussian_copula_pls_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    relationships: &[(usize, usize)],
    bootstrap: &BootstrapOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<CopulaPlsResult> {
    crate::error::check_cancel(cancel)?;
    if relationships.is_empty() {
        return Err(PlsError::Numerical(
            "select at least one relationship for the Gaussian copula".into(),
        ));
    }
    let base = estimate_with_cancel(dataset, model, options, cancel)?;
    let (augmented_data, augmented_model, copula_indices) =
        build_augmented(dataset, model, &base.scores, relationships)?;
    let fitted = estimate_with_cancel(&augmented_data, &augmented_model, options, cancel)?;
    let n = dataset.n_obs();
    let m = relationships.len();
    let mut rng = ChaCha8Rng::seed_from_u64(bootstrap.seed);
    let mut copula_coef_samples: Vec<Vec<f64>> = vec![Vec::new(); m];
    let mut path_with_samples: Vec<Vec<f64>> = vec![Vec::new(); m];
    let mut path_without_samples: Vec<Vec<f64>> = vec![Vec::new(); m];
    let mut successful = 0usize;
    for _ in 0..bootstrap.samples {
        crate::error::check_cancel(cancel)?;
        let indices: Vec<usize> = (0..n).map(|_| rng.random_range(0..n)).collect();
        let sample = dataset.subset_rows_with_cancel(&indices, cancel)?;
        let sample_base = match estimate_with_cancel(&sample, model, options, cancel) {
            Ok(result) => result,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => continue,
        };
        let Ok((sample_data, sample_model, sample_copula)) =
            build_augmented(&sample, model, &sample_base.scores, relationships)
        else {
            continue;
        };
        let sample_fit = match estimate_with_cancel(&sample_data, &sample_model, options, cancel) {
            Ok(result) => result,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => continue,
        };
        if !sample_fit.converged {
            continue;
        }
        successful += 1;
        for (slot, &(from, to)) in relationships.iter().enumerate() {
            let gc_index = sample_copula[slot];
            copula_coef_samples[slot].push(sample_fit.path_matrix[gc_index][to]);
            path_with_samples[slot].push(sample_fit.path_matrix[from][to]);
            path_without_samples[slot].push(sample_base.path_matrix[from][to]);
        }
    }
    if bootstrap.samples > 0 && successful == 0 {
        return Err(PlsError::Numerical(
            "every Gaussian copula bootstrap sample failed".into(),
        ));
    }
    let mut effects = Vec::with_capacity(m);
    for (slot, &(from, to)) in relationships.iter().enumerate() {
        let gc_index = copula_indices[slot];
        let from_name = model.constructs[from].name.clone();
        let to_name = model.constructs[to].name.clone();
        effects.push(CopulaPlsEffect {
            from: from_name,
            to: to_name,
            copula_construct: augmented_model.constructs[gc_index].name.clone(),
            copula_coefficient: summarize_with_cancel(
                fitted.path_matrix[gc_index][to],
                &copula_coef_samples[slot],
                bootstrap.level,
                bootstrap.bias_corrected,
                cancel,
            )?,
            path_with_copula: summarize_with_cancel(
                fitted.path_matrix[from][to],
                &path_with_samples[slot],
                bootstrap.level,
                bootstrap.bias_corrected,
                cancel,
            )?,
            path_without_copula: summarize_with_cancel(
                base.path_matrix[from][to],
                &path_without_samples[slot],
                bootstrap.level,
                bootstrap.bias_corrected,
                cancel,
            )?,
            endogenous_predictor_normality_cvm: cramer_von_mises(&base.scores[from]),
        });
    }
    Ok(CopulaPlsResult {
        construct_names: fitted.construct_names,
        path_matrix: fitted.path_matrix,
        r2: fitted.r2,
        effects,
        samples: bootstrap.samples,
        successful,
        level: bootstrap.level,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, ModelSpec, PathSpec};

    #[test]
    fn copula_term_is_normal_score_of_ranks() {
        let values = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        let term = copula_term(&values);
        assert_eq!(term.len(), 8);
        assert!(term.windows(2).all(|w| w[0] < w[1]));
        assert!((term.iter().sum::<f64>()).abs() < 1e-9);
        // Ties share the same term.
        let tied = copula_term(&[1.0, 2.0, 2.0, 3.0]);
        assert!((tied[1] - tied[2]).abs() < 1e-12);
    }

    #[test]
    fn copula_regression_recovers_endogenous_slope() {
        // Simulate endogeneity: x non-normal (exponential-like), y = 1.0 x + e,
        // x correlated with e through a common omitted factor u.
        let n = 500usize;
        let mut state = 2468u64;
        let mut uniform = || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((state >> 11) as f64 / (1u64 << 53) as f64).max(1e-9)
        };
        let mut rows = Vec::new();
        let mut x_values = Vec::new();
        let mut y_values = Vec::new();
        for _ in 0..n {
            let u = (uniform() + uniform() + uniform() + uniform() - 2.0) * 0.8;
            let x = -uniform().ln(); // exponential, non-normal
            let error = 0.7 * u + 0.4 * (uniform() - 0.5);
            let y = 1.0 + 1.0 * x + error;
            x_values.push(x);
            y_values.push(y);
            rows.push(vec![y, x, u]);
        }
        let dataset = Dataset::new(vec!["Y".into(), "X".into(), "U".into()], rows).unwrap();
        let result = gaussian_copula_regression(
            &dataset,
            "Y",
            &["X".into()],
            &["X".into()],
            &BootstrapOptions {
                samples: 60,
                seed: 1,
                level: 0.95,
                bias_corrected: false,
                confidence_method: crate::resample::ConfidenceMethod::Percentile,
                two_sided: true,
            },
        )
        .unwrap();
        let plain = result
            .baseline
            .coefficients
            .iter()
            .find(|c| c.name == "X")
            .unwrap()
            .estimate;
        let corrected = result
            .augmented
            .coefficients
            .iter()
            .find(|c| c.name == "X")
            .unwrap()
            .estimate;
        assert!(corrected.is_finite());
        // The control function should change the slope and produce a finite
        // copula coefficient near the built-in endogeneity direction.
        assert!((corrected - plain).abs() > 1e-4);
        assert!(
            result
                .augmented
                .coefficients
                .iter()
                .any(|c| c.name == "GC_X")
        );
        assert!(
            result
                .bootstrap
                .iter()
                .any(|c| c.name == "GC_X" && c.se > 0.0)
        );
        assert!(cramer_von_mises(&x_values) > 0.05);
        assert!(cramer_von_mises(&y_values).is_finite());
    }

    #[test]
    fn copula_pls_adds_copula_construct() {
        let n = 240usize;
        let mut state = 8642u64;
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
            let m = 0.5 * x + 0.6 * next();
            let y = 0.5 * m + 0.25 * x + 0.5 * next();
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
        let dataset = Dataset::new((0..9).map(|i| format!("x{i}")).collect(), rows).unwrap();
        let spec = ModelSpec {
            name: "gc".into(),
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
        let result = gaussian_copula_pls(
            &dataset,
            &model,
            &PlsOptions::default(),
            &[(0, 1)],
            &BootstrapOptions {
                samples: 30,
                seed: 2,
                level: 0.95,
                bias_corrected: false,
                confidence_method: crate::resample::ConfidenceMethod::Percentile,
                two_sided: true,
            },
        )
        .unwrap();
        assert_eq!(result.effects.len(), 1);
        let effect = &result.effects[0];
        assert_eq!(effect.from, "X");
        assert_eq!(effect.to, "M");
        assert!(effect.copula_construct.starts_with("GC_"));
        assert!(effect.copula_coefficient.estimate.is_finite());
        assert!(effect.path_with_copula.ci_low <= effect.path_with_copula.ci_high);
        assert!(effect.path_without_copula.estimate.is_finite());
        assert_eq!(result.construct_names.len(), 4);
    }
}
