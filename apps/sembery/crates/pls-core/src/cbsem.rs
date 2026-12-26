//! Covariance-based structural equation modeling (CB-SEM) and confirmatory
//! factor analysis (CFA).
//!
//! Latent variables are common factors measured by reflective indicators. The
//! model is estimated by maximum likelihood from the observed covariance
//! matrix (or correlation matrix when `standardize` is true):
//!
//! `F = log|Sigma| + tr(S Sigma^-1) - log|S| - p`
//!
//! The first loading of every construct is fixed to one, measurement errors
//! are uncorrelated, exogenous latent variables are freely correlated and
//! endogenous latent variables have free residual variances. Optimisation uses
//! BFGS with numerical gradients. The module also provides CB-SEM
//! bootstrapping, multigroup analysis, measurement invariance testing
//! (configural, metric, scalar, strict) and likelihood-ratio model comparison.

use std::collections::HashMap;

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use statrs::distribution::{ChiSquared, ContinuousCDF, Normal};

use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::linalg;
use crate::model::ResolvedModel;
use crate::resample::{BootstrapOptions, IntervalSummary, summarize_with_cancel};

fn default_epsilon() -> f64 {
    1e-6
}

fn default_delta() -> f64 {
    1e-9
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CbSemOptions {
    /// Estimate from the correlation matrix (standardised solution).
    pub standardize: bool,
    pub max_iterations: usize,
    /// Gradient stop criterion (SmartPLS `epsilon`, default 1e-6).
    #[serde(default = "default_epsilon")]
    pub epsilon: f64,
    /// Function-value stop criterion (SmartPLS `delta`, default 1e-9).
    #[serde(default = "default_delta")]
    pub delta: f64,
    /// Additional indicators loading on another construct (indicator, construct).
    #[serde(default)]
    pub cross_loadings: Vec<(String, String)>,
    /// Indicator pairs whose measurement errors are allowed to covary.
    #[serde(default)]
    pub correlated_residuals: Vec<(String, String)>,
}

impl Default for CbSemOptions {
    fn default() -> Self {
        Self {
            standardize: true,
            max_iterations: 1000,
            epsilon: default_epsilon(),
            delta: default_delta(),
            cross_loadings: Vec::new(),
            correlated_residuals: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CbSemCrossLoading {
    pub indicator: String,
    pub construct: String,
    pub estimate: f64,
    pub standardized: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CbSemCorrelatedResidual {
    pub indicator_a: String,
    pub indicator_b: String,
    pub covariance: f64,
    pub correlation: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CbSemResult {
    pub construct_names: Vec<String>,
    pub indicator_names: Vec<String>,
    pub loadings: Vec<Vec<f64>>,
    pub standardized_loadings: Vec<Vec<f64>>,
    pub error_variances: Vec<Vec<f64>>,
    pub latent_covariances: Vec<Vec<f64>>,
    pub latent_correlations: Vec<Vec<f64>>,
    pub path_matrix: Vec<Vec<f64>>,
    pub r2: Vec<f64>,
    pub ave: Vec<f64>,
    pub composite_reliability: Vec<f64>,
    pub chi_square: f64,
    pub df: usize,
    pub p_value: f64,
    pub cfi: f64,
    pub tli: f64,
    pub rmsea: f64,
    pub srmr: f64,
    pub gfi: f64,
    pub f_ml: f64,
    pub parameters: usize,
    pub iterations: usize,
    pub converged: bool,
    pub n: usize,
    pub implied_covariance: Vec<Vec<f64>>,
    pub observed_covariance: Vec<Vec<f64>>,
    #[serde(default)]
    pub cross_loadings: Vec<CbSemCrossLoading>,
    #[serde(default)]
    pub correlated_residuals: Vec<CbSemCorrelatedResidual>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InvarianceLevel {
    Configural,
    Metric,
    Scalar,
    Strict,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum LocalKind {
    Loading(usize, usize),
    Error(usize, usize),
    Path(usize, usize),
    ExoDiag(usize),
    ExoOff(usize, usize),
    EndoResid(usize),
    Intercept(usize),
    LatentMean(usize),
    Cross(usize, usize),
    ErrorCov(usize, usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct ParamKey {
    group: Option<usize>,
    kind: LocalKind,
}

struct LayoutBuilder {
    map: HashMap<ParamKey, usize>,
    initial: Vec<f64>,
}

impl LayoutBuilder {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
            initial: Vec::new(),
        }
    }

    fn add(&mut self, key: ParamKey, initial: f64) -> usize {
        if let Some(&index) = self.map.get(&key) {
            return index;
        }
        let index = self.initial.len();
        self.initial.push(initial);
        self.map.insert(key, index);
        index
    }
}

#[derive(Clone)]
struct GroupLayout {
    loading_idx: Vec<Vec<Option<usize>>>,
    error_idx: Vec<Vec<Option<usize>>>,
    path_idx: Vec<(usize, usize, usize)>,
    exo_constructs: Vec<usize>,
    exo_diag_idx: Vec<usize>,
    exo_off_idx: Vec<(usize, usize, usize)>,
    endo_resid_idx: Vec<Option<usize>>,
    intercept_idx: Vec<Option<usize>>,
    latent_mean_idx: Vec<Option<usize>>,
    cross_idx: Vec<(usize, usize, usize)>,
    error_cov_idx: Vec<(usize, usize, usize)>,
}

struct ModelDims {
    k: usize,
    p: usize,
    /// Per construct: number of indicators.
    counts: Vec<usize>,
    /// Offset of the first indicator of every construct.
    offsets: Vec<usize>,
    /// Exogenous constructs (no predecessors).
    exo: Vec<usize>,
    is_exo: Vec<bool>,
    /// Extra cross-loadings (global indicator slot, construct index).
    cross: Vec<(usize, usize)>,
    /// Correlated error pairs (global indicator slots, a < b).
    error_cov_pairs: Vec<(usize, usize)>,
}

impl ModelDims {
    fn new(model: &ResolvedModel, options: &CbSemOptions, dataset: &Dataset) -> Result<Self> {
        let k = model.constructs.len();
        let mut counts = Vec::with_capacity(k);
        let mut offsets = Vec::with_capacity(k);
        let mut slot_construct = Vec::new();
        let mut indicator_names: Vec<String> = Vec::new();
        let mut offset = 0usize;
        for (c, construct) in model.constructs.iter().enumerate() {
            counts.push(construct.indicators.len());
            offsets.push(offset);
            for (position, &column) in construct.indicators.iter().enumerate() {
                let _ = position;
                slot_construct.push(c);
                indicator_names.push(dataset.columns[column].clone());
                offset += 1;
            }
        }
        let p = offset;
        let mut predecessors = vec![Vec::new(); k];
        for &(from, to) in &model.paths {
            if !predecessors[to].contains(&from) {
                predecessors[to].push(from);
            }
        }
        let mut exo = Vec::new();
        let mut is_exo = vec![false; k];
        for c in 0..k {
            if predecessors[c].is_empty() {
                exo.push(c);
                is_exo[c] = true;
            }
        }
        let find_slot = |name: &str| -> Result<usize> {
            indicator_names
                .iter()
                .position(|indicator| indicator == name)
                .ok_or_else(|| PlsError::UnknownColumn(name.to_string()))
        };
        let mut cross: Vec<(usize, usize)> = Vec::new();
        for (indicator, construct_name) in &options.cross_loadings {
            let slot = find_slot(indicator.trim())?;
            let construct = model
                .constructs
                .iter()
                .position(|candidate| candidate.name == construct_name.trim())
                .ok_or_else(|| PlsError::UnknownConstruct(construct_name.trim().to_string()))?;
            if slot_construct[slot] == construct {
                return Err(PlsError::Numerical(format!(
                    "cross-loading of {indicator} on its own construct {construct_name} is redundant"
                )));
            }
            if !cross.contains(&(slot, construct)) {
                cross.push((slot, construct));
            }
        }
        let mut error_cov_pairs: Vec<(usize, usize)> = Vec::new();
        for (name_a, name_b) in &options.correlated_residuals {
            let a = find_slot(name_a.trim())?;
            let b = find_slot(name_b.trim())?;
            if a == b {
                return Err(PlsError::Numerical(format!(
                    "correlated residual needs two different indicators (got {name_a} twice)"
                )));
            }
            let pair = if a < b { (a, b) } else { (b, a) };
            if !error_cov_pairs.contains(&pair) {
                error_cov_pairs.push(pair);
            }
        }
        Ok(Self {
            k,
            p,
            counts,
            offsets,
            exo,
            is_exo,
            cross,
            error_cov_pairs,
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn build_layout(
    model: &ResolvedModel,
    dims: &ModelDims,
    means: &[f64],
    group: usize,
    group_count: usize,
    invariance: InvarianceLevel,
    with_means: bool,
    with_latent_means: bool,
    builder: &mut LayoutBuilder,
) -> LayoutBuilderResult {
    let multi = group_count > 1;
    let shared_loading = multi && invariance != InvarianceLevel::Configural;
    let shared_error = multi && invariance == InvarianceLevel::Strict;
    let shared_intercept = multi
        && matches!(
            invariance,
            InvarianceLevel::Scalar | InvarianceLevel::Strict
        );
    let free_key = |kind: LocalKind| ParamKey {
        group: Some(group),
        kind,
    };
    let shared_key = |kind: LocalKind| ParamKey { group: None, kind };

    // Measurement model.
    let mut loading_idx = Vec::with_capacity(dims.k);
    let mut error_idx = Vec::with_capacity(dims.k);
    for c in 0..dims.k {
        let count = dims.counts[c];
        let mut block_load = vec![None; count];
        let mut block_err = vec![None; count];
        if count == 1 {
            // Single indicator: loading fixed to one and error variance fixed
            // to zero so the latent variable is the observed indicator.
        } else {
            for position in 0..count {
                if position > 0 {
                    let key = if shared_loading {
                        shared_key(LocalKind::Loading(c, position))
                    } else {
                        free_key(LocalKind::Loading(c, position))
                    };
                    block_load[position] = Some(builder.add(key, 0.7));
                }
                let key = if shared_error {
                    shared_key(LocalKind::Error(c, position))
                } else {
                    free_key(LocalKind::Error(c, position))
                };
                block_err[position] = Some(builder.add(key, 0.5_f64.ln()));
            }
        }
        loading_idx.push(block_load);
        error_idx.push(block_err);
    }

    // Cross-loadings (follow the same invariance sharing as ordinary loadings).
    let mut cross_idx = Vec::with_capacity(dims.cross.len());
    for &(slot, construct) in &dims.cross {
        let key = if shared_loading {
            shared_key(LocalKind::Cross(slot, construct))
        } else {
            free_key(LocalKind::Cross(slot, construct))
        };
        let index = builder.add(key, 0.1);
        cross_idx.push((slot, construct, index));
    }
    // Correlated residual covariances (shared under strict invariance like errors).
    let mut error_cov_idx = Vec::with_capacity(dims.error_cov_pairs.len());
    for &(slot_a, slot_b) in &dims.error_cov_pairs {
        let key = if shared_error {
            shared_key(LocalKind::ErrorCov(slot_a, slot_b))
        } else {
            free_key(LocalKind::ErrorCov(slot_a, slot_b))
        };
        let index = builder.add(key, 0.0);
        error_cov_idx.push((slot_a, slot_b, index));
    }

    // Structural paths.
    let mut path_idx = Vec::with_capacity(model.paths.len());
    for &(from, to) in &model.paths {
        let key = free_key(LocalKind::Path(from, to));
        path_idx.push((from, to, builder.add(key, 0.0)));
    }

    // Exogenous covariance block via Cholesky factor with positive diagonal.
    let m = dims.exo.len();
    let mut exo_diag_idx = Vec::with_capacity(m);
    for a in 0..m {
        let key = free_key(LocalKind::ExoDiag(a));
        exo_diag_idx.push(builder.add(key, 0.0));
    }
    let mut exo_off_idx = Vec::new();
    for a in 1..m {
        for b in 0..a {
            let key = free_key(LocalKind::ExoOff(a, b));
            exo_off_idx.push((a, b, builder.add(key, 0.0)));
        }
    }

    // Residual variances of endogenous constructs.
    let mut endo_resid_idx = vec![None; dims.k];
    for c in 0..dims.k {
        if !dims.is_exo[c] {
            let key = free_key(LocalKind::EndoResid(c));
            endo_resid_idx[c] = Some(builder.add(key, 0.5_f64.ln()));
        }
    }

    // Intercepts (mean structure) and latent means (multi-group scalar/strict).
    let mut intercept_idx = vec![None; dims.p];
    if with_means {
        for j in 0..dims.p {
            let key = if shared_intercept {
                shared_key(LocalKind::Intercept(j))
            } else {
                free_key(LocalKind::Intercept(j))
            };
            intercept_idx[j] = Some(builder.add(key, means[j]));
        }
    }
    let mut latent_mean_idx = vec![None; dims.k];
    if with_latent_means && group > 0 {
        for c in 0..dims.k {
            let key = free_key(LocalKind::LatentMean(c));
            latent_mean_idx[c] = Some(builder.add(key, 0.0));
        }
    }

    LayoutBuilderResult {
        layout: GroupLayout {
            loading_idx,
            error_idx,
            path_idx,
            exo_constructs: dims.exo.clone(),
            exo_diag_idx,
            exo_off_idx,
            endo_resid_idx,
            intercept_idx,
            latent_mean_idx,
            cross_idx,
            error_cov_idx,
        },
    }
}

struct LayoutBuilderResult {
    layout: GroupLayout,
}

fn unpacked_values_out_of_range(
    loadings: &[Vec<f64>],
    errors: &[Vec<f64>],
    path_matrix: &[Vec<f64>],
) -> bool {
    loadings
        .iter()
        .flatten()
        .chain(errors.iter().flatten())
        .chain(path_matrix.iter().flatten())
        .any(|value| !value.is_finite() || value.abs() > 1e4)
}

struct Unpacked {
    loadings: Vec<Vec<f64>>,
    errors: Vec<Vec<f64>>,
    /// Full loading matrix: rows are global indicators, columns constructs.
    lambda: Vec<Vec<f64>>,
    /// Full measurement error covariance matrix (diagonal variances plus
    /// optional correlated residual covariances).
    theta: Vec<Vec<f64>>,
    path_matrix: Vec<Vec<f64>>,
    latent_covariances: Vec<Vec<f64>>,
    residual_variances: Vec<f64>,
    intercepts: Vec<f64>,
    latent_means: Vec<f64>,
}

#[allow(dead_code)]
fn unpack(layout: &GroupLayout, dims: &ModelDims, params: &[f64]) -> Option<Unpacked> {
    unpack_with_cancel(layout, dims, params, None)
        .ok()
        .flatten()
}

fn unpack_with_cancel(
    layout: &GroupLayout,
    dims: &ModelDims,
    params: &[f64],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Option<Unpacked>> {
    crate::error::check_cancel(cancel)?;
    let k = dims.k;
    let mut loadings = Vec::with_capacity(k);
    let mut errors = Vec::with_capacity(k);
    for c in 0..k {
        crate::error::check_cancel(cancel)?;
        let count = dims.counts[c];
        let mut block_l = vec![1.0; count];
        let mut block_e = vec![0.0; count];
        for position in 0..count {
            if let Some(index) = layout.loading_idx[c][position] {
                block_l[position] = params[index];
            }
            if let Some(index) = layout.error_idx[c][position] {
                block_e[position] = params[index].exp();
            }
        }
        loadings.push(block_l);
        errors.push(block_e);
    }
    let mut path_matrix = vec![vec![0.0; k]; k];
    for &(from, to, index) in &layout.path_idx {
        path_matrix[from][to] = params[index];
    }
    let m = layout.exo_constructs.len();
    let mut lower = vec![vec![0.0; m]; m];
    for (a, &index) in layout.exo_diag_idx.iter().enumerate() {
        lower[a][a] = params[index].exp();
    }
    for &(a, b, index) in &layout.exo_off_idx {
        lower[a][b] = params[index];
    }
    // Psi = residual covariance matrix of latent variables.
    let mut psi = vec![vec![0.0; k]; k];
    let mut exo_cov = vec![vec![0.0; m]; m];
    for a in 0..m {
        for b in 0..m {
            let mut value = 0.0;
            for l in 0..=a.min(b) {
                value += lower[a][l] * lower[b][l];
            }
            exo_cov[a][b] = value;
        }
    }
    for a in 0..m {
        for b in 0..m {
            psi[layout.exo_constructs[a]][layout.exo_constructs[b]] = exo_cov[a][b];
        }
    }
    let mut residual_variances = vec![0.0; k];
    for c in 0..k {
        if let Some(index) = layout.endo_resid_idx[c] {
            let variance = params[index].exp();
            psi[c][c] = variance;
            residual_variances[c] = variance;
        } else if dims.is_exo[c] {
            residual_variances[c] = 0.0;
        }
    }
    // Phi = (I - B)^-1 Psi (I - B)^-T.
    let mut system = linalg::identity(k);
    for i in 0..k {
        for j in 0..k {
            system[i][j] -= path_matrix[i][j];
        }
    }
    let inverse = match linalg::inverse_with_cancel(&system, cancel)? {
        Some(inverse) => inverse,
        None => return Ok(None),
    };
    // With B[from][to] the reduced form is eta = (I - B^T)^-1 zeta, hence
    // Phi = (I - B^T)^-1 Psi (I - B^T)^-T = Ainv^T Psi Ainv.
    let mut temp = vec![vec![0.0; k]; k];
    for i in 0..k {
        crate::error::check_cancel(cancel)?;
        for j in 0..k {
            let mut value = 0.0;
            for l in 0..k {
                value += inverse[l][i] * psi[l][j];
            }
            temp[i][j] = value;
        }
    }
    let mut latent_covariances = vec![vec![0.0; k]; k];
    for i in 0..k {
        crate::error::check_cancel(cancel)?;
        for j in 0..k {
            let mut value = 0.0;
            for l in 0..k {
                value += temp[i][l] * inverse[l][j];
            }
            latent_covariances[i][j] = value;
        }
    }
    for c in 0..k {
        let variance = latent_covariances[c][c];
        if !variance.is_finite() || variance <= 1e-8 || variance > 1e4 {
            return Ok(None);
        }
    }
    if unpacked_values_out_of_range(&loadings, &errors, &path_matrix) {
        return Ok(None);
    }
    let mut lambda = vec![vec![0.0; k]; dims.p];
    let mut theta = vec![vec![0.0; dims.p]; dims.p];
    for c in 0..k {
        crate::error::check_cancel(cancel)?;
        for position in 0..dims.counts[c] {
            let slot = dims.offsets[c] + position;
            lambda[slot][c] = loadings[c][position];
            theta[slot][slot] = errors[c][position];
        }
    }
    for &(slot, construct, index) in &layout.cross_idx {
        let value = params[index];
        if !value.is_finite() || value.abs() > 1e4 {
            return Ok(None);
        }
        lambda[slot][construct] = value;
    }
    for &(slot_a, slot_b, index) in &layout.error_cov_idx {
        let value = params[index];
        if !value.is_finite() || value.abs() > 1e4 {
            return Ok(None);
        }
        theta[slot_a][slot_b] = value;
        theta[slot_b][slot_a] = value;
    }
    let intercepts: Vec<f64> = (0..dims.p)
        .map(|j| layout.intercept_idx[j].map_or(0.0, |index| params[index]))
        .collect();
    let latent_means: Vec<f64> = (0..k)
        .map(|c| layout.latent_mean_idx[c].map_or(0.0, |index| params[index]))
        .collect();
    Ok(Some(Unpacked {
        loadings,
        errors,
        lambda,
        theta,
        path_matrix,
        latent_covariances,
        residual_variances,
        intercepts,
        latent_means,
    }))
}

struct GroupStats {
    n: usize,
    s: Vec<Vec<f64>>,
    mean: Vec<f64>,
    logdet_s: f64,
    p: usize,
}

fn data_stats(
    dataset: &Dataset,
    model: &ResolvedModel,
    dims: &ModelDims,
    standardize: bool,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<GroupStats> {
    crate::error::check_cancel(cancel)?;
    let n = dataset.n_obs();
    if n < 3 {
        return Err(PlsError::Numerical(
            "CB-SEM needs at least three observations".into(),
        ));
    }
    let mut raw: Vec<Vec<f64>> = Vec::new();
    for c in 0..dims.k {
        crate::error::check_cancel(cancel)?;
        for &column in &model.constructs[c].indicators {
            raw.push(dataset.column_with_cancel(column, cancel)?);
        }
    }
    let p = raw.len();
    let mut means = Vec::with_capacity(p);
    for column in &raw {
        crate::error::check_cancel(cancel)?;
        means.push(linalg::mean_with_cancel(column, cancel)?);
    }
    let mut s = vec![vec![0.0; p]; p];
    for i in 0..p {
        crate::error::check_cancel(cancel)?;
        for j in i..p {
            let value = if standardize {
                linalg::corr_with_cancel(&raw[i], &raw[j], cancel)?
            } else {
                linalg::cov_with_cancel(&raw[i], &raw[j], cancel)?
            };
            s[i][j] = value;
            s[j][i] = value;
        }
        if standardize {
            s[i][i] = 1.0;
        }
    }
    let logdet_s = logdet(&s, cancel)?.ok_or_else(|| {
        PlsError::Numerical("observed covariance matrix is not positive definite".into())
    })?;
    Ok(GroupStats {
        n,
        s,
        mean: means,
        logdet_s,
        p,
    })
}

/// Matrix determinant via Cholesky factorisation (positive definite matrices).
fn logdet(
    matrix: &[Vec<f64>],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Option<f64>> {
    crate::error::check_cancel(cancel)?;
    let n = matrix.len();
    let mut lower = vec![vec![0.0; n]; n];
    for i in 0..n {
        crate::error::check_cancel(cancel)?;
        for j in 0..=i {
            let mut sum = matrix[i][j];
            for k in 0..j {
                sum -= lower[i][k] * lower[j][k];
            }
            if i == j {
                if sum <= 1e-14 {
                    return Ok(None);
                }
                lower[i][j] = sum.sqrt();
            } else {
                lower[i][j] = sum / lower[j][j];
            }
        }
    }
    Ok(Some(
        lower
            .iter()
            .enumerate()
            .map(|(i, row)| 2.0 * row[i].ln())
            .sum(),
    ))
}

fn implied_covariance(
    unpacked: &Unpacked,
    dims: &ModelDims,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Option<Vec<Vec<f64>>>> {
    crate::error::check_cancel(cancel)?;
    let p = dims.p;
    let k = dims.k;
    let mut sigma = vec![vec![0.0; p]; p];
    for i in 0..p {
        crate::error::check_cancel(cancel)?;
        for j in i..p {
            let mut value = unpacked.theta[i][j];
            for a in 0..k {
                let la = unpacked.lambda[i][a];
                if la == 0.0 {
                    continue;
                }
                for b in 0..k {
                    let lb = unpacked.lambda[j][b];
                    if lb != 0.0 {
                        value += la * lb * unpacked.latent_covariances[a][b];
                    }
                }
            }
            if !value.is_finite() {
                return Ok(None);
            }
            if i == j && (value <= 1e-8 || value > 1e4) {
                return Ok(None);
            }
            sigma[i][j] = value;
            sigma[j][i] = value;
        }
    }
    Ok(Some(sigma))
}

fn implied_means(unpacked: &Unpacked, dims: &ModelDims) -> Vec<f64> {
    (0..dims.p)
        .map(|j| {
            let mut value = unpacked.intercepts[j];
            for c in 0..dims.k {
                value += unpacked.lambda[j][c] * unpacked.latent_means[c];
            }
            value
        })
        .collect()
}

/// Group ML discrepancy F (without sample-size weight).
fn group_discrepancy(
    layout: &GroupLayout,
    dims: &ModelDims,
    stats: &GroupStats,
    params: &[f64],
    with_means: bool,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<f64> {
    crate::error::check_cancel(cancel)?;
    let Some(unpacked) = unpack_with_cancel(layout, dims, params, cancel)? else {
        return Ok(1e12);
    };
    let Some(sigma) = implied_covariance(&unpacked, dims, cancel)? else {
        return Ok(1e12);
    };
    let Some(logdet_sigma) = logdet(&sigma, cancel)? else {
        return Ok(1e12);
    };
    let Some(inverse) = linalg::inverse_with_cancel(&sigma, cancel)? else {
        return Ok(1e12);
    };
    let p = stats.p;
    let mut trace = 0.0;
    for i in 0..p {
        if i % 64 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        for j in 0..p {
            trace += stats.s[i][j] * inverse[j][i];
        }
    }
    let mut value = logdet_sigma + trace - stats.logdet_s - p as f64;
    if with_means {
        let mu = implied_means(&unpacked, dims);
        let mut quadratic = 0.0;
        for i in 0..p {
            if i % 64 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            for j in 0..p {
                quadratic += (stats.mean[i] - mu[i]) * inverse[i][j] * (stats.mean[j] - mu[j]);
            }
        }
        value += quadratic;
    }
    Ok(if value.is_finite() && (-1e-6..1e9).contains(&value) {
        value
    } else {
        1e12
    })
}

/// BFGS minimiser with central-difference gradients and Armijo backtracking.
fn bfgs<F: FnMut(&[f64]) -> Result<f64>>(
    mut f: F,
    x0: Vec<f64>,
    max_iterations: usize,
    epsilon: f64,
    delta: f64,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<(Vec<f64>, f64, usize, bool)> {
    crate::error::check_cancel(cancel)?;
    let n = x0.len();
    let mut x = x0;
    let mut value = f(&x)?;
    if n == 0 {
        return Ok((x, value, 0, true));
    }
    let gradient = |f: &mut F, point: &[f64], base: f64| -> Result<Vec<f64>> {
        let mut g = vec![0.0; n];
        for i in 0..n {
            crate::error::check_cancel(cancel)?;
            let h = 1e-6 * (1.0 + point[i].abs());
            let mut xp = point.to_vec();
            xp[i] += h;
            let mut xm = point.to_vec();
            xm[i] -= h;
            let fp = f(&xp)?;
            let fm = f(&xm)?;
            g[i] = if fp < 1e11 && fm < 1e11 {
                (fp - fm) / (2.0 * h)
            } else if fp < 1e11 {
                (fp - base) / h
            } else if fm < 1e11 {
                (base - fm) / h
            } else {
                0.0
            };
        }
        Ok(g)
    };
    let mut g = gradient(&mut f, &x, value)?;
    let mut hessian_inverse = linalg::identity(n);
    let mut iterations = 0usize;
    let mut converged = false;
    while iterations < max_iterations {
        crate::error::check_cancel(cancel)?;
        let gnorm = g.iter().map(|v| v.abs()).fold(0.0, f64::max);
        if gnorm < epsilon * (1.0 + value.abs()) {
            converged = true;
            break;
        }
        iterations += 1;
        let mut direction = vec![0.0; n];
        for i in 0..n {
            let mut sum = 0.0;
            for j in 0..n {
                sum += hessian_inverse[i][j] * g[j];
            }
            direction[i] = -sum;
        }
        let gd: f64 = g.iter().zip(&direction).map(|(a, b)| a * b).sum();
        if gd >= 0.0 || !gd.is_finite() {
            hessian_inverse = linalg::identity(n);
            for i in 0..n {
                direction[i] = -g[i];
            }
        }
        let direction_norm = direction.iter().map(|v| v * v).sum::<f64>().sqrt();
        if direction_norm > 5.0 {
            for value in direction.iter_mut() {
                *value *= 5.0 / direction_norm;
            }
        }
        let gd: f64 = g.iter().zip(&direction).map(|(a, b)| a * b).sum();
        let mut alpha = 1.0;
        let mut accepted = false;
        let mut new_x = x.clone();
        let mut new_value = value;
        for _ in 0..50 {
            crate::error::check_cancel(cancel)?;
            for i in 0..n {
                new_x[i] = x[i] + alpha * direction[i];
            }
            new_value = f(&new_x)?;
            if new_value.is_finite() && new_value <= value + 1e-4 * alpha * gd {
                accepted = true;
                break;
            }
            alpha *= 0.5;
        }
        if !accepted {
            // Try steepest descent before giving up.
            for i in 0..n {
                direction[i] = -g[i];
            }
            let gd = -g.iter().map(|v| v * v).sum::<f64>();
            let mut step = 1.0 / (1.0 + gnorm);
            let mut ok = false;
            for _ in 0..60 {
                crate::error::check_cancel(cancel)?;
                for i in 0..n {
                    new_x[i] = x[i] + step * direction[i];
                }
                new_value = f(&new_x)?;
                if new_value.is_finite() && new_value <= value + 1e-4 * step * gd {
                    ok = true;
                    break;
                }
                step *= 0.5;
            }
            if !ok {
                break;
            }
            hessian_inverse = linalg::identity(n);
        }
        let new_g = gradient(&mut f, &new_x, new_value)?;
        let s: Vec<f64> = new_x.iter().zip(&x).map(|(a, b)| a - b).collect();
        let y: Vec<f64> = new_g.iter().zip(&g).map(|(a, b)| a - b).collect();
        let ys: f64 = y.iter().zip(&s).map(|(a, b)| a * b).sum();
        if ys > 1e-12 {
            let rho = 1.0 / ys;
            // H = (I - rho s y') H (I - rho y s') + rho s s'
            let mut left = linalg::identity(n);
            let mut right = linalg::identity(n);
            for i in 0..n {
                for j in 0..n {
                    left[i][j] -= rho * s[i] * y[j];
                    right[i][j] -= rho * y[i] * s[j];
                }
            }
            // temp = left * H
            let mut temp = vec![vec![0.0; n]; n];
            for i in 0..n {
                for j in 0..n {
                    let mut sum = 0.0;
                    for l in 0..n {
                        sum += left[i][l] * hessian_inverse[l][j];
                    }
                    temp[i][j] = sum;
                }
            }
            let mut updated = vec![vec![0.0; n]; n];
            for i in 0..n {
                for j in 0..n {
                    let mut sum = 0.0;
                    for l in 0..n {
                        sum += temp[i][l] * right[l][j];
                    }
                    updated[i][j] = sum + rho * s[i] * s[j];
                }
            }
            hessian_inverse = updated;
        } else {
            hessian_inverse = linalg::identity(n);
        }
        let change = new_value - value;
        x = new_x;
        value = new_value;
        g = new_g;
        let new_gnorm = g.iter().map(|v| v.abs()).fold(0.0, f64::max);
        if change.abs() < delta * (1.0 + value.abs()) && new_gnorm < 1e-2 {
            converged = true;
            break;
        }
    }
    if !converged {
        let end_gnorm = g.iter().map(|v| v.abs()).fold(0.0, f64::max);
        eprintln!("DEBUG bfgs end value={value} gnorm={end_gnorm} iters={iterations}");
    }
    Ok((x, value, iterations, converged))
}

struct GroupFitResult {
    chi_square: f64,
    df: usize,
    cfi: f64,
    tli: f64,
    rmsea: f64,
    srmr: f64,
    f_ml: f64,
    parameters: usize,
    iterations: usize,
    converged: bool,
    params: Vec<f64>,
    layouts: Vec<GroupLayout>,
}

#[allow(clippy::too_many_arguments)]
fn fit_groups(
    groups: &[GroupStats],
    model: &ResolvedModel,
    dims: &ModelDims,
    options: &CbSemOptions,
    invariance: InvarianceLevel,
    with_means: bool,
    with_latent_means: bool,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<GroupFitResult> {
    let group_count = groups.len();
    let mut builder = LayoutBuilder::new();
    let mut layouts = Vec::with_capacity(group_count);
    for (g, stats) in groups.iter().enumerate() {
        let result = build_layout(
            model,
            dims,
            &stats.mean,
            g,
            group_count,
            invariance,
            with_means,
            with_latent_means,
            &mut builder,
        );
        layouts.push(result.layout);
    }
    let initial = builder.initial.clone();
    let weights: Vec<f64> = groups.iter().map(|stats| (stats.n - 1) as f64).collect();
    let total_objective = |params: &[f64]| -> Result<f64> {
        crate::error::check_cancel(cancel)?;
        let mut total = 0.0;
        for (g, stats) in groups.iter().enumerate() {
            total += weights[g]
                * group_discrepancy(&layouts[g], dims, stats, params, with_means, cancel)?;
        }
        Ok(total)
    };
    let (params, _value, iterations, converged) = bfgs(
        total_objective,
        initial,
        options.max_iterations,
        options.epsilon,
        options.delta,
        cancel,
    )?;
    let mut chi_square = 0.0;
    let mut f_total = 0.0;
    let mut srmr_acc = 0.0;
    for (g, stats) in groups.iter().enumerate() {
        crate::error::check_cancel(cancel)?;
        let f = group_discrepancy(&layouts[g], dims, stats, &params, with_means, cancel)?;
        f_total += f;
        chi_square += weights[g] * f;
        // SRMR for this group.
        if let Some(unpacked) = unpack_with_cancel(&layouts[g], dims, &params, cancel)? {
            if let Some(sigma) = implied_covariance(&unpacked, dims, cancel)? {
                let p = stats.p;
                let mut sum = 0.0;
                let mut count = 0.0;
                for i in 0..p {
                    crate::error::check_cancel(cancel)?;
                    for j in 0..p {
                        let scale = (stats.s[i][i] * stats.s[j][j]).max(1e-12).sqrt();
                        let residual = (stats.s[i][j] - sigma[i][j]) / scale;
                        sum += residual * residual;
                        count += 1.0;
                    }
                }
                srmr_acc += if count > 0.0 {
                    (sum / count).sqrt()
                } else {
                    0.0
                };
            }
        }
    }
    let srmr = srmr_acc / group_count as f64;
    let parameters = builder.initial.len();
    let observed_stats_per_group = dims.p * (dims.p + 1) / 2 + if with_means { dims.p } else { 0 };
    let df = (group_count * observed_stats_per_group).saturating_sub(parameters);
    let f_baseline: f64 = groups
        .iter()
        .enumerate()
        .map(|(g, stats)| {
            let f0: f64 = (0..stats.p)
                .map(|i| stats.s[i][i].max(1e-300).ln())
                .sum::<f64>()
                - stats.logdet_s;
            weights[g] * f0
        })
        .sum();
    let df_baseline = group_count * dims.p * dims.p.saturating_sub(1) / 2;
    let chi2_baseline = f_baseline;
    let cfi = if df > 0 && df_baseline > 0 {
        let numerator = (chi_square - df as f64).max(0.0);
        let denominator = (chi2_baseline - df_baseline as f64)
            .max(chi_square - df as f64)
            .max(0.0);
        if denominator <= 0.0 {
            1.0
        } else {
            (1.0 - numerator / denominator).clamp(0.0, 1.0)
        }
    } else {
        f64::NAN
    };
    let tli = if df > 0 && df_baseline > 0 {
        let base = chi2_baseline / df_baseline as f64;
        let model_ratio = chi_square / df as f64;
        if (base - 1.0).abs() > 1e-12 {
            (base - model_ratio) / (base - 1.0)
        } else {
            f64::NAN
        }
    } else {
        f64::NAN
    };
    let n_total: usize = groups.iter().map(|stats| stats.n).sum();
    let rmsea = if df > 0 && n_total > 1 {
        ((chi_square - df as f64).max(0.0) / (df as f64 * (n_total as f64 - 1.0))).sqrt()
    } else if df == 0 {
        0.0
    } else {
        f64::NAN
    };
    Ok(GroupFitResult {
        chi_square,
        df,
        cfi,
        tli,
        rmsea,
        srmr,
        f_ml: f_total,
        parameters,
        iterations,
        converged,
        params,
        layouts,
    })
}

fn chi_square_p_value(chi_square: f64, df: usize) -> f64 {
    if df == 0 {
        return f64::NAN;
    }
    match ChiSquared::new(df as f64) {
        Ok(distribution) => (1.0 - distribution.cdf(chi_square.max(0.0))).clamp(0.0, 1.0),
        Err(_) => f64::NAN,
    }
}

/// Maximum-likelihood CB-SEM / CFA estimation.
///
/// With no structural paths the model is a confirmatory factor analysis with
/// freely correlated factors.
pub fn cb_sem(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &CbSemOptions,
) -> Result<CbSemResult> {
    cb_sem_with_cancel(dataset, model, options, None)
}

pub fn cb_sem_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &CbSemOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<CbSemResult> {
    crate::error::check_cancel(cancel)?;
    let dims = ModelDims::new(model, options, dataset)?;
    if dims.k == 0 {
        return Err(PlsError::EmptyModel);
    }
    let stats = data_stats(dataset, model, &dims, options.standardize, cancel)?;
    let fit = fit_groups(
        std::slice::from_ref(&stats),
        model,
        &dims,
        options,
        InvarianceLevel::Configural,
        false,
        false,
        cancel,
    )?;
    let layout = &fit.layouts[0];
    let unpacked = unpack_with_cancel(layout, &dims, &fit.params, cancel)?
        .ok_or_else(|| PlsError::Numerical("could not unpack CB-SEM parameters".into()))?;
    let sigma = implied_covariance(&unpacked, &dims, cancel)?
        .ok_or_else(|| PlsError::Numerical("could not compute implied covariance".into()))?;
    let p = dims.p;
    let k = dims.k;

    let mut standardized_loadings = vec![Vec::new(); k];
    let mut ave = vec![0.0; k];
    let mut composite_reliability = vec![0.0; k];
    for c in 0..k {
        let count = dims.counts[c];
        let mut block = Vec::with_capacity(count);
        let mut error_std = Vec::with_capacity(count);
        for position in 0..count {
            let j = dims.offsets[c] + position;
            let variance = sigma[j][j].max(1e-15);
            let standardized = unpacked.loadings[c][position]
                * (unpacked.latent_covariances[c][c] / variance)
                    .max(0.0)
                    .sqrt();
            block.push(standardized);
            error_std.push(unpacked.errors[c][position] / variance);
        }
        ave[c] = block.iter().map(|l| l * l).sum::<f64>() / count.max(1) as f64;
        let sum: f64 = block.iter().sum();
        let error_sum: f64 = error_std.iter().sum();
        let denominator = sum * sum + error_sum;
        composite_reliability[c] = if denominator > 0.0 {
            sum * sum / denominator
        } else {
            0.0
        };
        standardized_loadings[c] = block;
    }

    let mut r2 = vec![0.0; k];
    for c in 0..k {
        if unpacked.residual_variances[c] > 0.0 && unpacked.latent_covariances[c][c] > 1e-15 {
            r2[c] = (1.0 - unpacked.residual_variances[c] / unpacked.latent_covariances[c][c])
                .clamp(-1.0, 1.0);
        }
    }

    let mut latent_correlations = vec![vec![0.0; k]; k];
    for i in 0..k {
        for j in 0..k {
            let denominator = (unpacked.latent_covariances[i][i]
                * unpacked.latent_covariances[j][j])
                .max(1e-18)
                .sqrt();
            latent_correlations[i][j] =
                (unpacked.latent_covariances[i][j] / denominator).clamp(-1.0, 1.0);
        }
    }

    // GFI = 1 - tr((Sigma^-1 S - I)^2) / tr((Sigma^-1 S)^2)
    let gfi = match linalg::inverse_with_cancel(&sigma, cancel)? {
        Some(inverse) => {
            let mut product = vec![vec![0.0; p]; p];
            for i in 0..p {
                for j in 0..p {
                    let mut sum = 0.0;
                    for l in 0..p {
                        sum += inverse[i][l] * stats.s[l][j];
                    }
                    product[i][j] = sum;
                }
            }
            let mut numerator = 0.0;
            let mut denominator = 0.0;
            for i in 0..p {
                for j in 0..p {
                    let delta = product[i][j] - if i == j { 1.0 } else { 0.0 };
                    numerator += delta * delta;
                    denominator += product[i][j] * product[i][j];
                }
            }
            if denominator > 0.0 {
                (1.0 - numerator / denominator).clamp(0.0, 1.0)
            } else {
                f64::NAN
            }
        }
        None => f64::NAN,
    };

    let construct_names: Vec<String> = model
        .constructs
        .iter()
        .map(|construct| construct.name.clone())
        .collect();
    let indicator_names: Vec<String> = model
        .constructs
        .iter()
        .flat_map(|construct| {
            construct
                .indicators
                .iter()
                .map(|&column| dataset.columns[column].clone())
        })
        .collect();
    let cross_loadings = dims
        .cross
        .iter()
        .map(|&(slot, construct)| {
            let variance = sigma[slot][slot].max(1e-15);
            let estimate = unpacked.lambda[slot][construct];
            let standardized = estimate
                * (unpacked.latent_covariances[construct][construct] / variance)
                    .max(0.0)
                    .sqrt();
            CbSemCrossLoading {
                indicator: indicator_names[slot].clone(),
                construct: construct_names[construct].clone(),
                estimate,
                standardized,
            }
        })
        .collect();
    let correlated_residuals = dims
        .error_cov_pairs
        .iter()
        .map(|&(slot_a, slot_b)| {
            let covariance = unpacked.theta[slot_a][slot_b];
            let correlation = covariance
                / (sigma[slot_a][slot_a].max(1e-15) * sigma[slot_b][slot_b].max(1e-15)).sqrt();
            CbSemCorrelatedResidual {
                indicator_a: indicator_names[slot_a].clone(),
                indicator_b: indicator_names[slot_b].clone(),
                covariance,
                correlation,
            }
        })
        .collect();

    Ok(CbSemResult {
        construct_names,
        indicator_names,
        loadings: unpacked.loadings,
        standardized_loadings,
        error_variances: unpacked.errors,
        latent_covariances: unpacked.latent_covariances,
        latent_correlations,
        path_matrix: unpacked.path_matrix,
        r2,
        ave,
        composite_reliability,
        chi_square: fit.chi_square,
        df: fit.df,
        p_value: chi_square_p_value(fit.chi_square, fit.df),
        cfi: fit.cfi,
        tli: fit.tli,
        rmsea: fit.rmsea,
        srmr: fit.srmr,
        gfi,
        f_ml: fit.f_ml,
        parameters: fit.parameters,
        iterations: fit.iterations,
        converged: fit.converged,
        n: stats.n,
        implied_covariance: sigma,
        observed_covariance: stats.s,
        cross_loadings,
        correlated_residuals,
    })
}

// ---------------------------------------------------------------------------
// CB-SEM bootstrap
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CbSemBootstrapPath {
    pub from: String,
    pub to: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CbSemBootstrapLoading {
    pub construct: String,
    pub indicator: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CbSemBootstrapResult {
    pub samples: usize,
    pub successful: usize,
    pub level: f64,
    pub paths: Vec<CbSemBootstrapPath>,
    pub loadings: Vec<CbSemBootstrapLoading>,
}

/// Nonparametric CB-SEM bootstrap of path coefficients and loadings.
pub fn cb_sem_bootstrap(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &CbSemOptions,
    bootstrap: &BootstrapOptions,
) -> Result<CbSemBootstrapResult> {
    cb_sem_bootstrap_with_cancel(dataset, model, options, bootstrap, None)
}

pub fn cb_sem_bootstrap_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &CbSemOptions,
    bootstrap: &BootstrapOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<CbSemBootstrapResult> {
    crate::error::check_cancel(cancel)?;
    if bootstrap.samples == 0 {
        return Err(PlsError::Numerical(
            "bootstrap samples must be positive".into(),
        ));
    }
    let original = cb_sem_with_cancel(dataset, model, options, cancel)?;
    let n = dataset.n_obs();
    let k = model.constructs.len();
    let mut rng = ChaCha8Rng::seed_from_u64(bootstrap.seed);
    let mut path_samples: Vec<Vec<f64>> = vec![Vec::new(); model.paths.len()];
    let mut loading_samples: Vec<Vec<f64>> = vec![Vec::new(); original.indicator_names.len()];
    let mut successful = 0usize;
    let mut indices = vec![0usize; n];
    for _ in 0..bootstrap.samples {
        crate::error::check_cancel(cancel)?;
        for index in indices.iter_mut() {
            *index = rng.random_range(0..n);
        }
        let sample = dataset.subset_rows_with_cancel(&indices, cancel)?;
        let result = match cb_sem_with_cancel(&sample, model, options, cancel) {
            Ok(result) => result,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => continue,
        };
        if !result.converged {
            continue;
        }
        successful += 1;
        for (slot, &(from, to)) in model.paths.iter().enumerate() {
            path_samples[slot].push(result.path_matrix[from][to]);
        }
        let mut flat = 0usize;
        for c in 0..k {
            for position in 0..model.constructs[c].indicators.len() {
                loading_samples[flat].push(result.loadings[c][position]);
                flat += 1;
            }
        }
    }
    if successful == 0 {
        return Err(PlsError::Numerical(
            "every CB-SEM bootstrap sample failed".into(),
        ));
    }
    let mut paths = Vec::new();
    for (slot, &(from, to)) in model.paths.iter().enumerate() {
        paths.push(CbSemBootstrapPath {
            from: model.constructs[from].name.clone(),
            to: model.constructs[to].name.clone(),
            summary: summarize_with_cancel(
                original.path_matrix[from][to],
                &path_samples[slot],
                bootstrap.level,
                bootstrap.bias_corrected,
                cancel,
            )?,
        });
    }
    let mut loadings = Vec::new();
    let mut flat = 0usize;
    for (c, construct) in model.constructs.iter().enumerate() {
        for (position, &column) in construct.indicators.iter().enumerate() {
            loadings.push(CbSemBootstrapLoading {
                construct: construct.name.clone(),
                indicator: dataset.columns[column].clone(),
                summary: summarize_with_cancel(
                    original.loadings[c][position],
                    &loading_samples[flat],
                    bootstrap.level,
                    bootstrap.bias_corrected,
                    cancel,
                )?,
            });
            flat += 1;
        }
    }
    Ok(CbSemBootstrapResult {
        samples: bootstrap.samples,
        successful,
        level: bootstrap.level,
        paths,
        loadings,
    })
}

// ---------------------------------------------------------------------------
// CB-SEM multigroup analysis (bootstrap)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CbSemMgaOptions {
    pub group_column: String,
    pub group_a: f64,
    pub group_b: f64,
    pub samples: usize,
    pub seed: u64,
}

impl Default for CbSemMgaOptions {
    fn default() -> Self {
        Self {
            group_column: String::new(),
            group_a: 0.0,
            group_b: 1.0,
            samples: 500,
            seed: 42,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CbSemMgaPath {
    pub from: String,
    pub to: String,
    pub coefficient_a: f64,
    pub coefficient_b: f64,
    pub difference: f64,
    pub se: f64,
    pub z: f64,
    pub p_value: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CbSemMgaResult {
    pub group_a: String,
    pub group_b: String,
    pub n_a: usize,
    pub n_b: usize,
    pub samples: usize,
    pub successful: usize,
    pub paths: Vec<CbSemMgaPath>,
}

fn group_rows(dataset: &Dataset, column: &str, value: f64) -> Result<Vec<usize>> {
    let index = dataset
        .column_index(column)
        .ok_or_else(|| PlsError::UnknownColumn(column.to_string()))?;
    Ok(dataset
        .rows
        .iter()
        .enumerate()
        .filter(|(_, row)| (row[index] - value).abs() < 1e-9)
        .map(|(row_index, _)| row_index)
        .collect())
}

/// CB-SEM multigroup analysis with bootstrap standard errors of the path
/// differences (resampling within each group).
pub fn cb_sem_mga(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &CbSemOptions,
    mga: &CbSemMgaOptions,
) -> Result<CbSemMgaResult> {
    cb_sem_mga_with_cancel(dataset, model, options, mga, None)
}

pub fn cb_sem_mga_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &CbSemOptions,
    mga: &CbSemMgaOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<CbSemMgaResult> {
    crate::error::check_cancel(cancel)?;
    if mga.samples == 0 {
        return Err(PlsError::Numerical(
            "CB-SEM MGA needs at least one bootstrap sample".into(),
        ));
    }
    let rows_a = group_rows(dataset, &mga.group_column, mga.group_a)?;
    let rows_b = group_rows(dataset, &mga.group_column, mga.group_b)?;
    if rows_a.is_empty() || rows_b.is_empty() {
        return Err(PlsError::Numerical(
            "one of the CB-SEM MGA groups has no observations".into(),
        ));
    }
    let data_a = dataset.subset_rows_with_cancel(&rows_a, cancel)?;
    let data_b = dataset.subset_rows_with_cancel(&rows_b, cancel)?;
    let fit_a = cb_sem_with_cancel(&data_a, model, options, cancel)?;
    let fit_b = cb_sem_with_cancel(&data_b, model, options, cancel)?;
    let observed: Vec<f64> = model
        .paths
        .iter()
        .map(|&(from, to)| fit_a.path_matrix[from][to] - fit_b.path_matrix[from][to])
        .collect();
    let m = model.paths.len();
    let mut boot: Vec<Vec<f64>> = vec![Vec::new(); m];
    let mut rng = ChaCha8Rng::seed_from_u64(mga.seed);
    let mut successful = 0usize;
    for _ in 0..mga.samples {
        crate::error::check_cancel(cancel)?;
        let indices_a: Vec<usize> = (0..rows_a.len())
            .map(|_| rng.random_range(0..rows_a.len()))
            .collect();
        let indices_b: Vec<usize> = (0..rows_b.len())
            .map(|_| rng.random_range(0..rows_b.len()))
            .collect();
        let resample_a = match cb_sem_with_cancel(
            &data_a.subset_rows_with_cancel(&indices_a, cancel)?,
            model,
            options,
            cancel,
        ) {
            Ok(result) => result,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => continue,
        };
        let resample_b = match cb_sem_with_cancel(
            &data_b.subset_rows_with_cancel(&indices_b, cancel)?,
            model,
            options,
            cancel,
        ) {
            Ok(result) => result,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => continue,
        };
        if !resample_a.converged || !resample_b.converged {
            continue;
        }
        for (slot, &(from, to)) in model.paths.iter().enumerate() {
            boot[slot].push(resample_a.path_matrix[from][to] - resample_b.path_matrix[from][to]);
        }
        successful += 1;
    }
    if successful == 0 {
        return Err(PlsError::Numerical(
            "every CB-SEM MGA bootstrap sample failed".into(),
        ));
    }
    let normal = Normal::new(0.0, 1.0).expect("standard normal");
    let mut paths = Vec::new();
    for (slot, &(from, to)) in model.paths.iter().enumerate() {
        let difference = observed[slot];
        let se = linalg::sd_with_cancel(&boot[slot], cancel)?;
        let z = if se > 0.0 { difference / se } else { f64::NAN };
        let p_value = if z.is_finite() {
            2.0 * (1.0 - normal.cdf(z.abs()))
        } else {
            f64::NAN
        };
        paths.push(CbSemMgaPath {
            from: model.constructs[from].name.clone(),
            to: model.constructs[to].name.clone(),
            coefficient_a: fit_a.path_matrix[from][to],
            coefficient_b: fit_b.path_matrix[from][to],
            difference,
            se,
            z,
            p_value,
        });
    }
    Ok(CbSemMgaResult {
        group_a: mga.group_a.to_string(),
        group_b: mga.group_b.to_string(),
        n_a: data_a.n_obs(),
        n_b: data_b.n_obs(),
        samples: mga.samples,
        successful,
        paths,
    })
}

// ---------------------------------------------------------------------------
// Measurement invariance (configural, metric, scalar, strict)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InvarianceStep {
    pub model: String,
    pub constraints: String,
    pub chi_square: f64,
    pub df: usize,
    pub cfi: f64,
    pub tli: f64,
    pub rmsea: f64,
    pub srmr: f64,
    pub delta_chi_square: Option<f64>,
    pub delta_df: Option<usize>,
    pub p_value: Option<f64>,
    pub supported: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CbSemInvarianceResult {
    pub group_column: String,
    pub group_a: String,
    pub group_b: String,
    pub n_a: usize,
    pub n_b: usize,
    pub steps: Vec<InvarianceStep>,
    pub strict: bool,
}

/// Measurement invariance test sequence across two groups: configural (no
/// constraints), metric (equal loadings), scalar (equal loadings and
/// intercepts) and, when `strict` is true, strict (also equal error variances).
/// Each step reports a likelihood-ratio test against the previous step.
pub fn cb_sem_invariance(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &CbSemOptions,
    group_column: &str,
    group_a: f64,
    group_b: f64,
    strict: bool,
) -> Result<CbSemInvarianceResult> {
    cb_sem_invariance_with_cancel(
        dataset,
        model,
        options,
        group_column,
        group_a,
        group_b,
        strict,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn cb_sem_invariance_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &CbSemOptions,
    group_column: &str,
    group_a: f64,
    group_b: f64,
    strict: bool,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<CbSemInvarianceResult> {
    crate::error::check_cancel(cancel)?;
    let rows_a = group_rows(dataset, group_column, group_a)?;
    let rows_b = group_rows(dataset, group_column, group_b)?;
    if rows_a.is_empty() || rows_b.is_empty() {
        return Err(PlsError::Numerical(
            "one of the invariance groups has no observations".into(),
        ));
    }
    let dims = ModelDims::new(model, options, dataset)?;
    let data_a = dataset.subset_rows_with_cancel(&rows_a, cancel)?;
    let data_b = dataset.subset_rows_with_cancel(&rows_b, cancel)?;
    let stats_a = data_stats(&data_a, model, &dims, options.standardize, cancel)?;
    let stats_b = data_stats(&data_b, model, &dims, options.standardize, cancel)?;
    let groups = [stats_a, stats_b];

    let mut levels = vec![
        (
            InvarianceLevel::Configural,
            "Configural",
            "No cross-group constraints",
            false,
            false,
        ),
        (
            InvarianceLevel::Metric,
            "Metric",
            "Equal loadings",
            true,
            false,
        ),
        (
            InvarianceLevel::Scalar,
            "Scalar",
            "Equal loadings and intercepts",
            true,
            true,
        ),
    ];
    if strict {
        levels.push((
            InvarianceLevel::Strict,
            "Strict",
            "Equal loadings, intercepts and error variances",
            true,
            true,
        ));
    }
    let mut fits: Vec<(GroupFitResult, &str, &str)> = Vec::new();
    for (level, name, constraints, with_means, with_latent_means) in levels {
        crate::error::check_cancel(cancel)?;
        let fit = fit_groups(
            &groups,
            model,
            &dims,
            options,
            level,
            with_means,
            with_latent_means,
            cancel,
        )?;
        fits.push((fit, name, constraints));
    }
    let mut steps = Vec::new();
    for index in 0..fits.len() {
        let (fit, name, constraints) = &fits[index];
        let (delta_chi_square, delta_df, p_value, supported) = if index == 0 {
            (None, None, None, None)
        } else {
            let previous = &fits[index - 1].0;
            // The more constrained model has the larger chi-square; a negative
            // difference can only stem from local optima and is clipped to 0.
            let delta_chi = fit.chi_square - previous.chi_square;
            let delta_df = fit.df as i64 - previous.df as i64;
            if delta_df > 0 {
                let p = chi_square_p_value(delta_chi.max(0.0), delta_df as usize);
                (
                    Some(delta_chi),
                    Some(delta_df as usize),
                    Some(p),
                    Some(p > 0.05),
                )
            } else {
                (Some(delta_chi), None, None, None)
            }
        };
        steps.push(InvarianceStep {
            model: (*name).to_string(),
            constraints: (*constraints).to_string(),
            chi_square: fit.chi_square,
            df: fit.df,
            cfi: fit.cfi,
            tli: fit.tli,
            rmsea: fit.rmsea,
            srmr: fit.srmr,
            delta_chi_square,
            delta_df,
            p_value,
            supported,
        });
    }
    Ok(CbSemInvarianceResult {
        group_column: group_column.to_string(),
        group_a: group_a.to_string(),
        group_b: group_b.to_string(),
        n_a: data_a.n_obs(),
        n_b: data_b.n_obs(),
        steps,
        strict,
    })
}

// ---------------------------------------------------------------------------
// Model comparison
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CbSemComparison {
    pub chi_square_a: f64,
    pub df_a: usize,
    pub p_a: f64,
    pub cfi_a: f64,
    pub rmsea_a: f64,
    pub srmr_a: f64,
    pub aic_a: f64,
    pub bic_a: f64,
    pub chi_square_b: f64,
    pub df_b: usize,
    pub p_b: f64,
    pub cfi_b: f64,
    pub rmsea_b: f64,
    pub srmr_b: f64,
    pub aic_b: f64,
    pub bic_b: f64,
    /// Absolute chi-square difference (likelihood-ratio statistic).
    pub delta_chi_square: f64,
    /// df of model A minus df of model B (signed).
    pub delta_df: i64,
    pub p_value: f64,
    pub lower_aic: String,
    pub lower_bic: String,
}

/// Likelihood-ratio comparison of two CB-SEM models fitted to the same
/// indicators (models must be nested for the chi-square difference test).
pub fn cb_sem_compare(
    dataset: &Dataset,
    model_a: &ResolvedModel,
    model_b: &ResolvedModel,
    options: &CbSemOptions,
) -> Result<CbSemComparison> {
    cb_sem_compare_with_cancel(dataset, model_a, model_b, options, None)
}

pub fn cb_sem_compare_with_cancel(
    dataset: &Dataset,
    model_a: &ResolvedModel,
    model_b: &ResolvedModel,
    options: &CbSemOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<CbSemComparison> {
    crate::error::check_cancel(cancel)?;
    let fit_a = cb_sem_with_cancel(dataset, model_a, options, cancel)?;
    let fit_b = cb_sem_with_cancel(dataset, model_b, options, cancel)?;
    let n = dataset.n_obs() as f64;
    let aic_a = fit_a.chi_square + 2.0 * fit_a.parameters as f64;
    let aic_b = fit_b.chi_square + 2.0 * fit_b.parameters as f64;
    let bic_a = fit_a.chi_square + fit_a.parameters as f64 * n.ln();
    let bic_b = fit_b.chi_square + fit_b.parameters as f64 * n.ln();
    // The model with more degrees of freedom is the restricted model; the LR
    // statistic is the (positive) chi-square difference.
    let delta_df = fit_a.df as i64 - fit_b.df as i64;
    let delta_chi_square = (fit_a.chi_square - fit_b.chi_square).abs();
    let p_value = if delta_df != 0 {
        chi_square_p_value(delta_chi_square, delta_df.unsigned_abs() as usize)
    } else {
        f64::NAN
    };
    Ok(CbSemComparison {
        chi_square_a: fit_a.chi_square,
        df_a: fit_a.df,
        p_a: fit_a.p_value,
        cfi_a: fit_a.cfi,
        rmsea_a: fit_a.rmsea,
        srmr_a: fit_a.srmr,
        aic_a,
        bic_a,
        chi_square_b: fit_b.chi_square,
        df_b: fit_b.df,
        p_b: fit_b.p_value,
        cfi_b: fit_b.cfi,
        rmsea_b: fit_b.rmsea,
        srmr_b: fit_b.srmr,
        aic_b,
        bic_b,
        delta_chi_square,
        delta_df,
        p_value,
        lower_aic: if aic_a <= aic_b {
            "A".into()
        } else {
            "B".into()
        },
        lower_bic: if bic_a <= bic_b {
            "A".into()
        } else {
            "B".into()
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, Mode, ModelSpec, PathSpec};

    fn normal(state: &mut u64) -> f64 {
        let mut value = 0.0;
        for _ in 0..12 {
            *state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            value += (*state >> 11) as f64 / (1u64 << 53) as f64;
        }
        value - 6.0
    }

    fn sem_data(n_groups: bool) -> (Dataset, ResolvedModel) {
        let mut state = 777333u64;
        let mut rows = Vec::new();
        let n = if n_groups { 320 } else { 260 };
        for i in 0..n {
            let x = normal(&mut state);
            let m = 0.55 * x + normal(&mut state) * 0.85;
            let y = 0.5 * m + 0.3 * x + normal(&mut state) * 0.85;
            let mut row = Vec::new();
            for noise in [0.5, 0.65, 0.75] {
                row.push(x + noise * normal(&mut state));
            }
            for noise in [0.5, 0.65, 0.75] {
                row.push(m + noise * normal(&mut state));
            }
            for noise in [0.5, 0.65, 0.75] {
                row.push(y + noise * normal(&mut state));
            }
            let group = if i % 2 == 0 { 0.0 } else { 1.0 };
            row.push(group);
            rows.push(row);
        }
        let mut columns: Vec<String> = (0..9).map(|i| format!("x{i}")).collect();
        columns.push("group".into());
        let dataset = Dataset::new(columns, rows).unwrap();
        let spec = ModelSpec {
            name: "cbsem".into(),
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
        (dataset, model)
    }

    #[test]
    fn cancellable_unpack_matches_wrapper_and_propagates_cancel() {
        let (dataset, model) = sem_data(false);
        let options = CbSemOptions::default();
        let dims = ModelDims::new(&model, &options, &dataset).unwrap();
        let stats = data_stats(&dataset, &model, &dims, options.standardize, None).unwrap();
        let mut builder = LayoutBuilder::new();
        let layout = build_layout(
            &model,
            &dims,
            &stats.mean,
            0,
            1,
            InvarianceLevel::Configural,
            false,
            false,
            &mut builder,
        )
        .layout;
        let params = builder.initial;
        let legacy = unpack(&layout, &dims, &params).expect("initial parameters unpack");
        let cancelled = match unpack_with_cancel(
            &layout,
            &dims,
            &params,
            Some(&std::sync::atomic::AtomicBool::new(true)),
        ) {
            Err(error) => error,
            Ok(_) => panic!("expected cancellation while unpacking"),
        };
        assert!(matches!(cancelled, PlsError::Cancelled));
        let active = std::sync::atomic::AtomicBool::new(false);
        let unpacked = unpack_with_cancel(&layout, &dims, &params, Some(&active))
            .unwrap()
            .expect("uncancelled unpack");
        assert_eq!(unpacked.lambda, legacy.lambda);
        assert_eq!(unpacked.theta, legacy.theta);
        assert_eq!(unpacked.path_matrix, legacy.path_matrix);
        assert_eq!(unpacked.latent_covariances, legacy.latent_covariances);
        assert_eq!(unpacked.residual_variances, legacy.residual_variances);
    }

    #[test]
    fn cbsem_recovers_structural_paths_and_fit() {
        let (dataset, model) = sem_data(false);
        let result = cb_sem(&dataset, &model, &CbSemOptions::default()).unwrap();
        assert!(
            result.converged,
            "iterations {} df {}",
            result.iterations, result.df
        );
        assert!(
            result.path_matrix[0][1] > 0.25,
            "path X->M {}",
            result.path_matrix[0][1]
        );
        assert!(
            result.path_matrix[1][2] > 0.2,
            "path M->Y {}",
            result.path_matrix[1][2]
        );
        assert!(result.chi_square.is_finite() && result.chi_square > 0.0);
        assert!(result.df > 0);
        assert!(result.cfi > 0.8, "cfi {}", result.cfi);
        assert!(result.rmsea < 0.15, "rmsea {}", result.rmsea);
        assert!(result.srmr < 0.15, "srmr {}", result.srmr);
        assert!(result.ave.iter().all(|v| *v > 0.2));
        assert!(result.latent_correlations[0][0] > 0.99);
        // CFA: remove structural paths and allow all factors to correlate.
        let mut spec_model = model.clone();
        spec_model.paths.clear();
        let cfa = cb_sem(&dataset, &spec_model, &CbSemOptions::default()).unwrap();
        assert!(cfa.converged);
        assert!(cfa.path_matrix.iter().flatten().all(|v| *v == 0.0));
        assert!(cfa.latent_correlations[0][1] > 0.2);
        assert!(cfa.cfi > 0.8, "cfa cfi {}", cfa.cfi);
    }

    #[test]
    fn cbsem_bootstrap_mga_and_invariance_run() {
        let (dataset, model) = sem_data(true);
        let bootstrap = cb_sem_bootstrap(
            &dataset,
            &model,
            &CbSemOptions::default(),
            &BootstrapOptions {
                samples: 8,
                seed: 5,
                level: 0.95,
                bias_corrected: false,
                confidence_method: crate::resample::ConfidenceMethod::Percentile,
                two_sided: true,
            },
        )
        .unwrap();
        assert!(
            bootstrap.successful >= 5,
            "successful {}",
            bootstrap.successful
        );
        assert_eq!(bootstrap.paths.len(), 3);
        assert!(bootstrap.paths[0].summary.se > 0.0);

        let mga = cb_sem_mga(
            &dataset,
            &model,
            &CbSemOptions::default(),
            &CbSemMgaOptions {
                group_column: "group".into(),
                group_a: 0.0,
                group_b: 1.0,
                samples: 8,
                seed: 5,
            },
        )
        .unwrap();
        assert!(mga.successful >= 5);
        assert_eq!(mga.paths.len(), 3);
        assert!(mga.paths[0].difference.is_finite());
        assert!(mga.paths[0].se.is_finite() && mga.paths[0].se > 0.0);

        let invariance = cb_sem_invariance(
            &dataset,
            &model,
            &CbSemOptions::default(),
            "group",
            0.0,
            1.0,
            true,
        )
        .unwrap();
        let names: Vec<&str> = invariance.steps.iter().map(|s| s.model.as_str()).collect();
        assert_eq!(names, vec!["Configural", "Metric", "Scalar", "Strict"]);
        for step in &invariance.steps {
            assert!(step.chi_square.is_finite());
            assert!(step.cfi.is_finite());
        }
        // Data were generated with identical measurement parameters, so the
        // scalar invariance constraint should not be rejected.
        let scalar = invariance
            .steps
            .iter()
            .find(|s| s.model == "Scalar")
            .unwrap();
        assert!(scalar.delta_df.is_some());
        assert!(
            scalar.p_value.unwrap() > 0.01,
            "scalar p {:?}",
            scalar.p_value
        );
    }

    #[test]
    fn cbsem_model_comparison_works() {
        let (dataset, model) = sem_data(false);
        let mut restricted = model.clone();
        restricted
            .paths
            .retain(|&(from, to)| !(from == 0 && to == 2));
        let comparison =
            cb_sem_compare(&dataset, &restricted, &model, &CbSemOptions::default()).unwrap();
        assert_eq!(comparison.delta_df, 1);
        assert!(comparison.p_value.is_finite());
        assert!(comparison.aic_a.is_finite() && comparison.bic_b.is_finite());
    }

    #[test]
    fn cbsem_supports_cross_loadings_and_correlated_residuals() {
        let mut state = 31415926u64;
        let n = 260usize;
        let mut rows = Vec::new();
        for _ in 0..n {
            let f1 = normal(&mut state) * 0.8;
            let shared = 0.45 * normal(&mut state);
            let f2 = 0.3 * f1 + 0.8 * normal(&mut state);
            rows.push(vec![
                f1 + shared + 0.4 * normal(&mut state),
                0.9 * f1 + 0.4 * normal(&mut state),
                0.8 * f1 + 0.4 * normal(&mut state),
                0.8 * f2 + shared + 0.4 * normal(&mut state),
                0.9 * f2 + 0.4 * normal(&mut state),
                0.55 * f2 + 0.55 * f1 + 0.4 * normal(&mut state),
            ]);
        }
        let dataset = Dataset::new(
            vec![
                "x1".into(),
                "x2".into(),
                "x3".into(),
                "y1".into(),
                "y2".into(),
                "y3".into(),
            ],
            rows,
        )
        .unwrap();
        let spec = ModelSpec {
            name: "cbsem extensions".into(),
            constructs: vec![
                ConstructSpec {
                    name: "F1".into(),
                    indicators: vec!["x1".into(), "x2".into(), "x3".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "F2".into(),
                    indicators: vec!["y1".into(), "y2".into(), "y3".into()],
                    mode: Mode::A,
                },
            ],
            paths: Vec::new(),
        };
        let model = spec.resolve(&dataset).unwrap();
        let base = cb_sem(&dataset, &model, &CbSemOptions::default()).unwrap();
        assert!(base.converged);
        let options = CbSemOptions {
            cross_loadings: vec![("y3".into(), "F1".into())],
            correlated_residuals: vec![("x1".into(), "y1".into())],
            ..CbSemOptions::default()
        };
        let extended = cb_sem(&dataset, &model, &options).unwrap();
        assert!(extended.converged, "iterations {}", extended.iterations);
        assert_eq!(extended.cross_loadings.len(), 1);
        assert_eq!(extended.cross_loadings[0].indicator, "y3");
        assert_eq!(extended.cross_loadings[0].construct, "F1");
        assert!(
            extended.cross_loadings[0].estimate > 0.15,
            "cross-loading {}",
            extended.cross_loadings[0].estimate
        );
        assert_eq!(extended.correlated_residuals.len(), 1);
        assert!(
            extended.correlated_residuals[0].covariance > 0.02,
            "residual covariance {}",
            extended.correlated_residuals[0].covariance
        );
        assert!(
            extended.chi_square < base.chi_square - 1.0,
            "extended chi2 {} vs base {}",
            extended.chi_square,
            base.chi_square
        );
        let bad = CbSemOptions {
            cross_loadings: vec![("missing".into(), "F1".into())],
            ..CbSemOptions::default()
        };
        assert!(matches!(
            cb_sem(&dataset, &model, &bad).unwrap_err(),
            crate::error::PlsError::UnknownColumn(_)
        ));
    }
}
