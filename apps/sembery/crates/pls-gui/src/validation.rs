//! Live validation of the path model, used for red/amber canvas markers
//! and the Problems strip above the model canvas.

use std::collections::BTreeMap;

use pls_core::Dataset;
use pls_io::Project;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub struct Problem {
    pub severity: Severity,
    pub message: String,
    pub construct: Option<String>,
    pub path: Option<usize>,
}

/// Formats the user-facing Calculate gate message for validation errors.
/// Returns `None` when the model is valid.
pub fn calculation_gate_message(errors: &[String]) -> Option<String> {
    errors
        .first()
        .map(|first| format!("Cannot calculate: {first} Open Model → Problems for details."))
}

/// Validates the current model against the dataset. Errors block estimation;
/// warnings (isolated constructs) are informational.
pub fn validate_model(dataset: &Dataset, project: &Project) -> Vec<Problem> {
    let mut problems = Vec::new();
    let constructs = &project.model.constructs;
    if constructs.is_empty() {
        problems.push(Problem {
            severity: Severity::Error,
            message: "The model has no constructs. Add one on the canvas.".into(),
            construct: None,
            path: None,
        });
        return problems;
    }
    let mut used: BTreeMap<String, String> = BTreeMap::new();
    for construct in constructs {
        if construct.name.trim().is_empty() {
            problems.push(Problem {
                severity: Severity::Error,
                message: "A construct has an empty name.".into(),
                construct: Some(construct.name.clone()),
                path: None,
            });
        }
        if construct.indicators.is_empty() {
            problems.push(Problem {
                severity: Severity::Error,
                message: format!("{} has no indicators.", construct.name),
                construct: Some(construct.name.clone()),
                path: None,
            });
        }
        for indicator in &construct.indicators {
            if dataset.column_index(indicator).is_none() {
                problems.push(Problem {
                    severity: Severity::Error,
                    message: format!("{} uses unknown column {}.", construct.name, indicator),
                    construct: Some(construct.name.clone()),
                    path: None,
                });
            }
            if let Some(previous) = used.insert(indicator.clone(), construct.name.clone()) {
                if previous != construct.name {
                    problems.push(Problem {
                        severity: Severity::Error,
                        message: format!(
                            "Indicator {indicator} is used by both {previous} and {}.",
                            construct.name
                        ),
                        construct: Some(construct.name.clone()),
                        path: None,
                    });
                }
            }
        }
    }
    let unique_names: Vec<&str> = constructs.iter().map(|c| c.name.as_str()).collect();
    let mut seen_names: Vec<&str> = Vec::new();
    for name in &unique_names {
        if seen_names.contains(name) {
            problems.push(Problem {
                severity: Severity::Error,
                message: format!("The construct name {name} is not unique."),
                construct: Some((*name).to_string()),
                path: None,
            });
        }
        seen_names.push(name);
    }
    let index_of = |name: &str| constructs.iter().position(|c| c.name == name);
    // Duplicate paths.
    let mut seen_paths: Vec<(String, String)> = Vec::new();
    for (path_index, path) in project.model.paths.iter().enumerate() {
        let pair = (path.from.clone(), path.to.clone());
        if seen_paths.contains(&pair) {
            problems.push(Problem {
                severity: Severity::Error,
                message: format!("The path {} → {} already exists.", path.from, path.to),
                construct: Some(path.to.clone()),
                path: Some(path_index),
            });
        } else {
            seen_paths.push(pair);
        }
        if index_of(&path.from).is_none() || index_of(&path.to).is_none() {
            problems.push(Problem {
                severity: Severity::Error,
                message: format!(
                    "Path {} → {} refers to an unknown construct.",
                    path.from, path.to
                ),
                construct: None,
                path: Some(path_index),
            });
        }
    }
    // Cycle detection: each back edge is reported on its path index.
    let mut state: Vec<u8> = vec![0; constructs.len()];
    fn dfs(
        node: usize,
        constructs: &[pls_core::ConstructSpec],
        paths: &[pls_core::PathSpec],
        state: &mut [u8],
        reported: &mut Vec<usize>,
        problems: &mut Vec<Problem>,
    ) {
        state[node] = 1;
        for (path_index, path) in paths.iter().enumerate() {
            if path.from != constructs[node].name {
                continue;
            }
            let Some(next) = constructs.iter().position(|c| c.name == path.to) else {
                continue;
            };
            if state[next] == 1 {
                if !reported.contains(&path_index) {
                    reported.push(path_index);
                    problems.push(Problem {
                        severity: Severity::Error,
                        message: format!(
                            "The connection {} → {} is part of a cycle.",
                            path.from, path.to
                        ),
                        construct: Some(path.to.clone()),
                        path: Some(path_index),
                    });
                }
            } else if state[next] == 0 {
                dfs(next, constructs, paths, state, reported, problems);
            }
        }
        state[node] = 2;
    }
    let mut reported = Vec::new();
    for node in 0..constructs.len() {
        if state[node] == 0 {
            dfs(
                node,
                constructs,
                &project.model.paths,
                &mut state,
                &mut reported,
                &mut problems,
            );
        }
    }
    // Isolated constructs (warning only) when the model has several constructs.
    if constructs.len() > 1 {
        for construct in constructs {
            let connected = project
                .model
                .paths
                .iter()
                .any(|path| path.from == construct.name || path.to == construct.name);
            if !connected {
                problems.push(Problem {
                    severity: Severity::Warning,
                    message: format!("{} is not connected to another construct.", construct.name),
                    construct: Some(construct.name.clone()),
                    path: None,
                });
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use pls_core::{ConstructSpec, Mode, ModelSpec, PathSpec};

    fn project_with(constructs: Vec<ConstructSpec>, paths: Vec<PathSpec>) -> Project {
        Project::new(
            "test",
            "unused.csv",
            ModelSpec {
                name: "test".into(),
                constructs,
                paths,
            },
        )
    }

    fn dataset() -> Dataset {
        Dataset::new(
            vec!["x1".into(), "x2".into(), "y1".into()],
            vec![
                vec![1.0, 2.0, 3.0],
                vec![2.0, 3.0, 4.0],
                vec![3.0, 4.0, 5.0],
            ],
        )
        .unwrap()
    }

    #[test]
    fn reports_missing_indicators_and_cycles() {
        let ds = dataset();
        let project = project_with(
            vec![
                ConstructSpec {
                    name: "A".into(),
                    indicators: vec!["x1".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "B".into(),
                    indicators: vec![],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "C".into(),
                    indicators: vec!["y1".into()],
                    mode: Mode::A,
                },
            ],
            vec![
                PathSpec {
                    from: "A".into(),
                    to: "B".into(),
                },
                PathSpec {
                    from: "B".into(),
                    to: "A".into(),
                },
            ],
        );
        let problems = validate_model(&ds, &project);
        assert!(
            problems
                .iter()
                .any(|p| p.message.contains("B has no indicators"))
        );
        assert!(
            problems
                .iter()
                .any(|p| p.message.contains("part of a cycle"))
        );
        // C is isolated -> warning.
        assert!(
            problems.iter().any(
                |p| p.severity == Severity::Warning && p.message.contains("C is not connected")
            )
        );
    }

    #[test]
    fn reports_duplicate_indicators_and_unknown_columns() {
        let ds = dataset();
        let project = project_with(
            vec![
                ConstructSpec {
                    name: "A".into(),
                    indicators: vec!["x1".into(), "missing".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "B".into(),
                    indicators: vec!["x1".into()],
                    mode: Mode::A,
                },
            ],
            vec![PathSpec {
                from: "A".into(),
                to: "B".into(),
            }],
        );
        let problems = validate_model(&ds, &project);
        assert!(
            problems
                .iter()
                .any(|p| p.message.contains("unknown column missing"))
        );
        assert!(problems.iter().any(|p| p.message.contains("used by both")));
    }

    #[test]
    fn calculation_gate_explains_first_error_and_points_to_problems() {
        assert_eq!(calculation_gate_message(&[]), None);
        let message =
            calculation_gate_message(&["The model has no constructs.".to_string()]).unwrap();
        assert!(message.contains("Cannot calculate"), "{message}");
        assert!(
            message.contains("The model has no constructs."),
            "{message}"
        );
        assert!(message.contains("Problems"), "{message}");
    }
}
