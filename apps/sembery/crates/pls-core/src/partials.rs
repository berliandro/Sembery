//! Additional inference procedures built on the PLS engine:
//! * PLSc bootstrapping (consistent PLS-SEM bootstrap),
//! * bootstrap multigroup analysis (bootstrap MGA),
//! * PLS mediation analysis with specific and total indirect effects.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::advanced::{MgaOptions, mga, plsc_with_cancel};
use crate::algorithm::{PlsOptions, estimate_with_cancel};
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::model::ResolvedModel;
use crate::resample::{BootstrapOptions, IntervalSummary, summarize_with_cancel};

// ---------------------------------------------------------------------------
// PLSc bootstrap
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlscBootstrapPath {
    pub from: String,
    pub to: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlscBootstrapLoading {
    pub construct: String,
    pub indicator: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlscBootstrapReliability {
    pub construct: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlscBootstrapResult {
    pub samples: usize,
    pub successful: usize,
    pub level: f64,
    pub admissible_original: bool,
    pub admissible_share: f64,
    pub paths: Vec<PlscBootstrapPath>,
    pub loadings: Vec<PlscBootstrapLoading>,
    pub reliabilities: Vec<PlscBootstrapReliability>,
}

/// Bootstrap for consistent PLS-SEM (PLSc). Inadmissible bootstrap solutions
/// (reliability outside (0, 1]) are discarded, mirroring SmartPLS.
pub fn plsc_bootstrap(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    bootstrap: &BootstrapOptions,
) -> Result<PlscBootstrapResult> {
    plsc_bootstrap_with_cancel(dataset, model, options, bootstrap, None)
}

pub fn plsc_bootstrap_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    bootstrap: &BootstrapOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<PlscBootstrapResult> {
    crate::error::check_cancel(cancel)?;
    if bootstrap.samples == 0 {
        return Err(PlsError::Numerical(
            "bootstrap samples must be positive".into(),
        ));
    }
    let original = plsc_with_cancel(dataset, model, options, cancel)?;
    let n = dataset.n_obs();
    let k = model.constructs.len();
    let mut rng = ChaCha8Rng::seed_from_u64(bootstrap.seed);
    let mut path_samples: Vec<Vec<f64>> = vec![Vec::new(); model.paths.len()];
    let total_indicators: usize = model.constructs.iter().map(|c| c.indicators.len()).sum();
    let mut loading_samples: Vec<Vec<f64>> = vec![Vec::new(); total_indicators];
    let mut reliability_samples: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut successful = 0usize;
    let mut admissible_count = 0usize;
    for _ in 0..bootstrap.samples {
        crate::error::check_cancel(cancel)?;
        let indices: Vec<usize> = (0..n).map(|_| rng.random_range(0..n)).collect();
        let sample = dataset.subset_rows_with_cancel(&indices, cancel)?;
        let result = match plsc_with_cancel(&sample, model, options, cancel) {
            Ok(result) => result,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => continue,
        };
        if !result.admissible {
            continue;
        }
        admissible_count += 1;
        successful += 1;
        for (slot, &(from, to)) in model.paths.iter().enumerate() {
            path_samples[slot].push(result.path_matrix[from][to]);
        }
        let mut flat = 0usize;
        for j in 0..k {
            reliability_samples[j].push(result.reliabilities[j]);
            for position in 0..model.constructs[j].indicators.len() {
                loading_samples[flat].push(result.loadings[j][position]);
                flat += 1;
            }
        }
    }
    if successful == 0 {
        return Err(PlsError::Numerical(
            "every admissible PLSc bootstrap sample failed".into(),
        ));
    }
    let mut paths = Vec::new();
    for (slot, &(from, to)) in model.paths.iter().enumerate() {
        paths.push(PlscBootstrapPath {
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
    for (j, construct) in model.constructs.iter().enumerate() {
        for (position, &column) in construct.indicators.iter().enumerate() {
            loadings.push(PlscBootstrapLoading {
                construct: construct.name.clone(),
                indicator: dataset.columns[column].clone(),
                summary: summarize_with_cancel(
                    original.loadings[j][position],
                    &loading_samples[flat],
                    bootstrap.level,
                    bootstrap.bias_corrected,
                    cancel,
                )?,
            });
            flat += 1;
        }
    }
    let mut reliabilities = Vec::with_capacity(model.constructs.len());
    for (j, construct) in model.constructs.iter().enumerate() {
        reliabilities.push(PlscBootstrapReliability {
            construct: construct.name.clone(),
            summary: summarize_with_cancel(
                original.reliabilities[j],
                &reliability_samples[j],
                bootstrap.level,
                bootstrap.bias_corrected,
                cancel,
            )?,
        });
    }
    Ok(PlscBootstrapResult {
        samples: bootstrap.samples,
        successful,
        level: bootstrap.level,
        admissible_original: original.admissible,
        admissible_share: admissible_count as f64 / bootstrap.samples as f64,
        paths,
        loadings,
        reliabilities,
    })
}

// ---------------------------------------------------------------------------
// Bootstrap MGA
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MgaBootstrapPath {
    pub from: String,
    pub to: String,
    pub coefficient_a: f64,
    pub coefficient_b: f64,
    /// Bootstrap distribution of coefficient_a - coefficient_b.
    pub difference: IntervalSummary,
    /// Two-sided bootstrap p-value for H0: difference = 0.
    pub p_bootstrap: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MgaBootstrapResult {
    pub group_a: String,
    pub group_b: String,
    pub n_a: usize,
    pub n_b: usize,
    pub samples: usize,
    pub successful: usize,
    pub level: f64,
    pub paths: Vec<MgaBootstrapPath>,
}

/// Bootstrap multigroup analysis: observations are resampled with replacement
/// within each group separately, the model is re-estimated in every bootstrap
/// sample and the distribution of the group differences is summarised.
pub fn mga_bootstrap(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    mga_options: &MgaOptions,
    bootstrap: &BootstrapOptions,
) -> Result<MgaBootstrapResult> {
    mga_bootstrap_with_cancel(dataset, model, options, mga_options, bootstrap, None)
}

pub fn mga_bootstrap_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    mga_options: &MgaOptions,
    bootstrap: &BootstrapOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<MgaBootstrapResult> {
    crate::error::check_cancel(cancel)?;
    if bootstrap.samples == 0 {
        return Err(PlsError::Numerical(
            "bootstrap samples must be positive".into(),
        ));
    }
    let group_column = dataset
        .column_index(&mga_options.group_column)
        .ok_or_else(|| PlsError::UnknownColumn(mga_options.group_column.clone()))?;
    let rows_a: Vec<usize> = dataset
        .rows
        .iter()
        .enumerate()
        .filter(|(_, row)| (row[group_column] - mga_options.group_a).abs() < 1e-9)
        .map(|(index, _)| index)
        .collect();
    let rows_b: Vec<usize> = dataset
        .rows
        .iter()
        .enumerate()
        .filter(|(_, row)| (row[group_column] - mga_options.group_b).abs() < 1e-9)
        .map(|(index, _)| index)
        .collect();
    if rows_a.is_empty() || rows_b.is_empty() {
        return Err(PlsError::Numerical(
            "one of the MGA groups has no observations".into(),
        ));
    }
    let data_a = dataset.subset_rows_with_cancel(&rows_a, cancel)?;
    let data_b = dataset.subset_rows_with_cancel(&rows_b, cancel)?;
    let fit_a = estimate_with_cancel(&data_a, model, options, cancel)?;
    let fit_b = estimate_with_cancel(&data_b, model, options, cancel)?;
    let observed: Vec<f64> = model
        .paths
        .iter()
        .map(|&(from, to)| fit_a.path_matrix[from][to] - fit_b.path_matrix[from][to])
        .collect();
    let mut samples_by_path: Vec<Vec<f64>> = vec![Vec::new(); model.paths.len()];
    let mut rng = ChaCha8Rng::seed_from_u64(bootstrap.seed);
    let mut successful = 0usize;
    for _ in 0..bootstrap.samples {
        crate::error::check_cancel(cancel)?;
        let indices_a: Vec<usize> = (0..rows_a.len())
            .map(|_| rng.random_range(0..rows_a.len()))
            .collect();
        let indices_b: Vec<usize> = (0..rows_b.len())
            .map(|_| rng.random_range(0..rows_b.len()))
            .collect();
        let sample_a = match estimate_with_cancel(
            &data_a.subset_rows_with_cancel(&indices_a, cancel)?,
            model,
            options,
            cancel,
        ) {
            Ok(sample) => sample,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => continue,
        };
        let sample_b = match estimate_with_cancel(
            &data_b.subset_rows_with_cancel(&indices_b, cancel)?,
            model,
            options,
            cancel,
        ) {
            Ok(sample) => sample,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(_) => continue,
        };
        if !sample_a.converged || !sample_b.converged {
            continue;
        }
        successful += 1;
        for (slot, &(from, to)) in model.paths.iter().enumerate() {
            samples_by_path[slot]
                .push(sample_a.path_matrix[from][to] - sample_b.path_matrix[from][to]);
        }
    }
    if successful == 0 {
        return Err(PlsError::Numerical(
            "every bootstrap MGA sample failed".into(),
        ));
    }
    let mut paths = Vec::with_capacity(model.paths.len());
    for (slot, &(from, to)) in model.paths.iter().enumerate() {
        let samples = &samples_by_path[slot];
        let below = samples.iter().filter(|&&v| v <= 0.0).count();
        let above = samples.iter().filter(|&&v| v >= 0.0).count();
        let p_bootstrap =
            (2.0 * ((below.min(above) + 1) as f64 / (samples.len() as f64 + 1.0))).min(1.0);
        paths.push(MgaBootstrapPath {
            from: model.constructs[from].name.clone(),
            to: model.constructs[to].name.clone(),
            coefficient_a: fit_a.path_matrix[from][to],
            coefficient_b: fit_b.path_matrix[from][to],
            difference: summarize_with_cancel(
                observed[slot],
                samples,
                bootstrap.level,
                bootstrap.bias_corrected,
                cancel,
            )?,
            p_bootstrap,
        });
    }
    // Reuse the parametric/permutation MGA helper when requested? The
    // bootstrap procedure is self-contained; `mga` remains available for
    // parametric and permutation tests.
    let _ = mga;
    Ok(MgaBootstrapResult {
        group_a: mga_options.group_a.to_string(),
        group_b: mga_options.group_b.to_string(),
        n_a: data_a.n_obs(),
        n_b: data_b.n_obs(),
        samples: bootstrap.samples,
        successful,
        level: bootstrap.level,
        paths,
    })
}

// ---------------------------------------------------------------------------
// PLS mediation analysis
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpecificIndirectEffect {
    pub from: String,
    pub mediator: String,
    pub to: String,
    /// Direct path from -> mediator.
    pub a_path: f64,
    /// Direct path mediator -> to.
    pub b_path: f64,
    pub estimate: f64,
    pub summary: IntervalSummary,
    /// Estimate divided by the total effect (when the total effect is non-zero).
    pub proportion_of_total: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MediationResult {
    pub from: String,
    pub to: String,
    pub mediators: Vec<String>,
    pub direct: IntervalSummary,
    pub total: IntervalSummary,
    pub total_indirect: IntervalSummary,
    pub specific_indirect: Vec<SpecificIndirectEffect>,
    pub samples: usize,
    pub successful: usize,
    pub level: f64,
}

/// PLS mediation analysis for a set of parallel mediators.
///
/// The direct effect is the from -> to path coefficient, the total effect is
/// the sum of direct and indirect effects and the total indirect effect is
/// total - direct. Each specific indirect effect is the product of the direct
/// from -> mediator and mediator -> to path coefficients. Confidence
/// intervals, standard errors and p-values are obtained by bootstrapping the
/// whole model.
pub fn mediation(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    from: &str,
    mediators: &[String],
    to: &str,
    bootstrap: &BootstrapOptions,
) -> Result<MediationResult> {
    mediation_with_cancel(
        dataset, model, options, from, mediators, to, bootstrap, None,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn mediation_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    from: &str,
    mediators: &[String],
    to: &str,
    bootstrap: &BootstrapOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<MediationResult> {
    crate::error::check_cancel(cancel)?;
    if bootstrap.samples == 0 {
        return Err(PlsError::Numerical(
            "bootstrap samples must be positive".into(),
        ));
    }
    let index_of = |name: &str| -> Result<usize> {
        model
            .constructs
            .iter()
            .position(|construct| construct.name == name)
            .ok_or_else(|| PlsError::UnknownConstruct(name.to_string()))
    };
    let from_index = index_of(from)?;
    let to_index = index_of(to)?;
    if from_index == to_index {
        return Err(PlsError::Numerical(
            "mediator analysis needs distinct from and to constructs".into(),
        ));
    }
    if mediators.is_empty() {
        return Err(PlsError::Numerical(
            "mediation needs at least one mediator".into(),
        ));
    }
    let mut mediator_indices = Vec::with_capacity(mediators.len());
    for mediator in mediators {
        let index = index_of(mediator)?;
        if index == from_index || index == to_index || mediator_indices.contains(&index) {
            return Err(PlsError::Numerical(
                "mediators must be distinct from each other and from the from/to constructs".into(),
            ));
        }
        if !model.paths.contains(&(from_index, index)) || !model.paths.contains(&(index, to_index))
        {
            return Err(PlsError::Numerical(format!(
                "model must include the paths {from} -> {mediator} and {mediator} -> {to}"
            )));
        }
        mediator_indices.push(index);
    }

    let original = estimate_with_cancel(dataset, model, options, cancel)?;
    let original_direct = original.path_matrix[from_index][to_index];
    let original_total = original.total_effects[from_index][to_index];
    let original_total_indirect = original_total - original_direct;
    let original_specific: Vec<f64> = mediator_indices
        .iter()
        .map(|&m| original.path_matrix[from_index][m] * original.path_matrix[m][to_index])
        .collect();

    let n = dataset.n_obs();
    let mut rng = ChaCha8Rng::seed_from_u64(bootstrap.seed);
    let mut direct_samples = Vec::new();
    let mut total_samples = Vec::new();
    let mut total_indirect_samples = Vec::new();
    let mut specific_samples: Vec<Vec<f64>> = vec![Vec::new(); mediator_indices.len()];
    let mut successful = 0usize;
    for _ in 0..bootstrap.samples {
        crate::error::check_cancel(cancel)?;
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
        let direct = result.path_matrix[from_index][to_index];
        let total = result.total_effects[from_index][to_index];
        direct_samples.push(direct);
        total_samples.push(total);
        total_indirect_samples.push(total - direct);
        for (slot, &m) in mediator_indices.iter().enumerate() {
            specific_samples[slot]
                .push(result.path_matrix[from_index][m] * result.path_matrix[m][to_index]);
        }
    }
    if successful == 0 {
        return Err(PlsError::Numerical(
            "every mediation bootstrap sample failed".into(),
        ));
    }
    let level = bootstrap.level;
    let bias_corrected = bootstrap.bias_corrected;
    let direct = summarize_with_cancel(
        original_direct,
        &direct_samples,
        level,
        bias_corrected,
        cancel,
    )?;
    let total = summarize_with_cancel(
        original_total,
        &total_samples,
        level,
        bias_corrected,
        cancel,
    )?;
    let total_indirect = summarize_with_cancel(
        original_total_indirect,
        &total_indirect_samples,
        level,
        bias_corrected,
        cancel,
    )?;
    let mut specific_indirect = Vec::with_capacity(mediators.len());
    for (slot, mediator) in mediators.iter().enumerate() {
        let m = mediator_indices[slot];
        let a_path = original.path_matrix[from_index][m];
        let b_path = original.path_matrix[m][to_index];
        let estimate = original_specific[slot];
        specific_indirect.push(SpecificIndirectEffect {
            from: from.to_string(),
            mediator: mediator.clone(),
            to: to.to_string(),
            a_path,
            b_path,
            estimate,
            summary: summarize_with_cancel(
                estimate,
                &specific_samples[slot],
                level,
                bias_corrected,
                cancel,
            )?,
            proportion_of_total: if original_total.abs() > 1e-12 {
                Some(estimate / original_total)
            } else {
                None
            },
        });
    }
    Ok(MediationResult {
        from: from.to_string(),
        to: to.to_string(),
        mediators: mediators.to_vec(),
        direct,
        total,
        total_indirect,
        specific_indirect,
        samples: bootstrap.samples,
        successful,
        level,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, Mode, ModelSpec, PathSpec};
    use crate::resample::{PredictOptions, PredictionType, cvpat_compare};

    fn synthetic() -> (Dataset, ResolvedModel, ResolvedModel) {
        let n = 120usize;
        let mut rows = Vec::new();
        let mut state = 987654321u64;
        let mut next = || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((state >> 33) as f64 / (u32::MAX as f64)) - 0.5
        };
        for i in 0..n {
            let x = next();
            let m = 0.6 * x + 0.8 * next();
            let y = 0.5 * m + 0.25 * x + 0.6 * next();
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
                if i % 2 == 0 { 0.0 } else { 1.0 },
            ]);
        }
        let mut columns: Vec<String> = (0..9).map(|i| format!("x{i}")).collect();
        columns.push("group".into());
        let dataset = Dataset::new(columns, rows).unwrap();
        let constructs = vec![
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
        ];
        let spec = ModelSpec {
            name: "mediation".into(),
            constructs: constructs.clone(),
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
        let restricted_spec = ModelSpec {
            name: "restricted".into(),
            constructs,
            paths: vec![
                PathSpec {
                    from: "X".into(),
                    to: "M".into(),
                },
                PathSpec {
                    from: "M".into(),
                    to: "Y".into(),
                },
            ],
        };
        let model = spec.resolve(&dataset).unwrap();
        let restricted = restricted_spec.resolve(&dataset).unwrap();
        (dataset, model, restricted)
    }

    #[test]
    fn mediation_reports_specific_and_total_indirect_effects() {
        let (dataset, model, _) = synthetic();
        let result = mediation(
            &dataset,
            &model,
            &PlsOptions::default(),
            "X",
            &["M".into()],
            "Y",
            &BootstrapOptions {
                samples: 40,
                seed: 3,
                level: 0.95,
                bias_corrected: false,
                confidence_method: crate::resample::ConfidenceMethod::Percentile,
                two_sided: true,
            },
        )
        .unwrap();
        assert_eq!(result.successful, 40);
        let specific = &result.specific_indirect[0];
        assert!(specific.a_path > 0.2 && specific.b_path > 0.2);
        assert!((specific.estimate - specific.a_path * specific.b_path).abs() < 1e-12);
        assert!(specific.estimate > 0.05);
        assert!(specific.summary.se > 0.0);
        assert!(specific.summary.ci_low < specific.summary.ci_high);
        assert!(
            (result.direct.estimate + result.total_indirect.estimate - result.total.estimate).abs()
                < 1e-9
        );
    }

    #[test]
    fn plsc_and_mga_bootstrap_run() {
        let (dataset, model, _) = synthetic();
        let bootstrap = BootstrapOptions {
            samples: 18,
            seed: 5,
            level: 0.95,
            bias_corrected: false,
            confidence_method: crate::resample::ConfidenceMethod::Percentile,
            two_sided: true,
        };
        let plsc_result =
            plsc_bootstrap(&dataset, &model, &PlsOptions::default(), &bootstrap).unwrap();
        assert!(
            plsc_result.successful >= 8,
            "successful {}",
            plsc_result.successful
        );
        assert_eq!(plsc_result.paths.len(), 3);
        assert_eq!(plsc_result.loadings.len(), 9);
        assert_eq!(plsc_result.reliabilities.len(), 3);
        assert!(plsc_result.paths[0].summary.se.is_finite());

        let mga_result = mga_bootstrap(
            &dataset,
            &model,
            &PlsOptions::default(),
            &MgaOptions {
                group_column: "group".into(),
                group_a: 0.0,
                group_b: 1.0,
                permutations: 0,
                seed: 42,
            },
            &bootstrap,
        )
        .unwrap();
        assert!(mga_result.successful >= 8);
        assert_eq!(mga_result.n_a, 60);
        assert_eq!(mga_result.n_b, 60);
        assert!(
            mga_result
                .paths
                .iter()
                .all(|p| (0.0..=1.0).contains(&p.p_bootstrap))
        );
        assert!(mga_result.paths[0].difference.ci_low < mga_result.paths[0].difference.ci_high);
    }

    #[test]
    fn cvpat_compare_ranks_models() {
        let (dataset, model, restricted) = synthetic();
        let comparison = cvpat_compare(
            &dataset,
            &model,
            &restricted,
            &PlsOptions::default(),
            &PredictOptions {
                folds: 5,
                repetitions: 2,
                seed: 7,
                prediction_type: PredictionType::EarliestAntecedents,
            },
        )
        .unwrap();
        assert!(comparison.model_a_loss > 0.0 && comparison.model_b_loss > 0.0);
        assert!(comparison.t.is_finite());
        assert!(comparison.p_value >= 0.0 && comparison.p_value <= 1.0);
        assert!((comparison.akaike_weight_a + comparison.akaike_weight_b - 1.0).abs() < 1e-9);
        assert!(comparison.aic_a.is_finite() && comparison.bic_b.is_finite());
        assert_eq!(comparison.n, dataset.n_obs());
    }
}
