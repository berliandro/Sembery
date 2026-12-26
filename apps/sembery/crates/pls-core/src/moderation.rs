//! Two-stage moderation (interaction) analysis.
//!
//! The base model is estimated first, the standardised construct scores of the
//! predictor and the moderator are multiplied, and the product is added as a
//! single-indicator construct with a path to the dependent construct. Simple
//! slopes are reported at one standard deviation below the mean, at the mean
//! and one standard deviation above the mean of the moderator.

use serde::{Deserialize, Serialize};

use crate::algorithm::{PlsOptions, PlsResult, estimate_with_cancel};
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::model::{Mode, ResolvedConstruct, ResolvedModel};

/// Identifies the interaction to test by construct indices in the resolved model.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct InteractionSpec {
    pub from: usize,
    pub moderator: usize,
    pub to: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SimpleSlope {
    pub moderator_value: f64,
    pub slope: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InteractionResult {
    pub from: String,
    pub moderator: String,
    pub to: String,
    pub interaction_coefficient: f64,
    pub r2_base: f64,
    pub r2_interaction: f64,
    pub f2: f64,
    pub slopes: Vec<SimpleSlope>,
    #[serde(skip_serializing)]
    pub base: PlsResult,
    #[serde(skip_serializing)]
    pub augmented: PlsResult,
}

/// Runs the two-stage moderation analysis.
pub fn moderation(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    spec: &InteractionSpec,
) -> Result<InteractionResult> {
    moderation_with_cancel(dataset, model, options, spec, None)
}

/// Runs the two-stage moderation analysis with cooperative cancellation across
/// both PLS estimations and the interaction score construction.
pub fn moderation_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    spec: &InteractionSpec,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<InteractionResult> {
    crate::error::check_cancel(cancel)?;
    let k = model.constructs.len();
    if spec.from >= k || spec.moderator >= k || spec.to >= k {
        return Err(PlsError::Numerical(
            "interaction indices are outside the model".into(),
        ));
    }
    if spec.from == spec.moderator {
        return Err(PlsError::Numerical(
            "predictor and moderator must be different constructs".into(),
        ));
    }
    if !model.paths.contains(&(spec.from, spec.to))
        || !model.paths.contains(&(spec.moderator, spec.to))
    {
        return Err(PlsError::Numerical(
            "the base model needs paths from predictor and moderator to the dependent construct"
                .into(),
        ));
    }

    let base = estimate_with_cancel(dataset, model, options, cancel)?;
    crate::error::check_cancel(cancel)?;
    let interaction_column = "__interaction__".to_string();
    if dataset.column_index(&interaction_column).is_some() {
        return Err(PlsError::Data(
            "the dataset already contains a __interaction__ column".into(),
        ));
    }

    let mut columns = dataset.columns.clone();
    columns.push(interaction_column.clone());
    let mut rows = dataset.rows.clone();
    let values: Vec<f64> = (0..dataset.n_obs())
        .map(|row| base.scores[spec.from][row] * base.scores[spec.moderator][row])
        .collect();
    for (row, value) in rows.iter_mut().zip(values) {
        row.push(value);
    }
    let augmented_dataset = Dataset::new(columns, rows)?;

    let mut constructs = model.constructs.clone();
    constructs.push(ResolvedConstruct {
        name: "Interaction".to_string(),
        indicators: vec![dataset.n_vars()],
        mode: Mode::A,
    });
    let interaction_index = constructs.len() - 1;
    let mut paths = model.paths.clone();
    paths.push((interaction_index, spec.to));
    let augmented_model = ResolvedModel {
        name: format!("{} + interaction", model.name),
        constructs,
        paths,
    };

    crate::error::check_cancel(cancel)?;
    let augmented = estimate_with_cancel(&augmented_dataset, &augmented_model, options, cancel)?;
    let r2_base = base.r2[spec.to];
    let r2_interaction = augmented.r2[spec.to];
    let f2 = if (1.0 - r2_interaction).abs() > 1e-12 {
        (r2_interaction - r2_base) / (1.0 - r2_interaction)
    } else {
        0.0
    };
    let coefficient = augmented.path_matrix[interaction_index][spec.to];
    let predictor_path = augmented.path_matrix[spec.from][spec.to];
    let slopes = [-1.0, 0.0, 1.0]
        .iter()
        .map(|value| SimpleSlope {
            moderator_value: *value,
            slope: predictor_path + coefficient * value,
        })
        .collect();

    Ok(InteractionResult {
        from: model.constructs[spec.from].name.clone(),
        moderator: model.constructs[spec.moderator].name.clone(),
        to: model.constructs[spec.to].name.clone(),
        interaction_coefficient: coefficient,
        r2_base,
        r2_interaction,
        f2,
        slopes,
        base,
        augmented,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, ModelSpec, PathSpec};

    fn data() -> (Dataset, ModelSpec) {
        let mut rows = Vec::new();
        let mut state = 55555u64;
        let mut next = || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((state >> 33) as f64 / (u32::MAX as f64)) - 0.5
        };
        for _ in 0..200 {
            let x = next();
            let m = next();
            let y = 0.3 * x + 0.2 * m + 0.5 * x * m + 0.1 * next();
            rows.push(vec![
                x + 0.1 * next(),
                x + 0.1 * next(),
                m + 0.1 * next(),
                m + 0.1 * next(),
                y + 0.1 * next(),
                y + 0.1 * next(),
            ]);
        }
        let dataset = Dataset::new(
            vec![
                "x1".into(),
                "x2".into(),
                "m1".into(),
                "m2".into(),
                "y1".into(),
                "y2".into(),
            ],
            rows,
        )
        .unwrap();
        let spec = ModelSpec {
            name: "moderation".into(),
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
                    to: "Y".into(),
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
    fn detects_positive_interaction() {
        let (dataset, spec) = data();
        let model = spec.resolve(&dataset).unwrap();
        let result = moderation(
            &dataset,
            &model,
            &PlsOptions::default(),
            &InteractionSpec {
                from: 0,
                moderator: 1,
                to: 2,
            },
        )
        .unwrap();
        assert!(result.interaction_coefficient > 0.2);
        assert!(result.r2_interaction >= result.r2_base);
        assert_eq!(result.slopes.len(), 3);
        assert!(result.slopes[2].slope > result.slopes[0].slope);
    }
}
