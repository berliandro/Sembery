//! Regression-based path analysis (PROCESS-style) and regression bootstrap.
//!
//! Mirrors the PROCESS macro approach used by SmartPLS: each equation of a
//! mediation model (total effect, mediator equations, outcome equation) is
//! estimated by ordinary least squares, optionally on standardised data and
//! with control variables. Indirect effects are tested with a nonparametric
//! bootstrap over observations.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use statrs::distribution::{ContinuousCDF, Normal, StudentsT};

use crate::advanced::linear_regression_with_cancel;
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::linalg;
use crate::resample::{
    BootstrapOptions, ConfidenceMethod, summarize_method_with_cancel, summarize_with_cancel,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DataMetric {
    #[default]
    Unstandardized,
    Standardized,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProcessCoefficient {
    pub name: String,
    pub estimate: f64,
    pub se: f64,
    pub t: f64,
    pub p: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProcessEquation {
    pub outcome: String,
    pub predictors: Vec<String>,
    pub coefficients: Vec<ProcessCoefficient>,
    pub r2: f64,
    pub adjusted_r2: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProcessIndirectEffect {
    pub predictor: String,
    pub mediator: String,
    pub outcome: String,
    pub a_path: f64,
    pub b_path: f64,
    pub estimate: f64,
    pub se: f64,
    pub ci_low: f64,
    pub ci_high: f64,
    pub p: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProcessOptions {
    pub predictors: Vec<String>,
    pub mediators: Vec<String>,
    pub outcome: String,
    pub controls: Vec<String>,
    pub bootstrap_samples: usize,
    pub seed: u64,
    pub level: f64,
    pub metric: DataMetric,
    pub consider_control_variables: bool,
    /// Confidence interval method for the bootstrapped indirect effects
    /// (percentile by default; bias-corrected, BCa and studentized available).
    #[serde(default)]
    pub confidence_method: ConfidenceMethod,
}

impl Default for ProcessOptions {
    fn default() -> Self {
        Self {
            predictors: Vec::new(),
            mediators: Vec::new(),
            outcome: String::new(),
            controls: Vec::new(),
            bootstrap_samples: 500,
            seed: 42,
            level: 0.95,
            metric: DataMetric::Unstandardized,
            consider_control_variables: true,
            confidence_method: ConfidenceMethod::Percentile,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProcessResult {
    pub outcome: String,
    pub predictors: Vec<String>,
    pub mediators: Vec<String>,
    pub controls: Vec<String>,
    pub metric: DataMetric,
    pub n: usize,
    pub total_effect: ProcessEquation,
    pub mediator_equations: Vec<ProcessEquation>,
    pub outcome_equation: ProcessEquation,
    pub indirect_effects: Vec<ProcessIndirectEffect>,
    pub bootstrap_samples: usize,
    pub successful: usize,
    pub level: f64,
    #[serde(default)]
    pub confidence_method: ConfidenceMethod,
}

struct OlsFit {
    estimates: Vec<f64>,
    se: Vec<f64>,
    t: Vec<f64>,
    p: Vec<f64>,
    r2: f64,
    adjusted_r2: f64,
}

/// OLS with intercept. Returns coefficient statistics ordered as
/// [intercept, predictors...].
fn ols_fit(y: &[f64], xs: &[Vec<f64>]) -> Option<OlsFit> {
    let n = y.len();
    let p = xs.len();
    if p == 0 || n <= p + 1 || xs.iter().any(|column| column.len() != n) {
        return None;
    }
    let mean_y = linalg::mean(y);
    let y_centered: Vec<f64> = y.iter().map(|v| v - mean_y).collect();
    let means: Vec<f64> = xs.iter().map(|column| linalg::mean(column)).collect();
    let x_centered: Vec<Vec<f64>> = xs
        .iter()
        .zip(&means)
        .map(|(column, &mean)| column.iter().map(|v| v - mean).collect())
        .collect();
    let betas = linalg::ols(&y_centered, &x_centered)?;
    let intercept = mean_y
        - betas
            .iter()
            .enumerate()
            .map(|(j, b)| b * means[j])
            .sum::<f64>();
    let predicted: Vec<f64> = (0..n)
        .map(|row| {
            intercept
                + betas
                    .iter()
                    .enumerate()
                    .map(|(j, b)| b * xs[j][row])
                    .sum::<f64>()
        })
        .collect();
    let ss_res: f64 = y.iter().zip(&predicted).map(|(a, b)| (a - b).powi(2)).sum();
    let ss_tot: f64 = y_centered.iter().map(|v| v * v).sum();
    let r2 = if ss_tot > 0.0 {
        1.0 - ss_res / ss_tot
    } else {
        0.0
    };
    let df = n as f64 - p as f64 - 1.0;
    let adjusted_r2 = 1.0 - (1.0 - r2) * (n as f64 - 1.0) / df;
    let sigma2 = ss_res / df;
    let mut xtx = vec![vec![0.0; p]; p];
    for row in 0..n {
        for a in 0..p {
            for b in 0..p {
                xtx[a][b] += x_centered[a][row] * x_centered[b][row];
            }
        }
    }
    let inverse = linalg::inverse(&xtx)?;
    let distribution = StudentsT::new(0.0, 1.0, df.max(1.0)).ok()?;
    let p_value = |t: f64| 2.0 * (1.0 - distribution.cdf(t.abs()));

    let nf = n as f64;
    let mut intercept_factor = 1.0 / nf;
    for a in 0..p {
        for b in 0..p {
            intercept_factor += means[a] * inverse[a][b] * means[b];
        }
    }
    let intercept_se = (sigma2 * intercept_factor).max(0.0).sqrt();
    let intercept_t = if intercept_se > 0.0 {
        intercept / intercept_se
    } else {
        f64::NAN
    };
    let mut estimates = Vec::with_capacity(p + 1);
    let mut se = Vec::with_capacity(p + 1);
    let mut t_values = Vec::with_capacity(p + 1);
    let mut p_values = Vec::with_capacity(p + 1);
    estimates.push(intercept);
    se.push(intercept_se);
    t_values.push(intercept_t);
    p_values.push(if intercept_t.is_finite() {
        p_value(intercept_t)
    } else {
        f64::NAN
    });
    for j in 0..p {
        let coefficient_se = (sigma2 * inverse[j][j]).max(0.0).sqrt();
        let coefficient_t = if coefficient_se > 0.0 {
            betas[j] / coefficient_se
        } else {
            f64::NAN
        };
        estimates.push(betas[j]);
        se.push(coefficient_se);
        t_values.push(coefficient_t);
        p_values.push(if coefficient_t.is_finite() {
            p_value(coefficient_t)
        } else {
            f64::NAN
        });
    }
    Some(OlsFit {
        estimates,
        se,
        t: t_values,
        p: p_values,
        r2,
        adjusted_r2,
    })
}

/// Working variables: named columns, optionally standardised.
fn prepare_columns(
    dataset: &Dataset,
    names: &[String],
    metric: DataMetric,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<(String, Vec<f64>)>> {
    crate::error::check_cancel(cancel)?;
    let n = dataset.n_obs();
    let mut seen = std::collections::BTreeSet::new();
    let mut columns = Vec::with_capacity(names.len());
    for name in names {
        if !seen.insert(name.clone()) {
            return Err(PlsError::Numerical(format!(
                "variable {name} is used more than once in the path model"
            )));
        }
        let index = dataset
            .column_index(name)
            .ok_or_else(|| PlsError::UnknownColumn(name.clone()))?;
        let mut values = dataset.column_with_cancel(index, cancel)?;
        if metric == DataMetric::Standardized {
            let mean = linalg::mean_with_cancel(&values, cancel)?;
            let sd = linalg::sd_with_cancel(&values, cancel)?;
            if sd > 0.0 {
                for (position, value) in values.iter_mut().enumerate() {
                    if position % 4096 == 0 {
                        crate::error::check_cancel(cancel)?;
                    }
                    *value = (*value - mean) / sd;
                }
            } else {
                values.iter_mut().for_each(|value| *value = 0.0);
            }
        }
        let _ = n;
        columns.push((name.clone(), values));
    }
    Ok(columns)
}

fn column_of<'a>(columns: &'a [(String, Vec<f64>)], name: &str) -> Result<&'a [f64]> {
    columns
        .iter()
        .find(|(label, _)| label == name)
        .map(|(_, values)| values.as_slice())
        .ok_or_else(|| PlsError::UnknownColumn(name.to_string()))
}

/// Builds an equation from names in the prepared columns and fits it.
fn fit_equation(
    columns: &[(String, Vec<f64>)],
    outcome: &str,
    predictors: &[String],
) -> Result<ProcessEquation> {
    let y = column_of(columns, outcome)?;
    let xs: Vec<Vec<f64>> = predictors
        .iter()
        .map(|name| column_of(columns, name).map(|values| values.to_vec()))
        .collect::<Result<Vec<_>>>()?;
    let fit = ols_fit(y, &xs).ok_or_else(|| {
        PlsError::Numerical(format!(
            "could not estimate the regression of {outcome} on {}",
            predictors.join(", ")
        ))
    })?;
    let mut names = Vec::with_capacity(predictors.len() + 1);
    names.push("(Intercept)".to_string());
    names.extend(predictors.iter().cloned());
    let coefficients = names
        .into_iter()
        .enumerate()
        .map(|(j, name)| ProcessCoefficient {
            name,
            estimate: fit.estimates[j],
            se: fit.se[j],
            t: fit.t[j],
            p: fit.p[j],
        })
        .collect();
    Ok(ProcessEquation {
        outcome: outcome.to_string(),
        predictors: predictors.to_vec(),
        coefficients,
        r2: fit.r2,
        adjusted_r2: fit.adjusted_r2,
    })
}

fn coefficient_of(equation: &ProcessEquation, name: &str) -> f64 {
    equation
        .coefficients
        .iter()
        .find(|coefficient| coefficient.name == name)
        .map_or(f64::NAN, |coefficient| coefficient.estimate)
}

/// Regression-based path analysis with bootstrap indirect effects.
pub fn process_analysis(dataset: &Dataset, options: &ProcessOptions) -> Result<ProcessResult> {
    process_analysis_with_cancel(dataset, options, None)
}

pub fn process_analysis_with_cancel(
    dataset: &Dataset,
    options: &ProcessOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<ProcessResult> {
    crate::error::check_cancel(cancel)?;
    if options.predictors.is_empty() {
        return Err(PlsError::Numerical(
            "PROCESS path analysis needs at least one predictor".into(),
        ));
    }
    if options.outcome.is_empty() {
        return Err(PlsError::Numerical(
            "PROCESS path analysis needs an outcome".into(),
        ));
    }
    if options.bootstrap_samples == 0 {
        return Err(PlsError::Numerical(
            "PROCESS path analysis needs at least one bootstrap sample".into(),
        ));
    }
    if options.predictors.iter().any(|p| p == &options.outcome)
        || options.mediators.iter().any(|m| m == &options.outcome)
        || options
            .mediators
            .iter()
            .any(|m| options.predictors.contains(m))
    {
        return Err(PlsError::Numerical(
            "predictors, mediators and outcome must be distinct".into(),
        ));
    }
    let controls_used: Vec<String> = if options.consider_control_variables {
        options.controls.clone()
    } else {
        Vec::new()
    };

    let mut working_names: Vec<String> = Vec::new();
    for name in options
        .predictors
        .iter()
        .chain(options.mediators.iter())
        .chain(controls_used.iter())
        .chain(std::iter::once(&options.outcome))
    {
        if !working_names.contains(name) {
            working_names.push(name.clone());
        } else {
            return Err(PlsError::Numerical(format!(
                "variable {name} is used more than once in the path model"
            )));
        }
    }
    let columns = prepare_columns(dataset, &working_names, options.metric, cancel)?;
    let n = dataset.n_obs();

    let total_predictors: Vec<String> = options
        .predictors
        .iter()
        .chain(controls_used.iter())
        .cloned()
        .collect();
    let total_effect = fit_equation(&columns, &options.outcome, &total_predictors)?;
    let mut mediator_equations = Vec::with_capacity(options.mediators.len());
    for mediator in &options.mediators {
        let mut predictors = options.predictors.clone();
        predictors.extend(controls_used.iter().cloned());
        mediator_equations.push(fit_equation(&columns, mediator, &predictors)?);
    }
    let mut outcome_predictors = options.predictors.clone();
    outcome_predictors.extend(options.mediators.iter().cloned());
    outcome_predictors.extend(controls_used.iter().cloned());
    let outcome_equation = fit_equation(&columns, &options.outcome, &outcome_predictors)?;

    // Bootstrap the indirect effects a*b.
    let pairs: Vec<(usize, usize)> = (0..options.predictors.len())
        .flat_map(|p| (0..options.mediators.len()).map(move |m| (p, m)))
        .collect();
    let compute_indirect = |sample: &Dataset| -> Result<Option<Vec<f64>>> {
        let sample_columns = match prepare_columns(sample, &working_names, options.metric, cancel) {
            Ok(columns) => columns,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => return Ok(None),
        };
        let mut mediator_fits = Vec::with_capacity(options.mediators.len());
        for mediator in &options.mediators {
            crate::error::check_cancel(cancel)?;
            let mut predictors = options.predictors.clone();
            predictors.extend(controls_used.iter().cloned());
            let equation = match fit_equation(&sample_columns, mediator, &predictors) {
                Ok(equation) => equation,
                Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
                Err(_) => return Ok(None),
            };
            mediator_fits.push(equation);
        }
        let sample_outcome =
            match fit_equation(&sample_columns, &options.outcome, &outcome_predictors) {
                Ok(equation) => equation,
                Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
                Err(_) => return Ok(None),
            };
        let mut values = Vec::with_capacity(pairs.len());
        for &(p, m) in &pairs {
            let a = coefficient_of(&mediator_fits[m], &options.predictors[p]);
            let b = coefficient_of(&sample_outcome, &options.mediators[m]);
            values.push(a * b);
        }
        Ok(Some(values))
    };

    let mut boot: Vec<Vec<f64>> = vec![Vec::new(); pairs.len()];
    let mut rng = ChaCha8Rng::seed_from_u64(options.seed);
    let mut successful = 0usize;
    let mut indices: Vec<usize> = (0..n).collect();
    for sample_index in 0..options.bootstrap_samples {
        if sample_index % 8 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        indices.clear();
        for _ in 0..n {
            indices.push(rng.random_range(0..n));
        }
        let sample = dataset.subset_rows_with_cancel(&indices, cancel)?;
        let values = match compute_indirect(&sample) {
            Ok(Some(values)) => values,
            Ok(None) => continue,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => continue,
        };
        for (slot, value) in values.into_iter().enumerate() {
            boot[slot].push(value);
        }
        successful += 1;
    }
    if successful == 0 {
        return Err(PlsError::Numerical(
            "every PROCESS bootstrap sample failed".into(),
        ));
    }

    let needs_jackknife = matches!(
        options.confidence_method,
        ConfidenceMethod::Bca | ConfidenceMethod::Studentized
    );
    let mut jackknife: Vec<Vec<f64>> = vec![Vec::new(); pairs.len()];
    if needs_jackknife {
        let all_rows: Vec<usize> = (0..n).collect();
        for leave_out in 0..n {
            if leave_out % 8 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            let rows: Vec<usize> = all_rows
                .iter()
                .copied()
                .filter(|row| *row != leave_out)
                .collect();
            let sample = dataset.subset_rows_with_cancel(&rows, cancel)?;
            match compute_indirect(&sample) {
                Ok(Some(values)) => {
                    for (slot, value) in values.into_iter().enumerate() {
                        jackknife[slot].push(value);
                    }
                }
                Ok(None) => {}
                Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
                Err(_) => {}
            }
        }
    }

    let normal = Normal::new(0.0, 1.0).expect("standard normal");
    let mut indirect_effects = Vec::with_capacity(pairs.len());
    for (slot, &(p, m)) in pairs.iter().enumerate() {
        let predictor = &options.predictors[p];
        let mediator = &options.mediators[m];
        let a_path = coefficient_of(&mediator_equations[m], predictor);
        let b_path = coefficient_of(&outcome_equation, mediator);
        let estimate = a_path * b_path;
        let summary = summarize_method_with_cancel(
            estimate,
            &boot[slot],
            options.level,
            options.confidence_method,
            Some(&jackknife[slot]),
            true,
            cancel,
        )?;
        let ci_low = summary.ci_low;
        let ci_high = summary.ci_high;
        let se = summary.se;
        let p = if se > 0.0 {
            2.0 * (1.0 - normal.cdf((estimate / se).abs()))
        } else {
            f64::NAN
        };
        indirect_effects.push(ProcessIndirectEffect {
            predictor: predictor.clone(),
            mediator: mediator.clone(),
            outcome: options.outcome.clone(),
            a_path,
            b_path,
            estimate,
            se,
            ci_low,
            ci_high,
            p,
        });
    }

    Ok(ProcessResult {
        outcome: options.outcome.clone(),
        predictors: options.predictors.clone(),
        mediators: options.mediators.clone(),
        controls: controls_used,
        metric: options.metric,
        n,
        total_effect,
        mediator_equations,
        outcome_equation,
        indirect_effects,
        bootstrap_samples: options.bootstrap_samples,
        successful,
        level: options.level,
        confidence_method: options.confidence_method,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootCoefficient {
    pub name: String,
    pub estimate: f64,
    pub se: f64,
    pub ci_low: f64,
    pub ci_high: f64,
    pub p: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RegressionBootstrapResult {
    pub outcome: String,
    pub predictors: Vec<String>,
    pub coefficients: Vec<BootCoefficient>,
    pub r2: f64,
    pub adjusted_r2: f64,
    pub samples: usize,
    pub successful: usize,
    pub level: f64,
    pub n: usize,
}

/// Bootstrap standard errors, confidence intervals and p-values for a linear
/// regression (case resampling).
pub fn regression_bootstrap(
    dataset: &Dataset,
    outcome: &str,
    predictors: &[String],
    bootstrap: &BootstrapOptions,
) -> Result<RegressionBootstrapResult> {
    regression_bootstrap_with_cancel(dataset, outcome, predictors, bootstrap, None)
}

pub fn regression_bootstrap_with_cancel(
    dataset: &Dataset,
    outcome: &str,
    predictors: &[String],
    bootstrap: &BootstrapOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<RegressionBootstrapResult> {
    crate::error::check_cancel(cancel)?;
    if bootstrap.samples == 0 {
        return Err(PlsError::Numerical(
            "bootstrap samples must be positive".into(),
        ));
    }
    let original = linear_regression_with_cancel(dataset, outcome, predictors, cancel)?;
    let n = dataset.n_obs();
    let width = original.coefficients.len();
    let mut samples: Vec<Vec<f64>> = vec![Vec::new(); width];
    let mut rng = ChaCha8Rng::seed_from_u64(bootstrap.seed);
    let mut successful = 0usize;
    for _ in 0..bootstrap.samples {
        crate::error::check_cancel(cancel)?;
        let indices: Vec<usize> = (0..n).map(|_| rng.random_range(0..n)).collect();
        let sample = dataset.subset_rows_with_cancel(&indices, cancel)?;
        let fit = match linear_regression_with_cancel(&sample, outcome, predictors, cancel) {
            Ok(fit) => fit,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => continue,
        };
        if fit.coefficients.len() != width {
            continue;
        }
        for (slot, coefficient) in fit.coefficients.iter().enumerate() {
            samples[slot].push(coefficient.estimate);
        }
        successful += 1;
    }
    if successful == 0 {
        return Err(PlsError::Numerical(
            "every regression bootstrap sample failed".into(),
        ));
    }
    let mut coefficients = Vec::with_capacity(original.coefficients.len());
    for (slot, coefficient) in original.coefficients.iter().enumerate() {
        let summary = summarize_with_cancel(
            coefficient.estimate,
            &samples[slot],
            bootstrap.level,
            bootstrap.bias_corrected,
            cancel,
        )?;
        coefficients.push(BootCoefficient {
            name: coefficient.name.clone(),
            estimate: coefficient.estimate,
            se: summary.se,
            ci_low: summary.ci_low,
            ci_high: summary.ci_high,
            p: summary.p,
        });
    }
    Ok(RegressionBootstrapResult {
        outcome: outcome.to_string(),
        predictors: predictors.to_vec(),
        coefficients,
        r2: original.r2,
        adjusted_r2: original.adjusted_r2,
        samples: bootstrap.samples,
        successful,
        level: bootstrap.level,
        n,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mediation_data() -> Dataset {
        let n = 240usize;
        let mut state = 24680u64;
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
            let m = 0.6 * x + 0.5 * next();
            let y = 0.25 * x + 0.5 * m + 0.5 * next();
            let control = next();
            rows.push(vec![x, m, y, control]);
        }
        Dataset::new(vec!["X".into(), "M".into(), "Y".into(), "C".into()], rows).unwrap()
    }

    #[test]
    fn estimates_mediation_equations_and_indirect_effect() {
        let dataset = mediation_data();
        let result = process_analysis(
            &dataset,
            &ProcessOptions {
                predictors: vec!["X".into()],
                mediators: vec!["M".into()],
                outcome: "Y".into(),
                controls: vec!["C".into()],
                bootstrap_samples: 200,
                seed: 5,
                ..ProcessOptions::default()
            },
        )
        .unwrap();
        assert_eq!(result.successful, 200);
        assert_eq!(result.mediator_equations.len(), 1);
        let direct = coefficient_of(&result.outcome_equation, "X");
        let total = coefficient_of(&result.total_effect, "X");
        let indirect = &result.indirect_effects[0];
        assert!(indirect.estimate > 0.15, "indirect {}", indirect.estimate);
        assert!((direct + indirect.estimate - total).abs() < 1e-9);
        assert!(
            indirect.ci_low > 0.0,
            "CI [{}, {}]",
            indirect.ci_low,
            indirect.ci_high
        );
        assert!(result.outcome_equation.r2 > 0.3);
        // Standardised metric gives a positive, different scale.
        let standardized = process_analysis(
            &dataset,
            &ProcessOptions {
                predictors: vec!["X".into()],
                mediators: vec!["M".into()],
                outcome: "Y".into(),
                controls: vec!["C".into()],
                bootstrap_samples: 60,
                seed: 5,
                metric: DataMetric::Standardized,
                ..ProcessOptions::default()
            },
        )
        .unwrap();
        assert!(standardized.indirect_effects[0].estimate > 0.1);
    }

    #[test]
    fn process_supports_bca_confidence_intervals() {
        let dataset = mediation_data();
        let options = ProcessOptions {
            predictors: vec!["X".into()],
            mediators: vec!["M".into()],
            outcome: "Y".into(),
            controls: vec!["C".into()],
            bootstrap_samples: 120,
            seed: 5,
            confidence_method: ConfidenceMethod::Bca,
            ..ProcessOptions::default()
        };
        let bca = process_analysis(&dataset, &options).unwrap();
        assert_eq!(bca.confidence_method, ConfidenceMethod::Bca);
        let percentile = process_analysis(
            &dataset,
            &ProcessOptions {
                confidence_method: ConfidenceMethod::Percentile,
                ..options.clone()
            },
        )
        .unwrap();
        let bca_effect = &bca.indirect_effects[0];
        let percentile_effect = &percentile.indirect_effects[0];
        assert!(bca_effect.ci_low.is_finite() && bca_effect.ci_high.is_finite());
        assert!(bca_effect.ci_low <= bca_effect.ci_high);
        assert!(bca_effect.ci_low > 0.0, "BCa interval should exclude zero");
        assert_eq!(bca_effect.estimate, percentile_effect.estimate);
        assert!(
            (bca_effect.ci_low - percentile_effect.ci_low).abs()
                + (bca_effect.ci_high - percentile_effect.ci_high).abs()
                > 1e-9
        );
        assert_eq!(
            ProcessOptions::default().confidence_method,
            ConfidenceMethod::Percentile
        );
    }

    #[test]
    fn regression_bootstrap_recovers_slopes() {
        let dataset = mediation_data();
        let bootstrap = BootstrapOptions {
            samples: 150,
            seed: 9,
            level: 0.95,
            bias_corrected: false,
            confidence_method: crate::resample::ConfidenceMethod::Percentile,
            two_sided: true,
        };
        let result =
            regression_bootstrap(&dataset, "Y", &["X".into(), "M".into()], &bootstrap).unwrap();
        assert_eq!(result.successful, 150);
        assert_eq!(result.coefficients.len(), 3);
        let slope_m = result.coefficients.iter().find(|c| c.name == "M").unwrap();
        assert!((slope_m.estimate - 0.5).abs() < 0.15);
        assert!(slope_m.se > 0.0);
        assert!(slope_m.ci_low < slope_m.estimate && slope_m.estimate < slope_m.ci_high);
    }
}
