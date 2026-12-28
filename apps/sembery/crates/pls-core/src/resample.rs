use std::sync::atomic::{AtomicBool, Ordering};

use rand::Rng;
use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use statrs::distribution::{ContinuousCDF, Normal, StudentsT};

use crate::algorithm::{PlsOptions, estimate_with_cancel};
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::linalg;
use crate::model::ResolvedModel;

/// Confidence interval method for bootstrap inference, matching SmartPLS 4
/// (Percentile bootstrap is the default; Studentized and BCa are alternatives).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfidenceMethod {
    #[default]
    Percentile,
    /// Bias-corrected percentile bootstrap (legacy Sembery default).
    BiasCorrected,
    /// Bias-corrected and accelerated bootstrap (uses jackknife acceleration).
    Bca,
    /// Studentized bootstrap using the jackknife standard error.
    Studentized,
}

impl ConfidenceMethod {
    pub fn parse(text: &str) -> Option<Self> {
        match text
            .trim()
            .to_lowercase()
            .replace(['-', '_', ' '], "")
            .as_str()
        {
            "percentile" | "perc" => Some(Self::Percentile),
            "bias" | "biased" | "biascorrected" | "bc" => Some(Self::BiasCorrected),
            "bca" => Some(Self::Bca),
            "studentized" | "student" => Some(Self::Studentized),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Percentile => "Percentile bootstrap",
            Self::BiasCorrected => "Bias-corrected percentile",
            Self::Bca => "Bias-corrected and accelerated (BCa)",
            Self::Studentized => "Studentized bootstrap",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapOptions {
    pub samples: usize,
    pub seed: u64,
    /// Confidence level, for example 0.95.
    pub level: f64,
    /// Legacy bias-corrected flag. When true and `confidence_method` is left at
    /// its default, BiasCorrected is used for backward compatibility.
    #[serde(default)]
    pub bias_corrected: bool,
    #[serde(default)]
    pub confidence_method: ConfidenceMethod,
    #[serde(default = "default_true")]
    pub two_sided: bool,
}

fn default_true() -> bool {
    true
}

impl BootstrapOptions {
    /// Effective confidence interval method taking the legacy flag into account.
    pub fn effective_method(&self) -> ConfidenceMethod {
        if self.confidence_method == ConfidenceMethod::Percentile && self.bias_corrected {
            ConfidenceMethod::BiasCorrected
        } else {
            self.confidence_method
        }
    }
}

impl Default for BootstrapOptions {
    fn default() -> Self {
        Self {
            samples: 10_000,
            seed: 42,
            level: 0.95,
            bias_corrected: false,
            confidence_method: ConfidenceMethod::Percentile,
            two_sided: true,
        }
    }
}

fn nan_value() -> f64 {
    f64::NAN
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IntervalSummary {
    pub estimate: f64,
    pub mean: f64,
    pub se: f64,
    pub bias: f64,
    /// Interval of the selected confidence method.
    pub ci_low: f64,
    pub ci_high: f64,
    /// Percentile confidence interval (always computed for side-by-side views).
    #[serde(default = "nan_value")]
    pub percentile_low: f64,
    #[serde(default = "nan_value")]
    pub percentile_high: f64,
    /// Bias-corrected percentile confidence interval (always computed).
    #[serde(default = "nan_value")]
    pub bias_corrected_low: f64,
    #[serde(default = "nan_value")]
    pub bias_corrected_high: f64,
    pub t: f64,
    pub p: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapPath {
    pub from: String,
    pub to: String,
    pub direct: IntervalSummary,
    pub indirect: IntervalSummary,
    pub total: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapLoading {
    pub construct: String,
    pub indicator: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapWeight {
    pub construct: String,
    pub indicator: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapMetric {
    pub construct: String,
    pub alpha: IntervalSummary,
    pub rho_a: IntervalSummary,
    pub rho_c: IntervalSummary,
    pub ave: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapHtmt {
    pub construct_a: String,
    pub construct_b: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapR2 {
    pub construct: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapIntercept {
    pub construct: String,
    pub indicator: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapF2 {
    pub from: String,
    pub to: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapConditional {
    pub from: String,
    pub moderator: String,
    pub to: String,
    pub moderator_value: f64,
    #[serde(rename = "slope")]
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapInteraction {
    pub from: String,
    pub moderator: String,
    pub to: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapResult {
    pub samples: usize,
    pub successful: usize,
    pub level: f64,
    #[serde(default)]
    pub confidence_method: ConfidenceMethod,
    #[serde(default = "default_true")]
    pub two_sided: bool,
    pub paths: Vec<BootstrapPath>,
    pub loadings: Vec<BootstrapLoading>,
    #[serde(default)]
    pub weights: Vec<BootstrapWeight>,
    #[serde(default)]
    pub metrics: Vec<BootstrapMetric>,
    #[serde(default)]
    pub htmt: Vec<BootstrapHtmt>,
    #[serde(default)]
    pub r2: Vec<BootstrapR2>,
    #[serde(default)]
    pub r2_adjusted: Vec<BootstrapR2>,
    /// Indicator intercepts = original-scale indicator means (the intercept of
    /// each original-scale indicator regressed on its standardised construct).
    #[serde(default)]
    pub intercepts: Vec<BootstrapIntercept>,
    /// Bootstrapped f² effect sizes for every structural predecessor-target pair.
    #[serde(default)]
    pub f2: Vec<BootstrapF2>,
    /// Conditional direct effects (simple slopes from moderation bootstrap).
    #[serde(default)]
    pub conditional_effects: Vec<BootstrapConditional>,
    /// Interaction coefficient summary when `bootstrap_moderation` was used.
    #[serde(default)]
    pub interaction: Option<BootstrapInteraction>,
}

fn percentile(sorted: &[f64], probability: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let index = (probability * (sorted.len() as f64 - 1.0)).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

/// Legacy wrapper used by other modules that only know bias-corrected vs
/// percentile intervals.
#[allow(dead_code)]
pub(crate) fn summarize(
    original: f64,
    samples: &[f64],
    level: f64,
    bias_corrected: bool,
) -> IntervalSummary {
    summarize_with_cancel(original, samples, level, bias_corrected, None)
        .unwrap_or_else(|_| nan_interval_summary(original))
}

/// Cooperative-cancellable legacy bootstrap summary (checks the mean/SD
/// kernels, sample count passes and jackknife moments).
pub(crate) fn summarize_with_cancel(
    original: f64,
    samples: &[f64],
    level: f64,
    bias_corrected: bool,
    cancel: Option<&AtomicBool>,
) -> Result<IntervalSummary> {
    summarize_method_with_cancel(
        original,
        samples,
        level,
        if bias_corrected {
            ConfidenceMethod::BiasCorrected
        } else {
            ConfidenceMethod::Percentile
        },
        None,
        true,
        cancel,
    )
}

fn nan_interval_summary(original: f64) -> IntervalSummary {
    IntervalSummary {
        estimate: original,
        mean: f64::NAN,
        se: f64::NAN,
        bias: f64::NAN,
        ci_low: f64::NAN,
        ci_high: f64::NAN,
        percentile_low: f64::NAN,
        percentile_high: f64::NAN,
        bias_corrected_low: f64::NAN,
        bias_corrected_high: f64::NAN,
        t: f64::NAN,
        p: f64::NAN,
    }
}

/// Jackknife acceleration and standard error for BCa / studentized intervals.
#[allow(dead_code)]
pub(crate) fn jackknife_moments(values: &[f64], original: f64) -> (f64, f64) {
    jackknife_moments_with_cancel(values, original, None).unwrap_or((0.0, 0.0))
}

/// Cancellable jackknife moments (checks every 4096 finite values).
pub(crate) fn jackknife_moments_with_cancel(
    values: &[f64],
    original: f64,
    cancel: Option<&AtomicBool>,
) -> Result<(f64, f64)> {
    check_cancel(cancel)?;
    let mut usable = Vec::new();
    for (index, &value) in values.iter().enumerate() {
        if index % 4096 == 0 {
            check_cancel(cancel)?;
        }
        if value.is_finite() {
            usable.push(value);
        }
    }
    if usable.len() < 3 {
        return Ok((0.0, 0.0));
    }
    let m = usable.len() as f64;
    let mut sum = 0.0;
    for (index, &value) in usable.iter().enumerate() {
        if index % 4096 == 0 {
            check_cancel(cancel)?;
        }
        sum += value;
    }
    let mean = sum / m;
    let mut sum2 = 0.0;
    let mut sum3 = 0.0;
    for (index, &value) in usable.iter().enumerate() {
        if index % 4096 == 0 {
            check_cancel(cancel)?;
        }
        let centered = value - mean;
        sum2 += centered.powi(2);
        sum3 += centered.powi(3);
    }
    let se_jack = ((m - 1.0) / m * sum2).sqrt();
    let acceleration = if sum2 > 1e-18 {
        sum3 / (6.0 * sum2.powf(1.5))
    } else {
        0.0
    };
    let _ = original;
    Ok((acceleration, se_jack))
}

#[allow(clippy::too_many_arguments)]
#[allow(dead_code)]
pub(crate) fn summarize_method(
    original: f64,
    samples: &[f64],
    level: f64,
    method: ConfidenceMethod,
    jackknife: Option<&[f64]>,
    two_sided: bool,
) -> IntervalSummary {
    summarize_method_with_cancel(original, samples, level, method, jackknife, two_sided, None)
        .unwrap_or_else(|_| nan_interval_summary(original))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn summarize_method_with_cancel(
    original: f64,
    samples: &[f64],
    level: f64,
    method: ConfidenceMethod,
    jackknife: Option<&[f64]>,
    two_sided: bool,
    cancel: Option<&AtomicBool>,
) -> Result<IntervalSummary> {
    check_cancel(cancel)?;
    let n = samples.len();
    if n == 0 {
        return Ok(nan_interval_summary(original));
    }
    let mean = linalg::mean_with_cancel(samples, cancel)?;
    let se = linalg::sd_with_cancel(samples, cancel)?;
    let bias = mean - original;
    let alpha = 1.0 - level;
    let normal = Normal::new(0.0, 1.0).expect("standard normal");
    let z_low = normal.inverse_cdf(alpha / 2.0);
    let z_high = normal.inverse_cdf(1.0 - alpha / 2.0);
    let mut below_count = 0usize;
    for (index, &value) in samples.iter().enumerate() {
        if index % 4096 == 0 {
            check_cancel(cancel)?;
        }
        if value < original {
            below_count += 1;
        }
    }
    let below = below_count as f64 / n as f64;
    let z0 = normal.inverse_cdf(below.clamp(1e-6, 1.0 - 1e-6));
    let mut sorted = samples.to_vec();
    check_cancel(cancel)?;
    sorted.sort_by(|a, b| a.total_cmp(b));
    check_cancel(cancel)?;
    let percentile_low = percentile(&sorted, (alpha / 2.0).clamp(0.0, 1.0));
    let percentile_high = percentile(&sorted, (1.0 - alpha / 2.0).clamp(0.0, 1.0));
    let bc_low_prob = normal.cdf(2.0 * z0 + z_low).clamp(0.0, 1.0);
    let bc_high_prob = normal.cdf(2.0 * z0 + z_high).clamp(0.0, 1.0);
    let bias_corrected_low = percentile(&sorted, bc_low_prob);
    let bias_corrected_high = percentile(&sorted, bc_high_prob);
    let (ci_low, ci_high) = match method {
        ConfidenceMethod::Percentile => (percentile_low, percentile_high),
        ConfidenceMethod::BiasCorrected => (bias_corrected_low, bias_corrected_high),
        ConfidenceMethod::Bca => {
            let (acceleration, _) =
                jackknife_moments_with_cancel(jackknife.unwrap_or(&[]), original, cancel)?;
            let adjust = |z: f64| {
                let denominator = 1.0 - acceleration * (z0 + z);
                if denominator.abs() < 1e-12 {
                    0.5
                } else {
                    normal.cdf(z0 + (z0 + z) / denominator)
                }
            };
            (
                percentile(&sorted, adjust(z_low).clamp(0.0, 1.0)),
                percentile(&sorted, adjust(z_high).clamp(0.0, 1.0)),
            )
        }
        ConfidenceMethod::Studentized => {
            let (_, se_jack) =
                jackknife_moments_with_cancel(jackknife.unwrap_or(&[]), original, cancel)?;
            if se_jack > 1e-12 {
                let mut t_values: Vec<f64> = Vec::with_capacity(samples.len());
                for (index, value) in samples.iter().enumerate() {
                    if index % 4096 == 0 {
                        check_cancel(cancel)?;
                    }
                    t_values.push((value - original) / se_jack);
                }
                t_values.sort_by(|a, b| a.total_cmp(b));
                let q_low = percentile(&t_values, (alpha / 2.0).clamp(0.0, 1.0));
                let q_high = percentile(&t_values, (1.0 - alpha / 2.0).clamp(0.0, 1.0));
                (original + q_low * se_jack, original + q_high * se_jack)
            } else {
                (
                    percentile(&sorted, (alpha / 2.0).clamp(0.0, 1.0)),
                    percentile(&sorted, (1.0 - alpha / 2.0).clamp(0.0, 1.0)),
                )
            }
        }
    };
    let (t, p) = if se > 0.0 {
        let t = original / se;
        let distribution = StudentsT::new(0.0, 1.0, (n - 1) as f64).expect("student t");
        let p = if two_sided {
            2.0 * (1.0 - distribution.cdf(t.abs()))
        } else {
            1.0 - distribution.cdf(t)
        };
        (t, p)
    } else {
        (0.0, 1.0)
    };
    Ok(IntervalSummary {
        estimate: original,
        mean,
        se,
        bias,
        ci_low,
        ci_high,
        percentile_low,
        percentile_high,
        bias_corrected_low,
        bias_corrected_high,
        t,
        p,
    })
}

fn check_cancel(cancel: Option<&AtomicBool>) -> Result<()> {
    if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        Err(PlsError::Cancelled)
    } else {
        Ok(())
    }
}

/// Bootstraps a PLS model and summarises direct, indirect and total effects.
pub fn bootstrap(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    bootstrap: &BootstrapOptions,
) -> Result<BootstrapResult> {
    bootstrap_impl(dataset, model, options, bootstrap, None)
}

/// Cooperative-cancellable bootstrap (checks `cancel` before each replicate
/// and jackknife leave-one-out estimate).
pub fn bootstrap_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    bootstrap: &BootstrapOptions,
    cancel: Option<&AtomicBool>,
) -> Result<BootstrapResult> {
    bootstrap_impl(dataset, model, options, bootstrap, cancel)
}

fn bootstrap_impl(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    bootstrap: &BootstrapOptions,
    cancel: Option<&AtomicBool>,
) -> Result<BootstrapResult> {
    if bootstrap.samples == 0 {
        return Err(PlsError::Numerical(
            "bootstrap samples must be positive".into(),
        ));
    }
    let original = estimate_with_cancel(dataset, model, options, cancel)?;
    let n = dataset.n_obs();
    let k = model.constructs.len();
    let method = bootstrap.effective_method();
    let two_sided = bootstrap.two_sided;
    let level = bootstrap.level;
    let mut rng = ChaCha8Rng::seed_from_u64(bootstrap.seed);

    let mut direct_samples: Vec<Vec<f64>> = vec![Vec::new(); k * k];
    let mut total_samples: Vec<Vec<f64>> = vec![Vec::new(); k * k];
    let mut loading_samples: Vec<Vec<f64>> = vec![Vec::new(); original.indicator_names.len()];
    let mut weight_samples: Vec<Vec<f64>> = vec![Vec::new(); original.indicator_names.len()];
    let mut alpha_samples: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut rho_a_samples: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut rho_c_samples: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut ave_samples: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut r2_samples: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut r2_adjusted_samples: Vec<Vec<f64>> = vec![Vec::new(); k];
    let htmt_pairs: Vec<(usize, usize)> = (0..k)
        .flat_map(|i| ((i + 1)..k).map(move |j| (i, j)))
        .collect();
    let mut htmt_samples: Vec<Vec<f64>> = vec![Vec::new(); htmt_pairs.len()];
    let mut indicator_cols: Vec<usize> = Vec::new();
    let mut indicator_labels: Vec<(String, String)> = Vec::new();
    for construct in &model.constructs {
        for &column in &construct.indicators {
            indicator_cols.push(column);
            indicator_labels.push((construct.name.clone(), dataset.columns[column].clone()));
        }
    }
    let mut intercept_samples: Vec<Vec<f64>> = vec![Vec::new(); indicator_cols.len()];
    let mut f2_samples: Vec<Vec<f64>> = vec![Vec::new(); original.f2.len()];
    let mut successful = 0usize;

    for _ in 0..bootstrap.samples {
        check_cancel(cancel)?;
        let indices: Vec<usize> = (0..n).map(|_| rng.random_range(0..n)).collect();
        let sample = dataset.subset_rows_with_cancel(&indices, cancel)?;
        let result = match estimate_with_cancel(&sample, model, options, cancel) {
            Ok(result) => result,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => continue,
        };
        if !result.converged {
            continue;
        }
        successful += 1;
        for i in 0..k {
            for j in 0..k {
                direct_samples[i * k + j].push(result.path_matrix[i][j]);
                total_samples[i * k + j].push(result.total_effects[i][j]);
            }
        }
        let mut flat = 0;
        for j in 0..k {
            alpha_samples[j].push(result.metrics[j].alpha);
            rho_a_samples[j].push(result.metrics[j].rho_a);
            rho_c_samples[j].push(result.metrics[j].rho_c);
            ave_samples[j].push(result.metrics[j].ave);
            r2_samples[j].push(result.r2[j]);
            r2_adjusted_samples[j].push(result.r2_adjusted.get(j).copied().unwrap_or(result.r2[j]));
            for position in 0..result.loadings[j].len() {
                loading_samples[flat].push(result.loadings[j][position]);
                weight_samples[flat].push(result.weights[j][position]);
                flat += 1;
            }
        }
        for (slot, &(i, j)) in htmt_pairs.iter().enumerate() {
            htmt_samples[slot].push(result.htmt[i][j]);
        }
        let sample_means = sample.means_with_cancel(cancel)?;
        for (slot, &column) in indicator_cols.iter().enumerate() {
            intercept_samples[slot].push(sample_means[column]);
        }
        let replicate_f2 = crate::algorithm::effect_sizes_for_result(&result, model, n);
        for (slot, effect) in replicate_f2.iter().enumerate() {
            if slot < f2_samples.len() {
                f2_samples[slot].push(effect.f2);
            }
        }
    }

    if successful == 0 {
        return Err(PlsError::Numerical(
            "every bootstrap sample failed to estimate".into(),
        ));
    }

    // Leave-one-out estimates are only needed for BCa acceleration and
    // studentized intervals; the default percentile method skips this work.
    let needs_jackknife = matches!(
        method,
        ConfidenceMethod::Bca | ConfidenceMethod::Studentized
    );
    let mut jk_direct: Vec<Vec<f64>> = vec![Vec::new(); k * k];
    let mut jk_total: Vec<Vec<f64>> = vec![Vec::new(); k * k];
    let mut jk_loading: Vec<Vec<f64>> = vec![Vec::new(); original.indicator_names.len()];
    let mut jk_weight: Vec<Vec<f64>> = vec![Vec::new(); original.indicator_names.len()];
    let mut jk_alpha: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut jk_rho_a: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut jk_rho_c: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut jk_ave: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut jk_r2: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut jk_r2_adjusted: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut jk_htmt: Vec<Vec<f64>> = vec![Vec::new(); htmt_pairs.len()];
    if needs_jackknife && n > 1 {
        for omitted in 0..n {
            check_cancel(cancel)?;
            let indices: Vec<usize> = (0..n).filter(|&index| index != omitted).collect();
            let sample = dataset.subset_rows_with_cancel(&indices, cancel)?;
            let result = match estimate_with_cancel(&sample, model, options, cancel) {
                Ok(result) => result,
                Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
                Err(_) => continue,
            };
            for i in 0..k {
                for j in 0..k {
                    jk_direct[i * k + j].push(result.path_matrix[i][j]);
                    jk_total[i * k + j].push(result.total_effects[i][j]);
                }
            }
            let mut flat = 0;
            for j in 0..k {
                jk_alpha[j].push(result.metrics[j].alpha);
                jk_rho_a[j].push(result.metrics[j].rho_a);
                jk_rho_c[j].push(result.metrics[j].rho_c);
                jk_ave[j].push(result.metrics[j].ave);
                jk_r2[j].push(result.r2[j]);
                jk_r2_adjusted[j].push(result.r2_adjusted.get(j).copied().unwrap_or(result.r2[j]));
                for position in 0..result.loadings[j].len() {
                    jk_loading[flat].push(result.loadings[j][position]);
                    jk_weight[flat].push(result.weights[j][position]);
                    flat += 1;
                }
            }
            for (slot, &(i, j)) in htmt_pairs.iter().enumerate() {
                jk_htmt[slot].push(result.htmt[i][j]);
            }
        }
    }
    let summarize_item = |original_value: f64, samples: &[f64], jackknife: Option<&[f64]>| {
        summarize_method_with_cancel(
            original_value,
            samples,
            level,
            method,
            jackknife,
            two_sided,
            cancel,
        )
    };

    let mut paths = Vec::new();
    for &(from, to) in &model.paths {
        let slot = from * k + to;
        let direct = summarize_item(
            original.path_matrix[from][to],
            &direct_samples[slot],
            Some(&jk_direct[slot]),
        )?;
        let total = summarize_item(
            original.total_effects[from][to],
            &total_samples[slot],
            Some(&jk_total[slot]),
        )?;
        let indirect_samples: Vec<f64> = direct_samples[slot]
            .iter()
            .zip(total_samples[slot].iter())
            .map(|(direct, total)| total - direct)
            .collect();
        let jk_indirect: Vec<f64> = jk_direct[slot]
            .iter()
            .zip(jk_total[slot].iter())
            .map(|(d, t)| t - d)
            .collect();
        let indirect = summarize_item(
            original.total_effects[from][to] - original.path_matrix[from][to],
            &indirect_samples,
            Some(&jk_indirect),
        )?;
        paths.push(BootstrapPath {
            from: model.constructs[from].name.clone(),
            to: model.constructs[to].name.clone(),
            direct,
            indirect,
            total,
        });
    }

    let mut loadings = Vec::new();
    let mut flat = 0;
    for (j, construct) in model.constructs.iter().enumerate() {
        for (position, &column) in construct.indicators.iter().enumerate() {
            loadings.push(BootstrapLoading {
                construct: construct.name.clone(),
                indicator: dataset.columns[column].clone(),
                summary: summarize_item(
                    original.loadings[j][position],
                    &loading_samples[flat],
                    Some(&jk_loading[flat]),
                )?,
            });
            flat += 1;
        }
    }

    let mut weights = Vec::new();
    let mut flat = 0;
    for (j, construct) in model.constructs.iter().enumerate() {
        for (position, &column) in construct.indicators.iter().enumerate() {
            weights.push(BootstrapWeight {
                construct: construct.name.clone(),
                indicator: dataset.columns[column].clone(),
                summary: summarize_item(
                    original.weights[j][position],
                    &weight_samples[flat],
                    Some(&jk_weight[flat]),
                )?,
            });
            flat += 1;
        }
    }
    let mut metrics = Vec::new();
    let mut r2 = Vec::new();
    let mut r2_adjusted = Vec::new();
    for (j, construct) in model.constructs.iter().enumerate() {
        let metric = &original.metrics[j];
        metrics.push(BootstrapMetric {
            construct: construct.name.clone(),
            alpha: summarize_item(metric.alpha, &alpha_samples[j], Some(&jk_alpha[j]))?,
            rho_a: summarize_item(metric.rho_a, &rho_a_samples[j], Some(&jk_rho_a[j]))?,
            rho_c: summarize_item(metric.rho_c, &rho_c_samples[j], Some(&jk_rho_c[j]))?,
            ave: summarize_item(metric.ave, &ave_samples[j], Some(&jk_ave[j]))?,
        });
        r2.push(BootstrapR2 {
            construct: construct.name.clone(),
            summary: summarize_item(original.r2[j], &r2_samples[j], Some(&jk_r2[j]))?,
        });
        r2_adjusted.push(BootstrapR2 {
            construct: construct.name.clone(),
            summary: summarize_item(
                original
                    .r2_adjusted
                    .get(j)
                    .copied()
                    .unwrap_or(original.r2[j]),
                &r2_adjusted_samples[j],
                Some(&jk_r2_adjusted[j]),
            )?,
        });
    }
    let mut htmt = Vec::with_capacity(htmt_pairs.len());
    for (slot, &(i, j)) in htmt_pairs.iter().enumerate() {
        htmt.push(BootstrapHtmt {
            construct_a: model.constructs[i].name.clone(),
            construct_b: model.constructs[j].name.clone(),
            summary: summarize_item(
                original.htmt[i][j],
                &htmt_samples[slot],
                Some(&jk_htmt[slot]),
            )?,
        });
    }

    let original_means = dataset.means_with_cancel(cancel)?;
    let mut intercepts = Vec::with_capacity(indicator_labels.len());
    for (slot, (construct, indicator)) in indicator_labels.iter().enumerate() {
        intercepts.push(BootstrapIntercept {
            construct: construct.clone(),
            indicator: indicator.clone(),
            summary: summarize_item(
                original_means[indicator_cols[slot]],
                &intercept_samples[slot],
                None,
            )?,
        });
    }
    let mut f2 = Vec::with_capacity(original.f2.len());
    for (slot, effect) in original.f2.iter().enumerate() {
        f2.push(BootstrapF2 {
            from: effect.from.clone(),
            to: effect.to.clone(),
            summary: summarize_item(effect.f2, &f2_samples[slot], None)?,
        });
    }

    Ok(BootstrapResult {
        samples: bootstrap.samples,
        successful,
        level: bootstrap.level,
        confidence_method: method,
        two_sided,
        paths,
        loadings,
        weights,
        metrics,
        htmt,
        r2,
        r2_adjusted,
        intercepts,
        f2,
        conditional_effects: Vec::new(),
        interaction: None,
    })
}

/// Bootstrap with two-stage moderation conditional effects: computes the
/// standard bootstrap summaries plus bootstrap intervals for the interaction
/// coefficient and simple slopes at moderator levels -1 SD, mean and +1 SD
/// (moderator standardised). Requires paths `from -> to` and
/// `moderator -> to` in the base model.
pub fn bootstrap_moderation(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    bootstrap_opts: &BootstrapOptions,
    spec: &crate::moderation::InteractionSpec,
) -> Result<BootstrapResult> {
    bootstrap_moderation_with_cancel(dataset, model, options, bootstrap_opts, spec, None)
}

/// Bootstrap moderation with cooperative cancellation across the base
/// bootstrap, the original moderation fit and every resampled moderation fit.
pub fn bootstrap_moderation_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    bootstrap_opts: &BootstrapOptions,
    spec: &crate::moderation::InteractionSpec,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<BootstrapResult> {
    crate::error::check_cancel(cancel)?;
    if bootstrap_opts.samples == 0 {
        return Err(PlsError::Numerical(
            "bootstrap samples must be positive".into(),
        ));
    }
    let mut result = bootstrap_with_cancel(dataset, model, options, bootstrap_opts, cancel)?;
    let original =
        crate::moderation::moderation_with_cancel(dataset, model, options, spec, cancel)?;
    let n = dataset.n_obs();
    let mut rng = ChaCha8Rng::seed_from_u64(bootstrap_opts.seed ^ 0x5A5A_5A5A_9E37_79B9);
    let mut interaction_samples = Vec::new();
    let mut slope_samples: Vec<Vec<f64>> = vec![Vec::new(); original.slopes.len()];
    for _ in 0..bootstrap_opts.samples {
        crate::error::check_cancel(cancel)?;
        let indices: Vec<usize> = (0..n).map(|_| rng.random_range(0..n)).collect();
        let sample = dataset.subset_rows_with_cancel(&indices, cancel)?;
        let replicate = match crate::moderation::moderation_with_cancel(
            &sample, model, options, spec, cancel,
        ) {
            Ok(replicate) => replicate,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => continue,
        };
        interaction_samples.push(replicate.interaction_coefficient);
        for (slot, slope) in replicate.slopes.iter().enumerate() {
            if slot < slope_samples.len() {
                slope_samples[slot].push(slope.slope);
            }
        }
    }
    let method = bootstrap_opts.effective_method();
    let level = bootstrap_opts.level;
    let two_sided = bootstrap_opts.two_sided;
    result.interaction = Some(BootstrapInteraction {
        from: original.from.clone(),
        moderator: original.moderator.clone(),
        to: original.to.clone(),
        summary: summarize_method_with_cancel(
            original.interaction_coefficient,
            &interaction_samples,
            level,
            method,
            None,
            two_sided,
            cancel,
        )?,
    });
    let mut conditional_effects = Vec::with_capacity(original.slopes.len());
    for (slot, slope) in original.slopes.iter().enumerate() {
        conditional_effects.push(BootstrapConditional {
            from: original.from.clone(),
            moderator: original.moderator.clone(),
            to: original.to.clone(),
            moderator_value: slope.moderator_value,
            summary: summarize_method_with_cancel(
                slope.slope,
                &slope_samples[slot],
                level,
                method,
                None,
                two_sided,
                cancel,
            )?,
        });
    }
    result.conditional_effects = conditional_effects;
    Ok(result)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlindfoldOptions {
    pub omission_distance: usize,
}

impl Default for BlindfoldOptions {
    fn default() -> Self {
        Self {
            omission_distance: 7,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Q2Indicator {
    pub construct: String,
    pub indicator: String,
    pub q2: f64,
    pub sse: f64,
    pub sso: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Q2Construct {
    pub construct: String,
    pub q2: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlindfoldResult {
    pub omission_distance: usize,
    /// Cross-validated communality Q2 per construct.
    pub constructs: Vec<Q2Construct>,
    /// Cross-validated communality Q2 per indicator.
    pub indicators: Vec<Q2Indicator>,
    /// Cross-validated redundancy Q2 per endogenous construct.
    #[serde(default)]
    pub redundancy: Vec<Q2Construct>,
    /// Cross-validated redundancy Q2 per endogenous indicator.
    #[serde(default)]
    pub redundancy_indicators: Vec<Q2Indicator>,
}

/// Blindfolding with cross-validated redundancy (Stone-Geisser Q2).
///
/// The omitted cells are replaced with column means for estimation, then each
/// omitted cell is predicted from the construct score formed by the remaining
/// indicators of its own block.
pub fn blindfold(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    blindfold: &BlindfoldOptions,
) -> Result<BlindfoldResult> {
    blindfold_impl(dataset, model, options, blindfold, None)
}

pub fn blindfold_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    blindfold: &BlindfoldOptions,
    cancel: Option<&AtomicBool>,
) -> Result<BlindfoldResult> {
    blindfold_impl(dataset, model, options, blindfold, cancel)
}

fn blindfold_impl(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    blindfold: &BlindfoldOptions,
    cancel: Option<&AtomicBool>,
) -> Result<BlindfoldResult> {
    let n = dataset.n_obs();
    let distance = blindfold.omission_distance;
    if distance < 2 || distance > n {
        return Err(PlsError::Numerical(
            "omission distance must be between 2 and the number of observations".into(),
        ));
    }

    let total_indicators: usize = model.constructs.iter().map(|c| c.indicators.len()).sum();
    let mut sse = vec![0.0; total_indicators];
    let mut sso = vec![0.0; total_indicators];
    let mut red_sse = vec![0.0; total_indicators];
    let mut red_sso = vec![0.0; total_indicators];
    let predecessors: Vec<Vec<usize>> = (0..model.constructs.len())
        .map(|target| {
            model
                .paths
                .iter()
                .filter(|(_, to)| *to == target)
                .map(|(from, _)| *from)
                .collect()
        })
        .collect();

    let means = dataset.means_with_cancel(cancel)?;
    let sds = dataset.standard_deviations_with_cancel(cancel)?;

    for round in 0..distance {
        check_cancel(cancel)?;
        let mut modified = dataset.clone();
        for construct in &model.constructs {
            crate::error::check_cancel(cancel)?;
            for &column in &construct.indicators {
                for row in 0..n {
                    if row % 4096 == 0 {
                        check_cancel(cancel)?;
                    }
                    if row % distance == round {
                        modified.rows[row][column] = means[column];
                    }
                }
            }
        }
        let result = estimate_with_cancel(&modified, model, options, cancel)?;
        let omitted_rows: Vec<usize> = (0..n).filter(|row| row % distance == round).collect();
        // Construct scores of the omitted cases from the observed indicators
        // (using the weights estimated without their held-out cells).
        let mut full_scores = vec![vec![0.0; omitted_rows.len()]; model.constructs.len()];
        for (j, construct) in model.constructs.iter().enumerate() {
            for (ri, &row) in omitted_rows.iter().enumerate() {
                let mut value = 0.0;
                for (q, &column) in construct.indicators.iter().enumerate() {
                    let raw = dataset.rows[row][column];
                    let z = if sds[column] > 0.0 {
                        (raw - means[column]) / sds[column]
                    } else {
                        0.0
                    };
                    value += result.weights[j][q] * z;
                }
                full_scores[j][ri] = value;
            }
        }
        // Structural prediction of endogenous construct scores.
        let mut structural_scores = vec![vec![0.0; omitted_rows.len()]; model.constructs.len()];
        for target in 0..model.constructs.len() {
            if predecessors[target].is_empty() {
                continue;
            }
            for ri in 0..omitted_rows.len() {
                let mut value = 0.0;
                for &predecessor in &predecessors[target] {
                    value += result.path_matrix[predecessor][target] * full_scores[predecessor][ri];
                }
                structural_scores[target][ri] = value;
            }
        }
        let mut flat = 0;
        for (j, construct) in model.constructs.iter().enumerate() {
            let len = construct.indicators.len();
            for (position, &column) in construct.indicators.iter().enumerate() {
                for (ri, &row) in omitted_rows.iter().enumerate() {
                    let mut score = 0.0;
                    for q in 0..len {
                        if q == position {
                            continue;
                        }
                        let raw = dataset.rows[row][construct.indicators[q]];
                        let z = if sds[construct.indicators[q]] > 0.0 {
                            (raw - means[construct.indicators[q]]) / sds[construct.indicators[q]]
                        } else {
                            0.0
                        };
                        score += result.weights[j][q] * z;
                    }
                    let predicted =
                        means[column] + sds[column] * score * result.loadings[j][position];
                    let observed = dataset.rows[row][column];
                    sse[flat] += (observed - predicted).powi(2);
                    sso[flat] += (observed - means[column]).powi(2);
                    if !predecessors[j].is_empty() {
                        let redundancy_predicted = means[column]
                            + sds[column] * structural_scores[j][ri] * result.loadings[j][position];
                        red_sse[flat] += (observed - redundancy_predicted).powi(2);
                        red_sso[flat] += (observed - means[column]).powi(2);
                    }
                }
                flat += 1;
            }
        }
    }

    let mut indicators = Vec::new();
    let mut construct_sse = vec![0.0; model.constructs.len()];
    let mut construct_sso = vec![0.0; model.constructs.len()];
    let mut redundancy_indicators = Vec::new();
    let mut redundancy = Vec::new();
    let mut flat = 0;
    for (j, construct) in model.constructs.iter().enumerate() {
        let mut red_construct_sse = 0.0;
        let mut red_construct_sso = 0.0;
        for &column in &construct.indicators {
            let q2 = if sso[flat] > 0.0 {
                1.0 - sse[flat] / sso[flat]
            } else {
                0.0
            };
            indicators.push(Q2Indicator {
                construct: construct.name.clone(),
                indicator: dataset.columns[column].clone(),
                q2,
                sse: sse[flat],
                sso: sso[flat],
            });
            construct_sse[j] += sse[flat];
            construct_sso[j] += sso[flat];
            if !predecessors[j].is_empty() {
                let red_q2 = if red_sso[flat] > 0.0 {
                    1.0 - red_sse[flat] / red_sso[flat]
                } else {
                    0.0
                };
                redundancy_indicators.push(Q2Indicator {
                    construct: construct.name.clone(),
                    indicator: dataset.columns[column].clone(),
                    q2: red_q2,
                    sse: red_sse[flat],
                    sso: red_sso[flat],
                });
                red_construct_sse += red_sse[flat];
                red_construct_sso += red_sso[flat];
            }
            flat += 1;
        }
        if !predecessors[j].is_empty() {
            redundancy.push(Q2Construct {
                construct: construct.name.clone(),
                q2: if red_construct_sso > 0.0 {
                    1.0 - red_construct_sse / red_construct_sso
                } else {
                    0.0
                },
            });
        }
    }

    let constructs = model
        .constructs
        .iter()
        .enumerate()
        .map(|(j, construct)| Q2Construct {
            construct: construct.name.clone(),
            q2: if construct_sso[j] > 0.0 {
                1.0 - construct_sse[j] / construct_sso[j]
            } else {
                0.0
            },
        })
        .collect();

    Ok(BlindfoldResult {
        omission_distance: distance,
        constructs,
        indicators,
        redundancy,
        redundancy_indicators,
    })
}

/// Predictor set used for the benchmark (LM) and CVPAT benchmark predictions.
///
/// SmartPLS documents two prediction types for PLSpredict and CVPAT:
/// `EarliestAntecedents` (default) uses indicators of the earliest antecedent
/// constructs (constructs with no incoming path that reach the endogenous
/// target), while `DirectAntecedents` uses the immediate predecessors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PredictionType {
    #[default]
    EarliestAntecedents,
    DirectAntecedents,
}

impl PredictionType {
    pub fn parse(text: &str) -> Option<Self> {
        let normalized = text.trim().to_ascii_lowercase().replace('-', "_");
        match normalized.as_str() {
            "earliest" | "earliest_antecedents" | "earliest_antecedent" => {
                Some(Self::EarliestAntecedents)
            }
            "direct" | "direct_antecedents" | "direct_antecedent" => Some(Self::DirectAntecedents),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::EarliestAntecedents => "Earliest antecedents",
            Self::DirectAntecedents => "Direct antecedents",
        }
    }
}

/// Legacy result JSON files were written before the prediction type existed
/// and used direct predecessors for the benchmarks; deserialize them as such.
fn legacy_direct_prediction_type() -> PredictionType {
    PredictionType::DirectAntecedents
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PredictOptions {
    pub folds: usize,
    pub repetitions: usize,
    pub seed: u64,
    /// Benchmark predictor set; defaults to SmartPLS's earliest antecedents.
    #[serde(default)]
    pub prediction_type: PredictionType,
}

impl Default for PredictOptions {
    fn default() -> Self {
        Self {
            folds: 10,
            repetitions: 10,
            seed: 42,
            prediction_type: PredictionType::EarliestAntecedents,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PredictIndicator {
    pub construct: String,
    pub indicator: String,
    pub rmse: f64,
    pub mae: f64,
    pub q2_predict: f64,
    /// Mean absolute percentage error of the PLS-SEM predictions (percent).
    #[serde(default = "nan_value")]
    pub mape: f64,
    pub lm_rmse: f64,
    pub lm_mae: f64,
    /// Mean absolute percentage error of the LM benchmark (percent).
    #[serde(default = "nan_value")]
    pub lm_mape: f64,
    /// Indicator-average (IA) benchmark: training-sample mean prediction.
    #[serde(default = "nan_value")]
    pub ia_rmse: f64,
    #[serde(default = "nan_value")]
    pub ia_mae: f64,
    #[serde(default = "nan_value")]
    pub ia_mape: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PredictLvSummary {
    pub construct: String,
    pub rmse: f64,
    pub mae: f64,
    pub q2_predict: f64,
    pub lm_rmse: f64,
    pub lm_mae: f64,
    pub ia_rmse: f64,
    pub ia_mae: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PredictObservation {
    pub construct: String,
    pub indicator: String,
    pub observation: usize,
    pub observed: f64,
    pub predicted: f64,
    pub error: f64,
    pub lm_predicted: f64,
    pub lm_error: f64,
    pub ia_predicted: f64,
    pub ia_error: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PredictLvObservation {
    pub construct: String,
    pub observation: usize,
    pub observed: f64,
    pub predicted: f64,
    pub error: f64,
    pub lm_error: f64,
    pub ia_error: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PredictResult {
    pub folds: usize,
    pub repetitions: usize,
    /// Prediction type used for benchmark predictions (legacy JSON defaults to
    /// direct antecedents, which is how those files were computed).
    #[serde(default = "legacy_direct_prediction_type")]
    pub prediction_type: PredictionType,
    pub indicators: Vec<PredictIndicator>,
    #[serde(default)]
    pub lv_summary: Vec<PredictLvSummary>,
    #[serde(default)]
    pub observations: Vec<PredictObservation>,
    #[serde(default)]
    pub lv_observations: Vec<PredictLvObservation>,
}

fn predecessor_indices(paths: &[(usize, usize)], target: usize) -> Vec<usize> {
    paths
        .iter()
        .filter(|(_, to)| *to == target)
        .map(|(from, _)| *from)
        .collect()
}

/// Predictor constructs for benchmark (LM) predictions under the selected
/// prediction type. Earliest antecedents are the root constructs (no incoming
/// path) that are ancestors of `target`; direct antecedents are the immediate
/// predecessors. A model without root ancestors falls back to direct
/// predecessors.
fn predictor_construct_indices(
    paths: &[(usize, usize)],
    target: usize,
    k: usize,
    prediction_type: PredictionType,
) -> Vec<usize> {
    let direct = predecessor_indices(paths, target);
    if prediction_type == PredictionType::DirectAntecedents {
        return direct;
    }
    let mut ancestor = vec![false; k];
    let mut stack = direct.clone();
    while let Some(node) = stack.pop() {
        if node >= k || node == target || ancestor[node] {
            continue;
        }
        ancestor[node] = true;
        for &(from, to) in paths {
            if to == node {
                stack.push(from);
            }
        }
    }
    let roots: Vec<usize> = (0..k)
        .filter(|&construct| ancestor[construct] && !paths.iter().any(|(_, to)| *to == construct))
        .collect();
    if roots.is_empty() { direct } else { roots }
}

/// Constructs in topological order (sources before their targets), matching
/// how SmartPLS predicts exogenous scores from training weights and
/// endogenous scores recursively from predecessor predicted scores.
fn topological_construct_order(model: &ResolvedModel) -> Vec<usize> {
    let k = model.constructs.len();
    let mut remaining: Vec<usize> = (0..k).collect();
    let mut order = Vec::with_capacity(k);
    while !remaining.is_empty() {
        let mut progress = false;
        let mut chosen = None;
        for &candidate in &remaining {
            let has_remaining_predecessor = model
                .paths
                .iter()
                .any(|(from, to)| *to == candidate && remaining.contains(from));
            if !has_remaining_predecessor {
                chosen = Some(candidate);
                break;
            }
        }
        if let Some(index) = chosen {
            order.push(index);
            remaining.retain(|&value| value != index);
            progress = true;
        }
        if !progress {
            // Cyclic or malformed model: keep deterministic order.
            order.extend(remaining.iter().copied());
            break;
        }
    }
    order
}

/// PLSpredict with k-fold cross-validation and LM / indicator-average (IA)
/// benchmarks, construct-level (LV) summaries and observation-level errors.
/// Benchmarks use the configured antecedent type (SmartPLS default: earliest
/// antecedents); the IA naive benchmark predicts the training-sample mean.
pub fn plspredict(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    predict: &PredictOptions,
) -> Result<PredictResult> {
    plspredict_impl(dataset, model, options, predict, None)
}

pub fn plspredict_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    predict: &PredictOptions,
    cancel: Option<&AtomicBool>,
) -> Result<PredictResult> {
    plspredict_impl(dataset, model, options, predict, cancel)
}

fn plspredict_impl(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    predict: &PredictOptions,
    cancel: Option<&AtomicBool>,
) -> Result<PredictResult> {
    if predict.folds < 2 {
        return Err(PlsError::Numerical("folds must be at least 2".into()));
    }
    if predict.repetitions == 0 {
        return Err(PlsError::Numerical("repetitions must be positive".into()));
    }
    let n = dataset.n_obs();
    if predict.folds > n {
        return Err(PlsError::Numerical(
            "folds cannot exceed the number of observations".into(),
        ));
    }
    let k = model.constructs.len();
    let endogenous: Vec<bool> = (0..k)
        .map(|j| model.paths.iter().any(|(_, to)| *to == j))
        .collect();
    let topo = topological_construct_order(model);
    let indicator_count: usize = model.constructs.iter().map(|c| c.indicators.len()).sum();

    #[derive(Clone, Default)]
    struct Accumulator {
        sse: f64,
        sso: f64,
        ae: f64,
        ape: f64,
        ape_count: usize,
        lm_sse: f64,
        lm_ae: f64,
        lm_ape: f64,
        lm_ape_count: usize,
        ia_sse: f64,
        ia_ae: f64,
        ia_ape: f64,
        ia_ape_count: usize,
        count: usize,
    }

    let mut accumulators = vec![Accumulator::default(); indicator_count];
    let mut lv_accumulators = vec![Accumulator::default(); k];
    // Observation-level sums (indexed [indicator flat][row]) averaged over folds/repetitions.
    let mut obs_pred = vec![vec![0.0; n]; indicator_count];
    let mut obs_err = vec![vec![0.0; n]; indicator_count];
    let mut obs_lm_pred = vec![vec![0.0; n]; indicator_count];
    let mut obs_lm_err = vec![vec![0.0; n]; indicator_count];
    let mut obs_ia_pred = vec![vec![0.0; n]; indicator_count];
    let mut obs_ia_err = vec![vec![0.0; n]; indicator_count];
    let mut obs_count = vec![vec![0usize; n]; indicator_count];
    let mut lv_obs_observed = vec![vec![0.0; n]; k];
    let mut lv_obs_pred = vec![vec![0.0; n]; k];
    let mut lv_obs_err = vec![vec![0.0; n]; k];
    let mut lv_obs_lm_err = vec![vec![0.0; n]; k];
    let mut lv_obs_ia_err = vec![vec![0.0; n]; k];
    let mut lv_obs_count = vec![vec![0usize; n]; k];

    let mut rng = ChaCha8Rng::seed_from_u64(predict.seed);

    for _ in 0..predict.repetitions {
        check_cancel(cancel)?;
        let mut indices: Vec<usize> = (0..n).collect();
        indices.shuffle(&mut rng);
        let folds: Vec<Vec<usize>> = (0..predict.folds)
            .map(|fold| {
                indices
                    .iter()
                    .enumerate()
                    .filter(|(position, _)| position % predict.folds == fold)
                    .map(|(_, &index)| index)
                    .collect()
            })
            .collect();

        for fold in 0..predict.folds {
            let test_indices = &folds[fold];
            let train_indices: Vec<usize> = folds
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != fold)
                .flat_map(|(_, rows)| rows.iter().copied())
                .collect();
            if test_indices.is_empty() || train_indices.is_empty() {
                continue;
            }
            let train = dataset.subset_rows_with_cancel(&train_indices, cancel)?;
            let test = dataset.subset_rows_with_cancel(test_indices, cancel)?;
            let result = match estimate_with_cancel(&train, model, options, cancel) {
                Ok(result) => result,
                Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
                Err(_) => continue,
            };
            let train_means = train.means_with_cancel(cancel)?;
            let train_sds = train.standard_deviations_with_cancel(cancel)?;
            let mut lv_train_means = Vec::with_capacity(k);
            for construct in 0..k {
                lv_train_means.push(linalg::mean_with_cancel(&result.scores[construct], cancel)?);
            }

            // Per-fold benchmark regressions. The PLS structural prediction
            // always uses direct paths; the LM / IA benchmark predictors follow
            // the selected prediction type (earliest or direct antecedents).
            let mut indicator_betas: Vec<Option<Vec<f64>>> = vec![None; indicator_count];
            let mut lv_lm_betas: Vec<Option<Vec<f64>>> = vec![None; k];
            let mut flat_pre = 0;
            for (j, construct) in model.constructs.iter().enumerate() {
                let direct_predecessors = predecessor_indices(&model.paths, j);
                if direct_predecessors.is_empty() {
                    flat_pre += construct.indicators.len();
                    continue;
                }
                let predictors =
                    predictor_construct_indices(&model.paths, j, k, predict.prediction_type);
                let benchmark_columns: Vec<usize> = predictors
                    .iter()
                    .flat_map(|&predecessor| model.constructs[predecessor].indicators.clone())
                    .collect();
                let predictor_columns: Vec<Vec<f64>> = benchmark_columns
                    .iter()
                    .map(|&column| {
                        train
                            .rows
                            .iter()
                            .map(|row| row[column] - train_means[column])
                            .collect()
                    })
                    .collect();
                for (position, &target_column) in construct.indicators.iter().enumerate() {
                    let y: Vec<f64> = train
                        .rows
                        .iter()
                        .map(|row| row[target_column] - train_means[target_column])
                        .collect();
                    indicator_betas[flat_pre + position] = linalg::ols(&y, &predictor_columns);
                }
                let lv_predictors: Vec<Vec<f64>> = predictors
                    .iter()
                    .map(|&predecessor| result.scores[predecessor].clone())
                    .collect();
                lv_lm_betas[j] = linalg::ols(&result.scores[j], &lv_predictors);
                flat_pre += construct.indicators.len();
            }

            for (row, test_row) in test.rows.iter().enumerate() {
                let original_index = test_indices[row];
                // Standardised test indicators and observed construct composites.
                // SmartPLS uses these observed scores for exogenous constructs,
                // then predicts endogenous construct scores recursively from
                // their predecessors' predicted scores.
                let mut observed_scores = vec![0.0; k];
                for (j, construct) in model.constructs.iter().enumerate() {
                    let mut pls = 0.0;
                    for (position, &column) in construct.indicators.iter().enumerate() {
                        let z = standardised_value(
                            test_row[column],
                            train_means[column],
                            train_sds[column],
                        );
                        let weight = result
                            .weights
                            .get(j)
                            .and_then(|block| block.get(position))
                            .copied()
                            .unwrap_or(0.0);
                        pls += weight * z;
                    }
                    observed_scores[j] = pls;
                }
                let mut predicted_scores = vec![0.0; k];
                for &j in &topo {
                    let direct_predecessors = predecessor_indices(&model.paths, j);
                    if direct_predecessors.is_empty() {
                        predicted_scores[j] = observed_scores[j];
                    } else {
                        predicted_scores[j] = direct_predecessors
                            .iter()
                            .map(|&p| result.path_matrix[p][j] * predicted_scores[p])
                            .sum();
                    }
                }

                let mut flat = 0;
                for (j, construct) in model.constructs.iter().enumerate() {
                    let direct_predecessors = predecessor_indices(&model.paths, j);
                    if !direct_predecessors.is_empty() {
                        let predictors = predictor_construct_indices(
                            &model.paths,
                            j,
                            k,
                            predict.prediction_type,
                        );
                        let pls_hat = predicted_scores[j];
                        let lm_hat: f64 = lv_lm_betas[j]
                            .as_ref()
                            .map(|betas| {
                                predictors
                                    .iter()
                                    .enumerate()
                                    .map(|(slot, &p)| betas[slot] * observed_scores[p])
                                    .sum()
                            })
                            .unwrap_or(f64::NAN);
                        let ia_hat_lv = lv_train_means[j];
                        let observed_lv = observed_scores[j];
                        if observed_lv.is_finite() && pls_hat.is_finite() {
                            let acc = &mut lv_accumulators[j];
                            acc.sse += (observed_lv - pls_hat).powi(2);
                            acc.sso += (observed_lv - ia_hat_lv).powi(2);
                            acc.ae += (observed_lv - pls_hat).abs();
                            acc.lm_sse += (observed_lv - lm_hat).powi(2);
                            acc.lm_ae += (observed_lv - lm_hat).abs();
                            acc.ia_sse += (observed_lv - ia_hat_lv).powi(2);
                            acc.ia_ae += (observed_lv - ia_hat_lv).abs();
                            acc.count += 1;
                            lv_obs_observed[j][original_index] += observed_lv;
                            lv_obs_pred[j][original_index] += pls_hat;
                            lv_obs_err[j][original_index] += observed_lv - pls_hat;
                            lv_obs_lm_err[j][original_index] += observed_lv - lm_hat;
                            lv_obs_ia_err[j][original_index] += observed_lv - ia_hat_lv;
                            lv_obs_count[j][original_index] += 1;
                        }

                        for (position, &column) in construct.indicators.iter().enumerate() {
                            let observed = test_row[column];
                            if !observed.is_finite() || !pls_hat.is_finite() {
                                continue;
                            }
                            let predicted = train_means[column]
                                + train_sds[column] * pls_hat * result.loadings[j][position];
                            let predicted_ia = train_means[column];
                            let benchmark_columns: Vec<usize> = predictors
                                .iter()
                                .flat_map(|&p| model.constructs[p].indicators.clone())
                                .collect();
                            let predicted_lm = indicator_betas[flat + position]
                                .as_ref()
                                .map(|betas| {
                                    train_means[column]
                                        + betas
                                            .iter()
                                            .enumerate()
                                            .map(|(slot_index, beta)| {
                                                beta * (test_row[benchmark_columns[slot_index]]
                                                    - train_means[benchmark_columns[slot_index]])
                                            })
                                            .sum::<f64>()
                                })
                                .unwrap_or(f64::NAN);
                            let acc = &mut accumulators[flat + position];
                            acc.sse += (observed - predicted).powi(2);
                            acc.sso += (observed - predicted_ia).powi(2);
                            acc.ae += (observed - predicted).abs();
                            if let Some(ape) = absolute_percentage_error(observed, predicted) {
                                acc.ape += ape;
                                acc.ape_count += 1;
                            }
                            if let Some(ape) = absolute_percentage_error(observed, predicted_ia) {
                                acc.ia_ape += ape;
                                acc.ia_ape_count += 1;
                            }
                            acc.ia_sse += (observed - predicted_ia).powi(2);
                            acc.ia_ae += (observed - predicted_ia).abs();
                            if predicted_lm.is_finite() {
                                acc.lm_sse += (observed - predicted_lm).powi(2);
                                acc.lm_ae += (observed - predicted_lm).abs();
                                if let Some(ape) = absolute_percentage_error(observed, predicted_lm)
                                {
                                    acc.lm_ape += ape;
                                    acc.lm_ape_count += 1;
                                }
                            }
                            acc.count += 1;
                            let slot = flat + position;
                            obs_pred[slot][original_index] += predicted;
                            obs_err[slot][original_index] += observed - predicted;
                            obs_lm_pred[slot][original_index] += predicted_lm;
                            obs_lm_err[slot][original_index] += observed - predicted_lm;
                            obs_ia_pred[slot][original_index] += predicted_ia;
                            obs_ia_err[slot][original_index] += observed - predicted_ia;
                            obs_count[slot][original_index] += 1;
                        }
                    }
                    flat += construct.indicators.len();
                }
            }
        }
    }

    let mut indicators = Vec::new();
    let mut observations = Vec::new();
    let mut flat = 0;
    for (target, construct) in model.constructs.iter().enumerate() {
        let endpoint = endogenous[target];
        for &column in &construct.indicators {
            if endpoint {
                let accumulator = &accumulators[flat];
                let count = accumulator.count.max(1) as f64;
                let mean_or_nan = |sum: f64, count: usize| {
                    if count == 0 {
                        f64::NAN
                    } else {
                        sum / count as f64
                    }
                };
                indicators.push(PredictIndicator {
                    construct: construct.name.clone(),
                    indicator: dataset.columns[column].clone(),
                    rmse: (accumulator.sse / count).sqrt(),
                    mae: accumulator.ae / count,
                    q2_predict: if accumulator.sso > 0.0 {
                        1.0 - accumulator.sse / accumulator.sso
                    } else {
                        0.0
                    },
                    mape: mean_or_nan(accumulator.ape, accumulator.ape_count),
                    lm_rmse: (accumulator.lm_sse / count).sqrt(),
                    lm_mae: accumulator.lm_ae / count,
                    lm_mape: mean_or_nan(accumulator.lm_ape, accumulator.lm_ape_count),
                    ia_rmse: (accumulator.ia_sse / count).sqrt(),
                    ia_mae: accumulator.ia_ae / count,
                    ia_mape: mean_or_nan(accumulator.ia_ape, accumulator.ia_ape_count),
                });
                for observation in 0..n {
                    let seen = obs_count[flat][observation];
                    if seen == 0 {
                        continue;
                    }
                    let denominator = seen as f64;
                    let predicted = obs_pred[flat][observation] / denominator;
                    let lm_predicted = obs_lm_pred[flat][observation] / denominator;
                    let ia_predicted = obs_ia_pred[flat][observation] / denominator;
                    let observed = dataset.rows[observation][column];
                    if !observed.is_finite() {
                        continue;
                    }
                    observations.push(PredictObservation {
                        construct: construct.name.clone(),
                        indicator: dataset.columns[column].clone(),
                        observation,
                        observed,
                        predicted,
                        error: obs_err[flat][observation] / denominator,
                        lm_predicted,
                        lm_error: obs_lm_err[flat][observation] / denominator,
                        ia_predicted,
                        ia_error: obs_ia_err[flat][observation] / denominator,
                    });
                }
            }
            flat += 1;
        }
    }

    let mut lv_summary = Vec::new();
    let mut lv_observations = Vec::new();
    for (j, construct) in model.constructs.iter().enumerate() {
        if !endogenous[j] {
            continue;
        }
        let accumulator = &lv_accumulators[j];
        let count = accumulator.count.max(1) as f64;
        lv_summary.push(PredictLvSummary {
            construct: construct.name.clone(),
            rmse: (accumulator.sse / count).sqrt(),
            mae: accumulator.ae / count,
            q2_predict: if accumulator.sso > 0.0 {
                1.0 - accumulator.sse / accumulator.sso
            } else {
                0.0
            },
            lm_rmse: (accumulator.lm_sse / count).sqrt(),
            lm_mae: accumulator.lm_ae / count,
            ia_rmse: (accumulator.ia_sse / count).sqrt(),
            ia_mae: accumulator.ia_ae / count,
        });
        for observation in 0..n {
            let seen = lv_obs_count[j][observation];
            if seen == 0 {
                continue;
            }
            let denominator = seen as f64;
            lv_observations.push(PredictLvObservation {
                construct: construct.name.clone(),
                observation,
                observed: lv_obs_observed[j][observation] / denominator,
                predicted: lv_obs_pred[j][observation] / denominator,
                error: lv_obs_err[j][observation] / denominator,
                lm_error: lv_obs_lm_err[j][observation] / denominator,
                ia_error: lv_obs_ia_err[j][observation] / denominator,
            });
        }
    }

    Ok(PredictResult {
        folds: predict.folds,
        repetitions: predict.repetitions,
        prediction_type: predict.prediction_type,
        indicators,
        lv_summary,
        observations,
        lv_observations,
    })
}

fn standardised_value(value: f64, mean: f64, sd: f64) -> f64 {
    if value.is_finite() && sd > 0.0 {
        (value - mean) / sd
    } else {
        0.0
    }
}

fn absolute_percentage_error(observed: f64, predicted: f64) -> Option<f64> {
    if observed.is_finite() && predicted.is_finite() && observed.abs() > 1e-12 {
        Some((observed - predicted).abs() / observed.abs() * 100.0)
    } else {
        None
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CvpatConstruct {
    pub construct: String,
    pub model_loss: f64,
    pub benchmark_loss: f64,
    pub difference: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CvpatBenchmark {
    /// `PLS-SEM vs. Indicator average (IA)` or `PLS-SEM vs. Linear model (LM)`.
    pub benchmark: String,
    pub model_loss: f64,
    pub benchmark_loss: f64,
    pub difference: f64,
    pub t: f64,
    pub df: usize,
    pub p_value: f64,
    pub constructs: Vec<CvpatConstruct>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CvpatResult {
    pub folds: usize,
    pub repetitions: usize,
    /// Prediction type used for the benchmark predictions (legacy JSON
    /// defaults to direct antecedents, which is how those files were computed).
    #[serde(default = "legacy_direct_prediction_type")]
    pub prediction_type: PredictionType,
    /// Overall PLS-SEM loss (same in both benchmark comparisons).
    pub model_loss: f64,
    /// Legacy linear-model (LM) benchmark overall loss.
    pub benchmark_loss: f64,
    pub difference: f64,
    pub t: f64,
    pub df: usize,
    pub p_value: f64,
    /// Legacy per-construct LM comparison.
    pub constructs: Vec<CvpatConstruct>,
    /// Both SmartPLS LV benchmark comparisons: IA first, then LM.
    #[serde(default)]
    pub comparisons: Vec<CvpatBenchmark>,
}

/// Cross-validated predictive ability test (CVPAT).
///
/// Compares the out-of-sample squared-error loss of the PLS model with two
/// benchmarks: the linear model (LM) regressing each endogenous indicator on
/// the indicators of the predictor constructs (earliest antecedents by default,
/// direct antecedents optionally), and the indicator-average (IA) benchmark
/// predicting each endogenous indicator by its training-sample mean (the
/// indicator average). Observation-level loss differences are tested with a
/// one-sided paired t-test (null: PLS is not better than the benchmark).
pub fn cvpat(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    predict: &PredictOptions,
) -> Result<CvpatResult> {
    cvpat_impl(dataset, model, options, predict, None)
}

pub fn cvpat_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    predict: &PredictOptions,
    cancel: Option<&AtomicBool>,
) -> Result<CvpatResult> {
    cvpat_impl(dataset, model, options, predict, cancel)
}

fn cvpat_impl(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    predict: &PredictOptions,
    cancel: Option<&AtomicBool>,
) -> Result<CvpatResult> {
    if predict.folds < 2 {
        return Err(PlsError::Numerical("folds must be at least 2".into()));
    }
    if predict.repetitions == 0 {
        return Err(PlsError::Numerical("repetitions must be positive".into()));
    }
    let n = dataset.n_obs();
    if predict.folds > n {
        return Err(PlsError::Numerical(
            "folds cannot exceed the number of observations".into(),
        ));
    }

    let mut slots = vec![usize::MAX; model.constructs.len()];
    let mut endogenous = Vec::new();
    let mut total = 0usize;
    for j in 0..model.constructs.len() {
        if model.paths.iter().any(|(_, to)| *to == j) {
            slots[j] = total;
            total += model.constructs[j].indicators.len();
            endogenous.push(j);
        }
    }
    if endogenous.is_empty() {
        return Err(PlsError::Numerical(
            "CVPAT needs at least one endogenous construct".into(),
        ));
    }
    let topo = topological_construct_order(model);
    let mut model_loss = vec![vec![0.0; n]; total];
    let mut lm_loss = vec![vec![0.0; n]; total];
    let mut ia_loss = vec![vec![0.0; n]; total];
    let mut counts = vec![0usize; n];

    let mut rng = ChaCha8Rng::seed_from_u64(predict.seed);
    check_cancel(cancel)?;
    for _ in 0..predict.repetitions {
        check_cancel(cancel)?;
        let mut indices: Vec<usize> = (0..n).collect();
        indices.shuffle(&mut rng);
        let folds: Vec<Vec<usize>> = (0..predict.folds)
            .map(|fold| {
                indices
                    .iter()
                    .enumerate()
                    .filter(|(position, _)| position % predict.folds == fold)
                    .map(|(_, &index)| index)
                    .collect()
            })
            .collect();

        for fold in 0..predict.folds {
            check_cancel(cancel)?;
            let test_indices = &folds[fold];
            let train_indices: Vec<usize> = folds
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != fold)
                .flat_map(|(_, rows)| rows.iter().copied())
                .collect();
            if test_indices.is_empty() || train_indices.is_empty() {
                continue;
            }
            let train = dataset.subset_rows_with_cancel(&train_indices, cancel)?;
            let test = dataset.subset_rows_with_cancel(test_indices, cancel)?;
            let result = match estimate_with_cancel(&train, model, options, cancel) {
                Ok(result) => result,
                Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
                Err(_) => continue,
            };
            let train_means = train.means_with_cancel(cancel)?;
            let train_sds = train.standard_deviations_with_cancel(cancel)?;

            // Per-fold benchmark betas for each endogenous target indicator.
            let mut betas_by_construct: Vec<Vec<Option<Vec<f64>>>> =
                vec![Vec::new(); model.constructs.len()];
            let mut columns_by_construct: Vec<Vec<usize>> =
                vec![Vec::new(); model.constructs.len()];
            for &j in &endogenous {
                let construct = &model.constructs[j];
                let predictors_for_construct = predictor_construct_indices(
                    &model.paths,
                    j,
                    model.constructs.len(),
                    predict.prediction_type,
                );
                let benchmark_columns: Vec<usize> = predictors_for_construct
                    .iter()
                    .flat_map(|&predecessor| model.constructs[predecessor].indicators.clone())
                    .collect();
                let predictors: Vec<Vec<f64>> = benchmark_columns
                    .iter()
                    .map(|&index| {
                        train
                            .rows
                            .iter()
                            .map(|row| row[index] - train_means[index])
                            .collect()
                    })
                    .collect();
                for &column in &construct.indicators {
                    let y: Vec<f64> = train
                        .rows
                        .iter()
                        .map(|row| row[column] - train_means[column])
                        .collect();
                    betas_by_construct[j].push(linalg::ols(&y, &predictors));
                }
                columns_by_construct[j] = benchmark_columns;
            }

            for &j in &endogenous {
                let construct = &model.constructs[j];
                let slot = slots[j];
                let benchmark_columns = &columns_by_construct[j];
                for (row, test_row) in test.rows.iter().enumerate() {
                    let original = test_indices[row];
                    let mut observed_scores = vec![0.0; model.constructs.len()];
                    for (p, pred_construct) in model.constructs.iter().enumerate() {
                        let mut weighted = 0.0;
                        for (position, &column) in pred_construct.indicators.iter().enumerate() {
                            let z = standardised_value(
                                test_row[column],
                                train_means[column],
                                train_sds[column],
                            );
                            let weight = result
                                .weights
                                .get(p)
                                .and_then(|block| block.get(position))
                                .copied()
                                .unwrap_or(0.0);
                            weighted += weight * z;
                        }
                        observed_scores[p] = weighted;
                    }
                    let mut predicted_scores = vec![0.0; model.constructs.len()];
                    for &p in &topo {
                        let direct_predecessors = predecessor_indices(&model.paths, p);
                        if direct_predecessors.is_empty() {
                            predicted_scores[p] = observed_scores[p];
                        } else {
                            predicted_scores[p] = direct_predecessors
                                .iter()
                                .map(|&predecessor| {
                                    result.path_matrix[predecessor][p]
                                        * predicted_scores[predecessor]
                                })
                                .sum();
                        }
                    }
                    let pls_hat = predicted_scores[j];
                    for (position, &column) in construct.indicators.iter().enumerate() {
                        let observed = test_row[column];
                        if !observed.is_finite() {
                            continue;
                        }
                        let predicted = train_means[column]
                            + train_sds[column] * pls_hat * result.loadings[j][position];
                        let predicted_ia = train_means[column];
                        let target_slot = slot + position;
                        model_loss[target_slot][original] += (observed - predicted).powi(2);
                        if let Some(betas) = &betas_by_construct[j][position] {
                            let benchmark = train_means[column]
                                + betas
                                    .iter()
                                    .enumerate()
                                    .map(|(slot_index, beta)| {
                                        beta * (test_row[benchmark_columns[slot_index]]
                                            - train_means[benchmark_columns[slot_index]])
                                    })
                                    .sum::<f64>();
                            lm_loss[target_slot][original] += (observed - benchmark).powi(2);
                        }
                        ia_loss[target_slot][original] += (observed - predicted_ia).powi(2);
                    }
                }
            }
            for &original in test_indices {
                counts[original] += 1;
            }
        }
    }

    let mut model_row = Vec::new();
    let mut lm_row = Vec::new();
    let mut ia_row = Vec::new();
    let mut per_model = vec![0.0; endogenous.len()];
    let mut per_lm = vec![0.0; endogenous.len()];
    let mut per_ia = vec![0.0; endogenous.len()];
    let mut rows_with_data = 0usize;
    for row in 0..n {
        if counts[row] == 0 {
            continue;
        }
        rows_with_data += 1;
        let mut model_sum = 0.0;
        let mut lm_sum = 0.0;
        let mut ia_sum = 0.0;
        for &j in &endogenous {
            let slot = slots[j];
            let len = model.constructs[j].indicators.len();
            let mut construct_model = 0.0;
            let mut construct_lm = 0.0;
            let mut construct_ia = 0.0;
            for position in 0..len {
                let value = model_loss[slot + position][row] / counts[row] as f64;
                let lm = lm_loss[slot + position][row] / counts[row] as f64;
                let ia = ia_loss[slot + position][row] / counts[row] as f64;
                construct_model += value;
                construct_lm += lm;
                construct_ia += ia;
                model_sum += value;
                lm_sum += lm;
                ia_sum += ia;
            }
            // `slots[j]` is an indicator-offset, not the construct ordinal.
            let ordinal = endogenous.iter().position(|&value| value == j).unwrap();
            per_model[ordinal] += construct_model / len as f64;
            per_lm[ordinal] += construct_lm / len as f64;
            per_ia[ordinal] += construct_ia / len as f64;
        }
        let k_total = total as f64;
        model_row.push(model_sum / k_total);
        lm_row.push(lm_sum / k_total);
        ia_row.push(ia_sum / k_total);
    }
    if rows_with_data == 0 {
        return Err(PlsError::Numerical("no observation was held out".into()));
    }

    let _ = &slots;
    let ia_benchmark = cvpat_benchmark_with_t(
        "PLS-SEM vs. Indicator average (IA)",
        &model_row,
        &ia_row,
        &endogenous,
        &per_model,
        &per_ia,
        rows_with_data,
        model,
        cancel,
    )?;
    let lm_benchmark = cvpat_benchmark_with_t(
        "PLS-SEM vs. Linear model (LM)",
        &model_row,
        &lm_row,
        &endogenous,
        &per_model,
        &per_lm,
        rows_with_data,
        model,
        cancel,
    )?;

    Ok(CvpatResult {
        folds: predict.folds,
        repetitions: predict.repetitions,
        prediction_type: predict.prediction_type,
        model_loss: lm_benchmark.model_loss,
        benchmark_loss: lm_benchmark.benchmark_loss,
        difference: lm_benchmark.difference,
        t: lm_benchmark.t,
        df: lm_benchmark.df,
        p_value: lm_benchmark.p_value,
        constructs: lm_benchmark.constructs.clone(),
        comparisons: vec![ia_benchmark, lm_benchmark],
    })
}

#[allow(clippy::too_many_arguments)]
fn cvpat_benchmark_with_t(
    benchmark: &str,
    model_row: &[f64],
    benchmark_row: &[f64],
    endogenous: &[usize],
    per_model: &[f64],
    per_bench: &[f64],
    rows_with_data: usize,
    model: &ResolvedModel,
    cancel: Option<&AtomicBool>,
) -> Result<CvpatBenchmark> {
    check_cancel(cancel)?;
    let mut differences = Vec::with_capacity(model_row.len());
    for (index, (bench, model_value)) in benchmark_row.iter().zip(model_row).enumerate() {
        if index % 4096 == 0 {
            check_cancel(cancel)?;
        }
        // SmartPLS reports average loss difference = PLS loss - benchmark loss;
        // negative values indicate the PLS model has lower loss (better).
        differences.push(model_value - bench);
    }
    let mean_difference = linalg::mean_with_cancel(&differences, cancel)?;
    let sd_difference = linalg::sd_with_cancel(&differences, cancel)?;
    let (t, p_value) = if sd_difference > 0.0 {
        let t = mean_difference / (sd_difference / (differences.len() as f64).sqrt());
        match StudentsT::new(0.0, 1.0, (differences.len() - 1) as f64) {
            Ok(distribution) => (t, distribution.cdf(t)),
            Err(_) => (t, f64::NAN),
        }
    } else {
        (0.0, 0.5)
    };
    let constructs = endogenous
        .iter()
        .enumerate()
        .map(|(index, &j)| {
            let model_value = per_model[index] / rows_with_data as f64;
            let bench_value = per_bench[index] / rows_with_data as f64;
            CvpatConstruct {
                construct: model.constructs[j].name.clone(),
                model_loss: model_value,
                benchmark_loss: bench_value,
                difference: model_value - bench_value,
            }
        })
        .collect();
    let mut model_sum = 0.0;
    let mut benchmark_sum = 0.0;
    for (index, (&model_value, &bench_value)) in model_row.iter().zip(benchmark_row).enumerate() {
        if index % 4096 == 0 {
            check_cancel(cancel)?;
        }
        model_sum += model_value;
        benchmark_sum += bench_value;
    }
    Ok(CvpatBenchmark {
        benchmark: benchmark.to_string(),
        model_loss: model_sum / model_row.len() as f64,
        benchmark_loss: benchmark_sum / benchmark_row.len() as f64,
        difference: mean_difference,
        t,
        df: differences.len().saturating_sub(1),
        p_value,
        constructs,
    })
}

/// Out-of-sample PLS loss of every observation (average over all indicators
/// of endogenous constructs), used for model comparison.
fn cvpat_row_losses(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    predict: &PredictOptions,
    cancel: Option<&AtomicBool>,
) -> Result<(Vec<f64>, Vec<usize>, usize)> {
    check_cancel(cancel)?;
    if predict.folds < 2 {
        return Err(PlsError::Numerical("folds must be at least 2".into()));
    }
    if predict.repetitions == 0 {
        return Err(PlsError::Numerical("repetitions must be positive".into()));
    }
    let n = dataset.n_obs();
    if predict.folds > n {
        return Err(PlsError::Numerical(
            "folds cannot exceed the number of observations".into(),
        ));
    }
    let mut slots = vec![usize::MAX; model.constructs.len()];
    let mut endogenous = Vec::new();
    let mut total = 0usize;
    for j in 0..model.constructs.len() {
        if model.paths.iter().any(|(_, to)| *to == j) {
            slots[j] = total;
            total += model.constructs[j].indicators.len();
            endogenous.push(j);
        }
    }
    if endogenous.is_empty() {
        return Err(PlsError::Numerical(
            "CVPAT model comparison needs at least one endogenous construct".into(),
        ));
    }
    let topo = topological_construct_order(model);
    let mut model_loss = vec![vec![0.0; n]; total];
    let mut counts = vec![0usize; n];
    let mut rng = ChaCha8Rng::seed_from_u64(predict.seed);
    for _ in 0..predict.repetitions {
        check_cancel(cancel)?;
        let mut indices: Vec<usize> = (0..n).collect();
        indices.shuffle(&mut rng);
        let folds: Vec<Vec<usize>> = (0..predict.folds)
            .map(|fold| {
                indices
                    .iter()
                    .enumerate()
                    .filter(|(position, _)| position % predict.folds == fold)
                    .map(|(_, &index)| index)
                    .collect()
            })
            .collect();
        for fold in 0..predict.folds {
            check_cancel(cancel)?;
            let test_indices = &folds[fold];
            let train_indices: Vec<usize> = folds
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != fold)
                .flat_map(|(_, rows)| rows.iter().copied())
                .collect();
            if test_indices.is_empty() || train_indices.is_empty() {
                continue;
            }
            let train = dataset.subset_rows_with_cancel(&train_indices, cancel)?;
            let test = dataset.subset_rows_with_cancel(test_indices, cancel)?;
            let result = match estimate_with_cancel(&train, model, options, cancel) {
                Ok(result) => result,
                Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
                Err(_) => continue,
            };
            let train_means = train.means_with_cancel(cancel)?;
            let train_sds = train.standard_deviations_with_cancel(cancel)?;
            for (row, test_row) in test.rows.iter().enumerate() {
                let original = test_indices[row];
                let mut observed_scores = vec![0.0; model.constructs.len()];
                for (p, construct) in model.constructs.iter().enumerate() {
                    let mut weighted = 0.0;
                    for (position, &column) in construct.indicators.iter().enumerate() {
                        let z = standardised_value(
                            test_row[column],
                            train_means[column],
                            train_sds[column],
                        );
                        let weight = result
                            .weights
                            .get(p)
                            .and_then(|block| block.get(position))
                            .copied()
                            .unwrap_or(0.0);
                        weighted += weight * z;
                    }
                    observed_scores[p] = weighted;
                }
                let mut predicted_scores = vec![0.0; model.constructs.len()];
                for &p in &topo {
                    let direct_predecessors = predecessor_indices(&model.paths, p);
                    if direct_predecessors.is_empty() {
                        predicted_scores[p] = observed_scores[p];
                    } else {
                        predicted_scores[p] = direct_predecessors
                            .iter()
                            .map(|&predecessor| {
                                result.path_matrix[predecessor][p] * predicted_scores[predecessor]
                            })
                            .sum();
                    }
                }
                for &j in &endogenous {
                    let construct = &model.constructs[j];
                    let slot = slots[j];
                    let pls_hat = predicted_scores[j];
                    for (position, &column) in construct.indicators.iter().enumerate() {
                        let observed = test_row[column];
                        if !observed.is_finite() || !pls_hat.is_finite() {
                            continue;
                        }
                        let predicted = train_means[column]
                            + train_sds[column] * pls_hat * result.loadings[j][position];
                        model_loss[slot + position][original] += (observed - predicted).powi(2);
                    }
                }
                counts[original] += 1;
            }
        }
    }
    let mut rows = Vec::new();
    let mut losses = Vec::new();
    for row in 0..n {
        if counts[row] == 0 {
            continue;
        }
        let mut sum = 0.0;
        for slot in 0..total {
            sum += model_loss[slot][row] / counts[row] as f64;
        }
        rows.push(row);
        losses.push(sum / total as f64);
    }
    if rows.is_empty() {
        return Err(PlsError::Numerical("no observation was held out".into()));
    }
    Ok((losses, rows, total))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CvpatComparison {
    pub model_a_loss: f64,
    pub model_b_loss: f64,
    /// Mean paired loss difference (model A minus model B); negative means A
    /// predicts better.
    pub difference: f64,
    pub t: f64,
    pub df: usize,
    /// Two-sided p-value of the paired t-test on observation-level losses.
    pub p_value: f64,
    pub aic_a: f64,
    pub aic_b: f64,
    pub bic_a: f64,
    pub bic_b: f64,
    pub akaike_weight_a: f64,
    pub akaike_weight_b: f64,
    pub preferred_cvpat: String,
    pub preferred_aic: String,
    pub preferred_bic: String,
    pub indicators_a: usize,
    pub indicators_b: usize,
    pub n: usize,
    pub folds: usize,
    pub repetitions: usize,
}

/// CVPAT-based comparison of two competing models, complemented by Gaussian
/// likelihood AIC/BIC approximations and Akaike weights.
pub fn cvpat_compare(
    dataset: &Dataset,
    model_a: &ResolvedModel,
    model_b: &ResolvedModel,
    options: &PlsOptions,
    predict: &PredictOptions,
) -> Result<CvpatComparison> {
    cvpat_compare_with_cancel(dataset, model_a, model_b, options, predict, None)
}

pub fn cvpat_compare_with_cancel(
    dataset: &Dataset,
    model_a: &ResolvedModel,
    model_b: &ResolvedModel,
    options: &PlsOptions,
    predict: &PredictOptions,
    cancel: Option<&AtomicBool>,
) -> Result<CvpatComparison> {
    check_cancel(cancel)?;
    let (losses_a, rows_a, indicators_a) =
        cvpat_row_losses(dataset, model_a, options, predict, cancel)?;
    let (losses_b, rows_b, indicators_b) =
        cvpat_row_losses(dataset, model_b, options, predict, cancel)?;
    let n = dataset.n_obs();
    let mut lookup_b: Vec<Option<f64>> = vec![None; n];
    for (slot, &row) in rows_b.iter().enumerate() {
        lookup_b[row] = Some(losses_b[slot]);
    }
    let mut paired_a = Vec::new();
    let mut paired_b = Vec::new();
    for (slot, &row) in rows_a.iter().enumerate() {
        if let Some(value) = lookup_b[row] {
            paired_a.push(losses_a[slot]);
            paired_b.push(value);
        }
    }
    if paired_a.len() < 2 {
        return Err(PlsError::Numerical(
            "not enough paired observations for CVPAT model comparison".into(),
        ));
    }
    let differences: Vec<f64> = paired_a.iter().zip(&paired_b).map(|(a, b)| a - b).collect();
    let mean_difference = linalg::mean_with_cancel(&differences, cancel)?;
    let sd_difference = linalg::sd_with_cancel(&differences, cancel)?;
    let sample_count = differences.len();
    let (t, p_value) = if sd_difference > 0.0 {
        let t = mean_difference / (sd_difference / (sample_count as f64).sqrt());
        let distribution = StudentsT::new(0.0, 1.0, (sample_count - 1) as f64)
            .map_err(|error| PlsError::Numerical(format!("student t: {error}")))?;
        (t, 2.0 * (1.0 - distribution.cdf(t.abs())))
    } else {
        (0.0, 1.0)
    };
    let model_a_loss = linalg::mean_with_cancel(&paired_a, cancel)?;
    let model_b_loss = linalg::mean_with_cancel(&paired_b, cancel)?;
    // Gaussian log-likelihood proxy for the squared-error losses.
    let log_likelihood = |loss: f64| -> f64 {
        let safe = loss.max(1e-12);
        -0.5 * sample_count as f64 * ((2.0 * std::f64::consts::PI).ln() + safe.ln() + 1.0)
    };
    let nf = sample_count as f64;
    let aic_a = -2.0 * log_likelihood(model_a_loss) + 2.0 * indicators_a as f64;
    let aic_b = -2.0 * log_likelihood(model_b_loss) + 2.0 * indicators_b as f64;
    let bic_a = -2.0 * log_likelihood(model_a_loss) + indicators_a as f64 * nf.ln();
    let bic_b = -2.0 * log_likelihood(model_b_loss) + indicators_b as f64 * nf.ln();
    let min_aic = aic_a.min(aic_b);
    let weight_a_raw = (-0.5 * (aic_a - min_aic)).exp();
    let weight_b_raw = (-0.5 * (aic_b - min_aic)).exp();
    let weight_sum = weight_a_raw + weight_b_raw;
    let akaike_weight_a = weight_a_raw / weight_sum;
    let akaike_weight_b = weight_b_raw / weight_sum;
    let preferred_cvpat = if mean_difference <= 0.0 { "A" } else { "B" };
    let preferred_aic = if aic_a <= aic_b { "A" } else { "B" };
    let preferred_bic = if bic_a <= bic_b { "A" } else { "B" };
    Ok(CvpatComparison {
        model_a_loss,
        model_b_loss,
        difference: mean_difference,
        t,
        df: sample_count - 1,
        p_value,
        aic_a,
        aic_b,
        bic_a,
        bic_b,
        akaike_weight_a,
        akaike_weight_b,
        preferred_cvpat: preferred_cvpat.to_string(),
        preferred_aic: preferred_aic.to_string(),
        preferred_bic: preferred_bic.to_string(),
        indicators_a,
        indicators_b,
        n: sample_count,
        folds: predict.folds,
        repetitions: predict.repetitions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithm::estimate;
    use crate::model::{ConstructSpec, Mode, ModelSpec, PathSpec};

    fn synthetic() -> (Dataset, ModelSpec) {
        let n = 120usize;
        let mut rows = Vec::new();
        let mut state = 987654321u64;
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
        let dataset = Dataset::new((0..9).map(|i| format!("x{i}")).collect(), rows).unwrap();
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
    fn bootstrap_defaults_and_interval_methods_match_smartpls() {
        let defaults = BootstrapOptions::default();
        assert_eq!(defaults.samples, 10_000);
        assert_eq!(defaults.effective_method(), ConfidenceMethod::Percentile);
        assert!(defaults.two_sided);
        let legacy = BootstrapOptions {
            bias_corrected: true,
            confidence_method: ConfidenceMethod::Percentile,
            ..Default::default()
        };
        assert_eq!(legacy.effective_method(), ConfidenceMethod::BiasCorrected);
        assert_eq!(ConfidenceMethod::parse("bca"), Some(ConfidenceMethod::Bca));
        assert_eq!(
            ConfidenceMethod::parse("studentized"),
            Some(ConfidenceMethod::Studentized)
        );
        assert_eq!(
            ConfidenceMethod::parse("percentile"),
            Some(ConfidenceMethod::Percentile)
        );
    }

    #[test]
    fn bootstrap_bca_and_studentized_methods_produce_ordered_intervals() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        for method in [ConfidenceMethod::Bca, ConfidenceMethod::Studentized] {
            let result = bootstrap(
                &dataset,
                &model,
                &PlsOptions::default(),
                &BootstrapOptions {
                    samples: 12,
                    seed: 11,
                    confidence_method: method,
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(result.confidence_method, method);
            assert!(
                result
                    .paths
                    .iter()
                    .all(|path| path.direct.ci_low.is_finite()
                        && path.direct.ci_high.is_finite()
                        && path.direct.ci_low <= path.direct.ci_high)
            );
        }
    }

    #[test]
    fn bootstrap_reports_finite_intervals() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let result = bootstrap(
            &dataset,
            &model,
            &PlsOptions::default(),
            &BootstrapOptions {
                samples: 30,
                seed: 7,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(result.successful, 30);
        assert!(result.paths.iter().all(|path| path.direct.se.is_finite()));
        assert!(
            result
                .paths
                .iter()
                .all(|path| path.direct.ci_low <= path.direct.ci_high)
        );
    }

    #[test]
    fn blindfold_returns_reasonable_q2() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let result = blindfold(
            &dataset,
            &model,
            &PlsOptions::default(),
            &BlindfoldOptions {
                omission_distance: 5,
            },
        )
        .unwrap();
        assert_eq!(result.constructs.len(), 3);
        assert!(
            result
                .constructs
                .iter()
                .all(|construct| construct.q2.is_finite())
        );
    }

    #[test]
    fn predict_returns_finite_errors() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let result = plspredict(
            &dataset,
            &model,
            &PlsOptions::default(),
            &PredictOptions {
                folds: 4,
                repetitions: 1,
                seed: 3,
                prediction_type: PredictionType::EarliestAntecedents,
            },
        )
        .unwrap();
        assert!(
            result
                .indicators
                .iter()
                .all(|indicator| indicator.rmse.is_finite())
        );
        assert!(
            result
                .indicators
                .iter()
                .all(|indicator| indicator.mae >= 0.0)
        );
    }

    #[test]
    fn cvpat_reports_finite_losses() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let result = cvpat(
            &dataset,
            &model,
            &PlsOptions::default(),
            &PredictOptions {
                folds: 4,
                repetitions: 1,
                seed: 5,
                prediction_type: PredictionType::EarliestAntecedents,
            },
        )
        .unwrap();
        assert!(result.model_loss > 0.0);
        assert!(result.benchmark_loss > 0.0);
        assert!((0.0..=1.0).contains(&result.p_value));
        assert_eq!(result.constructs.len(), 2);
        assert_eq!(result.comparisons.len(), 2);
        assert!(
            result.comparisons[0]
                .benchmark
                .contains("Indicator average (IA)")
        );
        assert!(
            result.comparisons[1]
                .benchmark
                .contains("Linear model (LM)")
        );
        assert!(
            result
                .comparisons
                .iter()
                .all(|comparison| comparison.model_loss.is_finite()
                    && comparison.benchmark_loss.is_finite()
                    && comparison.p_value.is_finite()
                    && comparison.constructs.len() == 2)
        );
        // SmartPLS convention: average loss difference = PLS loss - benchmark
        // loss, so a lower-loss model has a negative difference and t.
        for comparison in &result.comparisons {
            assert!(
                (comparison.difference - (comparison.model_loss - comparison.benchmark_loss)).abs()
                    < 1e-12
            );
            for construct in &comparison.constructs {
                assert!(
                    (construct.difference - (construct.model_loss - construct.benchmark_loss))
                        .abs()
                        < 1e-12
                );
            }
            if comparison.difference < 0.0 {
                assert!(comparison.t < 0.0);
            } else if comparison.difference > 0.0 {
                assert!(comparison.t > 0.0);
            }
        }
        assert!((result.difference - (result.model_loss - result.benchmark_loss)).abs() < 1e-12);
    }

    #[test]
    fn cvpat_losses_match_plspredict_recursive_indicator_mse() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let predict = PredictOptions {
            folds: 4,
            repetitions: 2,
            seed: 9,
            prediction_type: PredictionType::EarliestAntecedents,
        };
        let pred = plspredict(&dataset, &model, &PlsOptions::default(), &predict).unwrap();
        let cv = cvpat(&dataset, &model, &PlsOptions::default(), &predict).unwrap();
        let overall_mse = pred
            .indicators
            .iter()
            .map(|indicator| indicator.rmse * indicator.rmse)
            .sum::<f64>()
            / pred.indicators.len() as f64;
        assert!(
            (cv.model_loss - overall_mse).abs() < 1e-9,
            "cvpat {} vs predict {}",
            cv.model_loss,
            overall_mse
        );
        for construct in &cv.comparisons[0].constructs {
            let values: Vec<f64> = pred
                .indicators
                .iter()
                .filter(|indicator| indicator.construct == construct.construct)
                .map(|indicator| indicator.rmse * indicator.rmse)
                .collect();
            let mean = values.iter().sum::<f64>() / values.len() as f64;
            assert!(
                (construct.model_loss - mean).abs() < 1e-9,
                "{}: cvpat {} vs predict {}",
                construct.construct,
                construct.model_loss,
                mean
            );
        }
    }

    #[test]
    fn predict_reports_lv_ia_observations_and_errors() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let result = plspredict(
            &dataset,
            &model,
            &PlsOptions::default(),
            &PredictOptions {
                folds: 4,
                repetitions: 1,
                seed: 7,
                prediction_type: PredictionType::EarliestAntecedents,
            },
        )
        .unwrap();
        assert_eq!(result.lv_summary.len(), 2);
        assert!(result.lv_summary.iter().all(|lv| lv.rmse.is_finite()
            && lv.mae >= 0.0
            && lv.q2_predict.is_finite()
            && lv.lm_rmse.is_finite()
            && lv.ia_rmse.is_finite()));
        assert!(
            result
                .indicators
                .iter()
                .all(|indicator| indicator.ia_rmse.is_finite() && indicator.ia_mae >= 0.0)
        );
        // 2 endogenous constructs x 3 indicators x 200 observations.
        assert_eq!(result.observations.len(), 6 * dataset.n_obs());
        assert_eq!(result.lv_observations.len(), 2 * dataset.n_obs());
        let first = &result.observations[0];
        assert!((first.error - (first.observed - first.predicted)).abs() < 1e-9);
        assert!(first.lm_error.is_finite() && first.ia_error.is_finite());
    }

    #[test]
    fn prediction_type_earliest_antecedents_differs_from_direct_on_chain_benchmark() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let k = model.constructs.len();
        assert_eq!(
            predictor_construct_indices(&model.paths, 1, k, PredictionType::EarliestAntecedents),
            vec![0]
        );
        let mut direct_y =
            predictor_construct_indices(&model.paths, 2, k, PredictionType::DirectAntecedents);
        direct_y.sort_unstable();
        assert_eq!(direct_y, vec![0, 1]);
        // Earliest antecedents of Y are the root X only (M has an incoming path).
        assert_eq!(
            predictor_construct_indices(&model.paths, 2, k, PredictionType::EarliestAntecedents),
            vec![0]
        );
        let options = |prediction_type| PredictOptions {
            folds: 4,
            repetitions: 1,
            seed: 9,
            prediction_type,
        };
        let earliest = plspredict(
            &dataset,
            &model,
            &PlsOptions::default(),
            &options(PredictionType::EarliestAntecedents),
        )
        .unwrap();
        let direct = plspredict(
            &dataset,
            &model,
            &PlsOptions::default(),
            &options(PredictionType::DirectAntecedents),
        )
        .unwrap();
        assert_eq!(
            earliest.prediction_type,
            PredictionType::EarliestAntecedents
        );
        assert_eq!(direct.prediction_type, PredictionType::DirectAntecedents);
        for (early, dir) in earliest.indicators.iter().zip(&direct.indicators) {
            assert_eq!(early.indicator, dir.indicator);
            assert!((early.rmse - dir.rmse).abs() < 1e-9);
            assert!((early.mae - dir.mae).abs() < 1e-9);
            assert!((early.q2_predict - dir.q2_predict).abs() < 1e-9);
            if early.construct == "Y" {
                assert!(
                    (early.lm_rmse - dir.lm_rmse).abs() > 1e-6,
                    "LM benchmark for the chain outcome must use earliest vs direct antecedents"
                );
            } else {
                assert!((early.lm_rmse - dir.lm_rmse).abs() < 1e-9);
            }
        }
        let cv_earliest = cvpat(
            &dataset,
            &model,
            &PlsOptions::default(),
            &options(PredictionType::EarliestAntecedents),
        )
        .unwrap();
        let cv_direct = cvpat(
            &dataset,
            &model,
            &PlsOptions::default(),
            &options(PredictionType::DirectAntecedents),
        )
        .unwrap();
        assert_eq!(
            cv_earliest.comparisons[0].benchmark_loss,
            cv_direct.comparisons[0].benchmark_loss
        );
        assert!((cv_earliest.model_loss - cv_direct.model_loss).abs() < 1e-9);
        assert_ne!(
            cv_earliest.comparisons[1].benchmark_loss,
            cv_direct.comparisons[1].benchmark_loss
        );
        assert!(
            (cv_earliest.comparisons[1].constructs[1].benchmark_loss
                - cv_direct.comparisons[1].constructs[1].benchmark_loss)
                .abs()
                > 0.0
        );
    }

    #[test]
    fn predict_reports_mape_and_ia_training_mean_benchmark() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let result = plspredict(
            &dataset,
            &model,
            &PlsOptions::default(),
            &PredictOptions {
                folds: 4,
                repetitions: 2,
                seed: 17,
                prediction_type: PredictionType::EarliestAntecedents,
            },
        )
        .unwrap();
        for indicator in &result.indicators {
            assert!(indicator.mape.is_finite() && indicator.mape >= 0.0);
            assert!(indicator.lm_mape.is_finite() && indicator.lm_mape >= 0.0);
            assert!(indicator.ia_mape.is_finite() && indicator.ia_mape >= 0.0);
            // IA predicts the training-sample mean, so SSE_IA = SSO and
            // Q2predict = 1 - SSE_PLS / SSE_IA = 1 - RMSE² / IA_RMSE².
            let identity = 1.0 - indicator.rmse.powi(2) / indicator.ia_rmse.powi(2);
            assert!((indicator.q2_predict - identity).abs() < 1e-9);
        }
        for observation in &result.observations {
            assert!(observation.ia_predicted.is_finite());
            assert!(
                (observation.ia_error - (observation.observed - observation.ia_predicted)).abs()
                    < 1e-9
            );
        }
    }

    #[test]
    fn bootstrap_reports_intercepts_f2_and_both_interval_views() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let original = estimate(&dataset, &model, &PlsOptions::default()).unwrap();
        let options = BootstrapOptions {
            samples: 80,
            seed: 11,
            level: 0.95,
            ..BootstrapOptions::default()
        };
        let result = bootstrap(&dataset, &model, &PlsOptions::default(), &options).unwrap();
        assert_eq!(result.intercepts.len(), 9);
        assert_eq!(result.f2.len(), original.f2.len());
        assert!(
            result
                .f2
                .iter()
                .any(|effect| effect.from == "X" && effect.to == "Y")
        );
        assert!(result.intercepts.iter().all(|intercept| {
            intercept.summary.estimate.is_finite()
                && intercept.summary.se >= 0.0
                && intercept.summary.percentile_low <= intercept.summary.percentile_high
                && intercept.summary.bias_corrected_low <= intercept.summary.bias_corrected_high
        }));
        assert!(result.f2.iter().all(|effect| {
            effect.summary.estimate.is_finite()
                && effect.summary.percentile_low <= effect.summary.percentile_high
                && effect.summary.bias_corrected_low <= effect.summary.bias_corrected_high
        }));
    }

    #[test]
    fn cooperative_cancel_stops_resampling_analyses_mid_iteration() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let cancelled = AtomicBool::new(true);
        let options = BootstrapOptions {
            samples: 500,
            seed: 1,
            ..BootstrapOptions::default()
        };
        let result = bootstrap_with_cancel(
            &dataset,
            &model,
            &PlsOptions::default(),
            &options,
            Some(&cancelled),
        );
        assert!(matches!(result, Err(PlsError::Cancelled)));
        let blindfold_result = blindfold_with_cancel(
            &dataset,
            &model,
            &PlsOptions::default(),
            &BlindfoldOptions {
                omission_distance: 4,
            },
            Some(&cancelled),
        );
        assert!(matches!(blindfold_result, Err(PlsError::Cancelled)));
        let predict_result = plspredict_with_cancel(
            &dataset,
            &model,
            &PlsOptions::default(),
            &PredictOptions {
                folds: 4,
                repetitions: 5,
                seed: 1,
                prediction_type: PredictionType::EarliestAntecedents,
            },
            Some(&cancelled),
        );
        assert!(matches!(predict_result, Err(PlsError::Cancelled)));
        let cvpat_result = cvpat_with_cancel(
            &dataset,
            &model,
            &PlsOptions::default(),
            &PredictOptions {
                folds: 4,
                repetitions: 5,
                seed: 1,
                prediction_type: PredictionType::EarliestAntecedents,
            },
            Some(&cancelled),
        );
        assert!(matches!(cvpat_result, Err(PlsError::Cancelled)));
        // Not cancelled -> normal result.
        let active = AtomicBool::new(false);
        let ok = bootstrap_with_cancel(
            &dataset,
            &model,
            &PlsOptions::default(),
            &BootstrapOptions {
                samples: 3,
                seed: 1,
                ..BootstrapOptions::default()
            },
            Some(&active),
        );
        assert!(ok.is_ok());
    }

    #[test]
    fn bootstrap_moderation_reports_conditional_slopes() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let options = BootstrapOptions {
            samples: 40,
            seed: 13,
            level: 0.95,
            ..BootstrapOptions::default()
        };
        let interaction = crate::moderation::InteractionSpec {
            from: 0,
            moderator: 1,
            to: 2,
        };
        let result = bootstrap_moderation(
            &dataset,
            &model,
            &PlsOptions::default(),
            &options,
            &interaction,
        )
        .unwrap();
        assert!(result.interaction.is_some());
        assert_eq!(result.conditional_effects.len(), 3);
        assert!(
            result
                .conditional_effects
                .iter()
                .all(|effect| effect.summary.estimate.is_finite()
                    && effect.summary.percentile_low <= effect.summary.percentile_high)
        );
        let values: Vec<f64> = result
            .conditional_effects
            .iter()
            .map(|effect| effect.moderator_value)
            .collect();
        assert_eq!(values, vec![-1.0, 0.0, 1.0]);
    }

    #[test]
    fn cancellable_summarize_matches_wrappers_and_propagates_cancel() {
        let samples: Vec<f64> = (0..6000)
            .map(|index| {
                let x = index as f64;
                (x * 0.0007).sin() * 0.25 + 0.3 + x * 1e-5
            })
            .collect();
        let jackknife: Vec<f64> = samples.iter().rev().take(120).copied().collect();
        let original = 0.31;

        assert_eq!(
            summarize_with_cancel(original, &samples, 0.95, false, None).unwrap(),
            summarize(original, &samples, 0.95, false)
        );
        assert_eq!(
            summarize_with_cancel(original, &samples, 0.95, true, None).unwrap(),
            summarize(original, &samples, 0.95, true)
        );
        assert_eq!(
            summarize_with_cancel(original, &samples, 0.90, true, None).unwrap(),
            summarize(original, &samples, 0.90, true)
        );
        for method in [
            ConfidenceMethod::Percentile,
            ConfidenceMethod::BiasCorrected,
            ConfidenceMethod::Bca,
            ConfidenceMethod::Studentized,
        ] {
            for two_sided in [true, false] {
                let legacy = summarize_method(
                    original,
                    &samples,
                    0.95,
                    method,
                    Some(&jackknife),
                    two_sided,
                );
                let cancellable = summarize_method_with_cancel(
                    original,
                    &samples,
                    0.95,
                    method,
                    Some(&jackknife),
                    two_sided,
                    None,
                )
                .unwrap();
                assert_eq!(cancellable, legacy);
            }
        }
        assert_eq!(
            jackknife_moments_with_cancel(&jackknife, original, None).unwrap(),
            jackknife_moments(&jackknife, original)
        );

        let cancel = AtomicBool::new(true);
        assert!(matches!(
            summarize_with_cancel(original, &samples, 0.95, false, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            summarize_method_with_cancel(
                original,
                &samples,
                0.95,
                ConfidenceMethod::Bca,
                Some(&jackknife),
                true,
                Some(&cancel),
            ),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            jackknife_moments_with_cancel(&jackknife, original, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        let active = AtomicBool::new(false);
        assert_eq!(
            summarize_with_cancel(original, &samples, 0.95, false, Some(&active)).unwrap(),
            summarize(original, &samples, 0.95, false)
        );
    }
}
