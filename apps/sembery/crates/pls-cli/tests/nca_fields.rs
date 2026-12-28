use std::fmt::Write as _;
use std::process::Command;

use serde_json::Value;

/// Normalised NCA fixture: CE-FDH step ceiling reaches the maximum outcome at
/// x=0.4 (condition inefficiency 60%) and starts at 0.2 (outcome inefficiency
/// 20%). CR-FDH OLS through the CE-FDH peers (the rising corner points
/// (0,0.2)..(0.4,1.0), excluding the flat top segment): y = 0.2 + 2x,
/// accuracy 100%, condition inefficiency 60%, outcome inefficiency 20%,
/// effect size 0.16.
fn fixture_csv() -> String {
    let rows = [
        (0.0, 0.2),
        (0.1, 0.4),
        (0.2, 0.6),
        (0.3, 0.8),
        (0.4, 1.0),
        (0.6, 0.5),
        (0.8, 0.2),
        (1.0, 0.0),
    ];
    let mut csv = String::from("cause,outcome\n");
    for (cause, outcome) in rows {
        writeln!(csv, "{cause:.1},{outcome:.1}").unwrap();
    }
    csv
}

const PROJECT_JSON: &str = r#"{
  "name": "NCA table fixture",
  "data": "data.csv",
  "delimiter": ",",
  "model": {
    "name": "fixture model",
    "constructs": [
      { "name": "Cause", "indicators": ["cause"], "mode": "a" },
      { "name": "Outcome", "indicators": ["outcome"], "mode": "a" }
    ],
    "paths": []
  }
}"#;

fn fixture_dir() -> std::path::PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let sequence = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "sembery-cli-nca-fields-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        sequence
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("data.csv"), fixture_csv()).unwrap();
    std::fs::write(dir.join("project.json"), PROJECT_JSON).unwrap();
    dir
}

fn run_nca(dir: &std::path::Path, ceiling: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_sembery"))
        .arg("nca")
        .arg("--project")
        .arg(dir.join("project.json"))
        .arg("--cause")
        .arg("cause")
        .arg("--outcome")
        .arg("outcome")
        .arg("--permutations")
        .arg("0")
        .arg("--ceiling")
        .arg(ceiling)
        .output()
        .expect("run sembery nca");
    assert!(
        output.status.success(),
        "CLI failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).to_string()
}

#[test]
fn nca_command_prints_and_writes_results_table_diagnostics() {
    let dir = fixture_dir();
    let stdout = run_nca(&dir, "ce-fdh");
    assert!(
        stdout.contains("cause -> outcome ceiling=CE-FDH d=0.200"),
        "unexpected summary line:\n{stdout}"
    );
    assert!(
        stdout.contains(
            "Accuracy=100.0% above=0 CR-FDH slope=2.0000 intercept=0.2000 condition inefficiency=60.0% outcome inefficiency=20.0%"
        ),
        "missing CE-FDH diagnostics:\n{stdout}"
    );
    let saved: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("nca.json")).unwrap()).unwrap();
    assert_eq!(saved["observations_above_ceiling"], serde_json::json!(0));
    assert!((saved["accuracy"].as_f64().unwrap() - 100.0).abs() < 1e-9);
    assert!((saved["cr_fdh_slope"].as_f64().unwrap() - 2.0).abs() < 1e-9);
    assert!((saved["cr_fdh_intercept"].as_f64().unwrap() - 0.2).abs() < 1e-9);
    assert!((saved["condition_inefficiency"].as_f64().unwrap() - 60.0).abs() < 1e-9);
    assert!((saved["outcome_inefficiency"].as_f64().unwrap() - 20.0).abs() < 1e-9);

    let stdout = run_nca(&dir, "cr-fdh");
    assert!(
        stdout.contains("cause -> outcome ceiling=CR-FDH d=0.160"),
        "unexpected CR-FDH summary line:\n{stdout}"
    );
    assert!(
        stdout.contains(
            "Accuracy=100.0% above=0 CR-FDH slope=2.0000 intercept=0.2000 condition inefficiency=60.0% outcome inefficiency=20.0%"
        ),
        "missing CR-FDH diagnostics:\n{stdout}"
    );
    let saved: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("nca.json")).unwrap()).unwrap();
    assert_eq!(saved["observations_above_ceiling"], serde_json::json!(0));
    assert!((saved["accuracy"].as_f64().unwrap() - 100.0).abs() < 1e-9);
    assert!((saved["condition_inefficiency"].as_f64().unwrap() - 60.0).abs() < 1e-9);
    assert!((saved["outcome_inefficiency"].as_f64().unwrap() - 20.0).abs() < 1e-9);

    // Report export renders the new diagnostic rows and their scope note.
    let report = Command::new(env!("CARGO_BIN_EXE_sembery"))
        .arg("report")
        .arg("--project")
        .arg(dir.join("project.json"))
        .arg("--format")
        .arg("md")
        .output()
        .expect("run sembery report");
    assert!(
        report.status.success(),
        "report failed: {}",
        String::from_utf8_lossy(&report.stderr)
    );
    let markdown = std::fs::read_to_string(dir.join("report.md")).unwrap();
    for expected in [
        "Observations above ceiling",
        "Accuracy",
        "CR-FDH slope",
        "CR-FDH intercept",
        "Condition inefficiency",
        "Outcome inefficiency",
        "normalised 0-1 scope",
    ] {
        assert!(
            markdown.contains(expected),
            "missing {expected:?} in report.md:\n{markdown}"
        );
    }
}

#[test]
fn legacy_nca_json_report_keeps_original_summary_without_diagnostics() {
    let dir = fixture_dir();
    let legacy = r#"{
      "cause": "cause", "outcome": "outcome", "ceiling_type": "ce-fdh",
      "effect_size": 0.4, "p_value": null, "ceiling": [], "bottleneck": []
    }"#;
    std::fs::write(dir.join("nca.json"), legacy).unwrap();
    let report = Command::new(env!("CARGO_BIN_EXE_sembery"))
        .arg("report")
        .arg("--project")
        .arg(dir.join("project.json"))
        .arg("--format")
        .arg("md")
        .output()
        .expect("run sembery report");
    assert!(
        report.status.success(),
        "report failed: {}",
        String::from_utf8_lossy(&report.stderr)
    );
    let markdown = std::fs::read_to_string(dir.join("report.md")).unwrap();
    assert!(markdown.contains("NCA effect summary"));
    assert!(markdown.contains("Effect size"));
    for absent in [
        "Observations above ceiling",
        "CR-FDH slope",
        "Condition inefficiency",
        "normalised 0-1 scope",
    ] {
        assert!(
            !markdown.contains(absent),
            "legacy NCA JSON report unexpectedly contains {absent:?}:\n{markdown}"
        );
    }
}
