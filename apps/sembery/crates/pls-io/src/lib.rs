//! CSV and project-file IO for the Sembery PLS-SEM application.

pub mod formats;
pub mod report;

use std::path::{Path, PathBuf};

use pls_core::{Dataset, ModelSpec, PlsError, PlsOptions, Result};
use serde::{Deserialize, Serialize};

fn default_delimiter() -> String {
    ";".to_string()
}

/// A saved analysis project.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    /// Path to the data file, relative to the project file.
    pub data: String,
    #[serde(default = "default_delimiter")]
    pub delimiter: String,
    pub model: ModelSpec,
    #[serde(default)]
    pub options: PlsOptions,
    #[serde(default)]
    pub missing_strategy: formats::MissingStrategy,
    /// Optional canvas positions of constructs (GUI layout), keyed by name.
    #[serde(default)]
    pub layout: std::collections::BTreeMap<String, [f32; 2]>,
}

impl Project {
    pub fn new(name: impl Into<String>, data: impl Into<String>, model: ModelSpec) -> Self {
        Self {
            name: name.into(),
            data: data.into(),
            delimiter: default_delimiter(),
            model,
            options: PlsOptions::default(),
            missing_strategy: formats::MissingStrategy::MeanReplacement,
            layout: std::collections::BTreeMap::new(),
        }
    }

    /// Loads a project and its data. Relative data paths resolve against the
    /// project file's folder.
    pub fn load(path: &Path) -> Result<(Self, Dataset)> {
        let text = std::fs::read_to_string(path)?;
        let project: Project =
            serde_json::from_str(&text).map_err(|error| PlsError::Data(error.to_string()))?;
        let base = path.parent().unwrap_or_else(|| Path::new("."));
        let data_path = base.join(&project.data);
        let delimiter = project
            .delimiter
            .as_bytes()
            .first()
            .copied()
            .unwrap_or(b';');
        let dataset = formats::read_data(&data_path, Some(delimiter), project.missing_strategy)?;
        Ok((project, dataset))
    }

    /// Writes the project atomically: the JSON goes to a same-folder temp file
    /// which is flushed and then renamed over the destination. A crash or power
    /// loss can therefore never leave a half-written project file behind.
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(self)
            .map_err(|error| PlsError::Data(error.to_string()))?;
        write_atomic(path, text.as_bytes())?;
        Ok(())
    }

    /// Absolute path to the data file.
    pub fn data_path(&self, project_path: &Path) -> PathBuf {
        project_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(&self.data)
    }
}

/// Replaces `path` with `bytes` atomically via a same-directory temp file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    if let Some(parent) = parent {
        std::fs::create_dir_all(parent)?;
    }
    let temp_name = format!(".{file_name}.{}.tmp", std::process::id());
    let temp_path = match parent {
        Some(parent) => parent.join(&temp_name),
        None => PathBuf::from(&temp_name),
    };
    let write_result = (|| -> std::io::Result<()> {
        let mut file = std::fs::File::create(&temp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temp_path, path)
    })();
    if write_result.is_err() {
        let _ = std::fs::remove_file(&temp_path);
    }
    write_result
}

pub(crate) fn parse_cell(value: &str) -> Option<f64> {
    let trimmed = value.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed.eq_ignore_ascii_case("na")
        || trimmed.eq_ignore_ascii_case("nan")
    {
        return None;
    }
    trimmed
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
}

/// Reads a numeric CSV file, replacing missing values with column means.
///
/// SmartPLS writes semicolon-separated files; the delimiter is configurable.
pub fn read_csv(path: &Path, delimiter: u8) -> Result<Dataset> {
    formats::read_csv_with(path, delimiter, formats::MissingStrategy::MeanReplacement)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_missing_cells() {
        assert_eq!(parse_cell(" 1.5 "), Some(1.5));
        assert_eq!(parse_cell("."), None);
        assert_eq!(parse_cell("NA"), None);
        assert_eq!(parse_cell("1,5"), Some(1.5));
    }

    #[test]
    fn atomic_save_replaces_existing_file_without_leftovers() {
        let dir = std::env::temp_dir().join(format!(
            "sembery-io-atomic-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("nested").join("project.json");
        write_atomic(&path, b"first").unwrap();
        write_atomic(&path, b"second-longer").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"second-longer");
        let leftovers: Vec<_> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(
            leftovers.is_empty(),
            "temp files left behind: {leftovers:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
