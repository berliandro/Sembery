//! Damaged-input sweeps for the file/project parsers. Adapted from the
//! hostile-input approach in craft-libs `craft-testkit` via the local
//! `pls-testkit` helper (deterministic mutations, truncations and per-case
//! timeout).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use pls_io::Project;
use pls_io::formats::{MissingStrategy, read_data};
use pls_testkit::hostile::hammer;

fn temp_dir(label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let unique = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "sembery-io-hostile-{label}-{}-{unique}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_and_parse(dir: &Path, file_name: &str, data: &[u8]) {
    let path = dir.join(file_name);
    std::fs::write(&path, data).unwrap();
    let _ = read_data(&path, None, MissingStrategy::MeanReplacement);
}

#[test]
fn csv_parser_never_panics_on_truncated_or_mutated_input() {
    let dir = temp_dir("csv");
    let path = dir.join("data.csv");
    let seed = b"a;b;c\n1;2;3\n4;5;6\n7;8;9\n";
    let parse_path = path.clone();
    hammer("numeric csv", seed, 500, move |data| {
        std::fs::write(&parse_path, data).unwrap();
        let _ = read_data(&parse_path, None, MissingStrategy::MeanReplacement);
        let _ = read_data(&parse_path, Some(b';'), MissingStrategy::CasewiseDeletion);
    });
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn project_json_and_load_never_panic_on_damaged_input() {
    let dir = temp_dir("project");
    let data_path = dir.join("data.csv");
    std::fs::write(&data_path, "a;b\n1;2\n3;4\n").unwrap();
    let project_path = dir.join("project.json");
    let seed = br#"{"name":"Demo","data":"data.csv","delimiter":";","model":{"name":"m","constructs":[],"paths":[]}}"#;

    // Pure serde path (fast): mutate the JSON and deserialize directly.
    hammer("project json", seed, 500, |data| {
        let _ = serde_json::from_slice::<Project>(data);
    });

    // End-to-end load path: includes serde + filesystem/data resolution.
    let load_path = project_path.clone();
    hammer("project load", seed, 150, move |data| {
        std::fs::write(&load_path, data).unwrap();
        let _ = Project::load(&load_path);
    });
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn xlsx_parser_never_panics_on_truncated_or_mutated_workbook() {
    let dir = temp_dir("xlsx");
    let seed_path = dir.join("seed.xlsx");
    let mut workbook = rust_xlsxwriter::Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.write_string(0, 0, "a").unwrap();
    sheet.write_string(0, 1, "b").unwrap();
    sheet.write_number(1, 0, 1.5).unwrap();
    sheet.write_number(1, 1, 2.0).unwrap();
    sheet.write_number(2, 0, 3.5).unwrap();
    workbook.save(&seed_path).unwrap();
    let seed = std::fs::read(&seed_path).unwrap();

    let case_path = dir.join("case.xlsx");
    hammer("numeric xlsx", &seed, 80, move |data| {
        std::fs::write(&case_path, data).unwrap();
        let _ = read_data(&case_path, None, MissingStrategy::MeanReplacement);
    });
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn data_dispatch_handles_empty_and_tiny_files_cleanly() {
    let dir = temp_dir("tiny");
    for (name, bytes) in [
        ("empty.csv", &b""[..]),
        ("one.csv", &b"a"[..]),
        ("sep.csv", &b";\n"[..]),
        ("broken.txt", &[0xFF, 0xFE, 0x00, 0x01][..]),
    ] {
        write_and_parse(&dir, name, bytes);
    }
    let _ = std::fs::remove_dir_all(&dir);
}
