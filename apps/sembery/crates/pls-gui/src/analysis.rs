//! Analysis launcher, saved results and report export.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pls_core::Dataset;
use pls_core::advanced::{
    MgaOptions, NcaCeiling, NcaOptions, ipma_with_scales, linear_regression, mga, nca, plsc,
};
use pls_core::algorithm::{PlsResult, estimate};
use pls_core::cbsem::{
    CbSemMgaOptions, CbSemOptions, cb_sem, cb_sem_bootstrap, cb_sem_compare, cb_sem_invariance,
    cb_sem_mga,
};
use pls_core::copula::{gaussian_copula_pls, gaussian_copula_regression};
use pls_core::cta::{CtaOptions, cta_pls};
use pls_core::fimix::{FimixOptions, fimix, fimix_select};
use pls_core::gsca::{GscaOptions, gsca, gsca_bootstrap};
use pls_core::higher_order::two_stage;
use pls_core::logistic::{LogisticOptions, logistic_regression};
use pls_core::micom::{MicomOptions, micom};
use pls_core::model::{ConstructSpec, Mode, ModelSpec, PathSpec, ResolvedModel};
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
            "cbsem" => Some(Self::Cbsem),
            "cfa" => Some(Self::Cfa),
            "fimix" => Some(Self::Fimix),
            _ => Self::ALL
                .iter()
                .copied()
                .find(|kind| kind.label_en().to_lowercase().replace(' ', "-") == normalized),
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
    pub other_project: String,
    pub bootstrap_samples: usize,
    pub seed: u64,
    pub folds: usize,
    pub repetitions: usize,
    pub max_iterations: usize,
    pub segments: usize,
    pub groups: usize,
    pub distance: usize,
    pub components: usize,
    pub permutations: usize,
    pub alpha: f64,
    pub path: f64,
    pub power: f64,
    pub two_tailed: bool,
    pub standardized: bool,
    pub raw: bool,
    pub weighted: bool,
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
            other_project: String::new(),
            bootstrap_samples: 500,
            seed: 42,
            folds: 10,
            repetitions: 10,
            max_iterations: 50,
            segments: 2,
            groups: 2,
            distance: 7,
            components: 0,
            permutations: 500,
            alpha: 0.05,
            path: 0.3,
            power: 0.8,
            two_tailed: true,
            standardized: false,
            raw: false,
            weighted: false,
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
    BootstrapOptions {
        samples: form.bootstrap_samples.max(1),
        seed: form.seed,
        level: 0.95,
        bias_corrected: true,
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

fn load_other_project(path: &str) -> Result<Project, String> {
    if path.trim().is_empty() {
        return Err(crate::i18n::tr("Choose the second project file (project.json)").into());
    }
    let text = std::fs::read_to_string(path.trim())
        .map_err(|error| format!("Could not read second project: {error}"))?;
    serde_json::from_str(&text).map_err(|error| format!("Second project is not valid: {error}"))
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
    let model = project
        .model
        .resolve(dataset)
        .map_err(|error| error.to_string())?;
    let mut outputs = Vec::new();
    match form.kind {
        AnalysisKind::Pls => {
            let result = estimate(dataset, &model, &project.options).map_err(|e| e.to_string())?;
            push(&mut outputs, "results.json", &result)?;
        }
        AnalysisKind::Bootstrap => {
            let result = bootstrap(dataset, &model, &project.options, &bootstrap_options(form))
                .map_err(|e| e.to_string())?;
            push(&mut outputs, "bootstrap.json", &result)?;
        }
        AnalysisKind::Blindfold => {
            let result = blindfold(
                dataset,
                &model,
                &project.options,
                &BlindfoldOptions {
                    omission_distance: form.distance.max(2),
                },
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "blindfold.json", &result)?;
        }
        AnalysisKind::Predict => {
            let result = plspredict(
                dataset,
                &model,
                &project.options,
                &PredictOptions {
                    folds: form.folds.max(2),
                    repetitions: form.repetitions.max(1),
                    seed: form.seed,
                },
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "predict.json", &result)?;
        }
        AnalysisKind::Cvpat => {
            let result = cvpat(
                dataset,
                &model,
                &project.options,
                &PredictOptions {
                    folds: form.folds.max(2),
                    repetitions: form.repetitions.max(1),
                    seed: form.seed,
                },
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
            let base = estimate(dataset, &model, &project.options).map_err(|e| e.to_string())?;
            let result = ipma_with_scales(dataset, &base, &model, target, scale)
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
            let result =
                mga(dataset, &model, &project.options, &options).map_err(|e| e.to_string())?;
            push(&mut outputs, "mga.json", &result)?;
            if form.run_bootstrap {
                let boot = mga_bootstrap(
                    dataset,
                    &model,
                    &project.options,
                    &options,
                    &bootstrap_options(form),
                )
                .map_err(|e| e.to_string())?;
                push(&mut outputs, "mga_bootstrap.json", &boot)?;
            }
        }
        AnalysisKind::Plsc => {
            let result = plsc(dataset, &model, &project.options).map_err(|e| e.to_string())?;
            push(&mut outputs, "plsc.json", &result)?;
            if form.run_bootstrap {
                let boot =
                    plsc_bootstrap(dataset, &model, &project.options, &bootstrap_options(form))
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
            let result = micom(
                dataset,
                &model,
                &project.options,
                &group_column,
                &MicomOptions {
                    permutations: form.permutations.max(1),
                    seed: form.seed,
                    alpha: 0.05,
                },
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
            let result =
                moderation(dataset, &model, &project.options, &spec).map_err(|e| e.to_string())?;
            push(&mut outputs, "moderation.json", &result)?;
        }
        AnalysisKind::Mediation => {
            validate_constructs(&model, &form.mediators, "mediator")?;
            let result = mediation(
                dataset,
                &model,
                &project.options,
                &form.from,
                &form.mediators,
                &form.to,
                &bootstrap_options(form),
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "mediation.json", &result)?;
        }
        AnalysisKind::Cta => {
            let result = cta_pls(
                dataset,
                &model,
                &project.options,
                &CtaOptions {
                    samples: form.bootstrap_samples.max(1),
                    seed: form.seed,
                    level: 0.95,
                    alpha: form.alpha,
                },
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "cta.json", &result)?;
        }
        AnalysisKind::Fimix => {
            if form.select_segments {
                let candidates: Vec<usize> = (1..=form.segments.max(1)).collect();
                let selection = fimix_select(
                    dataset,
                    &model,
                    &project.options,
                    &candidates,
                    form.repetitions.max(1),
                    form.max_iterations.max(1),
                    form.seed,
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
                let result = fimix(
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
                )
                .map_err(|e| e.to_string())?;
                push(&mut outputs, "fimix.json", &result)?;
            }
        }
        AnalysisKind::Pos => {
            let result = pls_pos(
                dataset,
                &model,
                &project.options,
                &PosOptions {
                    groups: form.groups.max(2),
                    repetitions: form.repetitions.max(1),
                    max_iterations: form.max_iterations.max(1),
                    seed: form.seed,
                    criterion: if form.weighted {
                        PosCriterion::WeightedRSquares
                    } else {
                        PosCriterion::SumOfRSquares
                    },
                    min_group_size: 0,
                },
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
            let result = weighted_pls_by_column(dataset, &model, &project.options, &weight_column)
                .map_err(|e| e.to_string())?;
            push(&mut outputs, "weighted.json", &result)?;
        }
        AnalysisKind::Ordpls => {
            let result = ordpls(dataset, &model, &project.options).map_err(|e| e.to_string())?;
            push(&mut outputs, "ordpls.json", &result)?;
            if form.run_bootstrap {
                let boot =
                    ordpls_bootstrap(dataset, &model, &project.options, &bootstrap_options(form))
                        .map_err(|e| e.to_string())?;
                push(&mut outputs, "ordpls_bootstrap.json", &boot)?;
            }
        }
        AnalysisKind::Gsca => {
            let options = GscaOptions::default();
            let result =
                gsca(dataset, &model, &project.options, &options).map_err(|e| e.to_string())?;
            push(&mut outputs, "gsca.json", &result)?;
            if form.run_bootstrap {
                let boot = gsca_bootstrap(
                    dataset,
                    &model,
                    &project.options,
                    &options,
                    &bootstrap_options(form),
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
            let result = cb_sem(dataset, &model, &options).map_err(|e| e.to_string())?;
            let file = if is_cfa { "cfa.json" } else { "cbsem.json" };
            push(&mut outputs, file, &result)?;
            if form.run_bootstrap {
                let boot = cb_sem_bootstrap(dataset, &model, &options, &bootstrap_options(form))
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
            let result = cb_sem_mga(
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
            let result = cb_sem_invariance(
                dataset,
                &model,
                &CbSemOptions::default(),
                &group_column,
                parse_f64("Group A value", &form.group_a)?,
                parse_f64("Group B value", &form.group_b)?,
                form.strict,
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "cbsem_invariance.json", &result)?;
        }
        AnalysisKind::CbsemCompare => {
            let other = load_other_project(&form.other_project)?;
            let other_model = other.model.resolve(dataset).map_err(|e| e.to_string())?;
            let result = cb_sem_compare(dataset, &model, &other_model, &CbSemOptions::default())
                .map_err(|e| e.to_string())?;
            push(&mut outputs, "cbsem_compare.json", &result)?;
        }
        AnalysisKind::CvpCompare => {
            let other = load_other_project(&form.other_project)?;
            let other_model = other.model.resolve(dataset).map_err(|e| e.to_string())?;
            let result = cvpat_compare(
                dataset,
                &model,
                &other_model,
                &project.options,
                &PredictOptions {
                    folds: form.folds.max(2),
                    repetitions: form.repetitions.max(1),
                    seed: form.seed,
                },
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "cvpat_compare.json", &result)?;
        }
        AnalysisKind::Regression => {
            validate_columns(dataset, &form.predictors, "predictor")?;
            if form.outcome.is_empty() {
                return Err(crate::i18n::tr("Choose an outcome column").into());
            }
            let result = linear_regression(dataset, &form.outcome, &form.predictors)
                .map_err(|e| e.to_string())?;
            push(&mut outputs, "regression.json", &result)?;
            if form.run_bootstrap {
                let boot = regression_bootstrap(
                    dataset,
                    &form.outcome,
                    &form.predictors,
                    &bootstrap_options(form),
                )
                .map_err(|e| e.to_string())?;
                push(&mut outputs, "regression_bootstrap.json", &boot)?;
            }
        }
        AnalysisKind::Logistic => {
            validate_columns(dataset, &form.predictors, "predictor")?;
            let outcome_column = column_index(dataset, &form.outcome)?;
            let y = dataset.column(outcome_column);
            let mut columns = Vec::new();
            for predictor in &form.predictors {
                let column = column_index(dataset, predictor)?;
                columns.push(dataset.column(column));
            }
            let result =
                logistic_regression(&y, &columns, &form.predictors, &LogisticOptions::default())
                    .map_err(|e| e.to_string())?;
            push(&mut outputs, "logistic.json", &result)?;
        }
        AnalysisKind::Process => {
            if form.outcome.is_empty() {
                return Err(crate::i18n::tr("Choose an outcome column").into());
            }
            validate_columns(dataset, &form.predictors, "predictor")?;
            validate_columns(dataset, &form.mediators, "mediator")?;
            let result = process_analysis(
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
                },
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "process.json", &result)?;
        }
        AnalysisKind::Nca => {
            let result = nca(
                dataset,
                &form.cause,
                &form.outcome,
                &NcaOptions {
                    steps: 100,
                    permutations: form.permutations,
                    seed: form.seed,
                    ceiling: form.ceiling,
                },
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "nca.json", &result)?;
        }
        AnalysisKind::CopulaRegression => {
            validate_columns(dataset, &form.predictors, "predictor")?;
            if form.outcome.is_empty() {
                return Err(crate::i18n::tr("Choose an outcome column").into());
            }
            let result = gaussian_copula_regression(
                dataset,
                &form.outcome,
                &form.predictors,
                &form.endogenous,
                &bootstrap_options(form),
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "copula_regression.json", &result)?;
        }
        AnalysisKind::CopulaPls => {
            let from = index_of(&model, &form.from)?;
            let to = index_of(&model, &form.to)?;
            let result = gaussian_copula_pls(
                dataset,
                &model,
                &project.options,
                &[(from, to)],
                &bootstrap_options(form),
            )
            .map_err(|e| e.to_string())?;
            push(&mut outputs, "copula_pls.json", &result)?;
        }
        AnalysisKind::Pca => {
            let result = pca(dataset, form.components).map_err(|e| e.to_string())?;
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
                let text = std::fs::read_to_string(path)
                    .map_err(|error| format!("Could not read second-stage model spec: {error}"))?;
                serde_json::from_str(&text)
                    .map_err(|error| format!("Second-stage model spec is not valid: {error}"))?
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
            let result = two_stage(dataset, &model, &project.options, &second_spec)
                .map_err(|error| error.to_string())?;
            push(&mut outputs, "higher_order.json", &result)?;
        }
        AnalysisKind::Power => {
            let result = minimum_sample_size(
                form.path,
                &PowerOptions {
                    alpha: form.alpha,
                    power: form.power,
                    two_tailed: form.two_tailed,
                },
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
    let mut map = BTreeMap::new();
    for file in RESULT_FILES {
        if let Ok(text) = std::fs::read_to_string(dir.join(file)) {
            if let Ok(value) = serde_json::from_str::<Value>(&text) {
                map.insert((*file).to_string(), value);
            }
        }
    }
    map
}

pub fn load_pls_result(dir: &Path) -> Option<PlsResult> {
    let text = std::fs::read_to_string(dir.join("results.json")).ok()?;
    serde_json::from_str(&text).ok()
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
            sections.extend(report::sections_from_json(&label, &value));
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
