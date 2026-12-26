use std::fmt::Write as _;
use std::process::Command;

use serde_json::Value;

/// Fixture with exact known inner/outer VIF and f-square results:
/// x1, x2 are orthogonal unit-variance vectors; y = 0.5*x1 + x2 + 1.5*noise.
/// R2 = 5/14, f2(X1->Y) = 1/9 ~= 0.111, f2(X2->Y) = 4/9 ~= 0.444.
/// All outer VIFs are 1.000 (single-indicator blocks) and both inner VIFs
/// are 1.000 because the two predictors are orthogonal.
fn fixture_csv() -> String {
    let c1 = [1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0];
    let c2 = [1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0];
    let c3 = [1.0, 1.0, 1.0, 1.0, -1.0, -1.0, -1.0, -1.0];
    let mut csv = String::from("x1,x2,y\n");
    for row in 0..8 {
        let y = 0.5 * c1[row] + c2[row] + 1.5 * c3[row];
        writeln!(csv, "{:.15},{:.15},{:.15}", c1[row], c2[row], y).unwrap();
    }
    csv
}

const PROJECT_JSON: &str = r#"{
  "name": "VIF f2 fixture",
  "data": "data.csv",
  "delimiter": ",",
  "model": {
    "name": "fixture model",
    "constructs": [
      { "name": "X1", "indicators": ["x1"], "mode": "a" },
      { "name": "X2", "indicators": ["x2"], "mode": "a" },
      { "name": "Y", "indicators": ["y"], "mode": "a" }
    ],
    "paths": [
      { "from": "X1", "to": "Y" },
      { "from": "X2", "to": "Y" }
    ]
  }
}"#;

#[test]
fn run_command_prints_inner_outer_vif_and_fsquare_with_known_values() {
    let dir = std::env::temp_dir().join(format!(
        "sembery-cli-vif-f2-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("data.csv"), fixture_csv()).unwrap();
    let project_path = dir.join("project.json");
    std::fs::write(&project_path, PROJECT_JSON).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_sembery"))
        .arg("run")
        .arg("--project")
        .arg(&project_path)
        .output()
        .expect("run sembery CLI");
    assert!(
        output.status.success(),
        "CLI failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let cell_rows: Vec<Vec<&str>> = stdout
        .lines()
        .map(|line| line.split_whitespace().collect())
        .collect();

    // Inner VIF: two orthogonal predictors => 1.000 for each.
    assert!(stdout.contains("Collinearity statistics (VIF) - Inner model"));
    for row in [vec!["X1", "Y", "1.000"], vec!["X2", "Y", "1.000"]] {
        assert!(
            cell_rows.contains(&row),
            "missing inner VIF row {row:?} in:\n{stdout}"
        );
    }

    // Outer VIF: single-indicator blocks => 1.000 each.
    assert!(stdout.contains("Collinearity statistics (VIF) - Outer model"));
    for row in [
        vec!["X1", "x1", "1.000"],
        vec!["X2", "x2", "1.000"],
        vec!["Y", "y", "1.000"],
    ] {
        assert!(
            cell_rows.contains(&row),
            "missing outer VIF row {row:?} in:\n{stdout}"
        );
    }

    // f-square: f2(X1 -> Y) = 1/9, f2(X2 -> Y) = 4/9.
    assert!(stdout.contains("f-square"));
    for row in [vec!["X1", "Y", "0.111"], vec!["X2", "Y", "0.444"]] {
        assert!(
            cell_rows.contains(&row),
            "missing f-square row {row:?} in:\n{stdout}"
        );
    }

    let saved: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("results.json")).unwrap()).unwrap();
    assert_eq!(saved["outer_vif"], serde_json::json!([[1.0], [1.0], [1.0]]));
    assert_eq!(
        saved["inner_vif_predictors"],
        serde_json::json!([[], [], ["X1", "X2"]])
    );
    let inner_vif = saved["inner_vif"][2].as_array().unwrap();
    assert_eq!(inner_vif.len(), 2);
    for value in inner_vif {
        assert!((value.as_f64().unwrap() - 1.0).abs() < 1e-6);
    }
    let f2 = saved["f2"].as_array().unwrap();
    assert_eq!(f2.len(), 2);
    let find_f2 = |from: &str| {
        f2.iter()
            .find(|effect| effect["from"] == from)
            .and_then(|effect| effect["f2"].as_f64())
            .unwrap()
    };
    assert!((find_f2("X1") - 1.0 / 9.0).abs() < 1e-6);
    assert!((find_f2("X2") - 4.0 / 9.0).abs() < 1e-6);

    let _ = std::fs::remove_dir_all(&dir);
}
