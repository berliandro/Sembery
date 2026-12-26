//! Analysis launcher, saved results and report export.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use pls_core::advanced::{
    MgaOptions, NcaCeiling, NcaOptions, ipma_with_indicator_scales_with_cancel,
    linear_regression_with_cancel, mga_with_cancel, nca_with_cancel, plsc_with_cancel,
};
use pls_core::algorithm::{PlsResult, estimate_with_cancel};
use pls_core::cbsem::{
    CbSemMgaOptions, CbSemOptions, cb_sem_bootstrap_with_cancel, cb_sem_compare_with_cancel,
    cb_sem_invariance_with_cancel, cb_sem_mga_with_cancel, cb_sem_with_cancel,
};
use pls_core::copula::{gaussian_copula_pls_with_cancel, gaussian_copula_regression_with_cancel};
use pls_core::cta::{CtaOptions, cta_pls_with_cancel};
use pls_core::fimix::{FimixOptions, fimix_select_with_cancel, fimix_with_cancel};
use pls_core::gsca::{GscaOptions, gsca_bootstrap_with_cancel, gsca_with_cancel};
use pls_core::higher_order::two_stage_with_cancel;
use pls_core::logistic::{LogisticOptions, logistic_regression_with_cancel};
use pls_core::micom::{MicomOptions, micom_with_cancel};
use pls_core::model::{ConstructSpec, Mode, ModelSpec, PathSpec, ResolvedModel};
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
use pls_core::{Dataset, PlsError};
use pls_io::Project;
use pls_io::report::{self, ReportSection};
use serde::Serialize;
use serde_json::Value;

pub const RESULT_FILES: &[&str] = &[
    "results.json",
    "higher_order.json",
    "bootstrap.json",
    "blindfold.json",
    "predict.json",
    "cvpat.json",
    "cvpat_compare.json",
    "ipma.json",
    "mga.json",
    "mga_bootstrap.json",
    "plsc.json",
    "plsc_bootstrap.json",
    "nca.json",
    "regression.json",
    "regression_bootstrap.json",
    "logistic.json",
    "pca.json",
    "micom.json",
    "moderation.json",
    "mediation.json",
    "cta.json",
    "fimix.json",
    "fimix_selection.json",
    "pos.json",
    "process.json",
    "copula_regression.json",
    "copula_pls.json",
    "weighted.json",
    "ordpls.json",
    "ordpls_bootstrap.json",
    "gsca.json",
    "gsca_bootstrap.json",
    "cbsem.json",
    "cfa.json",
    "cbsem_bootstrap.json",
    "cfa_bootstrap.json",
    "cbsem_mga.json",
    "cbsem_invariance.json",
    "cbsem_compare.json",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnalysisKind {
    Pls,
    Bootstrap,
    Blindfold,
    Predict,
    Cvpat,
    Ipma,
    Mga,
    Plsc,
    Micom,
    Moderation,
    Mediation,
    Cta,
    Fimix,
    Pos,
    Regression,
    Logistic,
    Process,
    Nca,
    CopulaRegression,
    CopulaPls,
    Weighted,
    Ordpls,
    Gsca,
    Pca,
    Power,
    Cbsem,
    Cfa,
    CbsemMga,
    CbsemInvariance,
    CbsemCompare,
    CvpCompare,
    HigherOrder,
}

impl AnalysisKind {
    pub const ALL: [AnalysisKind; 32] = [
        AnalysisKind::Pls,
        AnalysisKind::Bootstrap,
        AnalysisKind::Blindfold,
        AnalysisKind::Predict,
        AnalysisKind::Cvpat,
        AnalysisKind::Ipma,
        AnalysisKind::Plsc,
        AnalysisKind::Mga,
        AnalysisKind::Micom,
        AnalysisKind::Moderation,
        AnalysisKind::Mediation,
        AnalysisKind::Cta,
        AnalysisKind::Fimix,
        AnalysisKind::Pos,
        AnalysisKind::Weighted,
        AnalysisKind::Ordpls,
        AnalysisKind::Gsca,
        AnalysisKind::Cbsem,
        AnalysisKind::Cfa,
        AnalysisKind::CbsemMga,
        AnalysisKind::CbsemInvariance,
        AnalysisKind::CbsemCompare,
        AnalysisKind::CvpCompare,
        AnalysisKind::Regression,
        AnalysisKind::Logistic,
        AnalysisKind::Process,
        AnalysisKind::Nca,
        AnalysisKind::CopulaRegression,
        AnalysisKind::CopulaPls,
        AnalysisKind::Pca,
        AnalysisKind::Power,
        AnalysisKind::HigherOrder,
    ];

    fn label_en(self) -> &'static str {
        match self {
            AnalysisKind::Pls => "PLS-SEM algorithm",
            AnalysisKind::Bootstrap => "Bootstrapping",
            AnalysisKind::Blindfold => "Blindfolding Q²",
            AnalysisKind::Predict => "PLSpredict",
            AnalysisKind::Cvpat => "CVPAT",
            AnalysisKind::Ipma => "IPMA",
            AnalysisKind::Mga => "MGA",
            AnalysisKind::Plsc => "PLSc",
            AnalysisKind::Micom => "MICOM",
            AnalysisKind::Moderation => "Moderation",
            AnalysisKind::Mediation => "Mediation (PLS)",
            AnalysisKind::Cta => "CTA-PLS",
            AnalysisKind::Fimix => "FIMIX-PLS",
            AnalysisKind::Pos => "PLS-POS",
            AnalysisKind::Regression => "Linear regression",
            AnalysisKind::Logistic => "Logistic regression",
            AnalysisKind::Process => "PROCESS path analysis",
            AnalysisKind::Nca => "NCA",
            AnalysisKind::CopulaRegression => "Gaussian copula regression",
            AnalysisKind::CopulaPls => "Gaussian copula PLS",
            AnalysisKind::Weighted => "Weighted PLS",
            AnalysisKind::Ordpls => "Ordinal PLS",
            AnalysisKind::Gsca => "GSCA",
            AnalysisKind::Pca => "PCA",
            AnalysisKind::Power => "Sample size / power",
            AnalysisKind::Cbsem => "CB-SEM",
            AnalysisKind::Cfa => "CFA",
            AnalysisKind::CbsemMga => "CB-SEM MGA",
            AnalysisKind::CbsemInvariance => "CB-SEM invariance",
            AnalysisKind::CbsemCompare => "CB-SEM model comparison",
            AnalysisKind::CvpCompare => "CVPAT model comparison",
            AnalysisKind::HigherOrder => "Higher-order (two-stage)",
        }
    }

    pub fn label(self) -> &'static str {
        crate::i18n::tr(self.label_en())
    }

    pub fn group(self) -> &'static str {
        match self {
            AnalysisKind::Pls
            | AnalysisKind::Bootstrap
            | AnalysisKind::Blindfold
            | AnalysisKind::Predict
            | AnalysisKind::Cvpat
            | AnalysisKind::Ipma
            | AnalysisKind::Plsc
            | AnalysisKind::Mga
            | AnalysisKind::Micom
            | AnalysisKind::Moderation
            | AnalysisKind::Mediation
            | AnalysisKind::Cta => "Core PLS & validity",
            AnalysisKind::Fimix | AnalysisKind::Pos => "Heterogeneity",
            AnalysisKind::Weighted
            | AnalysisKind::Ordpls
            | AnalysisKind::Gsca
            | AnalysisKind::Cbsem
            | AnalysisKind::Cfa
            | AnalysisKind::CbsemMga
            | AnalysisKind::CbsemInvariance
            | AnalysisKind::CbsemCompare
            | AnalysisKind::HigherOrder => "Estimators & CB-SEM",
            AnalysisKind::Regression
            | AnalysisKind::Logistic
            | AnalysisKind::Process
            | AnalysisKind::Nca
            | AnalysisKind::CopulaRegression
            | AnalysisKind::CopulaPls => "Regression, PROCESS & NCA",
            AnalysisKind::Pca | AnalysisKind::Power | AnalysisKind::CvpCompare => {
                "Utilities & comparison"
            }
        }
    }

    fn description_en(self) -> &'static str {
        match self {
            AnalysisKind::Pls => {
                "Estimate construct scores, weights, loadings, reliability and path coefficients."
            }
            AnalysisKind::Bootstrap => {
                "Resample observations for standard errors, confidence intervals and p-values of paths, weights, loadings, reliability, HTMT and R²."
            }
            AnalysisKind::Blindfold => {
                "Omission-based cross-validation giving communality and redundancy Q²."
            }
            AnalysisKind::Predict => {
                "Out-of-sample indicator prediction with PLS and linear-model benchmarks."
            }
            AnalysisKind::Cvpat => "Compare PLS prediction loss with the linear-model benchmark.",
            AnalysisKind::Ipma => {
                "Map total effects (importance) against rescaled indicator performance."
            }
            AnalysisKind::Mga => {
                "Test group differences in path coefficients (parametric, permutation and optional bootstrap)."
            }
            AnalysisKind::Plsc => {
                "Correct reflective construct correlations for measurement error."
            }
            AnalysisKind::Micom => {
                "Configural, compositional and scalar measurement invariance between two groups."
            }
            AnalysisKind::Moderation => "Two-stage interaction term with simple slopes.",
            AnalysisKind::Mediation => {
                "Direct, total and specific indirect effects with bootstrap intervals."
            }
            AnalysisKind::Cta => "Tetrad test for reflective versus formative measurement.",
            AnalysisKind::Fimix => {
                "Latent-class segmentation of the structural model with information criteria."
            }
            AnalysisKind::Pos => "Prediction-oriented deterministic segmentation of observations.",
            AnalysisKind::Regression => "OLS regression with optional bootstrap inference.",
            AnalysisKind::Logistic => "Binary logistic regression with Wald tests and AUC.",
            AnalysisKind::Process => {
                "One-step regression path analysis with bootstrap indirect effects."
            }
            AnalysisKind::Nca => {
                "Necessary condition analysis with CE-FDH, CR-FDH or CR-LP ceiling lines."
            }
            AnalysisKind::CopulaRegression => {
                "Gaussian copula control-function correction for regression."
            }
            AnalysisKind::CopulaPls => {
                "Gaussian copula term on a structural path of the PLS model."
            }
            AnalysisKind::Weighted => "PLS with sampling weights (WPLS).",
            AnalysisKind::Ordpls => "PLS on polychoric and polyserial correlations.",
            AnalysisKind::Gsca => {
                "Component-based SEM with alternating least squares and model fit."
            }
            AnalysisKind::Pca => "Principal component analysis of the observed variables.",
            AnalysisKind::Power => "Inverse-square-root minimum sample size.",
            AnalysisKind::Cbsem => "Maximum-likelihood covariance-based SEM.",
            AnalysisKind::Cfa => "Confirmatory factor analysis with freely correlated factors.",
            AnalysisKind::CbsemMga => {
                "Bootstrap multigroup comparison of CB-SEM path coefficients."
            }
            AnalysisKind::CbsemInvariance => {
                "Configural, metric, scalar and strict measurement invariance tests."
            }
            AnalysisKind::CbsemCompare => {
                "Likelihood-ratio, AIC and BIC comparison with a second project."
            }
            AnalysisKind::CvpCompare => {
                "CVPAT loss comparison, AIC/BIC and Akaike weights with a second project."
            }
            AnalysisKind::HigherOrder => {
                "Two-stage higher-order model: first-stage construct scores become indicators of a second-stage model built from the form or loaded from a ModelSpec JSON file."
            }
        }
    }

    pub fn description(self) -> &'static str {
        crate::i18n::tr(self.description_en())
    }

    /// Parses a short slug or a label (\`higher-order\`, \`cbsem\`, labels with
    /// spaces replaced by hyphens) into an analysis kind.
    pub fn from_slug(slug: &str) -> Option<Self> {
        let normalized = slug.trim().to_lowercase().replace('_', "-");
        match normalized.as_str() {
            "higher-order" | "higher-order-two-stage" | "higherorder" => Some(Self::HigherOrder),
            "pls" | "pls-sem" | "pls-sem-algorithm" => Some(Self::Pls),
            "bootstrap" | "bootstrapping" => Some(Self::Bootstrap),
            "predict" | "plspredict" | "plspredict-cvpat" => Some(Self::Predict),
            "cvpat" => Some(Self::Cvpat),
            "ipma" => Some(Self::Ipma),
            "cbsem" => Some(Self::Cbsem),
            "cfa" => Some(Self::Cfa),
            "fimix" => Some(Self::Fimix),
            _ => Self::ALL
                .iter()
                .copied()
                .find(|kind| kind.label_en().to_lowercase().replace(' ', "-") == normalized),
        }
    }

    /// SmartPLS 4-aligned default sample count for bootstrap-style fields.
    pub fn default_bootstrap_samples(self) -> usize {
        match self {
            AnalysisKind::Bootstrap => 10_000,
            AnalysisKind::Process => 500,
            AnalysisKind::Cbsem | AnalysisKind::Cfa | AnalysisKind::CbsemMga => 1000,
            // Bundled SmartPLS gscaBootstrappingAlgorithmSettings uses 500
            // samples; CTA and OrdPLS use their own 5000/1000 samples.
            AnalysisKind::Gsca => 500,
            AnalysisKind::Cta | AnalysisKind::Ordpls => 5000,
            _ => 5000,
        }
    }

    /// SmartPLS 4-aligned default iteration count where the form exposes one.
    pub fn default_max_iterations(self) -> usize {
        match self {
            AnalysisKind::Fimix => 5000,
            AnalysisKind::Pos => 1000,
            _ => 50,
        }
    }

    /// SmartPLS 4-aligned default permutation count.
    pub fn default_permutations(self) -> usize {
        match self {
            AnalysisKind::Nca => 5000,
            AnalysisKind::Mga | AnalysisKind::Micom => 1000,
            _ => 500,
        }
    }

    pub fn output_file(self) -> &'static str {
        match self {
            AnalysisKind::Pls => "results.json",
            AnalysisKind::Bootstrap => "bootstrap.json",
            AnalysisKind::Blindfold => "blindfold.json",
            AnalysisKind::Predict => "predict.json",
            AnalysisKind::Cvpat => "cvpat.json",
            AnalysisKind::Ipma => "ipma.json",
            AnalysisKind::Mga => "mga.json",
            AnalysisKind::Plsc => "plsc.json",
            AnalysisKind::Micom => "micom.json",
            AnalysisKind::Moderation => "moderation.json",
            AnalysisKind::Mediation => "mediation.json",
            AnalysisKind::Cta => "cta.json",
            AnalysisKind::Fimix => "fimix.json",
            AnalysisKind::Pos => "pos.json",
            AnalysisKind::Regression => "regression.json",
            AnalysisKind::Logistic => "logistic.json",
            AnalysisKind::Process => "process.json",
            AnalysisKind::Nca => "nca.json",
            AnalysisKind::CopulaRegression => "copula_regression.json",
            AnalysisKind::CopulaPls => "copula_pls.json",
            AnalysisKind::Weighted => "weighted.json",
            AnalysisKind::Ordpls => "ordpls.json",
            AnalysisKind::Gsca => "gsca.json",
            AnalysisKind::Pca => "pca.json",
            AnalysisKind::Power => "power.json",
            AnalysisKind::Cbsem => "cbsem.json",
            AnalysisKind::Cfa => "cfa.json",
            AnalysisKind::CbsemMga => "cbsem_mga.json",
            AnalysisKind::CbsemInvariance => "cbsem_invariance.json",
            AnalysisKind::CbsemCompare => "cbsem_compare.json",
            AnalysisKind::CvpCompare => "cvpat_compare.json",
            AnalysisKind::HigherOrder => "higher_order.json",
        }
    }
}

#[derive(Clone)]
pub struct AnalysisForm {
    pub kind: AnalysisKind,
    pub target: String,
    pub from: String,
    pub to: String,
    pub moderator: String,
    pub mediators: Vec<String>,
    pub controls: Vec<String>,
    pub predictors: Vec<String>,
    pub endogenous: Vec<String>,
    pub group_column: String,
    pub group_a: String,
    pub group_b: String,
    pub cause: String,
    pub outcome: String,
    pub weight_column: String,
    pub ceiling: NcaCeiling,
    pub nca_steps: usize,
    pub nca_bottleneck_steps: usize,
    pub other_project: String,
    pub bootstrap_samples: usize,
    pub confidence_method: ConfidenceMethod,
    pub two_sided: bool,
    pub significance_level: f64,
    pub parallel_processing: bool,
    pub complete_results: bool,
    pub save_per_sample: bool,
    pub fixed_seed: bool,
    pub seed: u64,
    pub folds: usize,
    pub repetitions: usize,
    pub prediction_type: PredictionType,
    pub max_iterations: usize,
    pub segments: usize,
    pub groups: usize,
    pub pos_search_depth: usize,
    pub pos_initial_separation: PosInitialSeparation,
    pub pos_pre_segmentation: bool,
    pub pos_criterion: PosCriterion,
    pub pos_target_construct: String,
    pub distance: usize,
    pub components: usize,
    pub permutations: usize,
    pub alpha: f64,
    pub path: f64,
    pub power: f64,
    pub two_tailed: bool,
    pub standardized: bool,
    pub raw: bool,
    pub strict: bool,
    pub no_controls: bool,
    pub select_segments: bool,
    pub run_bootstrap: bool,
    pub use_scale: bool,
    pub scale_min: String,
    pub scale_max: String,
    pub higher_order_name: String,
    pub higher_order_indicators: Vec<String>,
    pub higher_order_outcome: String,
    pub higher_order_use_file: bool,
    pub higher_order_spec_file: String,
    pub cbsem_cross_loadings: String,
    pub cbsem_correlated_residuals: String,
}

impl Default for AnalysisForm {
    fn default() -> Self {
        Self {
            kind: AnalysisKind::Pls,
            target: String::new(),
            from: String::new(),
            to: String::new(),
            moderator: String::new(),
            mediators: Vec::new(),
            controls: Vec::new(),
            predictors: Vec::new(),
            endogenous: Vec::new(),
            group_column: String::new(),
            group_a: "1".into(),
            group_b: "2".into(),
            cause: String::new(),
            outcome: String::new(),
            weight_column: String::new(),
            ceiling: NcaCeiling::CeFdh,
            nca_steps: 100,
            nca_bottleneck_steps: 10,
            other_project: String::new(),
            bootstrap_samples: 10_000,
            confidence_method: ConfidenceMethod::Percentile,
            two_sided: true,
            significance_level: 0.05,
            parallel_processing: true,
            complete_results: true,
            save_per_sample: false,
            fixed_seed: true,
            seed: 42,
            folds: 10,
            repetitions: 10,
            prediction_type: PredictionType::EarliestAntecedents,
            max_iterations: 50,
            segments: 2,
            groups: 2,
            pos_search_depth: 1000,
            pos_initial_separation: PosInitialSeparation::RandomAssignment,
            pos_pre_segmentation: false,
            pos_criterion: PosCriterion::SumOfRSquares,
            pos_target_construct: String::new(),
            distance: 7,
            components: 0,
            permutations: 500,
            alpha: 0.05,
            path: 0.3,
            power: 0.8,
            two_tailed: true,
            standardized: false,
            raw: false,
            strict: false,
            no_controls: false,
            select_segments: false,
            run_bootstrap: false,
            use_scale: false,
            scale_min: "1".into(),
            scale_max: "5".into(),
            higher_order_name: "HIGHER_ORDER".into(),
            higher_order_indicators: Vec::new(),
            higher_order_outcome: String::new(),
            higher_order_use_file: false,
            higher_order_spec_file: String::new(),
            cbsem_cross_loadings: String::new(),
            cbsem_correlated_residuals: String::new(),
        }
    }
}

fn bootstrap_options(form: &AnalysisForm) -> BootstrapOptions {
    let seed = if form.fixed_seed {
        form.seed
    } else {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos() as u64)
            .unwrap_or(form.seed)
    };
    BootstrapOptions {
        samples: form.bootstrap_samples.max(1),
        seed,
        level: (1.0 - form.significance_level).clamp(0.01, 0.9999),
        bias_corrected: false,
        confidence_method: form.confidence_method,
        two_sided: form.two_sided,
    }
}

fn push<T: Serialize>(
    outputs: &mut Vec<(String, Value)>,
    file: &str,
    value: &T,
) -> Result<(), String> {
    let json = serde_json::to_value(value).map_err(|error| error.to_string())?;
    outputs.push((file.to_string(), json));
    Ok(())
}

fn index_of(model: &ResolvedModel, name: &str) -> Result<usize, String> {
    model
        .constructs
        .iter()
        .position(|construct| construct.name == name)
        .ok_or_else(|| format!("Choose a construct (missing: {name})"))
}

fn column_index(dataset: &Dataset, name: &str) -> Result<usize, String> {
    dataset
        .column_index(name)
        .ok_or_else(|| format!("Choose a data column (missing: {name})"))
}

fn parse_f64(label: &str, value: &str) -> Result<f64, String> {
    value
        .trim()
        .parse::<f64>()
        .map_err(|_| format!("{label} must be a number (got {value:?})"))
}

fn validate_columns(dataset: &Dataset, names: &[String], what: &str) -> Result<(), String> {
    if names.is_empty() {
        return Err(format!("Select at least one {what}"));
    }
    for name in names {
        column_index(dataset, name)?;
    }
    Ok(())
}

fn validate_constructs(model: &ResolvedModel, names: &[String], what: &str) -> Result<(), String> {
    if names.is_empty() {
        return Err(format!("Select at least one {what}"));
    }
    for name in names {
        index_of(model, name)?;
    }
    Ok(())
}

fn load_other_project(
    path: &str,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Project, String> {
    if path.trim().is_empty() {
        return Err(crate::i18n::tr("Choose the second project file (project.json)").into());
    }
    match pls_io::read_json_with_cancel(Path::new(path.trim()), cancel) {
        Ok(project) => Ok(project),
        Err(PlsError::Data(error)) => Err(format!("Second project is not valid: {error}")),
        Err(error) => Err(format!("Could not read second project: {error}")),
    }
}

fn load_second_stage_spec(
    path: &str,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<ModelSpec, String> {
    match pls_io::read_json_with_cancel(Path::new(path.trim()), cancel) {
        Ok(spec) => Ok(spec),
        Err(PlsError::Data(error)) => Err(format!("Second-stage model spec is not valid: {error}")),
        Err(error) => Err(format!("Could not read second-stage model spec: {error}")),
    }
}

fn parse_pair_list(text: &str, label: &str) -> Result<Vec<(String, String)>, String> {
    let mut pairs = Vec::new();
    for part in text
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
    {
        let Some((left, right)) = part.split_once('=') else {
            return Err(format!("{label} must look like A=B (got {part:?})"));
        };
        let (left, right) = (left.trim(), right.trim());
        if left.is_empty() || right.is_empty() {
            return Err(format!("{label} must look like A=B (got {part:?})"));
        }
        pairs.push((left.to_string(), right.to_string()));
    }
    Ok(pairs)
}

/// Runs the selected analysis, returning the saved files as JSON values.
/// The caller writes them to disk with `save_outputs`.
pub fn run_analysis(
    project: &Project,
    dataset: &Dataset,
    form: &AnalysisForm,
) -> Result<Vec<(String, Value)>, String> {
    run_analysis_inner(project, dataset, form, None)
}

/// Runs an analysis with a cooperative cancellation flag checked inside the
/// long-running resampling loops (bootstrap, blindfold, PLSpredict, CVPAT).
pub fn run_analysis_with_cancel(
    project: &Project,
    dataset: &Dataset,
    form: &AnalysisForm,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<Vec<(String, Value)>, String> {
    run_analysis_inner(project, dataset, form, Some(cancel))
}

fn run_analysis_inner(
    project: &Project,
    dataset: &Dataset,
    form: &AnalysisForm,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<(String, Value)>, String> {
    let model = project
        .model
        .resolve(dataset)
        .map_err(|error| error.to_string())?;
    let mut outputs = Vec::new();
    match form.kind {
        AnalysisKind::Pls => {
            let result = estimate_with_cancel(dataset, &model, &project.options, cancel)
                .map_err(|e| e.to_string())?;
            push(&mut outputs, "results.json", &result)?;
        }
        AnalysisKind::Bootstrap => {
            let result = bootstrap_with_cancel(
                dataset,
                &model,
                &project.options,
                &bootstrap_options(form),
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "bootstrap.json", &result)?;
        }
        AnalysisKind::Blindfold => {
            let result = blindfold_with_cancel(
                dataset,
                &model,
                &project.options,
                &BlindfoldOptions {
                    omission_distance: form.distance.max(2),
                },
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "blindfold.json", &result)?;
        }
        AnalysisKind::Predict => {
            let result = plspredict_with_cancel(
                dataset,
                &model,
                &project.options,
                &PredictOptions {
                    folds: form.folds.max(2),
                    repetitions: form.repetitions.max(1),
                    seed: form.seed,
                    prediction_type: form.prediction_type,
                },
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "predict.json", &result)?;
        }
        AnalysisKind::Cvpat => {
            let result = cvpat_with_cancel(
                dataset,
                &model,
                &project.options,
                &PredictOptions {
                    folds: form.folds.max(2),
                    repetitions: form.repetitions.max(1),
                    seed: form.seed,
                    prediction_type: form.prediction_type,
                },
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "cvpat.json", &result)?;
        }
        AnalysisKind::Ipma => {
            let target = index_of(&model, &form.target)?;
            let scale = if form.use_scale {
                Some((
                    parse_f64("Scale minimum", &form.scale_min)?,
                    parse_f64("Scale maximum", &form.scale_max)?,
                ))
            } else {
                None
            };
            let base = estimate_with_cancel(dataset, &model, &project.options, cancel)
                .map_err(|e| e.to_string())?;
            let indicator_scales: BTreeMap<String, (f64, f64)> = project
                .indicator_settings
                .iter()
                .filter_map(
                    |(name, settings)| match (settings.scale_min, settings.scale_max) {
                        (Some(min), Some(max))
                            if min.is_finite()
                                && max.is_finite()
                                && max > min
                                && dataset.column_index(name).is_some() =>
                        {
                            Some((name.clone(), (min, max)))
                        }
                        _ => None,
                    },
                )
                .collect();
            let result = ipma_with_indicator_scales_with_cancel(
                dataset,
                &base,
                &model,
                target,
                &indicator_scales,
                scale,
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "ipma.json", &result)?;
        }
        AnalysisKind::Mga => {
            let group_column = if form.group_column.is_empty() {
                return Err(crate::i18n::tr("Choose a group column").into());
            } else {
                form.group_column.clone()
            };
            column_index(dataset, &group_column)?;
            let options = MgaOptions {
                group_column,
                group_a: parse_f64("Group A value", &form.group_a)?,
                group_b: parse_f64("Group B value", &form.group_b)?,
                permutations: form.permutations,
                seed: form.seed,
            };
            let result = mga_with_cancel(dataset, &model, &project.options, &options, cancel)
                .map_err(|e| e.to_string())?;
            push(&mut outputs, "mga.json", &result)?;
            if form.run_bootstrap {
                if cancel.is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Relaxed)) {
                    return Err("calculation cancelled".into());
                }
                let boot = mga_bootstrap_with_cancel(
                    dataset,
                    &model,
                    &project.options,
                    &options,
                    &bootstrap_options(form),
                    cancel,
                )
                .map_err(|e| e.to_string())?;
                push(&mut outputs, "mga_bootstrap.json", &boot)?;
            }
        }
        AnalysisKind::Plsc => {
            let result = plsc_with_cancel(dataset, &model, &project.options, cancel)
                .map_err(|e| e.to_string())?;
            push(&mut outputs, "plsc.json", &result)?;
            if form.run_bootstrap {
                if cancel.is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Relaxed)) {
                    return Err("calculation cancelled".into());
                }
                let boot = plsc_bootstrap_with_cancel(
                    dataset,
                    &model,
                    &project.options,
                    &bootstrap_options(form),
                    cancel,
                )
                .map_err(|e| e.to_string())?;
                push(&mut outputs, "plsc_bootstrap.json", &boot)?;
            }
        }
        AnalysisKind::Micom => {
            let group_column = if form.group_column.is_empty() {
                return Err(crate::i18n::tr("Choose a group column").into());
            } else {
                form.group_column.clone()
            };
            column_index(dataset, &group_column)?;
            let result = micom_with_cancel(
                dataset,
                &model,
                &project.options,
                &group_column,
                &MicomOptions {
                    permutations: form.permutations.max(1),
                    seed: form.seed,
                    alpha: 0.05,
                },
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "micom.json", &result)?;
        }
        AnalysisKind::Moderation => {
            let spec = InteractionSpec {
                from: index_of(&model, &form.from)?,
                moderator: index_of(&model, &form.moderator)?,
                to: index_of(&model, &form.to)?,
            };
            let result = moderation_with_cancel(dataset, &model, &project.options, &spec, cancel)
                .map_err(|e| e.to_string())?;
            push(&mut outputs, "moderation.json", &result)?;
        }
        AnalysisKind::Mediation => {
            validate_constructs(&model, &form.mediators, "mediator")?;
            let result = mediation_with_cancel(
                dataset,
                &model,
                &project.options,
                &form.from,
                &form.mediators,
                &form.to,
                &bootstrap_options(form),
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "mediation.json", &result)?;
        }
        AnalysisKind::Cta => {
            let result = cta_pls_with_cancel(
                dataset,
                &model,
                &project.options,
                &CtaOptions {
                    samples: form.bootstrap_samples.max(1),
                    seed: form.seed,
                    level: 0.95,
                    alpha: form.alpha,
                },
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "cta.json", &result)?;
        }
        AnalysisKind::Fimix => {
            if form.select_segments {
                let candidates: Vec<usize> = (1..=form.segments.max(1)).collect();
                let selection = fimix_select_with_cancel(
                    dataset,
                    &model,
                    &project.options,
                    &candidates,
                    form.repetitions.max(1),
                    form.max_iterations.max(1),
                    form.seed,
                    cancel,
                )
                .map_err(|e| e.to_string())?;
                let best = selection
                    .candidates
                    .iter()
                    .find(|candidate| candidate.segments == selection.best_bic_segments)
                    .cloned()
                    .ok_or_else(|| {
                        crate::i18n::tr("Selected FIMIX model is missing").to_string()
                    })?;
                push(&mut outputs, "fimix_selection.json", &selection)?;
                push(&mut outputs, "fimix.json", &best)?;
            } else {
                let result = fimix_with_cancel(
                    dataset,
                    &model,
                    &project.options,
                    &FimixOptions {
                        segments: form.segments.max(1),
                        repetitions: form.repetitions.max(1),
                        max_iterations: form.max_iterations.max(1),
                        tolerance: 1e-7,
                        seed: form.seed,
                    },
                    cancel,
                )
                .map_err(|e| e.to_string())?;
                push(&mut outputs, "fimix.json", &result)?;
            }
        }
        AnalysisKind::Pos => {
            let result = pls_pos_with_cancel(
                dataset,
                &model,
                &project.options,
                &PosOptions {
                    groups: form.groups.max(2),
                    repetitions: form.repetitions.max(1),
                    max_iterations: form.max_iterations.max(1),
                    seed: form.seed,
                    criterion: form.pos_criterion,
                    min_group_size: 0,
                    search_depth: form.pos_search_depth.max(1),
                    initial_separation: form.pos_initial_separation,
                    pre_segmentation: form.pos_pre_segmentation,
                    fimix: pls_core::fimix::FimixOptions {
                        seed: form.seed,
                        ..pls_core::fimix::FimixOptions::default()
                    },
                    target_construct: {
                        let name = form.pos_target_construct.trim();
                        if name.is_empty() {
                            None
                        } else {
                            Some(name.to_string())
                        }
                    },
                },
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "pos.json", &result)?;
        }
        AnalysisKind::Weighted => {
            let weight_column = if form.weight_column.is_empty() {
                return Err(crate::i18n::tr("Choose a weight column").into());
            } else {
                form.weight_column.clone()
            };
            let result = weighted_pls_by_column_with_cancel(
                dataset,
                &model,
                &project.options,
                &weight_column,
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "weighted.json", &result)?;
        }
        AnalysisKind::Ordpls => {
            let result = ordpls_with_cancel(dataset, &model, &project.options, cancel)
                .map_err(|e| e.to_string())?;
            push(&mut outputs, "ordpls.json", &result)?;
            if form.run_bootstrap {
                let boot = ordpls_bootstrap_with_cancel(
                    dataset,
                    &model,
                    &project.options,
                    &bootstrap_options(form),
                    cancel,
                )
                .map_err(|e| e.to_string())?;
                push(&mut outputs, "ordpls_bootstrap.json", &boot)?;
            }
        }
        AnalysisKind::Gsca => {
            let options = GscaOptions::default();
            let result = gsca_with_cancel(dataset, &model, &project.options, &options, cancel)
                .map_err(|e| e.to_string())?;
            push(&mut outputs, "gsca.json", &result)?;
            if form.run_bootstrap {
                let boot = gsca_bootstrap_with_cancel(
                    dataset,
                    &model,
                    &project.options,
                    &options,
                    &bootstrap_options(form),
                    cancel,
                )
                .map_err(|e| e.to_string())?;
                push(&mut outputs, "gsca_bootstrap.json", &boot)?;
            }
        }
        AnalysisKind::Cbsem | AnalysisKind::Cfa => {
            let is_cfa = form.kind == AnalysisKind::Cfa;
            let options = CbSemOptions {
                standardize: !form.raw,
                cross_loadings: parse_pair_list(
                    &form.cbsem_cross_loadings,
                    "Cross-loading (indicator=construct)",
                )?,
                correlated_residuals: parse_pair_list(
                    &form.cbsem_correlated_residuals,
                    "Correlated residual (indicatorA=indicatorB)",
                )?,
                ..CbSemOptions::default()
            };
            let result =
                cb_sem_with_cancel(dataset, &model, &options, cancel).map_err(|e| e.to_string())?;
            let file = if is_cfa { "cfa.json" } else { "cbsem.json" };
            push(&mut outputs, file, &result)?;
            if form.run_bootstrap {
                let boot = cb_sem_bootstrap_with_cancel(
                    dataset,
                    &model,
                    &options,
                    &bootstrap_options(form),
                    cancel,
                )
                .map_err(|e| e.to_string())?;
                let file = if is_cfa {
                    "cfa_bootstrap.json"
                } else {
                    "cbsem_bootstrap.json"
                };
                push(&mut outputs, file, &boot)?;
            }
        }
        AnalysisKind::CbsemMga => {
            let group_column = if form.group_column.is_empty() {
                return Err(crate::i18n::tr("Choose a group column").into());
            } else {
                form.group_column.clone()
            };
            column_index(dataset, &group_column)?;
            let result = cb_sem_mga_with_cancel(
                dataset,
                &model,
                &CbSemOptions::default(),
                &CbSemMgaOptions {
                    group_column,
                    group_a: parse_f64("Group A value", &form.group_a)?,
                    group_b: parse_f64("Group B value", &form.group_b)?,
                    samples: form.bootstrap_samples.max(1),
                    seed: form.seed,
                },
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "cbsem_mga.json", &result)?;
        }
        AnalysisKind::CbsemInvariance => {
            let group_column = if form.group_column.is_empty() {
                return Err(crate::i18n::tr("Choose a group column").into());
            } else {
                form.group_column.clone()
            };
            column_index(dataset, &group_column)?;
            let result = cb_sem_invariance_with_cancel(
                dataset,
                &model,
                &CbSemOptions::default(),
                &group_column,
                parse_f64("Group A value", &form.group_a)?,
                parse_f64("Group B value", &form.group_b)?,
                form.strict,
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "cbsem_invariance.json", &result)?;
        }
        AnalysisKind::CbsemCompare => {
            let other = load_other_project(&form.other_project, cancel)?;
            let other_model = other.model.resolve(dataset).map_err(|e| e.to_string())?;
            let result = cb_sem_compare_with_cancel(
                dataset,
                &model,
                &other_model,
                &CbSemOptions::default(),
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "cbsem_compare.json", &result)?;
        }
        AnalysisKind::CvpCompare => {
            let other = load_other_project(&form.other_project, cancel)?;
            let other_model = other.model.resolve(dataset).map_err(|e| e.to_string())?;
            let result = cvpat_compare_with_cancel(
                dataset,
                &model,
                &other_model,
                &project.options,
                &PredictOptions {
                    folds: form.folds.max(2),
                    repetitions: form.repetitions.max(1),
                    seed: form.seed,
                    prediction_type: form.prediction_type,
                },
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "cvpat_compare.json", &result)?;
        }
        AnalysisKind::Regression => {
            validate_columns(dataset, &form.predictors, "predictor")?;
            if form.outcome.is_empty() {
                return Err(crate::i18n::tr("Choose an outcome column").into());
            }
            let result =
                linear_regression_with_cancel(dataset, &form.outcome, &form.predictors, cancel)
                    .map_err(|e| e.to_string())?;
            push(&mut outputs, "regression.json", &result)?;
            if form.run_bootstrap {
                let boot = regression_bootstrap_with_cancel(
                    dataset,
                    &form.outcome,
                    &form.predictors,
                    &bootstrap_options(form),
                    cancel,
                )
                .map_err(|e| e.to_string())?;
                push(&mut outputs, "regression_bootstrap.json", &boot)?;
            }
        }
        AnalysisKind::Logistic => {
            validate_columns(dataset, &form.predictors, "predictor")?;
            let outcome_column = column_index(dataset, &form.outcome)?;
            let y = dataset
                .column_with_cancel(outcome_column, cancel)
                .map_err(|e| e.to_string())?;
            let mut columns = Vec::new();
            for predictor in &form.predictors {
                let column = column_index(dataset, predictor)?;
                columns.push(
                    dataset
                        .column_with_cancel(column, cancel)
                        .map_err(|e| e.to_string())?,
                );
            }
            let result = logistic_regression_with_cancel(
                &y,
                &columns,
                &form.predictors,
                &LogisticOptions::default(),
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "logistic.json", &result)?;
        }
        AnalysisKind::Process => {
            if form.outcome.is_empty() {
                return Err(crate::i18n::tr("Choose an outcome column").into());
            }
            validate_columns(dataset, &form.predictors, "predictor")?;
            validate_columns(dataset, &form.mediators, "mediator")?;
            let result = process_analysis_with_cancel(
                dataset,
                &ProcessOptions {
                    predictors: form.predictors.clone(),
                    mediators: form.mediators.clone(),
                    outcome: form.outcome.clone(),
                    controls: form.controls.clone(),
                    bootstrap_samples: form.bootstrap_samples.max(1),
                    seed: form.seed,
                    level: 0.95,
                    metric: if form.standardized {
                        DataMetric::Standardized
                    } else {
                        DataMetric::Unstandardized
                    },
                    consider_control_variables: !form.no_controls,
                    confidence_method: form.confidence_method,
                },
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "process.json", &result)?;
        }
        AnalysisKind::Nca => {
            let result = nca_with_cancel(
                dataset,
                &form.cause,
                &form.outcome,
                &NcaOptions {
                    steps: form.nca_steps.max(1),
                    bottleneck_steps: form.nca_bottleneck_steps.max(1),
                    permutations: form.permutations,
                    seed: form.seed,
                    ceiling: form.ceiling,
                },
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "nca.json", &result)?;
        }
        AnalysisKind::CopulaRegression => {
            validate_columns(dataset, &form.predictors, "predictor")?;
            if form.outcome.is_empty() {
                return Err(crate::i18n::tr("Choose an outcome column").into());
            }
            let result = gaussian_copula_regression_with_cancel(
                dataset,
                &form.outcome,
                &form.predictors,
                &form.endogenous,
                &bootstrap_options(form),
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "copula_regression.json", &result)?;
        }
        AnalysisKind::CopulaPls => {
            let from = index_of(&model, &form.from)?;
            let to = index_of(&model, &form.to)?;
            let result = gaussian_copula_pls_with_cancel(
                dataset,
                &model,
                &project.options,
                &[(from, to)],
                &bootstrap_options(form),
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "copula_pls.json", &result)?;
        }
        AnalysisKind::Pca => {
            let result =
                pca_with_cancel(dataset, form.components, cancel).map_err(|e| e.to_string())?;
            push(&mut outputs, "pca.json", &result)?;
        }
        AnalysisKind::HigherOrder => {
            let second_spec: ModelSpec = if form.higher_order_use_file {
                let path = form.higher_order_spec_file.trim();
                if path.is_empty() {
                    return Err(
                        crate::i18n::tr("Choose the second-stage ModelSpec JSON file").into(),
                    );
                }
                load_second_stage_spec(path, cancel)?
            } else {
                let name = form.higher_order_name.trim();
                if name.is_empty() {
                    return Err(
                        crate::i18n::tr("Type a name for the higher-order construct").into(),
                    );
                }
                validate_constructs(
                    &model,
                    &form.higher_order_indicators,
                    "higher-order indicator",
                )?;
                if form.higher_order_indicators.iter().any(|item| item == name) {
                    return Err(crate::i18n::tr(
                        "The higher-order construct name must differ from its indicators",
                    )
                    .into());
                }
                if form.higher_order_outcome.is_empty() {
                    return Err(crate::i18n::tr("Choose an outcome construct").into());
                }
                index_of(&model, &form.higher_order_outcome)?;
                if form
                    .higher_order_indicators
                    .contains(&form.higher_order_outcome)
                {
                    return Err(
                        crate::i18n::tr("The outcome construct cannot also be an indicator of the higher-order construct").into(),
                    );
                }
                if form.higher_order_outcome == name {
                    return Err(crate::i18n::tr(
                        "The higher-order construct name must differ from the outcome construct",
                    )
                    .into());
                }
                ModelSpec {
                    name: format!("{} - higher-order second stage", project.model.name),
                    constructs: vec![
                        ConstructSpec {
                            name: name.to_string(),
                            indicators: form.higher_order_indicators.clone(),
                            mode: Mode::A,
                        },
                        ConstructSpec {
                            name: form.higher_order_outcome.clone(),
                            indicators: vec![form.higher_order_outcome.clone()],
                            mode: Mode::A,
                        },
                    ],
                    paths: vec![PathSpec {
                        from: name.to_string(),
                        to: form.higher_order_outcome.clone(),
                    }],
                }
            };
            let result =
                two_stage_with_cancel(dataset, &model, &project.options, &second_spec, cancel)
                    .map_err(|error| error.to_string())?;
            push(&mut outputs, "higher_order.json", &result)?;
        }
        AnalysisKind::Power => {
            let result = minimum_sample_size_with_cancel(
                form.path,
                &PowerOptions {
                    alpha: form.alpha,
                    power: form.power,
                    two_tailed: form.two_tailed,
                },
                cancel,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "power.json", &result)?;
        }
    }
    Ok(outputs)
}

pub fn save_outputs(dir: &Path, outputs: &[(String, Value)]) -> Result<(), String> {
    for (file, value) in outputs {
        let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
        std::fs::write(dir.join(file), text).map_err(|e| format!("writing {file}: {e}"))?;
    }
    Ok(())
}

pub fn load_results(dir: &Path) -> BTreeMap<String, Value> {
    load_results_with_cancel(dir, None).unwrap_or_default()
}

/// Cooperative-cancellable variant of [`load_results`]: every saved result
/// JSON is read and parsed through `pls_io::read_json_with_cancel`; cancellation
/// aborts the scan instead of returning a partial map. Missing or malformed
/// result files are skipped like the legacy wrapper.
pub fn load_results_with_cancel(
    dir: &Path,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<BTreeMap<String, Value>> {
    if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        return Err(PlsError::Cancelled);
    }
    let mut map = BTreeMap::new();
    for (index, file) in RESULT_FILES.iter().enumerate() {
        if index % 8 == 0 && cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            return Err(PlsError::Cancelled);
        }
        match pls_io::read_json_with_cancel::<Value>(&dir.join(file), cancel) {
            Ok(value) => {
                map.insert((*file).to_string(), value);
            }
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => {}
        }
    }
    Ok(map)
}

pub fn load_pls_result(dir: &Path) -> Option<PlsResult> {
    load_pls_result_with_cancel(dir, None).unwrap_or(None)
}

/// Cooperative-cancellable variant of [`load_pls_result`]: malformed or
/// missing `results.json` returns `Ok(None)`, cancellation returns
/// `Err(PlsError::Cancelled)`.
pub fn load_pls_result_with_cancel(
    dir: &Path,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Option<PlsResult>> {
    match pls_io::read_json_with_cancel::<PlsResult>(&dir.join("results.json"), cancel) {
        Ok(result) => Ok(Some(result)),
        Err(PlsError::Cancelled) => Err(PlsError::Cancelled),
        Err(_) => Ok(None),
    }
}

pub fn humanize(stem: &str) -> String {
    let mapped = |part: &str| -> Option<&'static str> {
        match part {
            "cbsem" => Some("CB-SEM"),
            "cfa" => Some("CFA"),
            "gsca" => Some("GSCA"),
            "ordpls" => Some("OrdPLS"),
            "fimix" => Some("FIMIX-PLS"),
            "pos" => Some("PLS-POS"),
            "ipma" => Some("IPMA"),
            "mga" => Some("MGA"),
            "plsc" => Some("PLSc"),
            "micom" => Some("MICOM"),
            "cta" => Some("CTA-PLS"),
            "nca" => Some("NCA"),
            "pca" => Some("PCA"),
            "cvpat" => Some("CVPAT"),
            "wpls" => Some("WPLS"),
            _ => None,
        }
    };
    stem.trim_end_matches(".json")
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            if let Some(fixed) = mapped(part) {
                return fixed.to_string();
            }
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Report sections assembled from every saved JSON result in the folder.
pub fn collect_report_sections(dir: &Path, title: &str) -> Vec<ReportSection> {
    let mut sections = Vec::new();
    if let Some(result) = load_pls_result(dir) {
        sections.extend(report::sections_from_pls(title, &result));
    }
    let saved = load_results(dir);
    for file in RESULT_FILES {
        if *file == "results.json" {
            continue;
        }
        if let Some(value) = saved.get(*file).cloned() {
            let label = humanize(file);
            match *file {
                "bootstrap.json" => {
                    sections.extend(report::sections_from_bootstrap(&label, &value));
                }
                "predict.json" => {
                    sections.extend(report::sections_from_predict(&label, &value));
                }
                "cvpat.json" => {
                    sections.extend(report::sections_from_cvpat(&label, &value));
                }
                "ipma.json" => {
                    sections.extend(report::sections_from_ipma(&label, &value));
                }
                "nca.json" => {
                    sections.extend(report::sections_from_nca(&label, &value));
                }
                _ => {
                    sections.extend(report::sections_from_json(&label, &value));
                }
            }
        }
    }
    sections
}

/// Exports the report in the requested format (`html`, `md`, `csv`, `xlsx`,
/// `docx` or `all`).
pub fn export_report(
    dir: &Path,
    title: &str,
    format: &str,
    out: Option<&Path>,
) -> Result<Vec<PathBuf>, String> {
    let sections = collect_report_sections(dir, title);
    let mut written = Vec::new();
    for requested in format.split(',') {
        let requested = requested.trim().to_lowercase();
        let (default_name, kind) = match requested.as_str() {
            "html" => ("report.html", "html"),
            "md" | "markdown" => ("report.md", "md"),
            "csv" => ("report.csv", "csv"),
            "xlsx" | "excel" => ("report.xlsx", "xlsx"),
            "docx" | "word" => ("report.docx", "docx"),
            "all" => {
                let paths = export_report(dir, title, "html,md,csv,xlsx,docx", None)?;
                return Ok(paths);
            }
            other => return Err(format!("Unknown report format: {other}")),
        };
        let path = out
            .map(Path::to_path_buf)
            .unwrap_or_else(|| dir.join(default_name));
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match kind {
            "html" => std::fs::write(&path, report::render_html(title, &sections))
                .map_err(|e| e.to_string())?,
            "md" => std::fs::write(&path, report::render_markdown(title, &sections))
                .map_err(|e| e.to_string())?,
            "csv" => {
                std::fs::write(&path, report::render_csv(&sections)).map_err(|e| e.to_string())?
            }
            "xlsx" => report::write_xlsx(&path, title, &sections).map_err(|e| e.to_string())?,
            "docx" => report::write_docx(&path, title, &sections).map_err(|e| e.to_string())?,
            _ => {}
        }
        written.push(path);
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pls_io::formats::{IndicatorSettings, ScaleType};

    #[test]
    fn analysis_dialog_slug_aliases_resolve() {
        assert_eq!(AnalysisKind::from_slug("pls"), Some(AnalysisKind::Pls));
        assert_eq!(
            AnalysisKind::from_slug("bootstrap"),
            Some(AnalysisKind::Bootstrap)
        );
        assert_eq!(AnalysisKind::from_slug("ipma"), Some(AnalysisKind::Ipma));
        assert_eq!(
            AnalysisKind::from_slug("predict"),
            Some(AnalysisKind::Predict)
        );
        assert_eq!(AnalysisKind::from_slug("cvpat"), Some(AnalysisKind::Cvpat));
    }

    #[test]
    fn bootstrap_options_use_significance_level_and_seed_settings() {
        let mut form = AnalysisForm::default();
        let options = bootstrap_options(&form);
        assert_eq!(options.samples, 10_000);
        assert_eq!(options.seed, 42);
        assert!((options.level - 0.95).abs() < 1e-12);
        form.significance_level = 0.10;
        assert!((bootstrap_options(&form).level - 0.90).abs() < 1e-12);
        form.kind = AnalysisKind::Bootstrap;
        assert_eq!(form.kind.default_bootstrap_samples(), 10_000);
    }

    #[test]
    fn ipma_analysis_uses_per_indicator_project_scales() {
        let rows: Vec<Vec<f64>> = (0..12)
            .map(|index| {
                let x = index as f64 + 1.0;
                vec![x, x + 0.5, 2.0 * x]
            })
            .collect();
        let dataset = Dataset::new(vec!["x1".into(), "x2".into(), "y1".into()], rows).unwrap();
        let mut project = Project::new(
            "ipma scales",
            "data.csv",
            ModelSpec {
                name: "model".into(),
                constructs: vec![
                    ConstructSpec {
                        name: "X".into(),
                        indicators: vec!["x1".into(), "x2".into()],
                        mode: Mode::A,
                    },
                    ConstructSpec {
                        name: "Y".into(),
                        indicators: vec!["y1".into()],
                        mode: Mode::A,
                    },
                ],
                paths: vec![PathSpec {
                    from: "X".into(),
                    to: "Y".into(),
                }],
            },
        );
        project.indicator_settings.insert(
            "x1".into(),
            IndicatorSettings::new(ScaleType::Metric, Some(0.0), Some(10.0)),
        );
        project.indicator_settings.insert(
            "x2".into(),
            IndicatorSettings::new(ScaleType::Metric, Some(0.0), Some(20.0)),
        );
        let form = AnalysisForm {
            kind: AnalysisKind::Ipma,
            target: "Y".into(),
            ..AnalysisForm::default()
        };
        let outputs = run_analysis(&project, &dataset, &form).unwrap();
        let (_, value) = outputs.first().unwrap();
        assert_eq!(
            value["performance_scale"],
            "indicator theoretical scales (0-100)"
        );
        let indicator_performance = |value: &serde_json::Value, name: &str| -> f64 {
            value["indicators"]
                .as_array()
                .unwrap()
                .iter()
                .find(|point| point["indicator"] == name)
                .unwrap()["performance"]
                .as_f64()
                .unwrap()
        };
        // x1 mean = 6.5 with [0, 10] -> 65; x2 mean = 7 with [0, 20] -> 35.
        assert!((indicator_performance(value, "x1") - 65.0).abs() < 1e-9);
        assert!((indicator_performance(value, "x2") - 35.0).abs() < 1e-9);
        // Editing the Data setup scale changes the IPMA performance.
        project.indicator_settings.insert(
            "x2".into(),
            IndicatorSettings::new(ScaleType::Metric, Some(0.0), Some(40.0)),
        );
        let outputs = run_analysis(&project, &dataset, &form).unwrap();
        let (_, value) = outputs.first().unwrap();
        assert!((indicator_performance(value, "x2") - 17.5).abs() < 1e-9);
    }

    #[test]
    fn cooperative_cancel_reaches_gui_analysis_dispatch() {
        let rows: Vec<Vec<f64>> = (0..30)
            .map(|index| {
                let x = (index as f64) / 10.0;
                let y = 0.5 * x + ((index % 5) as f64) * 0.1;
                vec![
                    x,
                    x + 0.1,
                    y,
                    y + 0.2,
                    if index % 2 == 0 { 1.0 } else { 2.0 },
                ]
            })
            .collect();
        let dataset = Dataset::new(
            vec![
                "x1".into(),
                "x2".into(),
                "y1".into(),
                "y2".into(),
                "grp".into(),
            ],
            rows,
        )
        .unwrap();
        let project = Project::new(
            "cancel",
            "data.csv",
            ModelSpec {
                name: "model".into(),
                constructs: vec![
                    ConstructSpec {
                        name: "X".into(),
                        indicators: vec!["x1".into(), "x2".into()],
                        mode: Mode::A,
                    },
                    ConstructSpec {
                        name: "Y".into(),
                        indicators: vec!["y1".into(), "y2".into()],
                        mode: Mode::A,
                    },
                ],
                paths: vec![PathSpec {
                    from: "X".into(),
                    to: "Y".into(),
                }],
            },
        );
        let other_project = std::env::temp_dir().join(format!(
            "sembery-wave6-cancel-project-{}.json",
            std::process::id()
        ));
        std::fs::write(
            &other_project,
            serde_json::to_string(&project).expect("project serializes"),
        )
        .expect("temporary comparison project can be written");
        let cancelled = std::sync::atomic::AtomicBool::new(true);
        for kind in [
            AnalysisKind::Pls,
            AnalysisKind::Bootstrap,
            AnalysisKind::Blindfold,
            AnalysisKind::Predict,
            AnalysisKind::Cvpat,
            AnalysisKind::Ipma,
            AnalysisKind::Mga,
            AnalysisKind::Micom,
            AnalysisKind::Moderation,
            AnalysisKind::Plsc,
            AnalysisKind::Mediation,
            AnalysisKind::Cta,
            AnalysisKind::Fimix,
            AnalysisKind::Pos,
            AnalysisKind::Weighted,
            AnalysisKind::Ordpls,
            AnalysisKind::Gsca,
            AnalysisKind::Cbsem,
            AnalysisKind::Cfa,
            AnalysisKind::CbsemMga,
            AnalysisKind::CbsemInvariance,
            AnalysisKind::CbsemCompare,
            AnalysisKind::CvpCompare,
            AnalysisKind::Regression,
            AnalysisKind::Logistic,
            AnalysisKind::Process,
            AnalysisKind::Nca,
            AnalysisKind::CopulaRegression,
            AnalysisKind::CopulaPls,
            AnalysisKind::Pca,
            AnalysisKind::HigherOrder,
            AnalysisKind::Power,
        ] {
            let mut form = AnalysisForm {
                kind,
                group_column: "grp".into(),
                group_a: "1".into(),
                group_b: "2".into(),
                cause: "x1".into(),
                outcome: "y1".into(),
                from: "X".into(),
                to: "Y".into(),
                target: "Y".into(),
                predictors: vec!["x1".into()],
                mediators: vec!["y1".into()],
                endogenous: vec!["x1".into()],
                other_project: other_project.display().to_string(),
                folds: 4,
                repetitions: 1,
                groups: 2,
                max_iterations: 5,
                bootstrap_samples: 10,
                permutations: 10,
                weight_column: "x1".into(),
                moderator: "Y".into(),
                higher_order_name: "H".into(),
                higher_order_indicators: vec!["X".into()],
                higher_order_outcome: "Y".into(),
                run_bootstrap: matches!(kind, AnalysisKind::Plsc | AnalysisKind::Mga),
                ..AnalysisForm::default()
            };
            if kind == AnalysisKind::Mediation {
                form.mediators = vec!["Y".into()];
            }
            let error = run_analysis_with_cancel(&project, &dataset, &form, &cancelled)
                .expect_err("pre-cancelled analysis should stop");
            assert!(
                error.contains("calculation cancelled"),
                "{kind:?} error was {error}"
            );
        }
        let _ = std::fs::remove_file(&other_project);
        assert_eq!(AnalysisKind::Gsca.default_bootstrap_samples(), 500);
        assert_eq!(AnalysisKind::Bootstrap.default_bootstrap_samples(), 10_000);
    }

    #[test]
    fn cooperative_cancel_stops_running_gui_analysis_mid_run() {
        let rows: Vec<Vec<f64>> = (0..40)
            .map(|index| {
                let x = (index as f64) / 10.0;
                let m = 0.6 * x + ((index % 5) as f64) * 0.1;
                let y = 0.5 * m + 0.2 * x + 0.08 * ((index % 3) as f64);
                vec![
                    x,
                    x + 0.1,
                    m,
                    m + 0.15,
                    y,
                    y + 0.2,
                    if index % 2 == 0 { 1.0 } else { 2.0 },
                    1.0 + (index % 3) as f64,
                ]
            })
            .collect();
        let dataset = Dataset::new(
            vec![
                "x1".into(),
                "x2".into(),
                "m1".into(),
                "m2".into(),
                "y1".into(),
                "y2".into(),
                "grp".into(),
                "w".into(),
            ],
            rows,
        )
        .unwrap();
        let project = Project::new(
            "cancel-mid-run",
            "data.csv",
            ModelSpec {
                name: "model".into(),
                constructs: vec![
                    ConstructSpec {
                        name: "X".into(),
                        indicators: vec!["x1".into(), "x2".into()],
                        mode: Mode::A,
                    },
                    ConstructSpec {
                        name: "M".into(),
                        indicators: vec!["m1".into(), "m2".into()],
                        mode: Mode::A,
                    },
                    ConstructSpec {
                        name: "Y".into(),
                        indicators: vec!["y1".into(), "y2".into()],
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
            },
        );
        let slow_project = {
            let mut slow = project.clone();
            slow.options.max_iterations = 1_000_000;
            slow.options.tolerance = 0.0;
            slow
        };
        let forms: Vec<(AnalysisKind, AnalysisForm, &Project)> = vec![
            (
                AnalysisKind::Bootstrap,
                AnalysisForm {
                    kind: AnalysisKind::Bootstrap,
                    bootstrap_samples: 200_000,
                    seed: 7,
                    ..AnalysisForm::default()
                },
                &project,
            ),
            (
                AnalysisKind::Mediation,
                AnalysisForm {
                    kind: AnalysisKind::Mediation,
                    from: "X".into(),
                    to: "Y".into(),
                    mediators: vec!["M".into()],
                    bootstrap_samples: 200_000,
                    seed: 7,
                    ..AnalysisForm::default()
                },
                &project,
            ),
            (
                AnalysisKind::Micom,
                AnalysisForm {
                    kind: AnalysisKind::Micom,
                    group_column: "grp".into(),
                    permutations: 50_000,
                    seed: 7,
                    ..AnalysisForm::default()
                },
                &project,
            ),
            (
                AnalysisKind::Moderation,
                AnalysisForm {
                    kind: AnalysisKind::Moderation,
                    from: "X".into(),
                    moderator: "M".into(),
                    to: "Y".into(),
                    ..AnalysisForm::default()
                },
                &slow_project,
            ),
            (
                AnalysisKind::Weighted,
                AnalysisForm {
                    kind: AnalysisKind::Weighted,
                    weight_column: "w".into(),
                    ..AnalysisForm::default()
                },
                &slow_project,
            ),
            (
                AnalysisKind::HigherOrder,
                AnalysisForm {
                    kind: AnalysisKind::HigherOrder,
                    higher_order_name: "H".into(),
                    higher_order_indicators: vec!["X".into()],
                    higher_order_outcome: "Y".into(),
                    ..AnalysisForm::default()
                },
                &slow_project,
            ),
        ];
        for (kind, form, run_project) in forms {
            let cancel = std::sync::atomic::AtomicBool::new(false);
            let started = std::time::Instant::now();
            let error = std::thread::scope(|scope| {
                let handle =
                    scope.spawn(|| run_analysis_with_cancel(run_project, &dataset, &form, &cancel));
                std::thread::sleep(std::time::Duration::from_millis(10));
                cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                handle.join().expect("analysis thread should not panic")
            })
            .expect_err("mid-run cancellation should stop the analysis");
            assert!(
                error.contains("calculation cancelled"),
                "{kind:?} error was {error}"
            );
            assert!(
                started.elapsed() < std::time::Duration::from_secs(20),
                "{kind:?} did not stop promptly after cancellation"
            );
        }
    }

    #[test]
    fn gui_cancellable_file_loads_and_logistic_columns_propagate_cancel() {
        let dir =
            std::env::temp_dir().join(format!("sembery-gui-load-cancel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let project = Project::new(
            "other",
            "data.csv",
            ModelSpec {
                name: "model".into(),
                constructs: vec![ConstructSpec {
                    name: "A".into(),
                    indicators: vec!["x1".into()],
                    mode: Mode::A,
                }],
                paths: Vec::new(),
            },
        );
        let project_path = dir.join("project.json");
        project.save(&project_path).unwrap();
        let spec = ModelSpec {
            name: "second".into(),
            constructs: vec![ConstructSpec {
                name: "H".into(),
                indicators: vec!["A".into()],
                mode: Mode::A,
            }],
            paths: Vec::new(),
        };
        let spec_path = dir.join("second.json");
        std::fs::write(&spec_path, serde_json::to_string_pretty(&spec).unwrap()).unwrap();

        let active = std::sync::atomic::AtomicBool::new(false);
        let loaded =
            load_other_project(&project_path.display().to_string(), Some(&active)).unwrap();
        assert_eq!(loaded.name, "other");
        let loaded_spec =
            load_second_stage_spec(&spec_path.display().to_string(), Some(&active)).unwrap();
        assert_eq!(loaded_spec.name, "second");
        assert_eq!(loaded_spec.constructs.len(), 1);

        let cancelled = std::sync::atomic::AtomicBool::new(true);
        let error =
            load_other_project(&project_path.display().to_string(), Some(&cancelled)).unwrap_err();
        assert!(error.contains("calculation cancelled"), "got: {error}");
        let error =
            load_second_stage_spec(&spec_path.display().to_string(), Some(&cancelled)).unwrap_err();
        assert!(error.contains("calculation cancelled"), "got: {error}");

        let dataset = Dataset::new(
            vec!["y".into(), "x".into()],
            vec![vec![1.0, 2.0], vec![0.0, 3.0]],
        )
        .unwrap();
        let logistic_project = Project::new(
            "logistic",
            "data.csv",
            ModelSpec {
                name: "m".into(),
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
            },
        );
        let form = AnalysisForm {
            kind: AnalysisKind::Logistic,
            outcome: "y".into(),
            predictors: vec!["x".into()],
            ..AnalysisForm::default()
        };
        let error = run_analysis_with_cancel(&logistic_project, &dataset, &form, &cancelled)
            .expect_err("cancelled logistic column extraction should stop");
        assert!(error.contains("calculation cancelled"), "got: {error}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gui_report_collection_renders_nca_results_table_diagnostics() {
        let dir =
            std::env::temp_dir().join(format!("sembery-gui-nca-report-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let nca = serde_json::json!({
            "cause": "CUSA", "outcome": "CUSL", "ceiling_type": "cr-fdh",
            "effect_size": 0.42, "p_value": 0.03,
            "observations_above_ceiling": 3, "accuracy": 62.5,
            "cr_fdh_slope": 0.760234, "cr_fdh_intercept": 0.426901,
            "condition_inefficiency": 24.615385,
            "outcome_inefficiency": 42.690058,
            "ceiling": [], "bottleneck": []
        });
        std::fs::write(
            dir.join("nca.json"),
            serde_json::to_string_pretty(&nca).unwrap(),
        )
        .unwrap();
        let sections = collect_report_sections(&dir, "Report");
        let summary = sections
            .iter()
            .find(|section| section.title.contains("NCA effect summary"))
            .expect("NCA effect summary collected from nca.json");
        for expected in [
            ("Observations above ceiling", "3"),
            ("Accuracy (%)", "62.500"),
            ("CR-FDH slope", "0.760"),
            ("CR-FDH intercept", "0.427"),
            ("Condition inefficiency (%)", "24.615"),
            ("Outcome inefficiency (%)", "42.690"),
        ] {
            assert!(
                summary
                    .rows
                    .iter()
                    .any(|row| row[0] == expected.0 && row[1] == expected.1),
                "missing GUI NCA row {expected:?} in {:?}",
                summary.rows
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gui_saved_results_loaders_match_legacy_and_propagate_cancel() {
        let dir = std::env::temp_dir().join(format!(
            "sembery-gui-results-cancel-{}-{}",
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
        std::fs::write(dir.join("broken.json"), "{not json").unwrap();
        let legacy = load_results(&dir);
        assert!(legacy.contains_key("nca.json"));
        let active = std::sync::atomic::AtomicBool::new(false);
        let cancellable = load_results_with_cancel(&dir, Some(&active)).unwrap();
        assert_eq!(cancellable.len(), legacy.len());
        assert_eq!(cancellable.get("nca.json"), legacy.get("nca.json"));
        let cancelled = std::sync::atomic::AtomicBool::new(true);
        assert!(matches!(
            load_results_with_cancel(&dir, Some(&cancelled)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            load_pls_result_with_cancel(&dir, Some(&cancelled)),
            Err(PlsError::Cancelled)
        ));
        assert!(
            load_pls_result_with_cancel(&dir, Some(&active))
                .unwrap()
                .is_none()
        );
        assert!(load_pls_result(&dir).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
