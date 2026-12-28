//! Cross-checks against the published SmartPLS 4 Corporate Reputation
//! (extended) example values (Hair et al. primer chapter 6, accessed
//! 2026-12-22; paired results CSV from quickpls.com/compare/smartpls/results).

use std::collections::BTreeMap;

use pls_core::Dataset;
use pls_core::algorithm::{PlsOptions, estimate};
use pls_core::model::{ConstructSpec, Mode, ModelSpec, PathSpec};

fn load_data() -> Dataset {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/corporate_reputation/data/corporate_reputation_smartpls.csv");
    let text = std::fs::read_to_string(&path).expect("read corporate reputation data");
    let mut lines = text.lines();
    let headers: Vec<String> = lines
        .next()
        .expect("header")
        .split(';')
        .map(|value| value.trim().to_string())
        .collect();
    let mut raw: Vec<Vec<Option<f64>>> = Vec::new();
    for line in lines.filter(|line| !line.trim().is_empty()) {
        let values: Vec<Option<f64>> = line
            .split(';')
            .map(|cell| cell.trim().parse::<f64>().ok())
            .collect();
        assert_eq!(values.len(), headers.len());
        raw.push(values);
    }
    let mut means = vec![0.0; headers.len()];
    for (column, mean) in means.iter_mut().enumerate() {
        let values: Vec<f64> = raw.iter().filter_map(|row| row[column]).collect();
        *mean = values.iter().sum::<f64>() / values.len() as f64;
    }
    let rows = raw
        .into_iter()
        .map(|row| {
            row.into_iter()
                .enumerate()
                .map(|(column, value)| value.unwrap_or(means[column]))
                .collect()
        })
        .collect();
    Dataset::new(headers, rows).expect("dataset")
}

fn extended_model() -> ModelSpec {
    let formative = |name: &str, indicators: &[&str]| ConstructSpec {
        name: name.to_string(),
        indicators: indicators.iter().map(|value| value.to_string()).collect(),
        mode: Mode::B,
    };
    let reflective = |name: &str, indicators: &[&str]| ConstructSpec {
        name: name.to_string(),
        indicators: indicators.iter().map(|value| value.to_string()).collect(),
        mode: Mode::A,
    };
    let path = |from: &str, to: &str| PathSpec {
        from: from.to_string(),
        to: to.to_string(),
    };
    ModelSpec {
        name: "Corporate Reputation extended".into(),
        constructs: vec![
            formative("ATTR", &["attr_1", "attr_2", "attr_3"]),
            formative("CSOR", &["csor_1", "csor_2", "csor_3", "csor_4", "csor_5"]),
            formative("PERF", &["perf_1", "perf_2", "perf_3", "perf_4", "perf_5"]),
            formative(
                "QUAL",
                &[
                    "qual_1", "qual_2", "qual_3", "qual_4", "qual_5", "qual_6", "qual_7", "qual_8",
                ],
            ),
            reflective("COMP", &["comp_1", "comp_2", "comp_3"]),
            reflective("LIKE", &["like_1", "like_2", "like_3"]),
            reflective("CUSA", &["cusa"]),
            reflective("CUSL", &["cusl_1", "cusl_2", "cusl_3"]),
        ],
        paths: vec![
            path("ATTR", "COMP"),
            path("ATTR", "LIKE"),
            path("CSOR", "COMP"),
            path("CSOR", "LIKE"),
            path("PERF", "COMP"),
            path("PERF", "LIKE"),
            path("QUAL", "COMP"),
            path("QUAL", "LIKE"),
            path("COMP", "CUSA"),
            path("COMP", "CUSL"),
            path("LIKE", "CUSA"),
            path("LIKE", "CUSL"),
            path("CUSA", "CUSL"),
        ],
    }
}

fn construct_index(names: &[String], target: &str) -> usize {
    names
        .iter()
        .position(|name| name == target)
        .unwrap_or_else(|| panic!("unknown construct {target}"))
}

#[test]
fn extended_reputation_matches_published_smartpls_paths_r2_and_fsquare() {
    let dataset = load_data();
    let model = extended_model().resolve(&dataset).expect("resolve model");
    let result = estimate(&dataset, &model, &PlsOptions::default()).expect("estimate");
    assert!(
        result.converged,
        "model did not converge in {} iterations",
        result.iterations
    );

    let paths = [
        ("ATTR", "COMP", 0.086),
        ("ATTR", "LIKE", 0.167),
        ("CSOR", "COMP", 0.059),
        ("CSOR", "LIKE", 0.178),
        ("PERF", "COMP", 0.295),
        ("PERF", "LIKE", 0.117),
        ("QUAL", "COMP", 0.430),
        ("QUAL", "LIKE", 0.380),
        ("COMP", "CUSA", 0.146),
        ("COMP", "CUSL", 0.006),
        ("LIKE", "CUSA", 0.436),
        ("LIKE", "CUSL", 0.344),
        ("CUSA", "CUSL", 0.505),
    ];
    for (from, to, expected) in paths {
        let from_index = construct_index(&result.construct_names, from);
        let to_index = construct_index(&result.construct_names, to);
        let actual = result.path_matrix[from_index][to_index];
        assert!(
            (actual - expected).abs() < 0.0006,
            "path {from}->{to}: got {actual:.4}, expected {expected:.3}"
        );
    }

    let r2 = [
        ("COMP", 0.631),
        ("LIKE", 0.558),
        ("CUSA", 0.292),
        ("CUSL", 0.562),
    ];
    for (construct, expected) in r2 {
        let index = construct_index(&result.construct_names, construct);
        let actual = result.r2[index];
        assert!(
            (actual - expected).abs() < 0.0006,
            "R2 {construct}: got {actual:.4}, expected {expected:.3}"
        );
    }

    // Published SmartPLS 4 f-square values (primer chapter 6 Exhibit A6.9 and
    // QuickPLS paired results). SmartPLS computes excluded R2 from the full
    // model's latent variable scores, which is what effect_sizes does.
    let f2_expected = [
        ("ATTR", "COMP", 0.009),
        ("ATTR", "LIKE", 0.030),
        ("CSOR", "COMP", 0.005),
        ("CSOR", "LIKE", 0.035),
        ("PERF", "COMP", 0.082),
        ("PERF", "LIKE", 0.011),
        ("QUAL", "COMP", 0.143),
        ("QUAL", "LIKE", 0.094),
        ("COMP", "CUSA", 0.018),
        ("COMP", "CUSL", 0.000),
        ("LIKE", "CUSA", 0.159),
        ("LIKE", "CUSL", 0.138),
        ("CUSA", "CUSL", 0.412),
    ];
    let observed: BTreeMap<(String, String), f64> = result
        .f2
        .iter()
        .map(|effect| ((effect.from.clone(), effect.to.clone()), effect.f2))
        .collect();
    assert_eq!(observed.len(), f2_expected.len());
    for (from, to, expected) in f2_expected {
        let actual = *observed
            .get(&(from.to_string(), to.to_string()))
            .unwrap_or_else(|| panic!("missing f2 {from}->{to}"));
        assert!(
            (actual - expected).abs() < 0.0006,
            "f2 {from}->{to}: got {actual:.4}, expected {expected:.3}"
        );
    }

    // SmartPLS 4 model-fit reference values for the same extended reputation
    // model (Hair et al. Primer 3e public case-study PDF chapters 5-6 and
    // OpenPLS validation supplement sidecar
    // `corporate-reputation-advanced__corporate-reputation-model.reference.json`,
    // CC BY 4.0, which recorded SmartPLS 4's Saturated/Estimated columns:
    // saturated SRMR 0.053, d_ULS 1.394, d_G 0.468, chi-square 894.538, NFI
    // 0.845; estimated SRMR 0.057, NFI 0.844). Reference values are rounded to
    // 3 decimals; tolerances allow rounding plus small construct-score drift.
    let fit = &result.model_fit;
    assert!(
        (fit.srmr_saturated - 0.053).abs() < 0.001,
        "saturated SRMR: {}",
        fit.srmr_saturated
    );
    assert!(
        (fit.d_uls_saturated - 1.394).abs() < 0.005,
        "saturated d_ULS: {}",
        fit.d_uls_saturated
    );
    assert!(
        (fit.d_g_saturated - 0.468).abs() < 0.003,
        "saturated d_G: {}",
        fit.d_g_saturated
    );
    assert!(
        (fit.chi_square_saturated - 894.538).abs() < 5.0,
        "saturated chi-square: {}",
        fit.chi_square_saturated
    );
    assert!(
        (fit.nfi_saturated - 0.845).abs() < 0.002,
        "saturated NFI: {}",
        fit.nfi_saturated
    );
    assert!(
        (fit.srmr - 0.057).abs() < 0.001,
        "estimated SRMR: {}",
        fit.srmr
    );
    assert!(
        (fit.nfi - 0.844).abs() < 0.002,
        "estimated NFI: {}",
        fit.nfi
    );

    // SmartPLS 4 HTMT values (same OpenPLS reference sidecar); single-indicator
    // CUSA pairs must not collapse to zero and HTMT uses absolute correlations.
    let htmt_expected = [
        ("COMP", "CUSA", 0.465),
        ("COMP", "CUSL", 0.532),
        ("CUSA", "CUSL", 0.755),
        ("COMP", "LIKE", 0.780),
        ("CUSA", "LIKE", 0.577),
        ("CUSL", "LIKE", 0.737),
    ];
    for (a, b, expected) in htmt_expected {
        let ia = construct_index(&result.construct_names, a);
        let ib = construct_index(&result.construct_names, b);
        let actual = result.htmt[ia][ib];
        assert!(
            (actual - expected).abs() < 0.002,
            "HTMT {a}:{b}: got {actual:.4}, expected {expected:.3}"
        );
    }
}
