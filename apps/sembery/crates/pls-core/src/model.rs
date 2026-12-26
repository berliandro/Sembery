use serde::{Deserialize, Serialize};

use crate::data::Dataset;
use crate::error::{PlsError, Result};

/// Measurement mode for a construct.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Reflective (Mode A) measurement.
    #[default]
    A,
    /// Formative (Mode B) measurement.
    B,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConstructSpec {
    pub name: String,
    pub indicators: Vec<String>,
    #[serde(default)]
    pub mode: Mode,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PathSpec {
    pub from: String,
    pub to: String,
}

/// A path model as written by a user.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ModelSpec {
    pub name: String,
    pub constructs: Vec<ConstructSpec>,
    #[serde(default)]
    pub paths: Vec<PathSpec>,
}

#[derive(Clone, Debug)]
pub struct ResolvedConstruct {
    pub name: String,
    /// Column indices into the dataset.
    pub indicators: Vec<usize>,
    pub mode: Mode,
}

/// A model with names turned into column and construct indices.
#[derive(Clone, Debug)]
pub struct ResolvedModel {
    pub name: String,
    pub constructs: Vec<ResolvedConstruct>,
    /// (from, to) construct indices.
    pub paths: Vec<(usize, usize)>,
}

impl ModelSpec {
    pub fn resolve(&self, dataset: &Dataset) -> Result<ResolvedModel> {
        self.resolve_with_cancel(dataset, None)
    }

    /// Resolves construct, indicator and path names into indices with
    /// cooperative cancellation checks per construct, indicator and path.
    pub fn resolve_with_cancel(
        &self,
        dataset: &Dataset,
        cancel: Option<&std::sync::atomic::AtomicBool>,
    ) -> Result<ResolvedModel> {
        crate::error::check_cancel(cancel)?;
        if self.constructs.is_empty() {
            return Err(PlsError::EmptyModel);
        }

        let mut used = vec![false; dataset.n_vars()];
        let mut constructs = Vec::with_capacity(self.constructs.len());

        for construct in &self.constructs {
            crate::error::check_cancel(cancel)?;
            if construct.indicators.is_empty() {
                return Err(PlsError::EmptyConstruct(construct.name.clone()));
            }
            let mut indicators = Vec::with_capacity(construct.indicators.len());
            for name in &construct.indicators {
                crate::error::check_cancel(cancel)?;
                let index = dataset
                    .column_index(name)
                    .ok_or_else(|| PlsError::UnknownColumn(name.clone()))?;
                if used[index] {
                    return Err(PlsError::DuplicateIndicator(name.clone()));
                }
                used[index] = true;
                indicators.push(index);
            }
            constructs.push(ResolvedConstruct {
                name: construct.name.clone(),
                indicators,
                mode: construct.mode,
            });
        }

        let index_of = |name: &str| {
            constructs
                .iter()
                .position(|construct| construct.name == name)
                .ok_or_else(|| PlsError::UnknownPathConstruct(name.to_string()))
        };

        let mut paths = Vec::with_capacity(self.paths.len());
        for path in &self.paths {
            crate::error::check_cancel(cancel)?;
            if path.from == path.to {
                return Err(PlsError::SelfPath(path.from.clone()));
            }
            paths.push((index_of(&path.from)?, index_of(&path.to)?));
        }

        Ok(ResolvedModel {
            name: self.name.clone(),
            constructs,
            paths,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dataset() -> Dataset {
        Dataset::new(
            vec!["x1".into(), "x2".into(), "y1".into()],
            vec![vec![1.0, 2.0, 3.0], vec![2.0, 3.0, 4.0]],
        )
        .unwrap()
    }

    #[test]
    fn resolves_names() {
        let spec = ModelSpec {
            name: "test".into(),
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
        };
        let resolved = spec.resolve(&dataset()).unwrap();
        assert_eq!(resolved.constructs.len(), 2);
        assert_eq!(resolved.paths, vec![(0, 1)]);
    }

    #[test]
    fn rejects_duplicate_indicator() {
        let spec = ModelSpec {
            name: "test".into(),
            constructs: vec![
                ConstructSpec {
                    name: "X".into(),
                    indicators: vec!["x1".into()],
                    mode: Mode::A,
                },
                ConstructSpec {
                    name: "Y".into(),
                    indicators: vec!["x1".into()],
                    mode: Mode::A,
                },
            ],
            paths: vec![],
        };
        assert!(matches!(
            spec.resolve(&dataset()).unwrap_err(),
            PlsError::DuplicateIndicator(_)
        ));
    }

    #[test]
    fn cancellable_resolve_matches_wrapper_and_propagates_cancel() {
        let spec = ModelSpec {
            name: "test".into(),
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
        };
        let dataset = dataset();
        let legacy = spec.resolve(&dataset).unwrap();
        let active = std::sync::atomic::AtomicBool::new(false);
        let (cancel, stop) = (active, std::sync::atomic::AtomicBool::new(true));
        let resolved = spec.resolve_with_cancel(&dataset, Some(&cancel)).unwrap();
        assert_eq!(resolved.paths, legacy.paths);
        assert_eq!(resolved.constructs.len(), legacy.constructs.len());
        assert_eq!(
            resolved.constructs[0].indicators,
            legacy.constructs[0].indicators
        );
        assert!(matches!(
            spec.resolve_with_cancel(&dataset, Some(&stop)),
            Err(PlsError::Cancelled)
        ));
    }
}
