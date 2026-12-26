//! PLS prediction-oriented segmentation (PLS-POS; Becker et al., 2013).
//!
//! Observations are assigned deterministically to a fixed number of groups.
//! For a partition the PLS model is estimated separately in every group and
//! the objective is the sum of the R-squared values of all endogenous
//! constructs (optionally weighted by group size). Starting from random
//! partitions, a hill-climbing search moves single observations between groups
//! while the objective improves. The best partition over all repetitions is
//! returned together with the group-specific PLS estimates.

use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::algorithm::{PlsOptions, estimate_with_cancel};
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::fimix::FimixOptions;
use crate::model::ResolvedModel;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PosCriterion {
    /// Sum of the R-squared values of all endogenous constructs across groups.
    #[default]
    SumOfRSquares,
    /// Sum of the target construct's R-squared values across groups.
    TargetConstructRSquare,
    /// Sum of all construct R-squared values weighted by relative group size.
    WeightedRSquares,
    /// Sum of the target construct's weighted R-squared values across groups.
    TargetConstructWeightedRSquare,
}

impl PosCriterion {
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_lowercase().replace(['_', ' '], "-").as_str() {
            "sum" | "sum-of-r-squares" | "sum-r-squares" | "all" => Some(Self::SumOfRSquares),
            "target" | "target-construct" | "target-r-square" | "target-construct-r-square" => {
                Some(Self::TargetConstructRSquare)
            }
            "weighted" | "weighted-r-squares" | "weighted-all" => Some(Self::WeightedRSquares),
            "target-weighted" | "weighted-target" | "target-construct-weighted-r-square" => {
                Some(Self::TargetConstructWeightedRSquare)
            }
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::SumOfRSquares => "Sum of all construct R²",
            Self::TargetConstructRSquare => "Sum of target construct R²",
            Self::WeightedRSquares => "Sum of all weighted construct R²",
            Self::TargetConstructWeightedRSquare => "Sum of target construct weighted R²",
        }
    }

    pub fn needs_target(self) -> bool {
        matches!(
            self,
            Self::TargetConstructRSquare | Self::TargetConstructWeightedRSquare
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PosInitialSeparation {
    /// Random (balanced) assignment to segments (SmartPLS RANDOM_CUT).
    #[default]
    RandomAssignment,
    /// Prior FIMIX-PLS segmentation (argmax class-membership probabilities).
    Fimix,
}

fn default_search_depth() -> usize {
    1000
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PosOptions {
    pub groups: usize,
    /// Number of random starting partitions.
    pub repetitions: usize,
    /// Maximum number of hill-climbing passes per repetition.
    pub max_iterations: usize,
    pub seed: u64,
    pub criterion: PosCriterion,
    /// Minimum number of observations per group. Zero chooses a safeguard of
    /// max(5, n / (4 * groups)) so tiny groups cannot dominate the objective.
    pub min_group_size: usize,
    /// Maximum number of candidate observations tested for reassignment per
    /// iteration (SmartPLS search depth; default 1000, clamped to sample size).
    #[serde(default = "default_search_depth")]
    pub search_depth: usize,
    /// Random assignment (default) or a prior FIMIX-PLS partition.
    #[serde(default)]
    pub initial_separation: PosInitialSeparation,
    /// Pre-segmentation round assigning every observation to its best-fitting
    /// group without checking objective improvement (SmartPLS option).
    #[serde(default)]
    pub pre_segmentation: bool,
    /// FIMIX-PLS settings used when initial_separation is Fimix.
    #[serde(default)]
    pub fimix: FimixOptions,
    /// Target construct for the two target-construct optimization criteria.
    #[serde(default)]
    pub target_construct: Option<String>,
}

impl Default for PosOptions {
    fn default() -> Self {
        Self {
            groups: 2,
            repetitions: 3,
            max_iterations: 1000,
            seed: 42,
            criterion: PosCriterion::SumOfRSquares,
            min_group_size: 0,
            search_depth: default_search_depth(),
            initial_separation: PosInitialSeparation::RandomAssignment,
            pre_segmentation: false,
            fimix: FimixOptions::default(),
            target_construct: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PosGroupResult {
    /// One-based group number.
    pub group: usize,
    pub size: usize,
    pub r2: Vec<f64>,
    pub path_matrix: Vec<Vec<f64>>,
    /// Contribution of this group to the total objective.
    pub objective: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PosResult {
    pub construct_names: Vec<String>,
    pub groups: Vec<PosGroupResult>,
    /// Zero-based group index for every observation (in dataset row order).
    pub assignment: Vec<usize>,
    pub objective: f64,
    pub criterion: PosCriterion,
    pub repetitions: usize,
    pub iterations: usize,
    #[serde(default = "default_search_depth")]
    pub search_depth: usize,
    #[serde(default)]
    pub initial_separation: PosInitialSeparation,
    #[serde(default)]
    pub pre_segmentation: bool,
    /// Target construct used by the target-construct criteria (None otherwise).
    #[serde(default)]
    pub target_construct: Option<String>,
}

struct Fit {
    r2: Vec<f64>,
    path_matrix: Vec<Vec<f64>>,
}

fn fit_group(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    rows: &[usize],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Option<Fit>> {
    if rows.len() < 2 {
        return Ok(None);
    }
    let subset = dataset.subset_rows_with_cancel(rows, cancel)?;
    match estimate_with_cancel(&subset, model, options, cancel) {
        Ok(result) => Ok(Some(Fit {
            r2: result.r2,
            path_matrix: result.path_matrix,
        })),
        Err(PlsError::Cancelled) => Err(PlsError::Cancelled),
        Err(_) => Ok(None),
    }
}

fn group_score(
    fit: &Fit,
    size: usize,
    total: usize,
    criterion: PosCriterion,
    target: Option<usize>,
) -> f64 {
    let finite = |value: f64| if value.is_finite() { value } else { 0.0 };
    let sum: f64 = fit.r2.iter().map(|value| finite(*value)).sum();
    let target_value = target
        .and_then(|index| fit.r2.get(index).copied())
        .map(finite)
        .unwrap_or(0.0);
    let weight = if total == 0 {
        0.0
    } else {
        size as f64 / total as f64
    };
    match criterion {
        PosCriterion::SumOfRSquares => sum,
        PosCriterion::TargetConstructRSquare => target_value,
        PosCriterion::WeightedRSquares => sum * weight,
        PosCriterion::TargetConstructWeightedRSquare => target_value * weight,
    }
}

#[allow(clippy::too_many_arguments)]
fn hill_climb(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    pos: &PosOptions,
    min_group_size: usize,
    mut assignment: Vec<usize>,
    rng: &mut ChaCha8Rng,
    target_index: Option<usize>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Option<(Vec<usize>, f64, usize)>> {
    let k = pos.groups;
    let n = dataset.n_obs();
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); k];
    for (obs, &group) in assignment.iter().enumerate() {
        members[group].push(obs);
    }
    let mut fits: Vec<Fit> = Vec::with_capacity(k);
    for group in 0..k {
        let Some(fit) = fit_group(dataset, model, options, &members[group], cancel)? else {
            return Ok(None);
        };
        fits.push(fit);
    }
    let mut scores: Vec<f64> = (0..k)
        .map(|group| {
            group_score(
                &fits[group],
                members[group].len(),
                n,
                pos.criterion,
                target_index,
            )
        })
        .collect();
    let mut total: f64 = scores.iter().sum();
    let mut iterations = 0usize;

    // Optional pre-segmentation round: assign every observation to its
    // best-fitting group without requiring an objective improvement.
    if pos.pre_segmentation {
        let mut order: Vec<usize> = (0..n).collect();
        order.shuffle(rng);
        for (candidate_index, &obs) in order.iter().enumerate() {
            if candidate_index % 8 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            let current = assignment[obs];
            if members[current].len() <= min_group_size.max(2) {
                continue;
            }
            let current_rows: Vec<usize> = members[current]
                .iter()
                .copied()
                .filter(|&other| other != obs)
                .collect();
            let Some(current_fit) = fit_group(dataset, model, options, &current_rows, cancel)?
            else {
                continue;
            };
            let current_score = group_score(
                &current_fit,
                current_rows.len(),
                n,
                pos.criterion,
                target_index,
            );
            let mut best_score = current_score;
            let mut best_move: Option<(usize, Fit, f64)> = None;
            for target in 0..k {
                if target == current {
                    continue;
                }
                let mut target_rows = members[target].clone();
                target_rows.push(obs);
                let Some(target_fit) = fit_group(dataset, model, options, &target_rows, cancel)?
                else {
                    continue;
                };
                let target_score = group_score(
                    &target_fit,
                    target_rows.len(),
                    n,
                    pos.criterion,
                    target_index,
                );
                if target_score > best_score + 1e-10 {
                    best_score = target_score;
                    best_move = Some((target, target_fit, target_score));
                }
            }
            if let Some((target, target_fit, target_score)) = best_move {
                total = total - scores[current] - scores[target] + current_score + target_score;
                members[current].retain(|&other| other != obs);
                members[target].push(obs);
                scores[current] = current_score;
                scores[target] = target_score;
                fits[current] = current_fit;
                fits[target] = target_fit;
                assignment[obs] = target;
            }
        }
    }

    let search_depth = pos.search_depth.clamp(1, n.max(1));
    while iterations < pos.max_iterations {
        crate::error::check_cancel(cancel)?;
        iterations += 1;
        let mut improved = false;
        let mut order: Vec<usize> = (0..n).collect();
        order.shuffle(rng);
        if order.len() > search_depth {
            order.truncate(search_depth);
        }
        for (candidate_index, &obs) in order.iter().enumerate() {
            if candidate_index % 8 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            let current = assignment[obs];
            // Keep every group at least at the minimum size (and estimable).
            if members[current].len() <= min_group_size.max(2) {
                continue;
            }
            let mut best: Option<(usize, Fit, Fit, f64)> = None;
            for target in 0..k {
                if target == current {
                    continue;
                }
                let current_rows: Vec<usize> = members[current]
                    .iter()
                    .copied()
                    .filter(|&other| other != obs)
                    .collect();
                let mut target_rows = members[target].clone();
                target_rows.push(obs);
                let Some(current_fit) = fit_group(dataset, model, options, &current_rows, cancel)?
                else {
                    continue;
                };
                let Some(target_fit) = fit_group(dataset, model, options, &target_rows, cancel)?
                else {
                    continue;
                };
                let current_score = group_score(
                    &current_fit,
                    current_rows.len(),
                    n,
                    pos.criterion,
                    target_index,
                );
                let target_score = group_score(
                    &target_fit,
                    target_rows.len(),
                    n,
                    pos.criterion,
                    target_index,
                );
                let candidate_total =
                    total - scores[current] - scores[target] + current_score + target_score;
                if candidate_total > total + 1e-10
                    && best
                        .as_ref()
                        .is_none_or(|(_, _, _, value)| candidate_total > *value)
                {
                    best = Some((target, current_fit, target_fit, candidate_total));
                }
            }
            if let Some((target, current_fit, target_fit, new_total)) = best {
                members[current].retain(|&other| other != obs);
                members[target].push(obs);
                scores[current] = group_score(
                    &current_fit,
                    members[current].len(),
                    n,
                    pos.criterion,
                    target_index,
                );
                scores[target] = group_score(
                    &target_fit,
                    members[target].len(),
                    n,
                    pos.criterion,
                    target_index,
                );
                fits[current] = current_fit;
                fits[target] = target_fit;
                total = new_total;
                assignment[obs] = target;
                improved = true;
            }
        }
        if !improved {
            break;
        }
    }
    Ok(Some((assignment, total, iterations)))
}

/// Estimates a PLS-POS segmentation with the requested number of groups.
pub fn pls_pos(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    pos: &PosOptions,
) -> Result<PosResult> {
    pls_pos_with_cancel(dataset, model, options, pos, None)
}

pub fn pls_pos_with_cancel(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    pos: &PosOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<PosResult> {
    crate::error::check_cancel(cancel)?;
    let k = pos.groups;
    let n = dataset.n_obs();
    if k < 2 {
        return Err(PlsError::Numerical(
            "PLS-POS needs at least two groups".into(),
        ));
    }
    if pos.repetitions == 0 {
        return Err(PlsError::Numerical(
            "PLS-POS needs at least one repetition".into(),
        ));
    }
    if n < 2 * k {
        return Err(PlsError::Numerical(
            "PLS-POS needs at least two observations per group".into(),
        ));
    }
    let min_group_size = if pos.min_group_size == 0 {
        (n / (4 * k)).max(5).min(n / k)
    } else {
        pos.min_group_size.max(2)
    };
    if min_group_size * k > n {
        return Err(PlsError::Numerical(
            "min_group_size is too large for the number of observations".into(),
        ));
    }

    if pos.search_depth == 0 {
        return Err(PlsError::Numerical(
            "PLS-POS search_depth must be positive".into(),
        ));
    }
    let target_index = if pos.criterion.needs_target() {
        let target_name = pos.target_construct.as_deref().ok_or_else(|| {
            PlsError::Numerical(
                "the target-construct PLS-POS criterion needs a target construct".into(),
            )
        })?;
        Some(
            model
                .constructs
                .iter()
                .position(|construct| construct.name == target_name)
                .ok_or_else(|| PlsError::UnknownConstruct(target_name.to_string()))?,
        )
    } else {
        None
    };
    let fimix_start: Option<Vec<usize>> = if pos.initial_separation == PosInitialSeparation::Fimix {
        let fimix_options = FimixOptions {
            segments: k,
            repetitions: pos.fimix.repetitions.max(1),
            max_iterations: pos.fimix.max_iterations.max(1),
            tolerance: pos.fimix.tolerance,
            seed: pos.seed,
        };
        let solution =
            crate::fimix::fimix_with_cancel(dataset, model, options, &fimix_options, cancel)?;
        let mut labels = solution.assignment;
        // Ensure every group has at least two observations for estimation.
        for group in 0..k {
            if labels.iter().filter(|&&label| label == group).count() >= 2 {
                continue;
            }
            let donor = (0..k)
                .max_by_key(|&other| labels.iter().filter(|&&label| label == other).count())
                .unwrap_or(0);
            if let Some(observation) = labels.iter().position(|&label| label == donor) {
                labels[observation] = group;
            }
        }
        Some(labels)
    } else {
        None
    };

    let mut best: Option<(Vec<usize>, f64, usize)> = None;
    for repetition in 0..pos.repetitions {
        crate::error::check_cancel(cancel)?;
        let mut rng = ChaCha8Rng::seed_from_u64(
            pos.seed
                .wrapping_add((repetition as u64 + 1).wrapping_mul(0xD1B5_4A32_D192_ED03)),
        );
        // Balanced random start: every group starts with the same size (+-1).
        let labels: Vec<usize> = if let Some(fimix_labels) = &fimix_start {
            let mut labels = fimix_labels.clone();
            if repetition > 0 {
                // Perturb later repetitions so they explore alternative optima.
                let swaps = (n / 10).max(1);
                for _ in 0..swaps {
                    let a = rng.random_range(0..n);
                    let b = rng.random_range(0..n);
                    labels.swap(a, b);
                }
            }
            labels
        } else {
            let mut labels: Vec<usize> = (0..n).map(|i| i % k).collect();
            labels.shuffle(&mut rng);
            // Jitter a few labels for variety between repetitions.
            let swaps = (n / 10).max(1);
            for _ in 0..swaps {
                let a = rng.random_range(0..n);
                let b = rng.random_range(0..n);
                labels.swap(a, b);
            }
            labels
        };
        if let Some((assignment, total, iterations)) = hill_climb(
            dataset,
            model,
            options,
            pos,
            min_group_size,
            labels,
            &mut rng,
            target_index,
            cancel,
        )? {
            if best.as_ref().is_none_or(|(_, current, _)| total > *current) {
                best = Some((assignment, total, iterations));
            }
        }
    }
    let (assignment, objective, iterations) = best
        .ok_or_else(|| PlsError::Numerical("every PLS-POS repetition failed to estimate".into()))?;

    let mut groups = Vec::with_capacity(k);
    for group in 0..k {
        let rows: Vec<usize> = assignment
            .iter()
            .enumerate()
            .filter(|(_, g)| **g == group)
            .map(|(row, _)| row)
            .collect();
        let fit = fit_group(dataset, model, options, &rows, cancel)?.ok_or_else(|| {
            PlsError::Numerical(format!(
                "PLS-POS group {} could not be estimated",
                group + 1
            ))
        })?;
        let objective = group_score(&fit, rows.len(), n, pos.criterion, target_index);
        groups.push(PosGroupResult {
            group: group + 1,
            size: rows.len(),
            r2: fit.r2,
            path_matrix: fit.path_matrix,
            objective,
        });
    }

    Ok(PosResult {
        construct_names: model
            .constructs
            .iter()
            .map(|construct| construct.name.clone())
            .collect(),
        groups,
        assignment,
        objective,
        criterion: pos.criterion,
        repetitions: pos.repetitions,
        iterations,
        search_depth: pos.search_depth.min(n),
        initial_separation: pos.initial_separation,
        pre_segmentation: pos.pre_segmentation,
        target_construct: pos.target_construct.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, Mode, ModelSpec, PathSpec};

    fn two_group_data() -> (Dataset, ResolvedModel) {
        let n = 80usize;
        let mut state = 13579u64;
        let mut next = || {
            let mut value = 0.0;
            for _ in 0..6 {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                value += ((state >> 11) as f64 / (1u64 << 53) as f64) - 0.5;
            }
            value
        };
        let mut rows = Vec::new();
        for i in 0..n {
            let strong = i % 2 == 0;
            let x = next();
            let y = if strong {
                0.9 * x + 0.25 * next()
            } else {
                -0.9 * x + 0.25 * next()
            };
            rows.push(vec![
                x + 0.1 * next(),
                x + 0.1 * next(),
                y + 0.1 * next(),
                y + 0.1 * next(),
            ]);
        }
        let dataset = Dataset::new(
            vec!["x1".into(), "x2".into(), "y1".into(), "y2".into()],
            rows,
        )
        .unwrap();
        let spec = ModelSpec {
            name: "pos".into(),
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
        };
        let model = spec.resolve(&dataset).unwrap();
        (dataset, model)
    }

    #[test]
    fn segments_observations_into_groups() {
        let (dataset, model) = two_group_data();
        let result = pls_pos(
            &dataset,
            &model,
            &PlsOptions::default(),
            &PosOptions {
                groups: 2,
                repetitions: 3,
                max_iterations: 12,
                seed: 11,
                criterion: PosCriterion::SumOfRSquares,
                min_group_size: 0,
                ..PosOptions::default()
            },
        )
        .unwrap();
        assert_eq!(result.groups.len(), 2);
        assert_eq!(result.search_depth, dataset.n_obs());
        assert_eq!(
            result.initial_separation,
            PosInitialSeparation::RandomAssignment
        );
        assert!(!result.pre_segmentation);
        assert_eq!(result.assignment.len(), dataset.n_obs());
        assert_eq!(
            result.groups.iter().map(|g| g.size).sum::<usize>(),
            dataset.n_obs()
        );
        assert!(result.groups.iter().all(|g| g.size >= 2));
        assert!(result.objective > 0.2);
        // The generated strong group (even rows) should mostly share a segment.
        let even_group = result.assignment[0];
        let agreement = result
            .assignment
            .iter()
            .enumerate()
            .filter(|(i, g)| (**g == even_group) == (i % 2 == 0))
            .count();
        assert!(
            agreement >= 56,
            "agreement {agreement} of {}",
            dataset.n_obs()
        );
    }

    #[test]
    fn pos_search_depth_pre_segmentation_and_fimix_initial_separation_run() {
        let (dataset, model) = two_group_data();
        let base = PosOptions {
            groups: 2,
            repetitions: 2,
            max_iterations: 8,
            seed: 11,
            criterion: PosCriterion::SumOfRSquares,
            min_group_size: 0,
            ..PosOptions::default()
        };
        assert_eq!(base.search_depth, 1000);
        assert_eq!(
            base.initial_separation,
            PosInitialSeparation::RandomAssignment
        );
        assert!(!base.pre_segmentation);

        // Search depth caps candidates per iteration.
        let shallow = pls_pos(
            &dataset,
            &model,
            &PlsOptions::default(),
            &PosOptions {
                search_depth: 5,
                ..base.clone()
            },
        )
        .unwrap();
        assert_eq!(shallow.search_depth, 5);
        assert_eq!(shallow.assignment.len(), dataset.n_obs());
        assert_eq!(
            shallow.groups.iter().map(|g| g.size).sum::<usize>(),
            dataset.n_obs()
        );

        // Pre-segmentation round and FIMIX-based initial separation execute
        // and produce valid partitions.
        let pre = pls_pos(
            &dataset,
            &model,
            &PlsOptions::default(),
            &PosOptions {
                pre_segmentation: true,
                ..base.clone()
            },
        )
        .unwrap();
        assert!(pre.pre_segmentation);
        assert_eq!(pre.groups.len(), 2);
        assert_eq!(pre.assignment.len(), dataset.n_obs());

        let fimix_start = pls_pos(
            &dataset,
            &model,
            &PlsOptions::default(),
            &PosOptions {
                initial_separation: PosInitialSeparation::Fimix,
                repetitions: 1,
                fimix: FimixOptions {
                    segments: 2,
                    repetitions: 1,
                    max_iterations: 60,
                    tolerance: 1e-5,
                    seed: 11,
                },
                ..base
            },
        )
        .unwrap();
        assert_eq!(fimix_start.initial_separation, PosInitialSeparation::Fimix);
        assert_eq!(fimix_start.groups.len(), 2);
        assert!(fimix_start.groups.iter().all(|group| group.size >= 2));
    }

    #[test]
    fn pos_target_and_weighted_criteria_follow_documented_formulas() {
        let (dataset, model) = two_group_data();
        let options = PlsOptions::default();
        let base = PosOptions {
            groups: 2,
            repetitions: 2,
            max_iterations: 6,
            seed: 11,
            criterion: PosCriterion::SumOfRSquares,
            min_group_size: 0,
            ..PosOptions::default()
        };
        let sum = pls_pos(&dataset, &model, &options, &base).unwrap();
        let sum_check: f64 = sum
            .groups
            .iter()
            .map(|group| group.r2.iter().filter(|v| v.is_finite()).sum::<f64>())
            .sum();
        assert!((sum.objective - sum_check).abs() < 1e-9);
        assert!(sum.objective > 0.2);
        assert!(sum.target_construct.is_none());

        // Target construct with no structural R² (exogenous X) gives objective 0.
        let target_x = pls_pos(
            &dataset,
            &model,
            &options,
            &PosOptions {
                criterion: PosCriterion::TargetConstructRSquare,
                target_construct: Some("X".into()),
                ..base.clone()
            },
        )
        .unwrap();
        assert_eq!(target_x.criterion, PosCriterion::TargetConstructRSquare);
        assert_eq!(target_x.target_construct.as_deref(), Some("X"));
        assert!(target_x.objective.abs() < 1e-12);
        assert!(
            target_x
                .groups
                .iter()
                .all(|group| group.objective.abs() < 1e-12)
        );

        // Weighted all-construct criterion is relative-size weighted per group.
        let weighted = pls_pos(
            &dataset,
            &model,
            &options,
            &PosOptions {
                criterion: PosCriterion::WeightedRSquares,
                ..base.clone()
            },
        )
        .unwrap();
        let n = dataset.n_obs() as f64;
        let mut weighted_sum = 0.0;
        for group in &weighted.groups {
            let r2_sum: f64 = group.r2.iter().filter(|v| v.is_finite()).sum();
            let expected = r2_sum * group.size as f64 / n;
            assert!((group.objective - expected).abs() < 1e-9);
            weighted_sum += group.objective;
        }
        assert!((weighted.objective - weighted_sum).abs() < 1e-9);
        assert!(weighted.objective < sum.objective);

        // Target construct weighted uses only Y's R² weighted by group size.
        let target_y = pls_pos(
            &dataset,
            &model,
            &options,
            &PosOptions {
                criterion: PosCriterion::TargetConstructWeightedRSquare,
                target_construct: Some("Y".into()),
                ..base.clone()
            },
        )
        .unwrap();
        let y_index = model
            .constructs
            .iter()
            .position(|construct| construct.name == "Y")
            .unwrap();
        for group in &target_y.groups {
            let expected = group.r2[y_index] * group.size as f64 / n;
            assert!((group.objective - expected).abs() < 1e-9);
        }

        assert_eq!(
            PosCriterion::parse("target-weighted"),
            Some(PosCriterion::TargetConstructWeightedRSquare)
        );
        assert_eq!(
            PosCriterion::parse("target"),
            Some(PosCriterion::TargetConstructRSquare)
        );
        assert_eq!(PosCriterion::parse("bogus"), None);

        // Target criterion without target construct is rejected clearly.
        let missing = pls_pos(
            &dataset,
            &model,
            &options,
            &PosOptions {
                criterion: PosCriterion::TargetConstructRSquare,
                target_construct: None,
                ..base.clone()
            },
        )
        .unwrap_err();
        assert!(matches!(missing, PlsError::Numerical(_)));
        let unknown = pls_pos(
            &dataset,
            &model,
            &options,
            &PosOptions {
                criterion: PosCriterion::TargetConstructRSquare,
                target_construct: Some("Nope".into()),
                ..base
            },
        )
        .unwrap_err();
        assert!(matches!(unknown, PlsError::UnknownConstruct(_)));
    }
}
