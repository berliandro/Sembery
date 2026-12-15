mod report;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use pls_core::Dataset;
use pls_core::advanced::{
    MgaOptions, NcaCeiling, NcaOptions, ipma_with_scales, linear_regression, mga, nca, plsc,
};
use pls_core::algorithm::{PlsResult, estimate};
use pls_core::cbsem::{CbSemMgaOptions, CbSemOptions, cb_sem, cb_sem_bootstrap, cb_sem_mga};
use pls_core::copula::{gaussian_copula_pls, gaussian_copula_regression};
use pls_core::cta::{CtaOptions, cta_pls};
use pls_core::fimix::{FimixOptions, fimix, fimix_select};
use pls_core::gsca::{GscaOptions, gsca, gsca_bootstrap};
use pls_core::logistic::{LogisticOptions, logistic_regression};
use pls_core::micom::{MicomOptions, micom};
use pls_core::model::{ModelSpec, ResolvedModel};
use pls_core::moderation::{InteractionSpec, moderation};
use pls_core::ordpls::{ordpls, ordpls_bootstrap};
use pls_core::partials::{mediation, mga_bootstrap, plsc_bootstrap};
use pls_core::pca::pca;
use pls_core::pos::{PosCriterion, PosOptions, pls_pos};
use pls_core::power::{PowerOptions, minimum_sample_size};
use pls_core::process::{DataMetric, ProcessOptions, process_analysis, regression_bootstrap};
use pls_core::resample::{
    BlindfoldOptions, BootstrapOptions, PredictOptions, blindfold, bootstrap, cvpat, cvpat_compare,
    plspredict,
};
use pls_core::weighted::weighted_pls_by_column;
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
}

#[derive(Subcommand)]
enum Command {
    /// Estimate the PLS model and write results.json
    Run {
        #[arg(long)]
        project: PathBuf,
    },
    /// Bootstrap path coefficients, indirect effects, weights, loadings, reliability and R2
    Bootstrap {
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = 5000)]
        samples: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value_t = 0.95)]
        level: f64,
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
        #[arg(long)]
        a: f64,
        #[arg(long)]
        b: f64,
        #[arg(long, default_value_t = 500)]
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
        #[arg(long, default_value_t = 500)]
        permutations: usize,
        #[arg(long, default_value = "ce-fdh")]
        ceiling: String,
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
        #[arg(long, default_value_t = 500)]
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
        #[arg(long, default_value_t = 25)]
        max_iterations: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value_t = false)]
        weighted: bool,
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
        #[arg(long, default_value_t = 5000)]
        bootstrap: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value_t = false)]
        standardized: bool,
        #[arg(long, default_value_t = false)]
        no_controls: bool,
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
    Project::load(project_path).map_err(Into::into)
}

fn resolve(project: &Project, dataset: &Dataset) -> Result<ResolvedModel> {
    project.model.resolve(dataset).map_err(Into::into)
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

fn print_result(result: &PlsResult) {
    println!(
        "Converged: {} after {} iterations",
        result.converged, result.iterations
    );
    println!();
    println!(
        "{:<14} {:>8} {:>8} {:>8} {:>8} {:>8}",
        "Construct", "alpha", "rho_A", "rho_C", "AVE", "R2"
    );
    for (index, name) in result.construct_names.iter().enumerate() {
        let metric = &result.metrics[index];
        println!(
            "{:<14} {:>8.3} {:>8.3} {:>8.3} {:>8.3} {:>8.3}",
            name, metric.alpha, metric.rho_a, metric.rho_c, metric.ave, result.r2[index]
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
    println!("SRMR: {:.3}", result.srmr);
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
        bias_corrected: true,
    }
}

fn run_cli() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Run { project } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = estimate(&dataset, &model, &proj.options)?;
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
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = bootstrap(
                &dataset,
                &model,
                &proj.options,
                &BootstrapOptions {
                    samples,
                    seed,
                    level,
                    bias_corrected: true,
                },
            )?;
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
            let path = base(&project).join("bootstrap.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Blindfold { project, distance } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = blindfold(
                &dataset,
                &model,
                &proj.options,
                &BlindfoldOptions {
                    omission_distance: distance,
                },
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
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = plspredict(
                &dataset,
                &model,
                &proj.options,
                &PredictOptions {
                    folds,
                    repetitions,
                    seed,
                },
            )?;
            for indicator in &result.indicators {
                println!(
                    "{:<12} {:<12} RMSE={:>7.3} MAE={:>7.3} Q2={:>7.3} LM_RMSE={:>7.3}",
                    indicator.construct,
                    indicator.indicator,
                    indicator.rmse,
                    indicator.mae,
                    indicator.q2_predict,
                    indicator.lm_rmse
                );
            }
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
            let result = estimate(&dataset, &model, &proj.options)?;
            let result = ipma_with_scales(&dataset, &result, &model, target_index, scale)?;
            println!("Performance scale: {}", result.performance_scale);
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
            let path = base(&project).join("ipma.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
        }
        Command::Mga {
            project,
            group,
            a,
            b,
            permutations,
            bootstrap: bootstrap_samples,
            seed,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let options = MgaOptions {
                group_column: group,
                group_a: a,
                group_b: b,
                permutations,
                seed,
            };
            let result = mga(&dataset, &model, &proj.options, &options)?;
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
                let boot = mga_bootstrap(
                    &dataset,
                    &model,
                    &proj.options,
                    &options,
                    &bootstrap_options(bootstrap_samples, seed),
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
            let result = plsc(&dataset, &model, &proj.options)?;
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
                let boot = plsc_bootstrap(
                    &dataset,
                    &model,
                    &proj.options,
                    &bootstrap_options(bootstrap_samples, seed),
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
        } => {
            let (_proj, dataset) = load(&project)?;
            let ceiling = match ceiling.to_lowercase().as_str() {
                "ce-fdh" | "cefdh" => NcaCeiling::CeFdh,
                "cr-fdh" | "crfdh" => NcaCeiling::CrFdh,
                "cr-lp" | "crlp" => NcaCeiling::CrLp,
                other => bail!("unknown NCA ceiling {other}; use ce-fdh, cr-fdh or cr-lp"),
            };
            let result = nca(
                &dataset,
                &cause,
                &outcome,
                &NcaOptions {
                    steps: 100,
                    permutations,
                    seed: 42,
                    ceiling,
                },
            )?;
            println!(
                "{} -> {} ceiling={} d={:.3} p={:?}",
                result.cause,
                result.outcome,
                result.ceiling_type.label(),
                result.effect_size,
                result.p_value
            );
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
            let result = linear_regression(&dataset, &outcome, &predictors)?;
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
                let boot = regression_bootstrap(
                    &dataset,
                    &outcome,
                    &predictors,
                    &bootstrap_options(bootstrap_samples, seed),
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
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = cvpat(
                &dataset,
                &model,
                &proj.options,
                &PredictOptions {
                    folds,
                    repetitions,
                    seed,
                },
            )?;
            println!(
                "CVPAT PLS loss={:.4} benchmark loss={:.4} difference={:.4} t={:.3} df={} p={:.4}",
                result.model_loss,
                result.benchmark_loss,
                result.difference,
                result.t,
                result.df,
                result.p_value
            );
            for construct in &result.constructs {
                println!(
                    "{:<12} PLS={:>8.4} benchmark={:>8.4} difference={:>8.4}",
                    construct.construct,
                    construct.model_loss,
                    construct.benchmark_loss,
                    construct.difference
                );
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
            let result = cvpat_compare(
                &dataset,
                &model,
                &model_b,
                &proj.options,
                &PredictOptions {
                    folds,
                    repetitions,
                    seed,
                },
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
            permutations,
            seed,
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = micom(
                &dataset,
                &model,
                &proj.options,
                &group,
                &MicomOptions {
                    permutations,
                    seed,
                    alpha: 0.05,
                },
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
            let result = moderation(&dataset, &model, &proj.options, &spec)?;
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
            let outcome_column = dataset
                .column_index(&outcome)
                .with_context(|| format!("unknown column: {outcome}"))?;
            let y = dataset.column(outcome_column);
            let mut columns = Vec::new();
            for predictor in &predictors {
                let column = dataset
                    .column_index(predictor)
                    .with_context(|| format!("unknown column: {predictor}"))?;
                columns.push(dataset.column(column));
            }
            let result =
                logistic_regression(&y, &columns, &predictors, &LogisticOptions::default())?;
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
            let result = pca(&dataset, components)?;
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
            let result = minimum_sample_size(
                path,
                &PowerOptions {
                    alpha,
                    power,
                    two_tailed,
                },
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
            let result = cb_sem(&dataset, &model, &options)?;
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
                let boot = cb_sem_bootstrap(
                    &dataset,
                    &model,
                    &options,
                    &bootstrap_options(bootstrap_samples, seed),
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
            let result = cb_sem_mga(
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
            let result = pls_core::cbsem::cb_sem_invariance(
                &dataset,
                &model,
                &CbSemOptions::default(),
                &group,
                a,
                b,
                strict,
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
            let result = pls_core::cbsem::cb_sem_compare(
                &dataset,
                &model_a,
                &model_b,
                &CbSemOptions::default(),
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
            let result = gsca(&dataset, &model, &proj.options, &GscaOptions::default())?;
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
                let boot = gsca_bootstrap(
                    &dataset,
                    &model,
                    &proj.options,
                    &GscaOptions::default(),
                    &bootstrap_options(bootstrap_samples, seed),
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
            let result = ordpls(&dataset, &model, &proj.options)?;
            print_result(&result);
            let path = base(&project).join("ordpls.json");
            write_json(&path, &result)?;
            println!("Wrote {}", path.display());
            if bootstrap_samples > 0 {
                let boot = ordpls_bootstrap(
                    &dataset,
                    &model,
                    &proj.options,
                    &bootstrap_options(bootstrap_samples, seed),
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
            let result = cta_pls(
                &dataset,
                &model,
                &proj.options,
                &CtaOptions {
                    samples,
                    seed,
                    level: 0.95,
                    alpha,
                },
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
                let selection = fimix_select(
                    &dataset,
                    &model,
                    &proj.options,
                    &candidates,
                    repetitions,
                    max_iterations,
                    seed,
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
                fimix(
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
        } => {
            let (proj, dataset) = load(&project)?;
            let model = resolve(&proj, &dataset)?;
            let result = pls_pos(
                &dataset,
                &model,
                &proj.options,
                &PosOptions {
                    groups,
                    repetitions,
                    max_iterations,
                    seed,
                    criterion: if weighted {
                        PosCriterion::WeightedRSquares
                    } else {
                        PosCriterion::SumOfRSquares
                    },
                    min_group_size: 0,
                },
            )?;
            println!(
                "PLS-POS groups={} objective={:.3} criterion={:?} iterations={}",
                result.groups.len(),
                result.objective,
                result.criterion,
                result.iterations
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
        } => {
            let (_proj, dataset) = load(&project)?;
            let result = process_analysis(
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
                },
            )?;
            println!(
                "PROCESS: n={} factor={} bootstrap {}/{} successful",
                result.n,
                if standardized {
                    "standardized"
                } else {
                    "unstandardized"
                },
                result.successful,
                result.bootstrap_samples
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
            let result = gaussian_copula_regression(
                &dataset,
                &outcome,
                &predictors,
                &endogenous,
                &bootstrap_options(bootstrap_samples, seed),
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
            let result = gaussian_copula_pls(
                &dataset,
                &model,
                &proj.options,
                &[(from_index, to_index)],
                &bootstrap_options(bootstrap_samples, seed),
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
            let result = weighted_pls_by_column(&dataset, &model, &proj.options, &weight)?;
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
            let result = mediation(
                &dataset,
                &model,
                &proj.options,
                &from,
                &mediators,
                &to,
                &bootstrap_options(samples, seed),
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
            let text = std::fs::read_to_string(&second)
                .with_context(|| format!("reading second-stage model spec {}", second.display()))?;
            let second_spec: ModelSpec = serde_json::from_str(&text)
                .with_context(|| format!("parsing second-stage model spec {}", second.display()))?;
            let result =
                pls_core::higher_order::two_stage(&dataset, &model, &proj.options, &second_spec)?;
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
            let written = report::export(&dir, &title, &format, out.as_deref())?;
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
