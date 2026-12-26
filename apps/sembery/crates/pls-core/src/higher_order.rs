//! Two-stage approach for higher-order constructs.
//!
//! The first stage estimates a model whose constructs are measured by observed
//! indicators. The resulting construct scores become the indicators of the
//! second stage, whose model spec refers to those constructs by name.

use serde::{Deserialize, Serialize};

use crate::algorithm::{PlsOptions, PlsResult, estimate_with_cancel};
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::model::{ModelSpec, ResolvedModel};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TwoStageResult {
    /// First-stage construct names, in score order.
    pub first_stage_names: Vec<String>,
    /// First-stage construct scores, one vector per construct.
    pub first_stage_scores: Vec<Vec<f64>>,
    /// Second-stage estimation using the first-stage scores as indicators.
    pub second_stage: PlsResult,
}

/// Estimates a first-stage model and uses its construct scores as indicators
/// for the second-stage model described by second_spec.
pub fn two_stage(
    dataset: &Dataset,
    first_model: &ResolvedModel,
    options: &PlsOptions,
    second_spec: &ModelSpec,
) -> Result<TwoStageResult> {
    two_stage_with_cancel(dataset, first_model, options, second_spec, None)
}

/// Two-stage higher-order estimation with cooperative cancellation checked
/// before each stage and while assembling the first-stage score dataset.
pub fn two_stage_with_cancel(
    dataset: &Dataset,
    first_model: &ResolvedModel,
    options: &PlsOptions,
    second_spec: &ModelSpec,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<TwoStageResult> {
    crate::error::check_cancel(cancel)?;
    let first = estimate_with_cancel(dataset, first_model, options, cancel)?;
    let columns: Vec<String> = first_model
        .constructs
        .iter()
        .map(|construct| construct.name.clone())
        .collect();
    let mut rows: Vec<Vec<f64>> = Vec::with_capacity(dataset.n_obs());
    for row in 0..dataset.n_obs() {
        if row % 256 == 0 {
            crate::error::check_cancel(cancel)?;
        }
        rows.push(
            (0..columns.len())
                .map(|construct| first.scores[construct][row])
                .collect(),
        );
    }
    let score_dataset = Dataset::new(columns, rows)?;
    let second_resolved = second_spec.resolve(&score_dataset)?;
    for construct in &second_resolved.constructs {
        if construct.indicators.is_empty() {
            return Err(PlsError::EmptyConstruct(construct.name.clone()));
        }
    }
    crate::error::check_cancel(cancel)?;
    let second_stage = estimate_with_cancel(&score_dataset, &second_resolved, options, cancel)?;
    Ok(TwoStageResult {
        first_stage_names: first_model
            .constructs
            .iter()
            .map(|construct| construct.name.clone())
            .collect(),
        first_stage_scores: first.scores.clone(),
        second_stage,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, Mode, PathSpec};

    fn data() -> (Dataset, ModelSpec) {
        let mut rows = Vec::new();
        let mut state = 999u64;
        let mut next = || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((state >> 33) as f64 / (u32::MAX as f64)) - 0.5
        };
        for _ in 0..150 {
            let a = next();
            let b = next();
            let h = 0.6 * a + 0.6 * b;
            let y = 0.5 * h + 0.2 * next();
            rows.push(vec![
                a + 0.1 * next(),
                a + 0.1 * next(),
                b + 0.1 * next(),
                b + 0.1 * next(),
                y + 0.1 * next(),
                y + 0.1 * next(),
            ]);
        }
        let dataset = Dataset::new(
            vec![
                "a1".into(),
                "a2".into(),
                "b1".into(),
                "b2".into(),
                "y1".into(),
                "y2".into(),
            ],
            rows,
        )
        .unwrap();
        let spec = ModelSpec {
            name: "first".into(),
            constructs: vec![
                ConstructSpec {
                    name: "A".into(),
                    indicators: vec!["a1".into(), "a2".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "B".into(),
                    indicators: vec!["b1".into(), "b2".into()],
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
                    from: "A".into(),
                    to: "Y".into(),
                },
                PathSpec {
                    from: "B".into(),
                    to: "Y".into(),
                },
            ],
        };
        (dataset, spec)
    }

    #[test]
    fn second_stage_uses_first_stage_scores() {
        let (dataset, spec) = data();
        let model = spec.resolve(&dataset).unwrap();
        let second = ModelSpec {
            name: "second".into(),
            constructs: vec![
                ConstructSpec {
                    name: "H".into(),
                    indicators: vec!["A".into(), "B".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "Y".into(),
                    indicators: vec!["Y".into()],
                    mode: Mode::A,
                },
            ],
            paths: vec![PathSpec {
                from: "H".into(),
                to: "Y".into(),
            }],
        };
        let result = two_stage(&dataset, &model, &PlsOptions::default(), &second).unwrap();
        assert_eq!(result.first_stage_names, vec!["A", "B", "Y"]);
        assert_eq!(result.second_stage.construct_names, vec!["H", "Y"]);
        let h = result
            .second_stage
            .construct_names
            .iter()
            .position(|name| name == "H")
            .unwrap();
        let y = result
            .second_stage
            .construct_names
            .iter()
            .position(|name| name == "Y")
            .unwrap();
        assert!(result.second_stage.path_matrix[h][y] > 0.3);
    }
}
