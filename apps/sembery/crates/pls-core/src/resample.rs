use rand::Rng;
use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use statrs::distribution::{ContinuousCDF, Normal, StudentsT};

use crate::algorithm::{PlsOptions, estimate};
use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::linalg;
use crate::model::ResolvedModel;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapOptions {
    pub samples: usize,
    pub seed: u64,
    /// Confidence level, for example 0.95.
    pub level: f64,
    /// Bias-corrected percentile intervals when true, plain percentile otherwise.
    pub bias_corrected: bool,
}

impl Default for BootstrapOptions {
    fn default() -> Self {
        Self {
            samples: 5000,
            seed: 42,
            level: 0.95,
            bias_corrected: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IntervalSummary {
    pub estimate: f64,
    pub mean: f64,
    pub se: f64,
    pub bias: f64,
    pub ci_low: f64,
    pub ci_high: f64,
    pub t: f64,
    pub p: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapPath {
    pub from: String,
    pub to: String,
    pub direct: IntervalSummary,
    pub indirect: IntervalSummary,
    pub total: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapLoading {
    pub construct: String,
    pub indicator: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapWeight {
    pub construct: String,
    pub indicator: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapMetric {
    pub construct: String,
    pub alpha: IntervalSummary,
    pub rho_a: IntervalSummary,
    pub rho_c: IntervalSummary,
    pub ave: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapHtmt {
    pub construct_a: String,
    pub construct_b: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapR2 {
    pub construct: String,
    pub summary: IntervalSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapResult {
    pub samples: usize,
    pub successful: usize,
    pub level: f64,
    pub paths: Vec<BootstrapPath>,
    pub loadings: Vec<BootstrapLoading>,
    #[serde(default)]
    pub weights: Vec<BootstrapWeight>,
    #[serde(default)]
    pub metrics: Vec<BootstrapMetric>,
    #[serde(default)]
    pub htmt: Vec<BootstrapHtmt>,
    #[serde(default)]
    pub r2: Vec<BootstrapR2>,
}

fn percentile(sorted: &[f64], probability: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let index = (probability * (sorted.len() as f64 - 1.0)).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

pub(crate) fn summarize(
    original: f64,
    samples: &[f64],
    level: f64,
    bias_corrected: bool,
) -> IntervalSummary {
    let n = samples.len();
    if n == 0 {
        return IntervalSummary {
            estimate: original,
            mean: f64::NAN,
            se: f64::NAN,
            bias: f64::NAN,
            ci_low: f64::NAN,
            ci_high: f64::NAN,
            t: f64::NAN,
            p: f64::NAN,
        };
    }
    let mean = linalg::mean(samples);
    let se = linalg::sd(samples);
    let bias = mean - original;
    let alpha = 1.0 - level;
    let normal = Normal::new(0.0, 1.0).expect("standard normal");
    let (low_probability, high_probability) = if bias_corrected {
        let below = samples.iter().filter(|&&value| value < original).count() as f64 / n as f64;
        let z0 = normal.inverse_cdf(below.clamp(1e-6, 1.0 - 1e-6));
        let z_low = normal.inverse_cdf(alpha / 2.0);
        let z_high = normal.inverse_cdf(1.0 - alpha / 2.0);
        (normal.cdf(2.0 * z0 + z_low), normal.cdf(2.0 * z0 + z_high))
    } else {
        (alpha / 2.0, 1.0 - alpha / 2.0)
    };
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let ci_low = percentile(&sorted, low_probability.clamp(0.0, 1.0));
    let ci_high = percentile(&sorted, high_probability.clamp(0.0, 1.0));
    let (t, p) = if se > 0.0 {
        let t = original / se;
        let distribution = StudentsT::new(0.0, 1.0, (n - 1) as f64).expect("student t");
        let p = 2.0 * (1.0 - distribution.cdf(t.abs()));
        (t, p)
    } else {
        (0.0, 1.0)
    };
    IntervalSummary {
        estimate: original,
        mean,
        se,
        bias,
        ci_low,
        ci_high,
        t,
        p,
    }
}

/// Bootstraps a PLS model and summarises direct, indirect and total effects.
pub fn bootstrap(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    bootstrap: &BootstrapOptions,
) -> Result<BootstrapResult> {
    if bootstrap.samples == 0 {
        return Err(PlsError::Numerical(
            "bootstrap samples must be positive".into(),
        ));
    }
    let original = estimate(dataset, model, options)?;
    let n = dataset.n_obs();
    let k = model.constructs.len();
    let mut rng = ChaCha8Rng::seed_from_u64(bootstrap.seed);

    let mut direct_samples: Vec<Vec<f64>> = vec![Vec::new(); k * k];
    let mut total_samples: Vec<Vec<f64>> = vec![Vec::new(); k * k];
    let mut loading_samples: Vec<Vec<f64>> = vec![Vec::new(); original.indicator_names.len()];
    let mut weight_samples: Vec<Vec<f64>> = vec![Vec::new(); original.indicator_names.len()];
    let mut alpha_samples: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut rho_a_samples: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut rho_c_samples: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut ave_samples: Vec<Vec<f64>> = vec![Vec::new(); k];
    let mut r2_samples: Vec<Vec<f64>> = vec![Vec::new(); k];
    let htmt_pairs: Vec<(usize, usize)> = (0..k)
        .flat_map(|i| ((i + 1)..k).map(move |j| (i, j)))
        .collect();
    let mut htmt_samples: Vec<Vec<f64>> = vec![Vec::new(); htmt_pairs.len()];
    let mut successful = 0usize;

    for _ in 0..bootstrap.samples {
        let indices: Vec<usize> = (0..n).map(|_| rng.random_range(0..n)).collect();
        let sample = dataset.subset_rows(&indices);
        let result = match estimate(&sample, model, options) {
            Ok(result) => result,
            Err(_) => continue,
        };
        if !result.converged {
            continue;
        }
        successful += 1;
        for i in 0..k {
            for j in 0..k {
                direct_samples[i * k + j].push(result.path_matrix[i][j]);
                total_samples[i * k + j].push(result.total_effects[i][j]);
            }
        }
        let mut flat = 0;
        for j in 0..k {
            alpha_samples[j].push(result.metrics[j].alpha);
            rho_a_samples[j].push(result.metrics[j].rho_a);
            rho_c_samples[j].push(result.metrics[j].rho_c);
            ave_samples[j].push(result.metrics[j].ave);
            r2_samples[j].push(result.r2[j]);
            for position in 0..result.loadings[j].len() {
                loading_samples[flat].push(result.loadings[j][position]);
                weight_samples[flat].push(result.weights[j][position]);
                flat += 1;
            }
        }
        for (slot, &(i, j)) in htmt_pairs.iter().enumerate() {
            htmt_samples[slot].push(result.htmt[i][j]);
        }
    }

    if successful == 0 {
        return Err(PlsError::Numerical(
            "every bootstrap sample failed to estimate".into(),
        ));
    }

    let mut paths = Vec::new();
    for &(from, to) in &model.paths {
        let slot = from * k + to;
        let direct = summarize(
            original.path_matrix[from][to],
            &direct_samples[slot],
            bootstrap.level,
            bootstrap.bias_corrected,
        );
        let total = summarize(
            original.total_effects[from][to],
            &total_samples[slot],
            bootstrap.level,
            bootstrap.bias_corrected,
        );
        let indirect_samples: Vec<f64> = direct_samples[slot]
            .iter()
            .zip(total_samples[slot].iter())
            .map(|(direct, total)| total - direct)
            .collect();
        let indirect = summarize(
            original.total_effects[from][to] - original.path_matrix[from][to],
            &indirect_samples,
            bootstrap.level,
            bootstrap.bias_corrected,
        );
        paths.push(BootstrapPath {
            from: model.constructs[from].name.clone(),
            to: model.constructs[to].name.clone(),
            direct,
            indirect,
            total,
        });
    }

    let mut loadings = Vec::new();
    let mut flat = 0;
    for (j, construct) in model.constructs.iter().enumerate() {
        for (position, &column) in construct.indicators.iter().enumerate() {
            loadings.push(BootstrapLoading {
                construct: construct.name.clone(),
                indicator: dataset.columns[column].clone(),
                summary: summarize(
                    original.loadings[j][position],
                    &loading_samples[flat],
                    bootstrap.level,
                    bootstrap.bias_corrected,
                ),
            });
            flat += 1;
        }
    }

    let mut weights = Vec::new();
    let mut flat = 0;
    for (j, construct) in model.constructs.iter().enumerate() {
        for (position, &column) in construct.indicators.iter().enumerate() {
            weights.push(BootstrapWeight {
                construct: construct.name.clone(),
                indicator: dataset.columns[column].clone(),
                summary: summarize(
                    original.weights[j][position],
                    &weight_samples[flat],
                    bootstrap.level,
                    bootstrap.bias_corrected,
                ),
            });
            flat += 1;
        }
    }
    let mut metrics = Vec::new();
    let mut r2 = Vec::new();
    for (j, construct) in model.constructs.iter().enumerate() {
        let metric = &original.metrics[j];
        metrics.push(BootstrapMetric {
            construct: construct.name.clone(),
            alpha: summarize(
                metric.alpha,
                &alpha_samples[j],
                bootstrap.level,
                bootstrap.bias_corrected,
            ),
            rho_a: summarize(
                metric.rho_a,
                &rho_a_samples[j],
                bootstrap.level,
                bootstrap.bias_corrected,
            ),
            rho_c: summarize(
                metric.rho_c,
                &rho_c_samples[j],
                bootstrap.level,
                bootstrap.bias_corrected,
            ),
            ave: summarize(
                metric.ave,
                &ave_samples[j],
                bootstrap.level,
                bootstrap.bias_corrected,
            ),
        });
        r2.push(BootstrapR2 {
            construct: construct.name.clone(),
            summary: summarize(
                original.r2[j],
                &r2_samples[j],
                bootstrap.level,
                bootstrap.bias_corrected,
            ),
        });
    }
    let htmt = htmt_pairs
        .iter()
        .enumerate()
        .map(|(slot, &(i, j))| BootstrapHtmt {
            construct_a: model.constructs[i].name.clone(),
            construct_b: model.constructs[j].name.clone(),
            summary: summarize(
                original.htmt[i][j],
                &htmt_samples[slot],
                bootstrap.level,
                bootstrap.bias_corrected,
            ),
        })
        .collect();

    Ok(BootstrapResult {
        samples: bootstrap.samples,
        successful,
        level: bootstrap.level,
        paths,
        loadings,
        weights,
        metrics,
        htmt,
        r2,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlindfoldOptions {
    pub omission_distance: usize,
}

impl Default for BlindfoldOptions {
    fn default() -> Self {
        Self {
            omission_distance: 7,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Q2Indicator {
    pub construct: String,
    pub indicator: String,
    pub q2: f64,
    pub sse: f64,
    pub sso: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Q2Construct {
    pub construct: String,
    pub q2: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlindfoldResult {
    pub omission_distance: usize,
    /// Cross-validated communality Q2 per construct.
    pub constructs: Vec<Q2Construct>,
    /// Cross-validated communality Q2 per indicator.
    pub indicators: Vec<Q2Indicator>,
    /// Cross-validated redundancy Q2 per endogenous construct.
    #[serde(default)]
    pub redundancy: Vec<Q2Construct>,
    /// Cross-validated redundancy Q2 per endogenous indicator.
    #[serde(default)]
    pub redundancy_indicators: Vec<Q2Indicator>,
}

/// Blindfolding with cross-validated redundancy (Stone-Geisser Q2).
///
/// The omitted cells are replaced with column means for estimation, then each
/// omitted cell is predicted from the construct score formed by the remaining
/// indicators of its own block.
pub fn blindfold(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    blindfold: &BlindfoldOptions,
) -> Result<BlindfoldResult> {
    let n = dataset.n_obs();
    let distance = blindfold.omission_distance;
    if distance < 2 || distance > n {
        return Err(PlsError::Numerical(
            "omission distance must be between 2 and the number of observations".into(),
        ));
    }

    let total_indicators: usize = model.constructs.iter().map(|c| c.indicators.len()).sum();
    let mut sse = vec![0.0; total_indicators];
    let mut sso = vec![0.0; total_indicators];
    let mut red_sse = vec![0.0; total_indicators];
    let mut red_sso = vec![0.0; total_indicators];
    let predecessors: Vec<Vec<usize>> = (0..model.constructs.len())
        .map(|target| {
            model
                .paths
                .iter()
                .filter(|(_, to)| *to == target)
                .map(|(from, _)| *from)
                .collect()
        })
        .collect();

    let means = dataset.means();
    let sds = dataset.standard_deviations();

    for round in 0..distance {
        let mut modified = dataset.clone();
        for construct in &model.constructs {
            for &column in &construct.indicators {
                for row in 0..n {
                    if row % distance == round {
                        modified.rows[row][column] = means[column];
                    }
                }
            }
        }
        let result = estimate(&modified, model, options)?;
        let omitted_rows: Vec<usize> = (0..n).filter(|row| row % distance == round).collect();
        // Construct scores of the omitted cases from the observed indicators
        // (using the weights estimated without their held-out cells).
        let mut full_scores = vec![vec![0.0; omitted_rows.len()]; model.constructs.len()];
        for (j, construct) in model.constructs.iter().enumerate() {
            for (ri, &row) in omitted_rows.iter().enumerate() {
                let mut value = 0.0;
                for (q, &column) in construct.indicators.iter().enumerate() {
                    let raw = dataset.rows[row][column];
                    let z = if sds[column] > 0.0 {
                        (raw - means[column]) / sds[column]
                    } else {
                        0.0
                    };
                    value += result.weights[j][q] * z;
                }
                full_scores[j][ri] = value;
            }
        }
        // Structural prediction of endogenous construct scores.
        let mut structural_scores = vec![vec![0.0; omitted_rows.len()]; model.constructs.len()];
        for target in 0..model.constructs.len() {
            if predecessors[target].is_empty() {
                continue;
            }
            for ri in 0..omitted_rows.len() {
                let mut value = 0.0;
                for &predecessor in &predecessors[target] {
                    value += result.path_matrix[predecessor][target] * full_scores[predecessor][ri];
                }
                structural_scores[target][ri] = value;
            }
        }
        let mut flat = 0;
        for (j, construct) in model.constructs.iter().enumerate() {
            let len = construct.indicators.len();
            for (position, &column) in construct.indicators.iter().enumerate() {
                for (ri, &row) in omitted_rows.iter().enumerate() {
                    let mut score = 0.0;
                    for q in 0..len {
                        if q == position {
                            continue;
                        }
                        let raw = dataset.rows[row][construct.indicators[q]];
                        let z = if sds[construct.indicators[q]] > 0.0 {
                            (raw - means[construct.indicators[q]]) / sds[construct.indicators[q]]
                        } else {
                            0.0
                        };
                        score += result.weights[j][q] * z;
                    }
                    let predicted =
                        means[column] + sds[column] * score * result.loadings[j][position];
                    let observed = dataset.rows[row][column];
                    sse[flat] += (observed - predicted).powi(2);
                    sso[flat] += (observed - means[column]).powi(2);
                    if !predecessors[j].is_empty() {
                        let redundancy_predicted = means[column]
                            + sds[column] * structural_scores[j][ri] * result.loadings[j][position];
                        red_sse[flat] += (observed - redundancy_predicted).powi(2);
                        red_sso[flat] += (observed - means[column]).powi(2);
                    }
                }
                flat += 1;
            }
        }
    }

    let mut indicators = Vec::new();
    let mut construct_sse = vec![0.0; model.constructs.len()];
    let mut construct_sso = vec![0.0; model.constructs.len()];
    let mut redundancy_indicators = Vec::new();
    let mut redundancy = Vec::new();
    let mut flat = 0;
    for (j, construct) in model.constructs.iter().enumerate() {
        let mut red_construct_sse = 0.0;
        let mut red_construct_sso = 0.0;
        for &column in &construct.indicators {
            let q2 = if sso[flat] > 0.0 {
                1.0 - sse[flat] / sso[flat]
            } else {
                0.0
            };
            indicators.push(Q2Indicator {
                construct: construct.name.clone(),
                indicator: dataset.columns[column].clone(),
                q2,
                sse: sse[flat],
                sso: sso[flat],
            });
            construct_sse[j] += sse[flat];
            construct_sso[j] += sso[flat];
            if !predecessors[j].is_empty() {
                let red_q2 = if red_sso[flat] > 0.0 {
                    1.0 - red_sse[flat] / red_sso[flat]
                } else {
                    0.0
                };
                redundancy_indicators.push(Q2Indicator {
                    construct: construct.name.clone(),
                    indicator: dataset.columns[column].clone(),
                    q2: red_q2,
                    sse: red_sse[flat],
                    sso: red_sso[flat],
                });
                red_construct_sse += red_sse[flat];
                red_construct_sso += red_sso[flat];
            }
            flat += 1;
        }
        if !predecessors[j].is_empty() {
            redundancy.push(Q2Construct {
                construct: construct.name.clone(),
                q2: if red_construct_sso > 0.0 {
                    1.0 - red_construct_sse / red_construct_sso
                } else {
                    0.0
                },
            });
        }
    }

    let constructs = model
        .constructs
        .iter()
        .enumerate()
        .map(|(j, construct)| Q2Construct {
            construct: construct.name.clone(),
            q2: if construct_sso[j] > 0.0 {
                1.0 - construct_sse[j] / construct_sso[j]
            } else {
                0.0
            },
        })
        .collect();

    Ok(BlindfoldResult {
        omission_distance: distance,
        constructs,
        indicators,
        redundancy,
        redundancy_indicators,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PredictOptions {
    pub folds: usize,
    pub repetitions: usize,
    pub seed: u64,
}

impl Default for PredictOptions {
    fn default() -> Self {
        Self {
            folds: 10,
            repetitions: 10,
            seed: 42,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PredictIndicator {
    pub construct: String,
    pub indicator: String,
    pub rmse: f64,
    pub mae: f64,
    pub q2_predict: f64,
    pub lm_rmse: f64,
    pub lm_mae: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PredictResult {
    pub folds: usize,
    pub repetitions: usize,
    pub indicators: Vec<PredictIndicator>,
}

fn predecessor_indices(paths: &[(usize, usize)], target: usize) -> Vec<usize> {
    paths
        .iter()
        .filter(|(_, to)| *to == target)
        .map(|(from, _)| *from)
        .collect()
}

/// PLSpredict with k-fold cross-validation and a linear-model benchmark.
pub fn plspredict(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    predict: &PredictOptions,
) -> Result<PredictResult> {
    if predict.folds < 2 {
        return Err(PlsError::Numerical("folds must be at least 2".into()));
    }
    if predict.repetitions == 0 {
        return Err(PlsError::Numerical("repetitions must be positive".into()));
    }
    let n = dataset.n_obs();
    if predict.folds > n {
        return Err(PlsError::Numerical(
            "folds cannot exceed the number of observations".into(),
        ));
    }

    struct Accumulator {
        sse: f64,
        sso: f64,
        ae: f64,
        lm_sse: f64,
        lm_ae: f64,
        count: usize,
    }

    let mut accumulators: Vec<Accumulator> = model
        .constructs
        .iter()
        .flat_map(|construct| {
            (0..construct.indicators.len()).map(|_| Accumulator {
                sse: 0.0,
                sso: 0.0,
                ae: 0.0,
                lm_sse: 0.0,
                lm_ae: 0.0,
                count: 0,
            })
        })
        .collect();

    let mut rng = ChaCha8Rng::seed_from_u64(predict.seed);

    for _ in 0..predict.repetitions {
        let mut indices: Vec<usize> = (0..n).collect();
        indices.shuffle(&mut rng);
        let folds: Vec<Vec<usize>> = (0..predict.folds)
            .map(|fold| {
                indices
                    .iter()
                    .enumerate()
                    .filter(|(position, _)| position % predict.folds == fold)
                    .map(|(_, &index)| index)
                    .collect()
            })
            .collect();

        for fold in 0..predict.folds {
            let test_indices = &folds[fold];
            let train_indices: Vec<usize> = folds
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != fold)
                .flat_map(|(_, rows)| rows.iter().copied())
                .collect();
            if test_indices.is_empty() || train_indices.is_empty() {
                continue;
            }
            let train = dataset.subset_rows(&train_indices);
            let test = dataset.subset_rows(test_indices);
            let result = match estimate(&train, model, options) {
                Ok(result) => result,
                Err(_) => continue,
            };
            let train_means = train.means();
            let train_sds = train.standard_deviations();

            let mut flat = 0;
            for (j, construct) in model.constructs.iter().enumerate() {
                let predecessors = predecessor_indices(&model.paths, j);
                if predecessors.is_empty() {
                    flat += construct.indicators.len();
                    continue;
                }
                for (row, test_row) in test.rows.iter().enumerate() {
                    let mut score_hat = 0.0;
                    for &predecessor in &predecessors {
                        let mut predictor_score = 0.0;
                        for (position, &column) in
                            model.constructs[predecessor].indicators.iter().enumerate()
                        {
                            let z = if train_sds[column] > 0.0 {
                                (test_row[column] - train_means[column]) / train_sds[column]
                            } else {
                                0.0
                            };
                            predictor_score += result.weights[predecessor][position] * z;
                        }
                        score_hat += result.path_matrix[predecessor][j] * predictor_score;
                    }
                    for (position, &column) in construct.indicators.iter().enumerate() {
                        let predicted = train_means[column]
                            + train_sds[column] * score_hat * result.loadings[j][position];
                        let observed = test_row[column];
                        let accumulator = &mut accumulators[flat + position];
                        accumulator.sse += (observed - predicted).powi(2);
                        accumulator.sso += (observed - train_means[column]).powi(2);
                        accumulator.ae += (observed - predicted).abs();
                        accumulator.count += 1;
                    }
                    let _ = row;
                }

                // Linear-model benchmark: regress each target indicator on all
                // indicators of its predecessor constructs.
                let benchmark_columns: Vec<usize> = predecessors
                    .iter()
                    .flat_map(|&predecessor| model.constructs[predecessor].indicators.clone())
                    .collect();
                if !benchmark_columns.is_empty() {
                    for (position, &target_column) in construct.indicators.iter().enumerate() {
                        let y: Vec<f64> = train
                            .rows
                            .iter()
                            .map(|row| row[target_column] - train_means[target_column])
                            .collect();
                        let predictors: Vec<Vec<f64>> = benchmark_columns
                            .iter()
                            .map(|&column| {
                                train
                                    .rows
                                    .iter()
                                    .map(|row| row[column] - train_means[column])
                                    .collect()
                            })
                            .collect();
                        if let Some(betas) = linalg::ols(&y, &predictors) {
                            for test_row in &test.rows {
                                let predicted = train_means[target_column]
                                    + betas
                                        .iter()
                                        .enumerate()
                                        .map(|(slot, beta)| {
                                            beta * (test_row[benchmark_columns[slot]]
                                                - train_means[benchmark_columns[slot]])
                                        })
                                        .sum::<f64>();
                                let observed = test_row[target_column];
                                let accumulator = &mut accumulators[flat + position];
                                accumulator.lm_sse += (observed - predicted).powi(2);
                                accumulator.lm_ae += (observed - predicted).abs();
                            }
                        }
                    }
                }
                flat += construct.indicators.len();
            }
        }
    }

    let mut indicators = Vec::new();
    let mut flat = 0;
    for (target, construct) in model.constructs.iter().enumerate() {
        let endogenous = model.paths.iter().any(|(_, to)| *to == target);
        for &column in &construct.indicators {
            if endogenous {
                let accumulator = &accumulators[flat];
                let count = accumulator.count.max(1) as f64;
                let lm_count = accumulator.count.max(1) as f64;
                indicators.push(PredictIndicator {
                    construct: construct.name.clone(),
                    indicator: dataset.columns[column].clone(),
                    rmse: (accumulator.sse / count).sqrt(),
                    mae: accumulator.ae / count,
                    q2_predict: if accumulator.sso > 0.0 {
                        1.0 - accumulator.sse / accumulator.sso
                    } else {
                        0.0
                    },
                    lm_rmse: (accumulator.lm_sse / lm_count).sqrt(),
                    lm_mae: accumulator.lm_ae / lm_count,
                });
            }
            flat += 1;
        }
    }

    Ok(PredictResult {
        folds: predict.folds,
        repetitions: predict.repetitions,
        indicators,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CvpatConstruct {
    pub construct: String,
    pub model_loss: f64,
    pub benchmark_loss: f64,
    pub difference: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CvpatResult {
    pub folds: usize,
    pub repetitions: usize,
    pub model_loss: f64,
    pub benchmark_loss: f64,
    pub difference: f64,
    pub t: f64,
    pub df: usize,
    pub p_value: f64,
    pub constructs: Vec<CvpatConstruct>,
}

/// Cross-validated predictive ability test (CVPAT).
///
/// Compares the out-of-sample squared-error loss of the PLS model with the loss
/// of a linear-model benchmark that regresses each endogenous indicator on the
/// indicators of its predecessors. The observation-level loss differences are
/// tested with a one-sided paired t-test; the null hypothesis is that the PLS
/// model is not better than the benchmark.
pub fn cvpat(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    predict: &PredictOptions,
) -> Result<CvpatResult> {
    if predict.folds < 2 {
        return Err(PlsError::Numerical("folds must be at least 2".into()));
    }
    if predict.repetitions == 0 {
        return Err(PlsError::Numerical("repetitions must be positive".into()));
    }
    let n = dataset.n_obs();
    if predict.folds > n {
        return Err(PlsError::Numerical(
            "folds cannot exceed the number of observations".into(),
        ));
    }

    let mut slots = vec![usize::MAX; model.constructs.len()];
    let mut endogenous = Vec::new();
    for j in 0..model.constructs.len() {
        if model.paths.iter().any(|(_, to)| *to == j) {
            slots[j] = endogenous.len();
            endogenous.push(j);
        }
    }
    if endogenous.is_empty() {
        return Err(PlsError::Numerical(
            "CVPAT needs at least one endogenous construct".into(),
        ));
    }
    let total: usize = endogenous
        .iter()
        .map(|&j| model.constructs[j].indicators.len())
        .sum();
    let mut model_loss = vec![vec![0.0; n]; total];
    let mut bench_loss = vec![vec![0.0; n]; total];
    let mut counts = vec![0usize; n];

    let mut rng = ChaCha8Rng::seed_from_u64(predict.seed);
    for _ in 0..predict.repetitions {
        let mut indices: Vec<usize> = (0..n).collect();
        indices.shuffle(&mut rng);
        let folds: Vec<Vec<usize>> = (0..predict.folds)
            .map(|fold| {
                indices
                    .iter()
                    .enumerate()
                    .filter(|(position, _)| position % predict.folds == fold)
                    .map(|(_, &index)| index)
                    .collect()
            })
            .collect();

        for fold in 0..predict.folds {
            let test_indices = &folds[fold];
            let train_indices: Vec<usize> = folds
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != fold)
                .flat_map(|(_, rows)| rows.iter().copied())
                .collect();
            if test_indices.is_empty() || train_indices.is_empty() {
                continue;
            }
            let train = dataset.subset_rows(&train_indices);
            let test = dataset.subset_rows(test_indices);
            let result = match estimate(&train, model, options) {
                Ok(result) => result,
                Err(_) => continue,
            };
            let train_means = train.means();
            let train_sds = train.standard_deviations();

            for &j in &endogenous {
                let construct = &model.constructs[j];
                let predecessors = predecessor_indices(&model.paths, j);
                let slot = slots[j];
                for (position, &column) in construct.indicators.iter().enumerate() {
                    let target_slot = slot + position;
                    let y: Vec<f64> = train
                        .rows
                        .iter()
                        .map(|row| row[column] - train_means[column])
                        .collect();
                    let benchmark_columns: Vec<usize> = predecessors
                        .iter()
                        .flat_map(|&predecessor| model.constructs[predecessor].indicators.clone())
                        .collect();
                    let predictors: Vec<Vec<f64>> = benchmark_columns
                        .iter()
                        .map(|&index| {
                            train
                                .rows
                                .iter()
                                .map(|row| row[index] - train_means[index])
                                .collect()
                        })
                        .collect();
                    let betas = linalg::ols(&y, &predictors);
                    for (row, test_row) in test.rows.iter().enumerate() {
                        let mut score_hat = 0.0;
                        for &predecessor in &predecessors {
                            let mut predictor_score = 0.0;
                            for (weight_position, &index) in
                                model.constructs[predecessor].indicators.iter().enumerate()
                            {
                                let z = if train_sds[index] > 0.0 {
                                    (test_row[index] - train_means[index]) / train_sds[index]
                                } else {
                                    0.0
                                };
                                predictor_score += result.weights[predecessor][weight_position] * z;
                            }
                            score_hat += result.path_matrix[predecessor][j] * predictor_score;
                        }
                        let predicted = train_means[column]
                            + train_sds[column] * score_hat * result.loadings[j][position];
                        let original = test_indices[row];
                        model_loss[target_slot][original] += (test_row[column] - predicted).powi(2);
                        if let Some(betas) = &betas {
                            let benchmark = train_means[column]
                                + betas
                                    .iter()
                                    .enumerate()
                                    .map(|(slot_index, beta)| {
                                        beta * (test_row[benchmark_columns[slot_index]]
                                            - train_means[benchmark_columns[slot_index]])
                                    })
                                    .sum::<f64>();
                            bench_loss[target_slot][original] +=
                                (test_row[column] - benchmark).powi(2);
                        }
                        counts[original] += 1;
                    }
                }
            }
        }
    }

    let mut model_row = Vec::new();
    let mut bench_row = Vec::new();
    let mut per_construct_model = vec![0.0; endogenous.len()];
    let mut per_construct_bench = vec![0.0; endogenous.len()];
    let mut rows_with_data = 0;
    for row in 0..n {
        if counts[row] == 0 {
            continue;
        }
        rows_with_data += 1;
        let mut model_sum = 0.0;
        let mut bench_sum = 0.0;
        for &j in &endogenous {
            let slot = slots[j];
            let len = model.constructs[j].indicators.len();
            let mut construct_model = 0.0;
            let mut construct_bench = 0.0;
            for position in 0..len {
                let value = model_loss[slot + position][row] / counts[row] as f64;
                let benchmark = bench_loss[slot + position][row] / counts[row] as f64;
                construct_model += value;
                construct_bench += benchmark;
                model_sum += value;
                bench_sum += benchmark;
            }
            per_construct_model[slot] += construct_model / len as f64;
            per_construct_bench[slot] += construct_bench / len as f64;
        }
        let k = total as f64;
        model_row.push(model_sum / k);
        bench_row.push(bench_sum / k);
    }
    if rows_with_data == 0 {
        return Err(PlsError::Numerical("no observation was held out".into()));
    }
    let model_loss_value = model_row.iter().sum::<f64>() / model_row.len() as f64;
    let bench_loss_value = bench_row.iter().sum::<f64>() / bench_row.len() as f64;
    let differences: Vec<f64> = bench_row
        .iter()
        .zip(&model_row)
        .map(|(benchmark, model)| benchmark - model)
        .collect();
    let mean_difference = linalg::mean(&differences);
    let sd_difference = linalg::sd(&differences);
    let (t, p_value) = if sd_difference > 0.0 {
        let t = mean_difference / (sd_difference / (differences.len() as f64).sqrt());
        let distribution = StudentsT::new(0.0, 1.0, (differences.len() - 1) as f64)
            .map_err(|error| PlsError::Numerical(format!("student t: {error}")))?;
        (t, 1.0 - distribution.cdf(t))
    } else {
        (0.0, 0.5)
    };

    let constructs = endogenous
        .iter()
        .enumerate()
        .map(|(index, &j)| {
            let model_value = per_construct_model[index] / rows_with_data as f64;
            let bench_value = per_construct_bench[index] / rows_with_data as f64;
            CvpatConstruct {
                construct: model.constructs[j].name.clone(),
                model_loss: model_value,
                benchmark_loss: bench_value,
                difference: bench_value - model_value,
            }
        })
        .collect();

    Ok(CvpatResult {
        folds: predict.folds,
        repetitions: predict.repetitions,
        model_loss: model_loss_value,
        benchmark_loss: bench_loss_value,
        difference: mean_difference,
        t,
        df: differences.len() - 1,
        p_value,
        constructs,
    })
}

/// Out-of-sample PLS loss of every observation (average over all indicators
/// of endogenous constructs), used for model comparison.
fn cvpat_row_losses(
    dataset: &Dataset,
    model: &ResolvedModel,
    options: &PlsOptions,
    predict: &PredictOptions,
) -> Result<(Vec<f64>, Vec<usize>, usize)> {
    if predict.folds < 2 {
        return Err(PlsError::Numerical("folds must be at least 2".into()));
    }
    if predict.repetitions == 0 {
        return Err(PlsError::Numerical("repetitions must be positive".into()));
    }
    let n = dataset.n_obs();
    if predict.folds > n {
        return Err(PlsError::Numerical(
            "folds cannot exceed the number of observations".into(),
        ));
    }
    let mut slots = vec![usize::MAX; model.constructs.len()];
    let mut endogenous = Vec::new();
    for j in 0..model.constructs.len() {
        if model.paths.iter().any(|(_, to)| *to == j) {
            slots[j] = endogenous.len();
            endogenous.push(j);
        }
    }
    if endogenous.is_empty() {
        return Err(PlsError::Numerical(
            "CVPAT model comparison needs at least one endogenous construct".into(),
        ));
    }
    let total: usize = endogenous
        .iter()
        .map(|&j| model.constructs[j].indicators.len())
        .sum();
    let mut model_loss = vec![vec![0.0; n]; total];
    let mut counts = vec![0usize; n];
    let mut rng = ChaCha8Rng::seed_from_u64(predict.seed);
    for _ in 0..predict.repetitions {
        let mut indices: Vec<usize> = (0..n).collect();
        indices.shuffle(&mut rng);
        let folds: Vec<Vec<usize>> = (0..predict.folds)
            .map(|fold| {
                indices
                    .iter()
                    .enumerate()
                    .filter(|(position, _)| position % predict.folds == fold)
                    .map(|(_, &index)| index)
                    .collect()
            })
            .collect();
        for fold in 0..predict.folds {
            let test_indices = &folds[fold];
            let train_indices: Vec<usize> = folds
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != fold)
                .flat_map(|(_, rows)| rows.iter().copied())
                .collect();
            if test_indices.is_empty() || train_indices.is_empty() {
                continue;
            }
            let train = dataset.subset_rows(&train_indices);
            let test = dataset.subset_rows(test_indices);
            let Ok(result) = estimate(&train, model, options) else {
                continue;
            };
            let train_means = train.means();
            let train_sds = train.standard_deviations();
            for &j in &endogenous {
                let construct = &model.constructs[j];
                let predecessors = predecessor_indices(&model.paths, j);
                let slot = slots[j];
                for (position, &column) in construct.indicators.iter().enumerate() {
                    let target_slot = slot + position;
                    for (row, test_row) in test.rows.iter().enumerate() {
                        let mut score_hat = 0.0;
                        for &predecessor in &predecessors {
                            let mut predictor_score = 0.0;
                            for (weight_position, &index) in
                                model.constructs[predecessor].indicators.iter().enumerate()
                            {
                                let z = if train_sds[index] > 0.0 {
                                    (test_row[index] - train_means[index]) / train_sds[index]
                                } else {
                                    0.0
                                };
                                predictor_score += result.weights[predecessor][weight_position] * z;
                            }
                            score_hat += result.path_matrix[predecessor][j] * predictor_score;
                        }
                        let predicted = train_means[column]
                            + train_sds[column] * score_hat * result.loadings[j][position];
                        let original = test_indices[row];
                        model_loss[target_slot][original] += (test_row[column] - predicted).powi(2);
                        counts[original] += 1;
                    }
                }
            }
        }
    }
    let mut rows = Vec::new();
    let mut losses = Vec::new();
    for row in 0..n {
        if counts[row] == 0 {
            continue;
        }
        let mut sum = 0.0;
        for slot in 0..total {
            sum += model_loss[slot][row] / counts[row] as f64;
        }
        rows.push(row);
        losses.push(sum / total as f64);
    }
    if rows.is_empty() {
        return Err(PlsError::Numerical("no observation was held out".into()));
    }
    Ok((losses, rows, total))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CvpatComparison {
    pub model_a_loss: f64,
    pub model_b_loss: f64,
    /// Mean paired loss difference (model A minus model B); negative means A
    /// predicts better.
    pub difference: f64,
    pub t: f64,
    pub df: usize,
    /// Two-sided p-value of the paired t-test on observation-level losses.
    pub p_value: f64,
    pub aic_a: f64,
    pub aic_b: f64,
    pub bic_a: f64,
    pub bic_b: f64,
    pub akaike_weight_a: f64,
    pub akaike_weight_b: f64,
    pub preferred_cvpat: String,
    pub preferred_aic: String,
    pub preferred_bic: String,
    pub indicators_a: usize,
    pub indicators_b: usize,
    pub n: usize,
    pub folds: usize,
    pub repetitions: usize,
}

/// CVPAT-based comparison of two competing models, complemented by Gaussian
/// likelihood AIC/BIC approximations and Akaike weights.
pub fn cvpat_compare(
    dataset: &Dataset,
    model_a: &ResolvedModel,
    model_b: &ResolvedModel,
    options: &PlsOptions,
    predict: &PredictOptions,
) -> Result<CvpatComparison> {
    let (losses_a, rows_a, indicators_a) = cvpat_row_losses(dataset, model_a, options, predict)?;
    let (losses_b, rows_b, indicators_b) = cvpat_row_losses(dataset, model_b, options, predict)?;
    let n = dataset.n_obs();
    let mut lookup_b: Vec<Option<f64>> = vec![None; n];
    for (slot, &row) in rows_b.iter().enumerate() {
        lookup_b[row] = Some(losses_b[slot]);
    }
    let mut paired_a = Vec::new();
    let mut paired_b = Vec::new();
    for (slot, &row) in rows_a.iter().enumerate() {
        if let Some(value) = lookup_b[row] {
            paired_a.push(losses_a[slot]);
            paired_b.push(value);
        }
    }
    if paired_a.len() < 2 {
        return Err(PlsError::Numerical(
            "not enough paired observations for CVPAT model comparison".into(),
        ));
    }
    let differences: Vec<f64> = paired_a.iter().zip(&paired_b).map(|(a, b)| a - b).collect();
    let mean_difference = linalg::mean(&differences);
    let sd_difference = linalg::sd(&differences);
    let sample_count = differences.len();
    let (t, p_value) = if sd_difference > 0.0 {
        let t = mean_difference / (sd_difference / (sample_count as f64).sqrt());
        let distribution = StudentsT::new(0.0, 1.0, (sample_count - 1) as f64)
            .map_err(|error| PlsError::Numerical(format!("student t: {error}")))?;
        (t, 2.0 * (1.0 - distribution.cdf(t.abs())))
    } else {
        (0.0, 1.0)
    };
    let model_a_loss = linalg::mean(&paired_a);
    let model_b_loss = linalg::mean(&paired_b);
    // Gaussian log-likelihood proxy for the squared-error losses.
    let log_likelihood = |loss: f64| -> f64 {
        let safe = loss.max(1e-12);
        -0.5 * sample_count as f64 * ((2.0 * std::f64::consts::PI).ln() + safe.ln() + 1.0)
    };
    let nf = sample_count as f64;
    let aic_a = -2.0 * log_likelihood(model_a_loss) + 2.0 * indicators_a as f64;
    let aic_b = -2.0 * log_likelihood(model_b_loss) + 2.0 * indicators_b as f64;
    let bic_a = -2.0 * log_likelihood(model_a_loss) + indicators_a as f64 * nf.ln();
    let bic_b = -2.0 * log_likelihood(model_b_loss) + indicators_b as f64 * nf.ln();
    let min_aic = aic_a.min(aic_b);
    let weight_a_raw = (-0.5 * (aic_a - min_aic)).exp();
    let weight_b_raw = (-0.5 * (aic_b - min_aic)).exp();
    let weight_sum = weight_a_raw + weight_b_raw;
    let akaike_weight_a = weight_a_raw / weight_sum;
    let akaike_weight_b = weight_b_raw / weight_sum;
    let preferred_cvpat = if mean_difference <= 0.0 { "A" } else { "B" };
    let preferred_aic = if aic_a <= aic_b { "A" } else { "B" };
    let preferred_bic = if bic_a <= bic_b { "A" } else { "B" };
    Ok(CvpatComparison {
        model_a_loss,
        model_b_loss,
        difference: mean_difference,
        t,
        df: sample_count - 1,
        p_value,
        aic_a,
        aic_b,
        bic_a,
        bic_b,
        akaike_weight_a,
        akaike_weight_b,
        preferred_cvpat: preferred_cvpat.to_string(),
        preferred_aic: preferred_aic.to_string(),
        preferred_bic: preferred_bic.to_string(),
        indicators_a,
        indicators_b,
        n: sample_count,
        folds: predict.folds,
        repetitions: predict.repetitions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ConstructSpec, Mode, ModelSpec, PathSpec};

    fn synthetic() -> (Dataset, ModelSpec) {
        let n = 120usize;
        let mut rows = Vec::new();
        let mut state = 987654321u64;
        let mut next = || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((state >> 33) as f64 / (u32::MAX as f64)) - 0.5
        };
        for _ in 0..n {
            let x = next();
            let m = 0.6 * x + 0.8 * next();
            let y = 0.5 * m + 0.6 * next();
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
            ]);
        }
        let dataset = Dataset::new((0..9).map(|i| format!("x{i}")).collect(), rows).unwrap();
        let spec = ModelSpec {
            name: "synthetic".into(),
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
        (dataset, spec)
    }

    #[test]
    fn bootstrap_reports_finite_intervals() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let result = bootstrap(
            &dataset,
            &model,
            &PlsOptions::default(),
            &BootstrapOptions {
                samples: 30,
                seed: 7,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(result.successful, 30);
        assert!(result.paths.iter().all(|path| path.direct.se.is_finite()));
        assert!(
            result
                .paths
                .iter()
                .all(|path| path.direct.ci_low <= path.direct.ci_high)
        );
    }

    #[test]
    fn blindfold_returns_reasonable_q2() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let result = blindfold(
            &dataset,
            &model,
            &PlsOptions::default(),
            &BlindfoldOptions {
                omission_distance: 5,
            },
        )
        .unwrap();
        assert_eq!(result.constructs.len(), 3);
        assert!(
            result
                .constructs
                .iter()
                .all(|construct| construct.q2.is_finite())
        );
    }

    #[test]
    fn predict_returns_finite_errors() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let result = plspredict(
            &dataset,
            &model,
            &PlsOptions::default(),
            &PredictOptions {
                folds: 4,
                repetitions: 1,
                seed: 3,
            },
        )
        .unwrap();
        assert!(
            result
                .indicators
                .iter()
                .all(|indicator| indicator.rmse.is_finite())
        );
        assert!(
            result
                .indicators
                .iter()
                .all(|indicator| indicator.mae >= 0.0)
        );
    }

    #[test]
    fn cvpat_reports_finite_losses() {
        let (dataset, spec) = synthetic();
        let model = spec.resolve(&dataset).unwrap();
        let result = cvpat(
            &dataset,
            &model,
            &PlsOptions::default(),
            &PredictOptions {
                folds: 4,
                repetitions: 1,
                seed: 5,
            },
        )
        .unwrap();
        assert!(result.model_loss > 0.0);
        assert!(result.benchmark_loss > 0.0);
        assert!((0.0..=1.0).contains(&result.p_value));
        assert_eq!(result.constructs.len(), 2);
    }
}
