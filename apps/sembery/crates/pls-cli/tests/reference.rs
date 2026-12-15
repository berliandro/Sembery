use std::path::PathBuf;

use pls_core::algorithm::estimate;
use pls_io::Project;

fn project_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("corporate_reputation")
        .join("project.json")
}

#[test]
fn corporate_reputation_matches_published_values() {
    let (project, dataset) = Project::load(&project_path()).expect("load project");
    let model = project.model.resolve(&dataset).expect("resolve model");
    let result = estimate(&dataset, &model, &project.options).expect("estimate");

    assert!(result.converged, "PLS algorithm must converge");
    assert_eq!(dataset.n_obs(), 344);

    let index = |name: &str| {
        result
            .construct_names
            .iter()
            .position(|construct| construct == name)
            .expect("construct present")
    };
    let metric = |name: &str| &result.metrics[index(name)];

    // Published values for the corporate reputation example (Hair et al.,
    // PLS-SEM primer and the open-access R companion): rho_A 0.832 / 0.836 /
    // 0.839, alpha 0.776 / 0.831 / 0.831, rho_C 0.865 / 0.899 / 0.899.
    let checks = [
        ("COMP", 0.776, 0.832, 0.865, 0.681),
        ("LIKE", 0.831, 0.836, 0.899, 0.747),
        ("CUSL", 0.831, 0.839, 0.899, 0.748),
    ];
    for (name, alpha, rho_a, rho_c, ave) in checks {
        let value = metric(name);
        assert!(
            (value.alpha - alpha).abs() < 0.003,
            "{name} alpha: {}",
            value.alpha
        );
        assert!(
            (value.rho_a - rho_a).abs() < 0.003,
            "{name} rho_A: {}",
            value.rho_a
        );
        assert!(
            (value.rho_c - rho_c).abs() < 0.003,
            "{name} rho_C: {}",
            value.rho_c
        );
        assert!((value.ave - ave).abs() < 0.003, "{name} AVE: {}", value.ave);
    }

    let comp = index("COMP");
    let like = index("LIKE");
    let cusa = index("CUSA");
    let cusl = index("CUSL");

    assert!((result.path_matrix[like][cusa] - 0.424).abs() < 0.01);
    assert!((result.path_matrix[cusa][cusl] - 0.504).abs() < 0.01);
    assert!((result.path_matrix[comp][cusa] - 0.162).abs() < 0.01);
    assert!((result.r2[cusa] - 0.295).abs() < 0.01);
    assert!((result.r2[cusl] - 0.562).abs() < 0.01);
    assert!((result.srmr - 0.074).abs() < 0.01);
}
