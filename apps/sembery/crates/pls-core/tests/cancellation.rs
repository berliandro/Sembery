//! Cooperative cancellation coverage for PLS and the long-running analyses
//! extended in Wave 5.

use std::sync::atomic::{AtomicBool, Ordering};

use pls_core::Dataset;
use pls_core::advanced::{
    MgaOptions, NcaOptions, ipma_with_cancel, ipma_with_indicator_scales_with_cancel,
    ipma_with_scales_with_cancel, linear_regression_with_cancel, mga_with_cancel, nca_with_cancel,
    plsc_with_cancel,
};
use pls_core::algorithm::{PlsOptions, estimate_with_cancel};
use pls_core::cbsem::{
    CbSemMgaOptions, CbSemOptions, cb_sem_compare_with_cancel, cb_sem_invariance_with_cancel,
    cb_sem_mga_with_cancel, cb_sem_with_cancel,
};
use pls_core::copula::{gaussian_copula_pls_with_cancel, gaussian_copula_regression_with_cancel};
use pls_core::cta::{CtaOptions, cta_pls_with_cancel};
use pls_core::error::PlsError;
use pls_core::fimix::{FimixOptions, fimix_with_cancel};
use pls_core::gsca::{GscaOptions, gsca_with_cancel};
use pls_core::higher_order::two_stage_with_cancel;
use pls_core::logistic::{LogisticOptions, logistic_regression_with_cancel};
use pls_core::micom::{MicomOptions, micom_with_cancel};
use pls_core::model::{ConstructSpec, Mode, ModelSpec, PathSpec};
use pls_core::moderation::{InteractionSpec, moderation_with_cancel};
use pls_core::ordpls::ordpls_with_cancel;
use pls_core::partials::{
    mediation_with_cancel, mga_bootstrap_with_cancel, plsc_bootstrap_with_cancel,
};
use pls_core::pca::pca_with_cancel;
use pls_core::pos::{PosOptions, pls_pos_with_cancel};
use pls_core::power::{
    PowerOptions, minimum_detectable_effect_with_cancel, minimum_sample_size_with_cancel,
    post_hoc_power_with_cancel,
};
use pls_core::process::{
    ProcessOptions, process_analysis_with_cancel, regression_bootstrap_with_cancel,
};
use pls_core::resample::{
    BootstrapOptions, ConfidenceMethod, PredictOptions, PredictionType,
    bootstrap_moderation_with_cancel, cvpat_compare_with_cancel, cvpat_with_cancel,
    plspredict_with_cancel,
};
use pls_core::weighted::{weighted_pls_by_column_with_cancel, weighted_pls_with_cancel};

fn fixture() -> (Dataset, pls_core::model::ResolvedModel) {
    let n = 60usize;
    let mut state = 123456789u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((state >> 33) as f64 / (u32::MAX as f64)) - 0.5
    };
    let mut rows = Vec::new();
    for index in 0..n {
        let x = next();
        let m = 0.6 * x + 0.8 * next();
        let y = 0.5 * m + 0.6 * next();
        let group = if index % 2 == 0 { 1.0 } else { 2.0 };
        let weight = 1.0 + (index % 3) as f64;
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
            group,
            weight,
        ]);
    }
    let columns: Vec<String> = (0..9)
        .map(|i| format!("x{i}"))
        .chain(["grp".to_string(), "w".to_string()])
        .collect();
    let dataset = Dataset::new(columns, rows).unwrap();
    let spec = ModelSpec {
        name: "fixture".into(),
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
    let model = spec.resolve(&dataset).unwrap();
    (dataset, model)
}

#[test]
fn cancellation_reaches_pls_and_long_analyses() {
    let (dataset, model) = fixture();
    let cancelled = AtomicBool::new(true);
    let options = PlsOptions::default();
    let flag = Some(&cancelled);

    assert!(matches!(
        estimate_with_cancel(&dataset, &model, &options, flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        plsc_with_cancel(&dataset, &model, &options, flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        mga_with_cancel(
            &dataset,
            &model,
            &options,
            &MgaOptions {
                group_column: "grp".into(),
                group_a: 1.0,
                group_b: 2.0,
                permutations: 100,
                seed: 1,
            },
            flag,
        ),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        fimix_with_cancel(
            &dataset,
            &model,
            &options,
            &FimixOptions {
                segments: 2,
                repetitions: 2,
                max_iterations: 20,
                tolerance: 1e-5,
                seed: 1,
            },
            flag,
        ),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        pls_pos_with_cancel(
            &dataset,
            &model,
            &options,
            &PosOptions {
                groups: 2,
                repetitions: 1,
                max_iterations: 3,
                seed: 1,
                ..PosOptions::default()
            },
            flag,
        ),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        gsca_with_cancel(&dataset, &model, &options, &GscaOptions::default(), flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        cb_sem_with_cancel(&dataset, &model, &CbSemOptions::default(), flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        cta_pls_with_cancel(
            &dataset,
            &model,
            &options,
            &CtaOptions {
                samples: 100,
                seed: 1,
                level: 0.95,
                alpha: 0.05,
            },
            flag,
        ),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        nca_with_cancel(
            &dataset,
            "x0",
            "x6",
            &NcaOptions {
                permutations: 100,
                ..NcaOptions::default()
            },
            flag,
        ),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        process_analysis_with_cancel(
            &dataset,
            &ProcessOptions {
                predictors: vec!["x0".into()],
                mediators: vec!["x3".into()],
                outcome: "x6".into(),
                bootstrap_samples: 50,
                ..ProcessOptions::default()
            },
            flag,
        ),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        ordpls_with_cancel(&dataset, &model, &options, flag),
        Err(PlsError::Cancelled)
    ));
    let predict = PredictOptions {
        folds: 4,
        repetitions: 2,
        seed: 1,
        prediction_type: PredictionType::EarliestAntecedents,
    };
    assert!(matches!(
        plspredict_with_cancel(&dataset, &model, &options, &predict, flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        cvpat_with_cancel(&dataset, &model, &options, &predict, flag),
        Err(PlsError::Cancelled)
    ));

    let bootstrap = BootstrapOptions {
        samples: 10,
        seed: 1,
        level: 0.95,
        bias_corrected: false,
        confidence_method: ConfidenceMethod::Percentile,
        two_sided: true,
    };
    let mga_options = MgaOptions {
        group_column: "grp".into(),
        group_a: 1.0,
        group_b: 2.0,
        permutations: 100,
        seed: 1,
    };
    assert!(matches!(
        plsc_bootstrap_with_cancel(&dataset, &model, &options, &bootstrap, flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        mga_bootstrap_with_cancel(&dataset, &model, &options, &mga_options, &bootstrap, flag,),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        mediation_with_cancel(
            &dataset,
            &model,
            &options,
            "X",
            &["M".into()],
            "Y",
            &bootstrap,
            flag,
        ),
        Err(PlsError::Cancelled)
    ));
    let cbsem_mga_options = CbSemMgaOptions {
        group_column: "grp".into(),
        group_a: 1.0,
        group_b: 2.0,
        samples: 5,
        seed: 1,
    };
    assert!(matches!(
        cb_sem_mga_with_cancel(
            &dataset,
            &model,
            &CbSemOptions::default(),
            &cbsem_mga_options,
            flag,
        ),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        cb_sem_invariance_with_cancel(
            &dataset,
            &model,
            &CbSemOptions::default(),
            "grp",
            1.0,
            2.0,
            false,
            flag,
        ),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        cb_sem_compare_with_cancel(&dataset, &model, &model, &CbSemOptions::default(), flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        cvpat_compare_with_cancel(&dataset, &model, &model, &options, &predict, flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        regression_bootstrap_with_cancel(
            &dataset,
            "x6",
            &["x0".into(), "x3".into()],
            &bootstrap,
            flag
        ),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        gaussian_copula_regression_with_cancel(
            &dataset,
            "x6",
            &["x0".into()],
            &["x0".into()],
            &bootstrap,
            flag,
        ),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        gaussian_copula_pls_with_cancel(&dataset, &model, &options, &[(0, 1)], &bootstrap, flag,),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        pca_with_cancel(&dataset, 2, flag),
        Err(PlsError::Cancelled)
    ));
    let binary_y: Vec<f64> = (0..dataset.n_obs())
        .map(|index| if index % 2 == 0 { 1.0 } else { 0.0 })
        .collect();
    let predictor = dataset.column(0);
    assert!(matches!(
        logistic_regression_with_cancel(
            &binary_y,
            &[predictor],
            &["x0".into()],
            &LogisticOptions::default(),
            flag,
        ),
        Err(PlsError::Cancelled)
    ));

    // Wave 7 helpers: every remaining helper exposes a cancellation variant
    // and reports PlsError::Cancelled for a pre-set flag.
    let base = estimate_with_cancel(&dataset, &model, &options, None).unwrap();
    let micom_settings = MicomOptions {
        permutations: 5,
        seed: 1,
        alpha: 0.05,
    };
    assert!(matches!(
        micom_with_cancel(&dataset, &model, &options, "grp", &micom_settings, flag),
        Err(PlsError::Cancelled)
    ));
    let interaction = InteractionSpec {
        from: 0,
        moderator: 1,
        to: 2,
    };
    assert!(matches!(
        moderation_with_cancel(&dataset, &model, &options, &interaction, flag),
        Err(PlsError::Cancelled)
    ));
    let moderation_bootstrap = BootstrapOptions {
        samples: 5,
        seed: 1,
        level: 0.95,
        bias_corrected: false,
        confidence_method: ConfidenceMethod::Percentile,
        two_sided: true,
    };
    assert!(matches!(
        bootstrap_moderation_with_cancel(
            &dataset,
            &model,
            &options,
            &moderation_bootstrap,
            &interaction,
            flag,
        ),
        Err(PlsError::Cancelled)
    ));
    let weights = dataset.column(dataset.column_index("w").unwrap());
    assert!(matches!(
        weighted_pls_with_cancel(&dataset, &model, &options, &weights, flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        weighted_pls_by_column_with_cancel(&dataset, &model, &options, "w", flag),
        Err(PlsError::Cancelled)
    ));
    let second_spec = ModelSpec {
        name: "second".into(),
        constructs: vec![
            ConstructSpec {
                name: "H".into(),
                indicators: vec!["X".into(), "M".into()],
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
    assert!(matches!(
        two_stage_with_cancel(&dataset, &model, &options, &second_spec, flag),
        Err(PlsError::Cancelled)
    ));
    let power = PowerOptions::default();
    assert!(matches!(
        minimum_sample_size_with_cancel(0.2, &power, flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        minimum_detectable_effect_with_cancel(100, &power, flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        post_hoc_power_with_cancel(0.2, 100, &power, flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        ipma_with_cancel(&base, &model, 2, flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        ipma_with_scales_with_cancel(&dataset, &base, &model, 2, None, flag),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        ipma_with_indicator_scales_with_cancel(
            &dataset,
            &base,
            &model,
            2,
            &std::collections::BTreeMap::new(),
            None,
            flag,
        ),
        Err(PlsError::Cancelled)
    ));
    assert!(matches!(
        linear_regression_with_cancel(&dataset, "x6", &["x0".into(), "x3".into()], flag),
        Err(PlsError::Cancelled)
    ));

    // Non-cancelled flag keeps the APIs usable.
    let active = AtomicBool::new(false);
    let result = estimate_with_cancel(&dataset, &model, &options, Some(&active)).unwrap();
    assert!(result.converged);
    let weighted =
        weighted_pls_by_column_with_cancel(&dataset, &model, &options, "w", Some(&active)).unwrap();
    assert!(weighted.converged);
    assert!(minimum_sample_size_with_cancel(0.2, &power, Some(&active)).is_ok());
    assert!(!active.load(Ordering::Relaxed));
}

#[test]
fn estimate_with_cancel_stops_mid_iteration() {
    let (dataset, model) = fixture();
    let options = PlsOptions {
        max_iterations: 50_000,
        tolerance: 0.0,
        ..PlsOptions::default()
    };
    let cancel = AtomicBool::new(false);
    let started = std::time::Instant::now();
    let error = std::thread::scope(|scope| {
        let handle =
            scope.spawn(|| estimate_with_cancel(&dataset, &model, &options, Some(&cancel)));
        std::thread::sleep(std::time::Duration::from_millis(5));
        cancel.store(true, Ordering::Relaxed);
        handle.join().expect("estimate thread should not panic")
    })
    .expect_err("mid-run cancellation should stop estimation inside an iteration");
    assert!(matches!(error, PlsError::Cancelled));
    assert!(
        started.elapsed() < std::time::Duration::from_secs(20),
        "estimate did not stop promptly after cancellation"
    );
}
