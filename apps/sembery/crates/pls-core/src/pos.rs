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

use crate::algorithm::{PlsOptions, estimate};
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::model::ResolvedModel;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PosCriterion {
    /// Sum of the R-squared values of all endogenous constructs across groups.
    #[default]
    SumOfRSquares,
    /// Sum of R-squared values weighted by each group's share of observations.
    WeightedRSquares,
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
}

impl Default for PosOptions {
    fn default() -> Self {
        Self {
            groups: 2,
            repetitions: 3,
            max_iterations: 25,
            seed: 42,
            criterion: PosCriterion::SumOfRSquares,
            min_group_size: 0,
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
) -> Option<Fit> {
    if rows.len() < 2 {
        return None;
    }
    let subset = dataset.subset_rows(rows);
    let result = estimate(&subset, model, options).ok()?;
    Some(Fit {
        r2: result.r2,
        path_matrix: result.path_matrix,
    })
}

fn group_score(fit: &Fit, size: usize, total: usize, criterion: PosCriterion) -> f64 {
    let sum: f64 = fit
        .r2
        .iter()
        .map(|v| if v.is_finite() { *v } else { 0.0 })
        .sum();
    match criterion {
        PosCriterion::SumOfRSquares => sum,
        PosCriterion::WeightedRSquares => {
            if total == 0 {
                0.0
            } else {
                sum * size as f64 / total as f64
            }
        }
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
) -> Option<(Vec<usize>, f64, usize)> {
    let k = pos.groups;
    let n = dataset.n_obs();
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); k];
    for (obs, &group) in assignment.iter().enumerate() {
        members[group].push(obs);
    }
    let mut fits: Vec<Fit> = Vec::with_capacity(k);
    for group in 0..k {
        fits.push(fit_group(dataset, model, options, &members[group])?);
    }
    let mut scores: Vec<f64> = (0..k)
        .map(|group| group_score(&fits[group], members[group].len(), n, pos.criterion))
        .collect();
    let mut total: f64 = scores.iter().sum();
    let mut iterations = 0usize;

    while iterations < pos.max_iterations {
        iterations += 1;
        let mut improved = false;
        let mut order: Vec<usize> = (0..n).collect();
        order.shuffle(rng);
        for &obs in &order {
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
                let Some(current_fit) = fit_group(dataset, model, options, &current_rows) else {
                    continue;
                };
                let Some(target_fit) = fit_group(dataset, model, options, &target_rows) else {
                    continue;
                };
                let current_score = group_score(&current_fit, current_rows.len(), n, pos.criterion);
                let target_score = group_score(&target_fit, target_rows.len(), n, pos.criterion);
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
                scores[current] =
                    group_score(&current_fit, members[current].len(), n, pos.criterion);
                scores[target] = group_score(&target_fit, members[target].len(), n, pos.criterion);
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
    Some((assignment, total, iterations))
}

/// Estimates a PLS-POS segmentation with the requested number of groups.
pub fn pls_pos(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    pos: &PosOptions,
) -> Result<PosResult> {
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

    let mut best: Option<(Vec<usize>, f64, usize)> = None;
    for repetition in 0..pos.repetitions {
        let mut rng = ChaCha8Rng::seed_from_u64(
            pos.seed
                .wrapping_add((repetition as u64 + 1).wrapping_mul(0xD1B5_4A32_D192_ED03)),
        );
        // Balanced random start: every group starts with the same size (+-1).
        let mut labels: Vec<usize> = (0..n).map(|i| i % k).collect();
        labels.shuffle(&mut rng);
        // Jitter a few labels for variety between repetitions.
        let swaps = (n / 10).max(1);
        for _ in 0..swaps {
            let a = rng.random_range(0..n);
            let b = rng.random_range(0..n);
            labels.swap(a, b);
        }
        if let Some((assignment, total, iterations)) = hill_climb(
            dataset,
            model,
            options,
            pos,
            min_group_size,
            labels,
            &mut rng,
        ) {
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
        let fit = fit_group(dataset, model, options, &rows).ok_or_else(|| {
            PlsError::Numerical(format!(
                "PLS-POS group {} could not be estimated",
                group + 1
            ))
        })?;
        let objective = group_score(&fit, rows.len(), n, pos.criterion);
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
            },
        )
        .unwrap();
        assert_eq!(result.groups.len(), 2);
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
}
