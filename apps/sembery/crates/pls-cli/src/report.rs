//! Report gathering and export (HTML, Markdown, CSV, Excel, Word).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, Result};
use pls_core::algorithm::PlsResult;
use pls_io::report::{self, ReportSection};
use serde_json::Value;

fn humanize(stem: &str) -> String {
    stem.split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

const ANALYSIS_FILES: &[&str] = &[
    "bootstrap.json",
    "blindfold.json",
    "predict.json",
    "cvpat.json",
    "cvpat_compare.json",
    "ipma.json",
    "mga.json",
    "mga_bootstrap.json",
    "plsc.json",
    "plsc_bootstrap.json",
    "nca.json",
    "regression.json",
    "regression_bootstrap.json",
    "logistic.json",
    "pca.json",
    "micom.json",
    "moderation.json",
    "mediation.json",
    "cta.json",
    "fimix.json",
    "fimix_selection.json",
    "pos.json",
    "process.json",
    "copula_regression.json",
    "copula_pls.json",
    "weighted.json",
    "ordpls.json",
    "ordpls_bootstrap.json",
    "gsca.json",
    "gsca_bootstrap.json",
    "cbsem.json",
    "cfa.json",
    "cbsem_bootstrap.json",
    "cbsem_mga.json",
    "cbsem_invariance.json",
    "cbsem_compare.json",
    "higher_order.json",
];

/// Collects report sections from every saved result JSON file in a project
/// directory. The core PLS result is rendered with dedicated tables; all
/// other analysis files are converted generically from their JSON.
#[allow(dead_code)]
pub fn collect_sections(dir: &Path, title: &str) -> Vec<ReportSection> {
    let mut sections = Vec::new();
    let results_path = dir.join("results.json");
    if let Ok(text) = std::fs::read_to_string(&results_path) {
        if let Ok(result) = serde_json::from_str::<PlsResult>(&text) {
            let core_title = format!("{title}: core model");
            sections.extend(report::sections_from_pls(&core_title, &result));
        } else if let Ok(value) = serde_json::from_str::<Value>(&text) {
            sections.extend(report::sections_from_json("Core model", &value));
        }
    }
    for file in ANALYSIS_FILES {
        let path = dir.join(file);
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let label = humanize(file.trim_end_matches(".json"));
        if *file == "bootstrap.json" {
            sections.extend(report::sections_from_bootstrap(&label, &value));
        } else if *file == "predict.json" {
            sections.extend(report::sections_from_predict(&label, &value));
        } else if *file == "cvpat.json" {
            sections.extend(report::sections_from_cvpat(&label, &value));
        } else if *file == "ipma.json" {
            sections.extend(report::sections_from_ipma(&label, &value));
        } else if *file == "nca.json" {
            sections.extend(report::sections_from_nca(&label, &value));
        } else {
            sections.extend(report::sections_from_json(&label, &value));
        }
    }
    sections
}

/// Cooperative-cancellable variant of [`collect_sections`]: each saved
/// result file is read and parsed through `pls_io::read_json_with_cancel`, so
/// large result folders stop promptly when `cancel` is set. Missing or
/// malformed files are skipped like the legacy reader; cancellation returns
/// `PlsError::Cancelled`.
pub fn collect_sections_with_cancel(
    dir: &Path,
    title: &str,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Vec<ReportSection>> {
    if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        return Err(pls_core::PlsError::Cancelled);
    }
    let mut sections = Vec::new();
    let results_path = dir.join("results.json");
    match pls_io::read_json_with_cancel::<Value>(&results_path, cancel) {
        Ok(value) => {
            if let Ok(result) = serde_json::from_value::<PlsResult>(value.clone()) {
                let core_title = format!("{title}: core model");
                sections.extend(report::sections_from_pls(&core_title, &result));
            } else {
                sections.extend(report::sections_from_json("Core model", &value));
            }
        }
        Err(pls_core::PlsError::Cancelled) => return Err(pls_core::PlsError::Cancelled),
        Err(_) => {}
    }
    for file in ANALYSIS_FILES {
        if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            return Err(pls_core::PlsError::Cancelled);
        }
        let path = dir.join(file);
        let value = match pls_io::read_json_with_cancel::<Value>(&path, cancel) {
            Ok(value) => value,
            Err(pls_core::PlsError::Cancelled) => return Err(pls_core::PlsError::Cancelled),
            Err(_) => continue,
        };
        let label = humanize(file.trim_end_matches(".json"));
        if *file == "bootstrap.json" {
            sections.extend(report::sections_from_bootstrap(&label, &value));
        } else if *file == "predict.json" {
            sections.extend(report::sections_from_predict(&label, &value));
        } else if *file == "cvpat.json" {
            sections.extend(report::sections_from_cvpat(&label, &value));
        } else if *file == "ipma.json" {
            sections.extend(report::sections_from_ipma(&label, &value));
        } else if *file == "nca.json" {
            sections.extend(report::sections_from_nca(&label, &value));
        } else {
            sections.extend(report::sections_from_json(&label, &value));
        }
    }
    Ok(sections)
}

/// Writes the report in the requested format (`html`, `md`, `csv`, `xlsx`,
/// `docx` or `all`). Returns the paths that were written.
#[allow(dead_code)]
pub fn export(dir: &Path, title: &str, format: &str, out: Option<&Path>) -> Result<Vec<PathBuf>> {
    let sections = collect_sections(dir, title);
    write_report_files(dir, title, &sections, format, out)
}

/// Cooperative-cancellable variant of [`export`]: result collection follows
/// `cancel`; report rendering and file writes remain one-shot.
pub fn export_with_cancel(
    dir: &Path,
    title: &str,
    format: &str,
    out: Option<&Path>,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<PathBuf>> {
    let sections = collect_sections_with_cancel(dir, title, cancel)?;
    write_report_files(dir, title, &sections, format, out)
}

fn write_report_files(
    dir: &Path,
    title: &str,
    sections: &[ReportSection],
    format: &str,
    out: Option<&Path>,
) -> Result<Vec<PathBuf>> {
    let normalized = format.to_lowercase();
    let formats: Vec<&str> = if normalized == "all" {
        vec!["html", "md", "csv", "xlsx", "docx"]
    } else {
        vec![normalized.as_str()]
    };
    let mut written = Vec::new();
    for requested in formats {
        let (default_name, kind) = match requested {
            "html" => ("report.html", "html"),
            "md" | "markdown" => ("report.md", "md"),
            "csv" => ("report.csv", "csv"),
            "xlsx" | "excel" => ("report.xlsx", "xlsx"),
            "docx" | "word" => ("report.docx", "docx"),
            other => anyhow::bail!(
                "unknown report format {other:?}; use html, md, csv, xlsx, docx or all"
            ),
        };
        let path = if normalized == "all" {
            dir.join(default_name)
        } else {
            out.map(Path::to_path_buf)
                .unwrap_or_else(|| dir.join(default_name))
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        match kind {
            "html" => {
                std::fs::write(&path, report::render_html(title, sections))
                    .with_context(|| format!("writing {}", path.display()))?;
            }
            "md" => {
                std::fs::write(&path, report::render_markdown(title, sections))
                    .with_context(|| format!("writing {}", path.display()))?;
            }
            "csv" => {
                std::fs::write(&path, report::render_csv(sections))
                    .with_context(|| format!("writing {}", path.display()))?;
            }
            "xlsx" => {
                report::write_xlsx(&path, title, sections)
                    .map_err(|error| anyhow::anyhow!(error))
                    .with_context(|| format!("writing {}", path.display()))?;
            }
            "docx" => {
                report::write_docx(&path, title, sections)
                    .map_err(|error| anyhow::anyhow!(error))
                    .with_context(|| format!("writing {}", path.display()))?;
            }
            _ => unreachable!(),
        }
        written.push(path);
    }
    Ok(written)
}
