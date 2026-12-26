//! Locks the SmartPLS 4-aligned defaults audited against the bundled SmartPLS
//! sample `.settings` and current official documentation (accessed 2026-12-22
//! and re-audited 2026-12-24 for Wave 4).

use pls_core::advanced::{MgaOptions, NcaOptions};
use pls_core::algorithm::PlsOptions;
use pls_core::cbsem::CbSemOptions;
use pls_core::cta::CtaOptions;
use pls_core::fimix::FimixOptions;
use pls_core::gsca::GscaOptions;
use pls_core::logistic::LogisticOptions;
use pls_core::micom::MicomOptions;
use pls_core::pos::PosOptions;
use pls_core::process::ProcessOptions;
use pls_core::resample::{BlindfoldOptions, BootstrapOptions, ConfidenceMethod, PredictOptions};

#[test]
fn defaults_match_smartpls_documented_and_sample_settings() {
    let pls = PlsOptions::default();
    assert_eq!(format!("{:?}", pls.weighting), "Path");
    assert_eq!(pls.tolerance, 1e-7);
    assert_eq!(pls.max_iterations, 3000);
    assert!(pls.standardize);
    assert_eq!(
        pls.pairwise_scores,
        pls_core::algorithm::PairwiseScoreHandling::ZeroFilledMeans
    );

    // Current SmartPLS docs: 10,000 subsamples, Percentile bootstrap default.
    // (Bundled sample .settings store 5000 / PERCENTILE_BC; documented as a
    // conflict in PORTING.md.)
    let bootstrap = BootstrapOptions::default();
    assert_eq!(bootstrap.samples, 10_000);
    assert_eq!(bootstrap.confidence_method, ConfidenceMethod::Percentile);
    assert!(bootstrap.two_sided);

    assert_eq!(BlindfoldOptions::default().omission_distance, 7);
    let predict = PredictOptions::default();
    assert_eq!((predict.folds, predict.repetitions), (10, 10));
    // SmartPLS docs: Prediction type default = Earliest antecedents.
    assert_eq!(
        predict.prediction_type,
        pls_core::resample::PredictionType::EarliestAntecedents
    );

    let fimix = FimixOptions::default();
    assert_eq!(fimix.segments, 2);
    assert_eq!(fimix.repetitions, 10);
    assert_eq!(fimix.max_iterations, 5000);
    assert_eq!(fimix.tolerance, 1e-7);

    let pos = PosOptions::default();
    assert_eq!(pos.groups, 2);
    // Official PLS-POS settings docs + bundled posAlgorithmSettings: default
    // maximum iterations 1000, search depth 1000, random initial separation.
    assert_eq!(pos.max_iterations, 1000);
    assert_eq!(pos.search_depth, 1000);
    assert_eq!(
        pos.initial_separation,
        pls_core::pos::PosInitialSeparation::RandomAssignment
    );
    assert!(!pos.pre_segmentation);

    let cta = CtaOptions::default();
    assert_eq!(cta.samples, 5000);
    assert_eq!(cta.alpha, 0.05);

    let mga = MgaOptions::default();
    assert_eq!(mga.permutations, 1000);
    let micom = MicomOptions::default();
    assert_eq!(micom.permutations, 1000);
    let nca = NcaOptions::default();
    assert_eq!(nca.permutations, 5000);
    // SmartPLS docs: 10 steps is the bottleneck-table granularity. Sembery
    // keeps `steps` (100) as the legacy numerical ceiling-search resolution and
    // exposes `bottleneck_steps` (10) separately for the bottleneck table.
    assert_eq!(nca.steps, 100);
    assert_eq!(nca.bottleneck_steps, 10);

    let gsca = GscaOptions::default();
    assert_eq!(gsca.max_iterations, 3000);
    assert_eq!(gsca.tolerance, 1e-7);

    let cbsem = CbSemOptions::default();
    assert_eq!(cbsem.max_iterations, 1000);
    assert_eq!(cbsem.epsilon, 1e-6);
    assert_eq!(cbsem.delta, 1e-9);
    assert!(cbsem.standardize);

    let logistic = LogisticOptions::default();
    assert_eq!(logistic.max_iterations, 1000);
    assert_eq!(logistic.tolerance, 1e-5);

    let process = ProcessOptions::default();
    assert_eq!(process.bootstrap_samples, 500);
    assert_eq!(process.level, 0.95);
    // Percentile default preserves prior Sembery behaviour; BCa/BC/studentized
    // are selectable via ProcessOptions.confidence_method. Bundled SmartPLS
    // sample settings conflict across files (PERCENTILE_BC vs PERCENTILE_BCA).
    assert_eq!(
        process.confidence_method,
        pls_core::resample::ConfidenceMethod::Percentile
    );
}
