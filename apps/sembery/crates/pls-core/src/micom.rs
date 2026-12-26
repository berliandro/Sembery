//! MICOM measurement invariance (Henseler, Ringle and Sarstedt, 2016).
//!
//! Step 1 (configural invariance) is qualitative and only recorded in the
//! result. Step 2 tests compositional invariance by comparing the correlation
//! of the two groups' composite scores with the alpha quantile of its
//! permutation distribution. Step 3 tests equality of composite means and
//! variances with permutation confidence intervals.

use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::algorithm::{PlsOptions, estimate_with_cancel};
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::linalg;
use crate::model::ResolvedModel;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct MicomOptions {
    pub permutations: usize,
    pub seed: u64,
    pub alpha: f64,
}

impl Default for MicomOptions {
    fn default() -> Self {
        Self {
            permutations: 1000,
            seed: 42,
            alpha: 0.05,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MicomConstruct {
    pub construct: String,
    pub correlation: f64,
    pub correlation_quantile: f64,
    pub compositional_invariance: bool,
    pub mean_difference: f64,
    pub mean_ci_low: f64,
    pub mean_ci_high: f64,
    pub variance_difference: f64,
    pub variance_ci_low: f64,
    pub variance_ci_high: f64,
    pub mean_invariance: bool,
    pub variance_invariance: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MicomResult {
    pub group_column: String,
    pub group_a: f64,
    pub group_b: f64,
    pub group_a_size: usize,
    pub group_b_size: usize,
    pub permutations: usize,
    pub alpha: f64,
    pub configural_note: String,
    pub constructs: Vec<MicomConstruct>,
}

fn composite_scores(
    dataset: &Dataset,
    model: &ResolvedModel,
    weights: &[Vec<f64>],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Vec<Vec<f64>>> {
    let standardized = dataset.standardize_with_cancel(cancel)?;
    let mut scores = Vec::with_capacity(model.constructs.len());
    for (j, construct) in model.constructs.iter().enumerate() {
        crate::error::check_cancel(cancel)?;
        let mut construct_scores = Vec::with_capacity(dataset.n_obs());
        for row in 0..dataset.n_obs() {
            if row % 4096 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            construct_scores.push(
                construct
                    .indicators
                    .iter()
                    .enumerate()
                    .map(|(position, &column)| {
                        weights[j][position] * standardized.rows[row][column]
                    })
                    .sum(),
            );
        }
        scores.push(construct_scores);
    }
    Ok(scores)
}

fn quantile(values: &[f64], probability: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let position = probability.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let low = position.floor() as usize;
    let high = position.ceil() as usize;
    let weight = position - low as f64;
    sorted[low] * (1.0 - weight) + sorted[high] * weight
}

fn group_moments(
    dataset: &Dataset,
    model: &ResolvedModel,
    indices: &[usize],
    weights: &[Vec<f64>],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<(Vec<f64>, Vec<f64>)> {
    let scores = composite_scores(dataset, model, weights, cancel)?;
    let mut means = Vec::with_capacity(scores.len());
    let mut variances = Vec::with_capacity(scores.len());
    for score in &scores {
        crate::error::check_cancel(cancel)?;
        let values: Vec<f64> = indices.iter().map(|&row| score[row]).collect();
        means.push(linalg::mean_with_cancel(&values, cancel)?);
        variances.push(linalg::variance_with_cancel(&values, cancel)?);
    }
    Ok((means, variances))
}

/// Tests measurement invariance between the two groups in a numeric column.
pub fn micom(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    group_column: &str,
    settings: &MicomOptions,
) -> Result<MicomResult> {
    micom_with_cancel(dataset, model, options, group_column, settings, None)
}

/// MICOM with cooperative cancellation checked before estimation and at each
/// permutation.
pub fn micom_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    group_column: &str,
    settings: &MicomOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<MicomResult> {
    crate::error::check_cancel(cancel)?;
    if settings.permutations == 0 {
        return Err(PlsError::Data("permutations must be positive".into()));
    }
    let column = dataset
        .column_index(group_column)
        .ok_or_else(|| PlsError::UnknownColumn(group_column.to_string()))?;
    let labels: Vec<f64> = dataset.column_with_cancel(column, cancel)?;
    let mut distinct: Vec<f64> = Vec::new();
    for label in &labels {
        if !distinct.iter().any(|value| (value - label).abs() < 1e-9) {
            distinct.push(*label);
        }
    }
    if distinct.len() != 2 {
        return Err(PlsError::Data(format!(
            "MICOM needs exactly two groups in {group_column}, found {}",
            distinct.len()
        )));
    }
    let group_a = distinct[0];
    let group_b = distinct[1];
    let indices_a: Vec<usize> = (0..labels.len())
        .filter(|&row| (labels[row] - group_a).abs() < 1e-9)
        .collect();
    let indices_b: Vec<usize> = (0..labels.len())
        .filter(|&row| (labels[row] - group_b).abs() < 1e-9)
        .collect();
    if indices_a.len() < 2 || indices_b.len() < 2 {
        return Err(PlsError::Data(
            "each MICOM group needs at least two observations".into(),
        ));
    }

    let estimate_weights = |indices: &[usize]| -> Result<Vec<Vec<f64>>> {
        let subset = dataset.subset_rows_with_cancel(indices, cancel)?;
        Ok(estimate_with_cancel(&subset, model, options, cancel)?.weights)
    };

    let weights_a = estimate_weights(&indices_a)?;
    let weights_b = estimate_weights(&indices_b)?;
    let scores_a = composite_scores(dataset, model, &weights_a, cancel)?;
    let scores_b = composite_scores(dataset, model, &weights_b, cancel)?;
    let mut correlations = Vec::with_capacity(model.constructs.len());
    for j in 0..model.constructs.len() {
        crate::error::check_cancel(cancel)?;
        correlations.push(linalg::corr_with_cancel(
            &scores_a[j],
            &scores_b[j],
            cancel,
        )?);
    }

    let (means_a, variances_a) = group_moments(dataset, model, &indices_a, &weights_a, cancel)?;
    let (means_b, variances_b) = group_moments(dataset, model, &indices_b, &weights_b, cancel)?;
    let mean_differences: Vec<f64> = (0..model.constructs.len())
        .map(|j| means_a[j] - means_b[j])
        .collect();
    let variance_differences: Vec<f64> = (0..model.constructs.len())
        .map(|j| variances_a[j] - variances_b[j])
        .collect();

    let mut rng = ChaCha8Rng::seed_from_u64(settings.seed);
    let mut permutation_correlations = vec![Vec::new(); model.constructs.len()];
    let mut permutation_means = vec![Vec::new(); model.constructs.len()];
    let mut permutation_variances = vec![Vec::new(); model.constructs.len()];
    let mut shuffled: Vec<usize> = (0..dataset.n_obs()).collect();

    for _ in 0..settings.permutations {
        crate::error::check_cancel(cancel)?;
        shuffled.shuffle(&mut rng);
        let first: Vec<usize> = shuffled[..indices_a.len()].to_vec();
        let second: Vec<usize> =
            shuffled[indices_a.len()..indices_a.len() + indices_b.len()].to_vec();
        let random_a = estimate_weights(&first)?;
        let random_b = estimate_weights(&second)?;
        let random_scores_a = composite_scores(dataset, model, &random_a, cancel)?;
        let random_scores_b = composite_scores(dataset, model, &random_b, cancel)?;
        for j in 0..model.constructs.len() {
            crate::error::check_cancel(cancel)?;
            permutation_correlations[j].push(linalg::corr_with_cancel(
                &random_scores_a[j],
                &random_scores_b[j],
                cancel,
            )?);
        }
        let (random_means_a, random_variances_a) =
            group_moments(dataset, model, &first, &random_a, cancel)?;
        let (random_means_b, random_variances_b) =
            group_moments(dataset, model, &second, &random_b, cancel)?;
        for j in 0..model.constructs.len() {
            permutation_means[j].push(random_means_a[j] - random_means_b[j]);
            permutation_variances[j].push(random_variances_a[j] - random_variances_b[j]);
        }
    }

    let low = settings.alpha / 2.0;
    let high = 1.0 - settings.alpha / 2.0;
    let constructs = model
        .constructs
        .iter()
        .enumerate()
        .map(|(j, construct)| {
            let correlation_quantile = quantile(&permutation_correlations[j], settings.alpha);
            let mean_ci_low = quantile(&permutation_means[j], low);
            let mean_ci_high = quantile(&permutation_means[j], high);
            let variance_ci_low = quantile(&permutation_variances[j], low);
            let variance_ci_high = quantile(&permutation_variances[j], high);
            let mean_invariance = mean_ci_low <= 0.0 && mean_ci_high >= 0.0;
            let variance_invariance = variance_ci_low <= 0.0 && variance_ci_high >= 0.0;
            MicomConstruct {
                construct: construct.name.clone(),
                correlation: correlations[j],
                correlation_quantile,
                compositional_invariance: correlations[j] >= correlation_quantile,
                mean_difference: mean_differences[j],
                mean_ci_low,
                mean_ci_high,
                variance_difference: variance_differences[j],
                variance_ci_low,
                variance_ci_high,
                mean_invariance,
                variance_invariance,
            }
        })
        .collect();

    Ok(MicomResult {
        group_column: group_column.to_string(),
        group_a,
        group_b,
        group_a_size: indices_a.len(),
        group_b_size: indices_b.len(),
        permutations: settings.permutations,
        alpha: settings.alpha,
        configural_note: "Configural invariance requires identical indicators, scaling and algorithm settings in both groups.".to_string(),
        constructs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, Mode, ModelSpec, PathSpec};

    fn grouped() -> (Dataset, ModelSpec) {
        let mut rows = Vec::new();
        let mut state = 123456789u64;
        let mut next = || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((state >> 33) as f64 / (u32::MAX as f64)) - 0.5
        };
        for row in 0..120 {
            let group = if row < 60 { 1.0 } else { 2.0 };
            let x = next();
            let m = 0.5 * x + 0.6 * next();
            let y = 0.4 * m + 0.7 * next();
            rows.push(vec![
                group,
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
        let columns = vec![
            "group".to_string(),
            "x0".into(),
            "x1".into(),
            "x2".into(),
            "m0".into(),
            "m1".into(),
            "m2".into(),
            "y0".into(),
            "y1".into(),
            "y2".into(),
        ];
        let dataset = Dataset::new(columns, rows).unwrap();
        let spec = ModelSpec {
            name: "grouped".into(),
            constructs: vec![
                ConstructSpec {
                    name: "X".into(),
                    indicators: vec!["x0".into(), "x1".into(), "x2".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "M".into(),
                    indicators: vec!["m0".into(), "m1".into(), "m2".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "Y".into(),
                    indicators: vec!["y0".into(), "y1".into(), "y2".into()],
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
            ],
        };
        (dataset, spec)
    }

    #[test]
    fn reports_all_three_steps() {
        let (dataset, spec) = grouped();
        let model = spec.resolve(&dataset).unwrap();
        let result = micom(
            &dataset,
            &model,
            &PlsOptions::default(),
            "group",
            &MicomOptions {
                permutations: 20,
                seed: 4,
                alpha: 0.05,
            },
        )
        .unwrap();
        assert_eq!(result.group_a_size, 60);
        assert_eq!(result.group_b_size, 60);
        assert_eq!(result.constructs.len(), 3);
        for construct in &result.constructs {
            assert!(construct.correlation.is_finite());
            assert!(construct.mean_ci_low <= construct.mean_ci_high);
            assert!(construct.variance_ci_low <= construct.variance_ci_high);
        }
    }

    #[test]
    fn needs_two_groups() {
        let (dataset, spec) = grouped();
        let model = spec.resolve(&dataset).unwrap();
        let error = micom(
            &dataset,
            &model,
            &PlsOptions::default(),
            "x0",
            &MicomOptions {
                permutations: 5,
                seed: 1,
                alpha: 0.05,
            },
        )
        .unwrap_err();
        assert!(matches!(error, PlsError::Data(_)));
    }
}
