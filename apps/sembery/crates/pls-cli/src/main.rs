mod report;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use pls_core::Dataset;
use pls_core::advanced::{
    MgaOptions, NcaCeiling, NcaOptions, ipma_with_indicator_scales_with_cancel,
    ipma_with_scales_with_cancel, linear_regression_with_cancel, mga_with_cancel, nca_with_cancel,
    plsc_with_cancel,
};
use pls_core::algorithm::{PlsResult, estimate_with_cancel};
use pls_core::cbsem::{
    CbSemMgaOptions, CbSemOptions, cb_sem_bootstrap_with_cancel, cb_sem_mga_with_cancel,
    cb_sem_with_cancel,
};
use pls_core::copula::{gaussian_copula_pls_with_cancel, gaussian_copula_regression_with_cancel};
use pls_core::cta::{CtaOptions, cta_pls_with_cancel};
use pls_core::fimix::{FimixOptions, fimix_select_with_cancel, fimix_with_cancel};
use pls_core::gsca::{GscaOptions, gsca_bootstrap_with_cancel, gsca_with_cancel};
use pls_core::logistic::{LogisticOptions, logistic_regression_with_cancel};
use pls_core::micom::{MicomOptions, micom_with_cancel};
use pls_core::model::{ModelSpec, ResolvedModel};
use pls_core::moderation::{InteractionSpec, moderation_with_cancel};
use pls_core::ordpls::{ordpls_bootstrap_with_cancel, ordpls_with_cancel};
use pls_core::partials::{
    mediation_with_cancel, mga_bootstrap_with_cancel, plsc_bootstrap_with_cancel,
};
use pls_core::pca::pca_with_cancel;
use pls_core::pos::{PosCriterion, PosInitialSeparation, PosOptions, pls_pos_with_cancel};
use pls_core::power::{PowerOptions, minimum_sample_size_with_cancel};
use pls_core::process::{
    DataMetric, ProcessOptions, process_analysis_with_cancel, regression_bootstrap_with_cancel,
};
use pls_core::resample::{
    BlindfoldOptions, BootstrapOptions, ConfidenceMethod, PredictOptions, PredictionType,
    blindfold_with_cancel, bootstrap_with_cancel, cvpat_compare_with_cancel, cvpat_with_cancel,
    plspredict_with_cancel,
};
use pls_core::weighted::weighted_pls_by_column_with_cancel;
use pls_io::Project;
use serde::Serialize;

#[derive(Parser)]
#[command(
    name = "sembery",
    version,
    about = "PLS-SEM analysis from the command line"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    /// Create this file (or directory) to cooperatively cancel the running analysis
    #[arg(long, global = true, value_name = "PATH")]
    cancel_file: Option<PathBuf>,
    /// Deterministic cancellation hook: request cancellation after this many milliseconds
    #[arg(long, global = true, value_name = "MS")]
    cancel_after_ms: Option<u64>,
}

/// Cooperative cancellation flag for every CLI analysis. Ctrl-C / SIGINT, the
/// optional `--cancel-file` watcher and the `--cancel-after-ms` hook set it.
static CANCEL_REQUESTED: AtomicBool = AtomicBool::new(false);

fn cancel_flag() -> Option<&'static AtomicBool> {
    Some(&CANCEL_REQUESTED)
}

fn request_cancel() {
    CANCEL_REQUESTED.store(true, Ordering::SeqCst);
}

#[cfg(windows)]
fn install_cancel_handler() {
    use windows_sys::Win32::System::Console::{
        CTRL_BREAK_EVENT, CTRL_C_EVENT, SetConsoleCtrlHandler,
    };
    unsafe extern "system" fn handler(ctrl_type: u32) -> i32 {
        if ctrl_type == CTRL_C_EVENT || ctrl_type == CTRL_BREAK_EVENT {
            request_cancel();
            1
        } else {
            0
        }
    }
    unsafe {
        SetConsoleCtrlHandler(Some(handler), 1);
    }
}

#[cfg(unix)]
extern "C" fn handle_signal(_signal: libc::c_int) {
    request_cancel();
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn install_cancel_handler() {
    let handler = handle_signal as extern "C" fn(libc::c_int);
    unsafe {
        libc::signal(libc::SIGINT, handler as usize as libc::sighandler_t);
        libc::signal(libc::SIGTERM, handler as usize as libc::sighandler_t);
    }
}

#[cfg(all(unix, not(any(target_os = "linux", target_os = "android"))))]
fn install_cancel_handler() {
    unsafe {
        libc::signal(libc::SIGINT, Some(handle_signal));
        libc::signal(libc::SIGTERM, Some(handle_signal));
    }
}

#[cfg(not(any(windows, unix)))]
fn install_cancel_handler() {}

fn start_cancellation(cancel_file: Option<PathBuf>, cancel_after_ms: Option<u64>) {
    install_cancel_handler();
    if let Some(path) = cancel_file {
        std::thread::spawn(move || {
            while !CANCEL_REQUESTED.load(Ordering::Relaxed) {
                if path.exists() {
                    request_cancel();
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        });
    }
    if let Some(milliseconds) = cancel_after_ms {
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(milliseconds));
            request_cancel();
        });
    }
}

#[derive(Subcommand)]
enum Command {
    /// Estimate the PLS model and write results.json
    Run {
        #[arg(long)]
        project: PathBuf,
        /// Missing-score strategy for pairwise data: zero-filled (default) or available-case
        #[arg(long)]
        pairwise_scores: Option<String>,
    },
    /// Bootstrap path coefficients, indirect effects, weights, loadings, reliability and R2
    Bootstrap {
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = 10000)]
        samples: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value_t = 0.95)]
        level: f64,
        /// Confidence interval method: percentile, bias-corrected, bca, studentized
        #[arg(long, default_value = "percentile")]
        confidence_method: String,
        /// Perform a one-sided significance test instead of two-sided
        #[arg(long, default_value_t = false)]
        one_sided: bool,
        /// Optional two-stage moderation conditional effects: predictor construct
        #[arg(long)]
        conditional_from: Option<String>,
        /// Optional two-stage moderation conditional effects: moderator construct
        #[arg(long)]
        conditional_moderator: Option<String>,
        /// Optional two-stage moderation conditional effects: dependent construct
        #[arg(long)]
        conditional_to: Option<String>,
    },
    /// Blindfolding Q2 (communality and redundancy)
    Blindfold {
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = 7)]
        distance: usize,
    },
    /// PLSpredict cross-validation
    Predict {
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = 10)]
        folds: usize,
        #[arg(long, default_value_t = 10)]
        repetitions: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        /// Benchmark predictor set: earliest (default) or direct antecedents
        #[arg(long, default_value = "earliest")]
        prediction_type: String,
    },
    /// Importance-performance map analysis
    Ipma {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        target: String,
        /// Theoretical minimum of the indicator scale (use with --scale-max)
        #[arg(long)]
        scale_min: Option<f64>,
        /// Theoretical maximum of the indicator scale (use with --scale-min)
        #[arg(long)]
        scale_max: Option<f64>,
    },
    /// Multigroup analysis (parametric + permutation; optional bootstrap MGA)
    Mga {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        group: String,
        /// Optional named data group set from the project (overrides --group column)
        #[arg(long)]
        group_set: Option<String>,
        #[arg(long)]
        a: f64,
        #[arg(long)]
        b: f64,
        #[arg(long, default_value_t = 1000)]
        permutations: usize,
        /// Additional bootstrap MGA with this many samples (0 disables)
        #[arg(long, default_value_t = 0)]
        bootstrap: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Consistent PLS (optional PLSc bootstrap)
    Plsc {
        #[arg(long)]
        project: PathBuf,
        /// Additional PLSc bootstrap samples (0 disables)
        #[arg(long, default_value_t = 0)]
        bootstrap: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Necessary condition analysis (ceiling: ce-fdh, cr-fdh or cr-lp)
    Nca {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        cause: String,
        #[arg(long)]
        outcome: String,
        #[arg(long, default_value_t = 5000)]
        permutations: usize,
        #[arg(long, default_value = "ce-fdh")]
        ceiling: String,
        /// Numerical ceiling-search resolution (legacy Sembery option)
        #[arg(long, default_value_t = 100)]
        steps: usize,
        /// Number of steps for the bottleneck table (SmartPLS default 10)
        #[arg(long, default_value_t = 10)]
        bottleneck_steps: usize,
    },
    /// Linear regression with an intercept (optional bootstrap)
    Regression {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        outcome: String,
        predictors: Vec<String>,
        /// Additional bootstrap samples for regression coefficients (0 disables)
        #[arg(long, default_value_t = 0)]
        bootstrap: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Cross-validated predictive ability test
    Cvpat {
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = 10)]
        folds: usize,
        #[arg(long, default_value_t = 10)]
        repetitions: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        /// Benchmark predictor set: earliest (default) or direct antecedents
        #[arg(long, default_value = "earliest")]
        prediction_type: String,
    },
    /// CVPAT model comparison (with BIC and Akaike weights)
    CvpCompare {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        other: PathBuf,
        #[arg(long, default_value_t = 10)]
        folds: usize,
        #[arg(long, default_value_t = 10)]
        repetitions: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// MICOM measurement invariance between two groups
    Micom {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        group: String,
        /// Optional named data group set from the project (overrides --group column)
        #[arg(long)]
        group_set: Option<String>,
        #[arg(long, default_value_t = 1000)]
        permutations: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Two-stage moderation analysis
    Moderation {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        from: String,
        #[arg(long)]
        moderator: String,
        #[arg(long)]
        to: String,
    },
    /// Logistic regression
    Logistic {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        outcome: String,
        predictors: Vec<String>,
    },
    /// Principal component analysis of the dataset
    Pca {
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = 0)]
        components: usize,
    },
    /// Inverse square root minimum sample size
    Power {
        #[arg(long)]
        path: f64,
        #[arg(long, default_value_t = 0.05)]
        alpha: f64,
        #[arg(long, default_value_t = 0.80)]
        power: f64,
        #[arg(long, default_value_t = false)]
        two_tailed: bool,
    },
    /// CB-SEM maximum-likelihood estimation (CFA when the model has no paths)
    Cbsem {
        #[arg(long)]
        project: PathBuf,
        /// Estimate from the raw covariance matrix instead of correlations
        #[arg(long)]
        raw: bool,
        /// Cross-loading as INDICATOR=CONSTRUCT (repeatable)
        #[arg(long = "cross-loading")]
        cross_loadings: Vec<String>,
        /// Correlated residual pair as INDICATOR_A=INDICATOR_B (repeatable)
        #[arg(long = "correlated-residual")]
        correlated_residuals: Vec<String>,
        #[arg(long, default_value_t = 0)]
        bootstrap: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Confirmatory factor analysis (CB-SEM measurement model)
    Cfa {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        raw: bool,
        /// Cross-loading as INDICATOR=CONSTRUCT (repeatable)
        #[arg(long = "cross-loading")]
        cross_loadings: Vec<String>,
        /// Correlated residual pair as INDICATOR_A=INDICATOR_B (repeatable)
        #[arg(long = "correlated-residual")]
        correlated_residuals: Vec<String>,
        #[arg(long, default_value_t = 0)]
        bootstrap: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// CB-SEM multigroup analysis (bootstrap)
    CbsemMga {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        group: String,
        #[arg(long)]
        a: f64,
        #[arg(long)]
        b: f64,
        #[arg(long, default_value_t = 100)]
        samples: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// CB-SEM measurement invariance (configural, metric, scalar, strict)
    CbsemInvariance {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        group: String,
        #[arg(long)]
        a: f64,
        #[arg(long)]
        b: f64,
        #[arg(long, default_value_t = false)]
        strict: bool,
    },
    /// CB-SEM likelihood-ratio model comparison against another project
    CbsemCompare {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        other: PathBuf,
    },
    /// Generalized structured component analysis (GSCA)
    Gsca {
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = 0)]
        bootstrap: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Ordinal PLS-SEM (polychoric/polyserial correlations)
    Ordpls {
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = 0)]
        bootstrap: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Confirmatory tetrad analysis (CTA-PLS)
    Cta {
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = 5000)]
        samples: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value_t = 0.05)]
        alpha: f64,
    },
    /// FIMIX-PLS latent class segmentation
    Fimix {
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = 2)]
        segments: usize,
        #[arg(long, default_value_t = 10)]
        repetitions: usize,
        #[arg(long, default_value_t = 5000)]
        max_iterations: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        /// Estimate 1..=MAX segments and select by BIC/AIC
        #[arg(long)]
        max_segments: Option<usize>,
    },
    /// PLS prediction-oriented segmentation (PLS-POS)
    Pos {
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = 2)]
        groups: usize,
        #[arg(long, default_value_t = 3)]
        repetitions: usize,
        #[arg(long, default_value_t = 1000)]
        max_iterations: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value_t = false)]
        weighted: bool,
        /// Maximum observations tested per reassignment pass (SmartPLS search depth)
        #[arg(long, default_value_t = 1000)]
        search_depth: usize,
        /// Initial separation: random (default) or fimix
        #[arg(long, default_value = "random")]
        initial_separation: String,
        /// Optimization criterion: sum, target, weighted, target-weighted
        #[arg(long)]
        criterion: Option<String>,
        /// Target construct for target/target-weighted criteria
        #[arg(long)]
        target_construct: Option<String>,
        /// Use a pre-segmentation round before hill climbing
        #[arg(long, default_value_t = false)]
        pre_segmentation: bool,
    },
    /// Regression-based path analysis (PROCESS-style) with bootstrap indirect effects
    Process {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        outcome: String,
        #[arg(long, num_args = 1..)]
        predictors: Vec<String>,
        #[arg(long, num_args = 1..)]
        mediators: Vec<String>,
        #[arg(long, num_args = 1..)]
        controls: Vec<String>,
        #[arg(long, default_value_t = 500)]
        bootstrap: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value_t = false)]
        standardized: bool,
        #[arg(long, default_value_t = false)]
        no_controls: bool,
        /// Indirect-effect CI method: percentile, bias-corrected, bca, studentized
        #[arg(long, default_value = "percentile")]
        confidence_method: String,
    },
    /// Gaussian copula regression (endogeneity control function)
    CopulaRegression {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        outcome: String,
        #[arg(long, num_args = 1..)]
        predictors: Vec<String>,
        #[arg(long, num_args = 1..)]
        endogenous: Vec<String>,
        #[arg(long, default_value_t = 5000)]
        bootstrap: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Gaussian copula endogeneity correction for a PLS-SEM path
    CopulaPls {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
        #[arg(long, default_value_t = 5000)]
        bootstrap: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Weighted PLS (WPLS) with a sampling-weight column
    Weighted {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        weight: String,
    },
    /// PLS mediation analysis (direct, total and specific indirect effects)
    Mediation {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        from: String,
        #[arg(long = "mediator", num_args = 1..)]
        mediators: Vec<String>,
        #[arg(long)]
        to: String,
        #[arg(long, default_value_t = 5000)]
        samples: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Two-stage higher-order construct model (second-stage ModelSpec JSON file)
    HigherOrder {
        #[arg(long)]
        project: PathBuf,
        /// JSON file with the second-stage ModelSpec (constructs measured by first-stage construct names)
        #[arg(long)]
        second: PathBuf,
    },
    /// Build a report from saved results (format: html, md, csv, xlsx, docx, all)
    Report {
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value = "html")]
        format: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

fn load(project_path: &Path) -> Result<(Project, Dataset)> {
    Project::load_with_cancel(project_path, cancel_flag()).map_err(Into::into)
}

fn resolve(project: &Project, dataset: &Dataset) -> Result<ResolvedModel> {
    project
        .model
        .resolve_with_cancel(dataset, cancel_flag())
        .map_err(Into::into)
}

/// Extracts the logistic outcome and predictor columns through the public
/// cancellable Dataset helper so pre-analysis column copies honor cancellation.
fn logistic_columns(
    dataset: &Dataset,
    outcome: &str,
    predictors: &[String],
    cancel: Option<&AtomicBool>,
) -> Result<(Vec<f64>, Vec<Vec<f64>>)> {
    let outcome_column = dataset
        .column_index(outcome)
        .with_context(|| format!("unknown column: {outcome}"))?;
    let y = dataset.column_with_cancel(outcome_column, cancel)?;
    let mut columns = Vec::with_capacity(predictors.len());
    for predictor in predictors {
        let column = dataset
            .column_index(predictor)
            .with_context(|| format!("unknown column: {predictor}"))?;
        columns.push(dataset.column_with_cancel(column, cancel)?);
    }
    Ok((y, columns))
}

fn base(project_path: &Path) -> PathBuf {
    project_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf()
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let text = serde_json::to_string_pretty(value)?;
    std::fs::write(path, text).with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

fn print_number(value: f64) -> String {
    if value.is_finite() {
        format!("{value:.3}")
    } else {
        "n/a".to_string()
    }
}

fn print_result(result: &PlsResult) {
    println!(
        "Converged: {} after {} iterations",
        result.converged, result.iterations
    );
    println!();
    println!(
        "{:<14} {:>8} {:>8} {:>8} {:>8} {:>8} {:>10}",
        "Construct", "alpha", "rho_A", "rho_C", "AVE", "R2", "R2 adj"
    );
    for (index, name) in result.construct_names.iter().enumerate() {
        let metric = &result.metrics[index];
        let r2_adjusted = result.r2_adjusted.get(index).copied().unwrap_or(f64::NAN);
        println!(
            "{:<14} {:>8.3} {:>8.3} {:>8.3} {:>8.3} {:>8.3} {:>10}",
            name,
            metric.alpha,
            metric.rho_a,
            metric.rho_c,
            metric.ave,
            result.r2[index],
            print_number(r2_adjusted)
        );
    }
    println!();
    println!(
        "{:<14} {:<14} {:>10} {:>10}",
        "From", "To", "Direct", "Total"
    );
    for (from, name) in result.construct_names.iter().enumerate() {
        for (to, target) in result.construct_names.iter().enumerate() {
            if result.path_matrix[from][to].abs() > 1e-12 {
                println!(
                    "{:<14} {:<14} {:>10.3} {:>10.3}",
                    name, target, result.path_matrix[from][to], result.total_effects[from][to]
                );
            }
        }
    }
    println!();
    println!("Collinearity statistics (VIF) - Inner model");
    println!("{:<14} {:<14} {:>8}", "Predictor", "Endogenous", "VIF");
    for (target, name) in result.construct_names.iter().enumerate() {
        let values = result.inner_vif.get(target).cloned().unwrap_or_default();
        let predictors: Vec<String> = result
            .inner_vif_predictors
            .get(target)
            .cloned()
            .filter(|names| names.len() == values.len())
            .unwrap_or_default();
        for (position, value) in values.iter().enumerate() {
            println!(
                "{:<14} {:<14} {:>8}",
                predictors
                    .get(position)
                    .cloned()
                    .unwrap_or_else(|| format!("P{}", position + 1)),
                name,
                print_number(*value)
            );
        }
    }
    println!();
    println!("Collinearity statistics (VIF) - Outer model");
    println!("{:<14} {:<14} {:>8}", "Construct", "Indicator", "VIF");
    let mut offset = 0usize;
    for (construct_index, block) in result.loadings.iter().enumerate() {
        let values = result
            .outer_vif
            .get(construct_index)
            .cloned()
            .unwrap_or_default();
        for position in 0..block.len() {
            let indicator = result
                .indicator_names
                .get(offset + position)
                .cloned()
                .unwrap_or_default();
            let value = values.get(position).copied().unwrap_or(f64::NAN);
            println!(
                "{:<14} {:<14} {:>8}",
                result.construct_names[construct_index],
                indicator,
                print_number(value)
            );
        }
        offset += block.len();
    }
    println!();
    println!("f-square");
    println!("{:<14} {:<14} {:>8}", "Predictor", "Endogenous", "f2");
    for effect in &result.f2 {
        println!(
            "{:<14} {:<14} {:>8}",
            effect.from,
            effect.to,
            print_number(effect.f2)
        );
    }
    println!();
    let fit = &result.model_fit;
    let saturated_or_estimated = |saturated: f64, estimated: f64| {
        if saturated != 0.0 {
            saturated
        } else {
            estimated
        }
    };
    println!(
        "Model fit (estimated / saturated): SRMR: {} / {}; d_ULS: {} / {}; d_G: {} / {}; Chi-square: {} / {}; df: {}; NFI: {} / {}",
        print_number(if fit.srmr != 0.0 {
            fit.srmr
        } else {
            result.srmr
        }),
        print_number(if fit.srmr_saturated != 0.0 {
            fit.srmr_saturated
        } else {
            result.srmr
        }),
        print_number(fit.d_uls),
        print_number(saturated_or_estimated(fit.d_uls_saturated, fit.d_uls)),
        print_number(fit.d_g),
        print_number(saturated_or_estimated(fit.d_g_saturated, fit.d_g)),
        print_number(fit.chi_square),
        print_number(saturated_or_estimated(
            fit.chi_square_saturated,
            fit.chi_square
        )),
        fit.df,
        print_number(fit.nfi),
        print_number(saturated_or_estimated(fit.nfi_saturated, fit.nfi))
    );
}

fn construct_index(model: &ResolvedModel, name: &str) -> Result<usize> {
    model
        .constructs
        .iter()
        .position(|construct| construct.name == name)
        .with_context(|| format!("unknown construct: {name}"))
}

fn parse_assignment(spec: &str, label: &str) -> Result<(String, String)> {
    let (left, right) = spec
        .split_once('=')
        .ok_or_else(|| anyhow::anyhow!("{label} must look like A=B (got {spec:?})"))?;
    let (left, right) = (left.trim(), right.trim());
    if left.is_empty() || right.is_empty() {
        bail!("{label} must look like A=B (got {spec:?})");
    }
    Ok((left.to_string(), right.to_string()))
}

fn bootstrap_options(samples: usize, seed: u64) -> BootstrapOptions {
    BootstrapOptions {
        samples,
        seed,
        level: 0.95,
        bias_corrected: false,
        confidence_method: pls_core::resample::ConfidenceMethod::Percentile,
        two_sided: true,
    }
}

fn run_cli() -> Result<()> {
    let cli = Cli::parse();
    start_cancellation(cli.cancel_file.clone(), cli.cancel_after_ms);
    match cli.command {
        Command::Run {
            project,
            pairwise_scores,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let mut options = proj.options.clone();
            if let Some(strategy) = pairwise_scores {
                options.pairwise_scores = pls_core::algorithm::PairwiseScoreHandling::parse(&strategy)
                    .ok_or_else(|| {
                        anyhow::anyhow!(
                            "unknown pairwise score strategy {strategy:?} (use zero-filled or available-case)"
                        )
                    })?;
            }
            println!(
                "Pairwise score handling: {}",
                options.pairwise_scores.label()
            );
            let result = estimate_with_cancel(&dataset, &model, &options, cancel_flag())?;
            print_result(&result);
            let path = base(&project).join("results.json");
            write_json(&path, &result)?;
            println!();
            println!("Wrote {}", path.display());
        }
        Command::Bootstrap {
            project,
            samples,
            seed,
            level,
            confidence_method,
            one_sided,
            conditional_from,
            conditional_moderator,
            conditional_to,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let method = pls_core::resample::ConfidenceMethod::parse(&confidence_method)
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "unknown confidence method {confidence_method:?} (use percentile, bias-corrected, bca or studentized)"
                    )
                })?;
            let options = BootstrapOptions {
                samples,
                seed,
                level,
                bias_corrected: false,
                confidence_method: method,
                two_sided: !one_sided,
            };
            let result = match (conditional_from, conditional_moderator, conditional_to) {
                (Some(from), Some(moderator), Some(to)) => {
                    let spec = pls_core::moderation::InteractionSpec {
                        from: construct_index(&model, &from)?,
                        moderator: construct_index(&model, &moderator)?,
                        to: construct_index(&model, &to)?,
                    };
                    pls_core::resample::bootstrap_moderation_with_cancel(
                        &dataset,
                        &model,
                        &proj.options,
                        &options,
                        &spec,
                        cancel_flag(),
                    )?
                }
                (None, None, None) => {
                    bootstrap_with_cancel(&dataset, &model, &proj.options, &options, cancel_flag())?
                }
                _ => bail!(
                    "conditional bootstrap needs --conditional-from, --conditional-moderator and --conditional-to together"
                ),
            };
            println!(
                "Bootstrap: {} requested, {} successful",
                result.samples, result.successful
            );
            for path in &result.paths {
                println!(
                    "{:<12} -> {:<12} beta={:>7.3} SE={:>6.3} CI=[{:>6.3}, {:>6.3}] p={:.3}",
                    path.from,
                    path.to,
                    path.direct.estimate,
                    path.direct.se,
                    path.direct.ci_low,
                    path.direct.ci_high,
                    path.direct.p
                );
                println!(
                    "    indirect={:>7.3} CI=[{:>6.3}, {:>6.3}]  total={:>7.3} CI=[{:>6.3}, {:>6.3}]",
                    path.indirect.estimate,
                    path.indirect.ci_low,
                    path.indirect.ci_high,
                    path.total.estimate,
                    path.total.ci_low,
                    path.total.ci_high
                );
            }
            for r2 in &result.r2 {
                println!(
                    "R2 {:<12} {:>7.3} CI=[{:>6.3}, {:>6.3}]",
                    r2.construct, r2.summary.estimate, r2.summary.ci_low, r2.summary.ci_high
                );
            }
            for intercept in result.intercepts.iter().take(3) {
                println!(
                    "Intercept {:<10} {:<10} {:>7.3} CI=[{:>6.3}, {:>6.3}]",
                    intercept.construct,
                    intercept.indicator,
                    intercept.summary.estimate,
                    intercept.summary.percentile_low,
                    intercept.summary.percentile_high
                );
            }
            for effect in &result.f2 {
                println!(
                    "f2 {:<10} -> {:<10} {:>7.3} percentile CI=[{:>6.3}, {:>6.3}] BC CI=[{:>6.3}, {:>6.3}]",
                    effect.from,
                    effect.to,
                    effect.summary.estimate,
                    effect.summary.percentile_low,
                    effect.summary.percentile_high,
                    effect.summary.bias_corrected_low,
                    effect.summary.bias_corrected_high
                );
            }
            for effect in &result.conditional_effects {
                println!(
                    "Conditional {:<8} -> {:<8} moderator {:<8} at {:+.1}: slope={:>7.3} CI=[{:>6.3}, {:>6.3}]",
                    effect.from,
                    effect.to,
                    effect.moderator,
                    effect.moderator_value,
                    effect.summary.estimate,
                    effect.summary.percentile_low,
                    effect.summary.percentile_high
                );
            }
            if let Some(interaction) = &result.interaction {
                println!(
                    "Interaction {} x {} -> {}: {:>7.3}",
                    interaction.from,
                    interaction.moderator,
                    interaction.to,
                    interaction.summary.estimate
                );
            }
            let path = base(&project).join("bootstrap.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Blindfold { project, distance } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = blindfold_with_cancel(
                &dataset,
                &model,
                &proj.options,
                &BlindfoldOptions {
                    omission_distance: distance,
                },
                cancel_flag(),
            )?;
            for construct in &result.constructs {
                let redundancy = result
                    .redundancy
                    .iter()
                    .find(|r| r.construct == construct.construct)
                    .map(|r| format!("{:>7.3}", r.q2))
                    .unwrap_or_else(|| "    n/a".to_string());
                println!(
                    "{:<12} communality Q2={:>7.3}  redundancy Q2={}",
                    construct.construct, construct.q2, redundancy
                );
            }
            let path = base(&project).join("blindfold.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Predict {
            project,
            folds,
            repetitions,
            seed,
            prediction_type,
        } => {
            let prediction_type = PredictionType::parse(&prediction_type).ok_or_else(|| {
                anyhow::anyhow!(
                    "unknown prediction type {prediction_type:?} (use earliest or direct)"
                )
            })?;
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = plspredict_with_cancel(
                &dataset,
                &model,
                &proj.options,
                &PredictOptions {
                    folds,
                    repetitions,
                    seed,
                    prediction_type,
                },
                cancel_flag(),
            )?;
            println!("Prediction type: {}", result.prediction_type.label());
            for indicator in &result.indicators {
                println!(
                    "{:<12} {:<12} RMSE={:>7.3} MAE={:>7.3} MAPE={:>7.3}% Q2={:>7.3} LM_RMSE={:>7.3} LM_MAPE={:>7.3}% IA_RMSE={:>7.3} IA_MAPE={:>7.3}%",
                    indicator.construct,
                    indicator.indicator,
                    indicator.rmse,
                    indicator.mae,
                    indicator.mape,
                    indicator.q2_predict,
                    indicator.lm_rmse,
                    indicator.lm_mape,
                    indicator.ia_rmse,
                    indicator.ia_mape
                );
            }
            for lv in &result.lv_summary {
                println!(
                    "LV {:<12} RMSE={:>7.3} MAE={:>7.3} Q2={:>7.3} LM_RMSE={:>7.3} IA_RMSE={:>7.3}",
                    lv.construct, lv.rmse, lv.mae, lv.q2_predict, lv.lm_rmse, lv.ia_rmse
                );
            }
            println!(
                "Observations: {} indicator rows, {} LV rows",
                result.observations.len(),
                result.lv_observations.len()
            );
            let path = base(&project).join("predict.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Ipma {
            project,
            target,
            scale_min,
            scale_max,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let target_index = construct_index(&model, &target)?;
            let scale = match (scale_min, scale_max) {
                (Some(min), Some(max)) => Some((min, max)),
                (None, None) => None,
                _ => bail!("IPMA needs both --scale-min and --scale-max, or neither"),
            };
            let result = estimate_with_cancel(&dataset, &model, &proj.options, cancel_flag())?;
            let indicator_scales: std::collections::BTreeMap<String, (f64, f64)> = proj
                .indicator_settings
                .iter()
                .filter_map(
                    |(name, settings)| match (settings.scale_min, settings.scale_max) {
                        (Some(min), Some(max))
                            if min.is_finite() && max.is_finite() && max > min =>
                        {
                            Some((name.clone(), (min, max)))
                        }
                        _ => None,
                    },
                )
                .collect();
            let result = if indicator_scales.is_empty() {
                ipma_with_scales_with_cancel(
                    &dataset,
                    &result,
                    &model,
                    target_index,
                    scale,
                    cancel_flag(),
                )?
            } else {
                ipma_with_indicator_scales_with_cancel(
                    &dataset,
                    &result,
                    &model,
                    target_index,
                    &indicator_scales,
                    scale,
                    cancel_flag(),
                )?
            };
            println!("Performance scale: {}", result.performance_scale);
            println!("Target LV performance: {:.3}", result.target_performance);
            for point in &result.points {
                println!(
                    "{:<12} importance={:>7.3} performance={:>7.3}",
                    point.construct, point.importance, point.performance
                );
            }
            for point in &result.indicators {
                println!(
                    "  {:<12} {:<12} importance={:>7.3} performance={:>7.3}",
                    point.construct, point.indicator, point.importance, point.performance
                );
            }
            for weight in &result.outer_weights {
                println!(
                    "  weight {:<12} {:<12} standardized={:>7.3} rescaled={:>7.3}",
                    weight.construct,
                    weight.indicator,
                    weight.standardized_weight,
                    weight.rescaled_weight
                );
            }
            let path = base(&project).join("ipma.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Mga {
            project,
            group,
            group_set,
            a,
            b,
            permutations,
            bootstrap: bootstrap_samples,
            seed,
        } => {
            let (proj, mut dataset) = load(&project)?;
            let group = if let Some(name) = group_set {
                proj.apply_named_group(&mut dataset, &name).ok_or_else(|| {
                    anyhow::anyhow!("named group set {name:?} not found or has wrong length")
                })?
            } else {
                group
            };
            let model = resolve(&proj, &dataset)?;
            let options = MgaOptions {
                group_column: group,
                group_a: a,
                group_b: b,
                permutations,
                seed,
            };
            let result = mga_with_cancel(&dataset, &model, &proj.options, &options, cancel_flag())?;
            println!("Group A n={} group B n={}", result.n_a, result.n_b);
            for path in &result.paths {
                println!(
                    "{:<12} -> {:<12} A={:>7.3} B={:>7.3} diff={:>7.3} p={:>7.3} p_perm={:?}",
                    path.from,
                    path.to,
                    path.coefficient_a,
                    path.coefficient_b,
                    path.difference,
                    path.p_parametric,
                    path.p_permutation
                );
            }
            let path = base(&project).join("mga.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
            if bootstrap_samples > 0 {
                let boot = mga_bootstrap_with_cancel(
                    &dataset,
                    &model,
                    &proj.options,
                    &options,
                    &bootstrap_options(bootstrap_samples, seed),
                    cancel_flag(),
                )?;
                println!(
                    "Bootstrap MGA: {} requested, {} successful",
                    boot.samples, boot.successful
                );
                for path in &boot.paths {
                    println!(
                        "{:<12} -> {:<12} A={:>7.3} B={:>7.3} diff={:>7.3} SE={:>6.3} CI=[{:>6.3}, {:>6.3}] p={:.3}",
                        path.from,
                        path.to,
                        path.coefficient_a,
                        path.coefficient_b,
                        path.difference.estimate,
                        path.difference.se,
                        path.difference.ci_low,
                        path.difference.ci_high,
                        path.p_bootstrap
                    );
                }
                let path = base(&project).join("mga_bootstrap.json");
                write_json(&path, &boot)?;
                println!("Wrote {}", path.display());
            }
        }
        Command::Plsc {
            project,
            bootstrap: bootstrap_samples,
            seed,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = plsc_with_cancel(&dataset, &model, &proj.options, cancel_flag())?;
            println!("Admissible: {}", result.admissible);
            for (index, name) in result.construct_names.iter().enumerate() {
                println!(
                    "{:<12} rho_A={:>7.3} R2={:>7.3}",
                    name, result.reliabilities[index], result.r2[index]
                );
            }
            let path = base(&project).join("plsc.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
            if bootstrap_samples > 0 {
                let boot = plsc_bootstrap_with_cancel(
                    &dataset,
                    &model,
                    &proj.options,
                    &bootstrap_options(bootstrap_samples, seed),
                    cancel_flag(),
                )?;
                println!(
                    "PLSc bootstrap: {} requested, {} admissible",
                    boot.samples, boot.successful
                );
                for path in &boot.paths {
                    println!(
                        "{:<12} -> {:<12} beta={:>7.3} SE={:>6.3} CI=[{:>6.3}, {:>6.3}] p={:.3}",
                        path.from,
                        path.to,
                        path.summary.estimate,
                        path.summary.se,
                        path.summary.ci_low,
                        path.summary.ci_high,
                        path.summary.p
                    );
                }
                let path = base(&project).join("plsc_bootstrap.json");
                write_json(&path, &boot)?;
                println!("Wrote {}", path.display());
            }
        }
        Command::Nca {
            project,
            cause,
            outcome,
            permutations,
            ceiling,
            steps,
            bottleneck_steps,
        } => {
            let (_proj, dataset) = load(&project)?;
            let ceiling = match ceiling.to_lowercase().as_str() {
                "ce-fdh" | "cefdh" => NcaCeiling::CeFdh,
                "cr-fdh" | "crfdh" => NcaCeiling::CrFdh,
                "cr-lp" | "crlp" => NcaCeiling::CrLp,
                other => bail!("unknown NCA ceiling {other}; use ce-fdh, cr-fdh or cr-lp"),
            };
            let result = nca_with_cancel(
                &dataset,
                &cause,
                &outcome,
                &NcaOptions {
                    steps,
                    bottleneck_steps,
                    permutations,
                    seed: 42,
                    ceiling,
                },
                cancel_flag(),
            )?;
            println!(
                "{} -> {} ceiling={} d={:.3} p={:?}",
                result.cause,
                result.outcome,
                result.ceiling_type.label(),
                result.effect_size,
                result.p_value
            );
            let optional_number = |value: f64, digits: usize| -> String {
                if value.is_finite() {
                    format!("{value:.digits$}")
                } else {
                    "n/a".to_string()
                }
            };
            let above = result
                .observations_above_ceiling
                .map(|count| count.to_string())
                .unwrap_or_else(|| "n/a".to_string());
            println!(
                "Accuracy={}% above={} CR-FDH slope={} intercept={} condition inefficiency={}% outcome inefficiency={}%",
                optional_number(result.accuracy, 1),
                above,
                optional_number(result.cr_fdh_slope, 4),
                optional_number(result.cr_fdh_intercept, 4),
                optional_number(result.condition_inefficiency, 1),
                optional_number(result.outcome_inefficiency, 1),
            );
            println!(
                "Bottleneck table ({} steps, {} rows):",
                bottleneck_steps,
                result.bottleneck.len()
            );
            println!(
                "{:>8} {:>12} {:>16} {:>6} {:>10}",
                "Outcome%", "Outcome", "Required", "Count", "Percentile"
            );
            for row in &result.bottleneck {
                let required = row
                    .required
                    .map(|value| format!("{value:>16.3}"))
                    .unwrap_or_else(|| format!("{:>16}", "NN"));
                println!(
                    "{:>8.1} {:>12.3} {} {:>6} {:>10.2}",
                    row.outcome_percent, row.outcome_value, required, row.count, row.percentile
                );
            }
            let path = base(&project).join("nca.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Regression {
            project,
            outcome,
            predictors,
            bootstrap: bootstrap_samples,
            seed,
        } => {
            let (_proj, dataset) = load(&project)?;
            let result =
                linear_regression_with_cancel(&dataset, &outcome, &predictors, cancel_flag())?;
            println!(
                "R2={:.3} adjusted R2={:.3} n={}",
                result.r2, result.adjusted_r2, result.n
            );
            for coefficient in &result.coefficients {
                println!(
                    "{:<16} {:>10.3} SE={:>8.3} t={:>8.3} p={:>7.3}",
                    coefficient.name,
                    coefficient.estimate,
                    coefficient.se,
                    coefficient.t,
                    coefficient.p
                );
            }
            let path = base(&project).join("regression.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
            if bootstrap_samples > 0 {
                let boot = regression_bootstrap_with_cancel(
                    &dataset,
                    &outcome,
                    &predictors,
                    &bootstrap_options(bootstrap_samples, seed),
                    cancel_flag(),
                )?;
                println!(
                    "Regression bootstrap: {} requested, {} successful",
                    boot.samples, boot.successful
                );
                for coefficient in &boot.coefficients {
                    println!(
                        "{:<16} {:>10.3} SE={:>8.3} CI=[{:>8.3}, {:>8.3}] p={:>7.3}",
                        coefficient.name,
                        coefficient.estimate,
                        coefficient.se,
                        coefficient.ci_low,
                        coefficient.ci_high,
                        coefficient.p
                    );
                }
                let path = base(&project).join("regression_bootstrap.json");
                write_json(&path, &boot)?;
                println!("Wrote {}", path.display());
            }
        }
        Command::Cvpat {
            project,
            folds,
            repetitions,
            seed,
            prediction_type,
        } => {
            let prediction_type = PredictionType::parse(&prediction_type).ok_or_else(|| {
                anyhow::anyhow!(
                    "unknown prediction type {prediction_type:?} (use earliest or direct)"
                )
            })?;
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = cvpat_with_cancel(
                &dataset,
                &model,
                &proj.options,
                &PredictOptions {
                    folds,
                    repetitions,
                    seed,
                    prediction_type,
                },
                cancel_flag(),
            )?;
            println!("Prediction type: {}", result.prediction_type.label());
            println!(
                "CVPAT PLS loss={:.4} benchmark loss={:.4} difference={:.4} t={:.3} df={} p={:.4}",
                result.model_loss,
                result.benchmark_loss,
                result.difference,
                result.t,
                result.df,
                result.p_value
            );
            for comparison in &result.comparisons {
                println!(
                    "{}: PLS loss={:.4} benchmark loss={:.4} difference={:.4} t={:.3} df={} p={:.4}",
                    comparison.benchmark,
                    comparison.model_loss,
                    comparison.benchmark_loss,
                    comparison.difference,
                    comparison.t,
                    comparison.df,
                    comparison.p_value
                );
                for construct in &comparison.constructs {
                    println!(
                        "{:<12} PLS={:>8.4} benchmark={:>8.4} difference={:>8.4}",
                        construct.construct,
                        construct.model_loss,
                        construct.benchmark_loss,
                        construct.difference
                    );
                }
            }
            let path = base(&project).join("cvpat.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::CvpCompare {
            project,
            other,
            folds,
            repetitions,
            seed,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let (proj_b, _) = load(&other)?;
            let model_b = resolve(&proj_b, &dataset)?;
            let result = cvpat_compare_with_cancel(
                &dataset,
                &model,
                &model_b,
                &proj.options,
                &PredictOptions {
                    folds,
                    repetitions,
                    seed,
                    prediction_type: PredictionType::EarliestAntecedents,
                },
                cancel_flag(),
            )?;
            println!(
                "Model A loss={:.4} BIC={:.2} AIC={:.2}; Model B loss={:.4} BIC={:.2} AIC={:.2}",
                result.model_a_loss,
                result.bic_a,
                result.aic_a,
                result.model_b_loss,
                result.bic_b,
                result.aic_b
            );
            println!(
                "Difference A-B={:.4} t={:.3} df={} p={:.4}; preferred CVPAT={} AIC={} BIC={}",
                result.difference,
                result.t,
                result.df,
                result.p_value,
                result.preferred_cvpat,
                result.preferred_aic,
                result.preferred_bic
            );
            let path = base(&project).join("cvpat_compare.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Micom {
            project,
            group,
            group_set,
            permutations,
            seed,
        } => {
            let (proj, mut dataset) = load(&project)?;
            let group = if let Some(name) = group_set {
                proj.apply_named_group(&mut dataset, &name).ok_or_else(|| {
                    anyhow::anyhow!("named group set {name:?} not found or has wrong length")
                })?
            } else {
                group
            };
            let model = resolve(&proj, &dataset)?;
            let result = micom_with_cancel(
                &dataset,
                &model,
                &proj.options,
                &group,
                &MicomOptions {
                    permutations,
                    seed,
                    alpha: 0.05,
                },
                cancel_flag(),
            )?;
            println!(
                "Groups {} (n={}) and {} (n={}); {} permutations",
                result.group_a,
                result.group_a_size,
                result.group_b,
                result.group_b_size,
                result.permutations
            );
            for construct in &result.constructs {
                println!(
                    "{:<12} c={:>6.3} q={:>6.3} compositional={:<5} mean_diff={:>7.3} CI=[{:>7.3},{:>7.3}] var_diff={:>7.3} CI=[{:>7.3},{:>7.3}]",
                    construct.construct,
                    construct.correlation,
                    construct.correlation_quantile,
                    construct.compositional_invariance,
                    construct.mean_difference,
                    construct.mean_ci_low,
                    construct.mean_ci_high,
                    construct.variance_difference,
                    construct.variance_ci_low,
                    construct.variance_ci_high
                );
            }
            let path = base(&project).join("micom.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Moderation {
            project,
            from,
            moderator,
            to,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let spec = InteractionSpec {
                from: construct_index(&model, &from)?,
                moderator: construct_index(&model, &moderator)?,
                to: construct_index(&model, &to)?,
            };
            let result =
                moderation_with_cancel(&dataset, &model, &proj.options, &spec, cancel_flag())?;
            println!(
                "{:<12} interaction={:.3} R2 base={:.3} interaction={:.3} f2={:.3}",
                format!("{} x {}", result.from, result.moderator),
                result.interaction_coefficient,
                result.r2_base,
                result.r2_interaction,
                result.f2
            );
            for slope in &result.slopes {
                println!(
                    "moderator={:>6.2} slope={:>7.3}",
                    slope.moderator_value, slope.slope
                );
            }
            let path = base(&project).join("moderation.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Logistic {
            project,
            outcome,
            predictors,
        } => {
            let (_proj, dataset) = load(&project)?;
            let (y, columns) = logistic_columns(&dataset, &outcome, &predictors, cancel_flag())?;
            let result = logistic_regression_with_cancel(
                &y,
                &columns,
                &predictors,
                &LogisticOptions::default(),
                cancel_flag(),
            )?;
            println!(
                "McFadden R2={:.3} accuracy={:.3} AUC={:.3} iterations={} converged={}",
                result.mcfadden_r2,
                result.accuracy,
                result.auc,
                result.iterations,
                result.converged
            );
            println!("intercept={:.3}", result.intercept);
            for coefficient in &result.coefficients {
                println!(
                    "{:<16} {:>10.3} SE={:>8.3} z={:>8.3} p={:>7.3}",
                    coefficient.name,
                    coefficient.estimate,
                    coefficient.std_error,
                    coefficient.z,
                    coefficient.p
                );
            }
            let path = base(&project).join("logistic.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Pca {
            project,
            components,
        } => {
            let (_proj, dataset) = load(&project)?;
            let result = pca_with_cancel(&dataset, components, cancel_flag())?;
            for (index, name) in result.component_names.iter().enumerate() {
                println!(
                    "{:<6} eigenvalue={:>7.3} explained={:>6.1}% cumulative={:>6.1}%",
                    name,
                    result.eigenvalues[index],
                    result.explained_variance[index] * 100.0,
                    result.cumulative_variance[index] * 100.0
                );
            }
            let path = base(&project).join("pca.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Power {
            path,
            alpha,
            power,
            two_tailed,
        } => {
            let result = minimum_sample_size_with_cancel(
                path,
                &PowerOptions {
                    alpha,
                    power,
                    two_tailed,
                },
                cancel_flag(),
            )?;
            println!(
                "smallest |beta|={:.3} constant={:.3} minimum sample size={}",
                result.smallest_path, result.critical_constant, result.minimum_sample_size
            );
        }
        Command::Cbsem {
            project,
            raw,
            cross_loadings,
            correlated_residuals,
            bootstrap: bootstrap_samples,
            seed,
        }
        | Command::Cfa {
            project,
            raw,
            cross_loadings,
            correlated_residuals,
            bootstrap: bootstrap_samples,
            seed,
        } => {
            let is_cfa = matches!(std::env::args().nth(1).as_deref(), Some("cfa"));
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let cross_loadings = cross_loadings
                .iter()
                .map(|spec| parse_assignment(spec, "cross-loading INDICATOR=CONSTRUCT"))
                .collect::<Result<Vec<_>>>()?;
            let correlated_residuals = correlated_residuals
                .iter()
                .map(|spec| parse_assignment(spec, "correlated residual INDICATOR_A=INDICATOR_B"))
                .collect::<Result<Vec<_>>>()?;
            let options = CbSemOptions {
                standardize: !raw,
                cross_loadings,
                correlated_residuals,
                ..CbSemOptions::default()
            };
            let result = cb_sem_with_cancel(&dataset, &model, &options, cancel_flag())?;
            println!(
                "{}: chi2={:.3} df={} p={:.4} CFI={:.3} TLI={:.3} RMSEA={:.3} SRMR={:.3} GFI={:.3} converged={} iterations={}",
                if is_cfa { "CFA" } else { "CB-SEM" },
                result.chi_square,
                result.df,
                result.p_value,
                result.cfi,
                result.tli,
                result.rmsea,
                result.srmr,
                result.gfi,
                result.converged,
                result.iterations
            );
            for (c, name) in result.construct_names.iter().enumerate() {
                println!(
                    "{:<12} AVE={:.3} CR={:.3} R2={:.3}",
                    name, result.ave[c], result.composite_reliability[c], result.r2[c]
                );
            }
            for &(from, to) in &model.paths {
                println!(
                    "{:<12} -> {:<12} {:.3}",
                    model.constructs[from].name,
                    model.constructs[to].name,
                    result.path_matrix[from][to]
                );
            }
            for cross in &result.cross_loadings {
                println!(
                    "cross-loading {:<12} -> {:<12} {:.3} (std {:.3})",
                    cross.indicator, cross.construct, cross.estimate, cross.standardized
                );
            }
            for residual in &result.correlated_residuals {
                println!(
                    "correlated residual {:<10} ~~ {:<10} cov={:.3} corr={:.3}",
                    residual.indicator_a,
                    residual.indicator_b,
                    residual.covariance,
                    residual.correlation
                );
            }
            let name = if is_cfa { "cfa.json" } else { "cbsem.json" };
            let path = base(&project).join(name);
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
            if bootstrap_samples > 0 {
                let boot = cb_sem_bootstrap_with_cancel(
                    &dataset,
                    &model,
                    &options,
                    &bootstrap_options(bootstrap_samples, seed),
                    cancel_flag(),
                )?;
                println!(
                    "CB-SEM bootstrap: {} requested, {} successful",
                    boot.samples, boot.successful
                );
                let name = if is_cfa {
                    "cfa_bootstrap.json"
                } else {
                    "cbsem_bootstrap.json"
                };
                let path = base(&project).join(name);
                write_json(&path, &boot)?;
                println!("Wrote {}", path.display());
            }
        }
        Command::CbsemMga {
            project,
            group,
            a,
            b,
            samples,
            seed,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = cb_sem_mga_with_cancel(
                &dataset,
                &model,
                &CbSemOptions::default(),
                &CbSemMgaOptions {
                    group_column: group,
                    group_a: a,
                    group_b: b,
                    samples,
                    seed,
                },
                cancel_flag(),
            )?;
            println!(
                "CB-SEM MGA: nA={} nB={} {}/{} bootstrap samples successful",
                result.n_a, result.n_b, result.successful, result.samples
            );
            for path in &result.paths {
                println!(
                    "{:<12} -> {:<12} A={:>7.3} B={:>7.3} diff={:>7.3} SE={:>6.3} z={:>6.3} p={:>6.3}",
                    path.from,
                    path.to,
                    path.coefficient_a,
                    path.coefficient_b,
                    path.difference,
                    path.se,
                    path.z,
                    path.p_value
                );
            }
            let path = base(&project).join("cbsem_mga.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::CbsemInvariance {
            project,
            group,
            a,
            b,
            strict,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = pls_core::cbsem::cb_sem_invariance_with_cancel(
                &dataset,
                &model,
                &CbSemOptions::default(),
                &group,
                a,
                b,
                strict,
                cancel_flag(),
            )?;
            println!(
                "CB-SEM invariance: group {} (n={}) vs {} (n={})",
                result.group_a, result.n_a, result.group_b, result.n_b
            );
            for step in &result.steps {
                println!(
                    "{:<12} chi2={:>8.3} df={:<3} CFI={:.3} TLI={:.3} RMSEA={:.3} SRMR={:.3} delta={:?} p={:?}",
                    step.model,
                    step.chi_square,
                    step.df,
                    step.cfi,
                    step.tli,
                    step.rmsea,
                    step.srmr,
                    step.delta_chi_square,
                    step.p_value
                );
            }
            let path = base(&project).join("cbsem_invariance.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::CbsemCompare { project, other } => {
            let (proj, dataset) = load(&project)?;
            let model_a = resolve(&proj, &dataset)?;
            let (proj_b, _) = load(&other)?;
            let model_b = resolve(&proj_b, &dataset)?;
            let result = pls_core::cbsem::cb_sem_compare_with_cancel(
                &dataset,
                &model_a,
                &model_b,
                &CbSemOptions::default(),
                cancel_flag(),
            )?;
            println!(
                "Model A chi2={:.3} df={} CFI={:.3} AIC={:.2} BIC={:.2}",
                result.chi_square_a, result.df_a, result.cfi_a, result.aic_a, result.bic_a
            );
            println!(
                "Model B chi2={:.3} df={} CFI={:.3} AIC={:.2} BIC={:.2}",
                result.chi_square_b, result.df_b, result.cfi_b, result.aic_b, result.bic_b
            );
            println!(
                "Delta chi2={:.3} delta df={} p={:.4}; lower AIC={} lower BIC={}",
                result.delta_chi_square,
                result.delta_df,
                result.p_value,
                result.lower_aic,
                result.lower_bic
            );
            let path = base(&project).join("cbsem_compare.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Gsca {
            project,
            bootstrap: bootstrap_samples,
            seed,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = gsca_with_cancel(
                &dataset,
                &model,
                &proj.options,
                &GscaOptions::default(),
                cancel_flag(),
            )?;
            println!(
                "GSCA fit={:.3} converged={} iterations={}",
                result.fit, result.converged, result.iterations
            );
            for (c, name) in result.construct_names.iter().enumerate() {
                println!("{:<12} R2={:>7.3}", name, result.r2[c]);
            }
            for &(from, to) in &model.paths {
                println!(
                    "{:<12} -> {:<12} {:.3}",
                    model.constructs[from].name,
                    model.constructs[to].name,
                    result.path_matrix[from][to]
                );
            }
            let path = base(&project).join("gsca.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
            if bootstrap_samples > 0 {
                let boot = gsca_bootstrap_with_cancel(
                    &dataset,
                    &model,
                    &proj.options,
                    &GscaOptions::default(),
                    &bootstrap_options(bootstrap_samples, seed),
                    cancel_flag(),
                )?;
                println!(
                    "GSCA bootstrap: {} requested, {} successful",
                    boot.samples, boot.successful
                );
                let path = base(&project).join("gsca_bootstrap.json");
                write_json(&path, &boot)?;
                println!("Wrote {}", path.display());
            }
        }
        Command::Ordpls {
            project,
            bootstrap: bootstrap_samples,
            seed,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = ordpls_with_cancel(&dataset, &model, &proj.options, cancel_flag())?;
            print_result(&result);
            let path = base(&project).join("ordpls.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
            if bootstrap_samples > 0 {
                let boot = ordpls_bootstrap_with_cancel(
                    &dataset,
                    &model,
                    &proj.options,
                    &bootstrap_options(bootstrap_samples, seed),
                    cancel_flag(),
                )?;
                println!(
                    "OrdPLS bootstrap: {} requested, {} successful",
                    boot.samples, boot.successful
                );
                let path = base(&project).join("ordpls_bootstrap.json");
                write_json(&path, &boot)?;
                println!("Wrote {}", path.display());
            }
        }
        Command::Cta {
            project,
            samples,
            seed,
            alpha,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = cta_pls_with_cancel(
                &dataset,
                &model,
                &proj.options,
                &CtaOptions {
                    samples,
                    seed,
                    level: 0.95,
                    alpha,
                },
                cancel_flag(),
            )?;
            println!(
                "CTA-PLS: {} requested, {} successful",
                result.samples, result.successful
            );
            for construct in &result.constructs {
                println!(
                    "{:<12} verdict={:<12} tetrads={}",
                    construct.construct,
                    construct.verdict,
                    construct.tetrads.len()
                );
            }
            let path = base(&project).join("cta.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Fimix {
            project,
            segments,
            repetitions,
            max_iterations,
            seed,
            max_segments,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = if let Some(maximum) = max_segments {
                let candidates: Vec<usize> = (1..=maximum.max(1)).collect();
                let selection = fimix_select_with_cancel(
                    &dataset,
                    &model,
                    &proj.options,
                    &candidates,
                    repetitions,
                    max_iterations,
                    seed,
                    cancel_flag(),
                )?;
                println!(
                    "FIMIX selection: best BIC={} segments, best AIC={} segments",
                    selection.best_bic_segments, selection.best_aic_segments
                );
                for candidate in &selection.candidates {
                    println!(
                        "  segments={} LL={:.2} AIC={:.2} BIC={:.2} CAIC={:.2} HQ={:.2} entropy={:.3}",
                        candidate.segments,
                        candidate.log_likelihood,
                        candidate.aic,
                        candidate.bic,
                        candidate.caic,
                        candidate.hq,
                        candidate.entropy
                    );
                }
                let selection_path = base(&project).join("fimix_selection.json");
                write_json(&selection_path, &selection)?;
                println!("Wrote {}", selection_path.display());
                selection
                    .candidates
                    .iter()
                    .find(|candidate| candidate.segments == selection.best_bic_segments)
                    .cloned()
                    .ok_or_else(|| anyhow::anyhow!("selected FIMIX model missing"))?
            } else {
                fimix_with_cancel(
                    &dataset,
                    &model,
                    &proj.options,
                    &FimixOptions {
                        segments,
                        repetitions,
                        max_iterations,
                        tolerance: 1e-7,
                        seed,
                    },
                    cancel_flag(),
                )?
            };
            println!(
                "FIMIX-PLS segments={} LL={:.2} AIC={:.2} BIC={:.2} CAIC={:.2} HQ={:.2} entropy={:.3} converged={} iterations={}",
                result.segments,
                result.log_likelihood,
                result.aic,
                result.bic,
                result.caic,
                result.hq,
                result.entropy,
                result.converged,
                result.iterations
            );
            for class in &result.classes {
                println!(
                    "  class {}: proportion={:.3} size={:.1}",
                    class.class, class.proportion, class.size
                );
            }
            let path = base(&project).join("fimix.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Pos {
            project,
            groups,
            repetitions,
            max_iterations,
            seed,
            weighted,
            search_depth,
            initial_separation,
            pre_segmentation,
            criterion,
            target_construct,
        } => {
            let initial_separation = match initial_separation.to_lowercase().as_str() {
                "random" | "random_assignment" | "randomcut" => {
                    PosInitialSeparation::RandomAssignment
                }
                "fimix" | "fimix_segmentation" => PosInitialSeparation::Fimix,
                other => bail!("unknown initial separation {other}; use random or fimix"),
            };
            let criterion = match criterion.as_deref() {
                Some(text) => PosCriterion::parse(text).ok_or_else(|| {
                    anyhow::anyhow!(
                        "unknown POS criterion {text}; use sum, target, weighted, or target-weighted"
                    )
                })?,
                None if weighted => PosCriterion::WeightedRSquares,
                None => PosCriterion::SumOfRSquares,
            };
            let target_construct = target_construct
                .map(|name| name.trim().to_string())
                .filter(|name| !name.is_empty());
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = pls_pos_with_cancel(
                &dataset,
                &model,
                &proj.options,
                &PosOptions {
                    groups,
                    repetitions,
                    max_iterations,
                    seed,
                    criterion,
                    min_group_size: 0,
                    search_depth,
                    initial_separation,
                    pre_segmentation,
                    fimix: pls_core::fimix::FimixOptions {
                        seed,
                        ..pls_core::fimix::FimixOptions::default()
                    },
                    target_construct,
                },
                cancel_flag(),
            )?;
            println!(
                "PLS-POS groups={} objective={:.3} criterion={:?} target={:?} iterations={} search_depth={} initial={:?} pre_segmentation={}",
                result.groups.len(),
                result.objective,
                result.criterion,
                result.target_construct,
                result.iterations,
                result.search_depth,
                result.initial_separation,
                result.pre_segmentation
            );
            for group in &result.groups {
                println!(
                    "  group {}: size={} r2={:?}",
                    group.group, group.size, group.r2
                );
            }
            let path = base(&project).join("pos.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Process {
            project,
            outcome,
            predictors,
            mediators,
            controls,
            bootstrap: bootstrap_samples,
            seed,
            standardized,
            no_controls,
            confidence_method,
        } => {
            let confidence_method = ConfidenceMethod::parse(&confidence_method).ok_or_else(|| {
                anyhow::anyhow!(
                    "unknown confidence method {confidence_method:?} (use percentile, bias-corrected, bca or studentized)"
                )
            })?;
            let (_proj, dataset) = load(&project)?;
            let result = process_analysis_with_cancel(
                &dataset,
                &ProcessOptions {
                    predictors,
                    mediators,
                    outcome,
                    controls,
                    bootstrap_samples,
                    seed,
                    level: 0.95,
                    metric: if standardized {
                        DataMetric::Standardized
                    } else {
                        DataMetric::Unstandardized
                    },
                    consider_control_variables: !no_controls,
                    confidence_method,
                },
                cancel_flag(),
            )?;
            println!(
                "PROCESS: n={} factor={} bootstrap {}/{} successful CI={}",
                result.n,
                if standardized {
                    "standardized"
                } else {
                    "unstandardized"
                },
                result.successful,
                result.bootstrap_samples,
                result.confidence_method.label()
            );
            println!(
                "Total effect on {}: R2={:.3} adjusted R2={:.3}",
                result.outcome, result.total_effect.r2, result.total_effect.adjusted_r2
            );
            for equation in &result.mediator_equations {
                println!("Equation {} -> R2={:.3}", equation.outcome, equation.r2);
                for coefficient in &equation.coefficients {
                    println!(
                        "  {:<16} {:>10.3} SE={:>8.3} t={:>8.3} p={:>7.3}",
                        coefficient.name,
                        coefficient.estimate,
                        coefficient.se,
                        coefficient.t,
                        coefficient.p
                    );
                }
            }
            println!(
                "Outcome equation {} -> R2={:.3}",
                result.outcome_equation.outcome, result.outcome_equation.r2
            );
            for coefficient in &result.outcome_equation.coefficients {
                println!(
                    "  {:<16} {:>10.3} SE={:>8.3} t={:>8.3} p={:>7.3}",
                    coefficient.name,
                    coefficient.estimate,
                    coefficient.se,
                    coefficient.t,
                    coefficient.p
                );
            }
            for indirect in &result.indirect_effects {
                println!(
                    "Indirect {} -> {} -> {}: est={:.4} SE={:.4} CI=[{:.4}, {:.4}] p={:.4}",
                    indirect.predictor,
                    indirect.mediator,
                    indirect.outcome,
                    indirect.estimate,
                    indirect.se,
                    indirect.ci_low,
                    indirect.ci_high,
                    indirect.p
                );
            }
            let path = base(&project).join("process.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::CopulaRegression {
            project,
            outcome,
            predictors,
            endogenous,
            bootstrap: bootstrap_samples,
            seed,
        } => {
            let (_proj, dataset) = load(&project)?;
            let result = gaussian_copula_regression_with_cancel(
                &dataset,
                &outcome,
                &predictors,
                &endogenous,
                &bootstrap_options(bootstrap_samples, seed),
                cancel_flag(),
            )?;
            println!(
                "Gaussian copula regression for {}: baseline R2={:.3} augmented R2={:.3}",
                result.outcome, result.baseline.r2, result.augmented.r2
            );
            for coefficient in &result.augmented.coefficients {
                let boot = result.bootstrap.iter().find(|c| c.name == coefficient.name);
                match boot {
                    Some(c) => println!(
                        "{:<16} {:>10.3} SE={:>8.3} CI=[{:>8.3}, {:>8.3}] p={:>7.3}",
                        coefficient.name, coefficient.estimate, c.se, c.ci_low, c.ci_high, c.p
                    ),
                    None => println!(
                        "{:<16} {:>10.3} SE={:>8.3} p={:>7.3}",
                        coefficient.name, coefficient.estimate, coefficient.se, coefficient.p
                    ),
                }
            }
            let path = base(&project).join("copula_regression.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::CopulaPls {
            project,
            from,
            to,
            bootstrap: bootstrap_samples,
            seed,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let from_index = construct_index(&model, &from)?;
            let to_index = construct_index(&model, &to)?;
            let result = gaussian_copula_pls_with_cancel(
                &dataset,
                &model,
                &proj.options,
                &[(from_index, to_index)],
                &bootstrap_options(bootstrap_samples, seed),
                cancel_flag(),
            )?;
            println!(
                "Gaussian copula PLS: {} path(s), {}/{} bootstrap samples successful",
                result.effects.len(),
                result.successful,
                result.samples
            );
            for effect in &result.effects {
                println!(
                    "{:<12} -> {:<12} copula={} coef={:>7.3} SE={:>6.3} CI=[{:>6.3}, {:>6.3}] p={:.3}",
                    effect.from,
                    effect.to,
                    effect.copula_construct,
                    effect.copula_coefficient.estimate,
                    effect.copula_coefficient.se,
                    effect.copula_coefficient.ci_low,
                    effect.copula_coefficient.ci_high,
                    effect.copula_coefficient.p
                );
                println!(
                    "    path with copula={:>7.3} (without={:>7.3}, CVM={:.3})",
                    effect.path_with_copula.estimate,
                    effect.path_without_copula.estimate,
                    effect.endogenous_predictor_normality_cvm
                );
            }
            let path = base(&project).join("copula_pls.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Weighted { project, weight } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = weighted_pls_by_column_with_cancel(
                &dataset,
                &model,
                &proj.options,
                &weight,
                cancel_flag(),
            )?;
            print_result(&result);
            let path = base(&project).join("weighted.json");
            write_json(&path, &result)?;
            println!();
            println!("Wrote {}", path.display());
        }
        Command::Mediation {
            project,
            from,
            mediators,
            to,
            samples,
            seed,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = mediation_with_cancel(
                &dataset,
                &model,
                &proj.options,
                &from,
                &mediators,
                &to,
                &bootstrap_options(samples, seed),
                cancel_flag(),
            )?;
            println!(
                "Mediation {} -> {:?} -> {}: {}/{} bootstrap samples successful",
                result.from, result.mediators, result.to, result.successful, result.samples
            );
            println!(
                "Direct  est={:>7.3} SE={:>6.3} CI=[{:>6.3}, {:>6.3}] p={:.3}",
                result.direct.estimate,
                result.direct.se,
                result.direct.ci_low,
                result.direct.ci_high,
                result.direct.p
            );
            println!(
                "Total   est={:>7.3} SE={:>6.3} CI=[{:>6.3}, {:>6.3}] p={:.3}",
                result.total.estimate,
                result.total.se,
                result.total.ci_low,
                result.total.ci_high,
                result.total.p
            );
            println!(
                "Indirect est={:>7.3} SE={:>6.3} CI=[{:>6.3}, {:>6.3}] p={:.3}",
                result.total_indirect.estimate,
                result.total_indirect.se,
                result.total_indirect.ci_low,
                result.total_indirect.ci_high,
                result.total_indirect.p
            );
            for specific in &result.specific_indirect {
                println!(
                    "  via {:<12} a={:>7.3} b={:>7.3} est={:>7.3} CI=[{:>6.3}, {:>6.3}] p={:.3}",
                    specific.mediator,
                    specific.a_path,
                    specific.b_path,
                    specific.estimate,
                    specific.summary.ci_low,
                    specific.summary.ci_high,
                    specific.summary.p
                );
            }
            let path = base(&project).join("mediation.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::HigherOrder { project, second } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let second_spec: ModelSpec = pls_io::read_json_with_cancel(&second, cancel_flag())
                .with_context(|| format!("reading second-stage model spec {}", second.display()))?;
            let result = pls_core::higher_order::two_stage_with_cancel(
                &dataset,
                &model,
                &proj.options,
                &second_spec,
                cancel_flag(),
            )?;
            println!(
                "Two-stage higher-order model: first stage {} constructs, second stage {} constructs",
                result.first_stage_names.len(),
                result.second_stage.construct_names.len()
            );
            print_result(&result.second_stage);
            let path = base(&project).join("higher_order.json");
            write_json(&path, &result)?;
            println!();
            println!("Wrote {}", path.display());
        }
        Command::Report {
            project,
            format,
            out,
        } => {
            let (proj, _dataset) = load(&project)?;
            let dir = base(&project);
            let title = format!("{} - Sembery report", proj.name);
            let written =
                report::export_with_cancel(&dir, &title, &format, out.as_deref(), cancel_flag())?;
            for path in written {
                println!("Wrote {}", path.display());
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    // Debug builds of the large command dispatcher need more stack than the
    // default main-thread stack on Windows; run it on a dedicated thread.
    let handle = std::thread::Builder::new()
        .name("sembery".to_string())
        .stack_size(64 * 1024 * 1024)
        .spawn(run_cli)?;
    match handle.join() {
        Ok(result) => result,
        Err(_) => bail!("sembery worker thread panicked"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logistic_columns_use_cancellable_extraction() {
        let dataset = Dataset::new(
            vec!["y".into(), "x1".into(), "x2".into()],
            vec![vec![1.0, 2.0, 3.0], vec![0.0, 4.0, 5.0]],
        )
        .unwrap();
        let predictors = vec!["x1".to_string(), "x2".to_string()];
        let (y, columns) = logistic_columns(&dataset, "y", &predictors, None).unwrap();
        assert_eq!(y, dataset.column(0));
        assert_eq!(columns, vec![dataset.column(1), dataset.column(2)]);
        let active = AtomicBool::new(false);
        let (y, columns) = logistic_columns(&dataset, "y", &predictors, Some(&active)).unwrap();
        assert_eq!(y, dataset.column(0));
        assert_eq!(columns, vec![dataset.column(1), dataset.column(2)]);
        let cancel = AtomicBool::new(true);
        let error = logistic_columns(&dataset, "y", &predictors, Some(&cancel)).unwrap_err();
        assert!(error.to_string().contains("calculation cancelled"));
        let unknown = logistic_columns(&dataset, "missing", &predictors, None).unwrap_err();
        assert!(unknown.to_string().contains("unknown column: missing"));
    }

    #[test]
    fn report_collection_and_export_with_cancel_match_legacy_and_propagate_cancel() {
        let dir = std::env::temp_dir().join(format!(
            "sembery-cli-report-cancel-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let nca = serde_json::json!({
            "cause": "CUSA", "outcome": "CUSL", "ceiling_type": "ce-fdh",
            "effect_size": 0.4, "p_value": 0.02, "ceiling": [], "bottleneck": []
        });
        std::fs::write(
            dir.join("nca.json"),
            serde_json::to_string_pretty(&nca).unwrap(),
        )
        .unwrap();
        let legacy = report::collect_sections(&dir, "Report");
        let active = AtomicBool::new(false);
        let cancellable =
            report::collect_sections_with_cancel(&dir, "Report", Some(&active)).unwrap();
        assert_eq!(cancellable.len(), legacy.len());
        assert_eq!(cancellable[0].title, legacy[0].title);
        assert_eq!(cancellable[0].rows, legacy[0].rows);

        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            report::collect_sections_with_cancel(&dir, "Report", Some(&cancelled)),
            Err(pls_core::PlsError::Cancelled)
        ));
        let error =
            report::export_with_cancel(&dir, "Report", "md", None, Some(&cancelled)).unwrap_err();
        assert!(
            error.to_string().contains("calculation cancelled"),
            "{error}"
        );
        assert!(!dir.join("report.md").exists());
        let written =
            report::export_with_cancel(&dir, "Report", "md", None, Some(&active)).unwrap();
        assert_eq!(written.len(), 1);
        assert!(dir.join("report.md").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
