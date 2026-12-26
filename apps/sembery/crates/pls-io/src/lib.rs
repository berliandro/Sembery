//! CSV and project-file IO for the Sembery PLS-SEM application.

pub mod formats;
pub mod report;

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use pls_core::{Dataset, ModelSpec, PlsError, PlsOptions, Result};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Chunk size used by cancellable file reads and JSON parser slices.
const CANCEL_IO_CHUNK: usize = 4096;

/// Reads a file in bounded 64 KiB chunks with cancellation checked before and
/// after every chunk. I/O failures stay `PlsError::Io`; cancellation returns
/// `PlsError::Cancelled`.
pub(crate) fn read_file_bytes_with_cancel(
    path: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<u8>> {
    formats::check_cancel(cancel)?;
    let mut file = std::fs::File::open(path)?;
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 64 * 1024];
    loop {
        formats::check_cancel(cancel)?;
        let read = file.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..read]);
        formats::check_cancel(cancel)?;
    }
    formats::check_cancel(cancel)?;
    Ok(bytes)
}

/// Bounded slice reader used by `serde_json::from_reader` so JSON parsing
/// checks cancellation between 4 KiB slices instead of one-shot parsing a
/// whole buffer.
struct CancellableSliceReader<'a> {
    bytes: &'a [u8],
    position: usize,
    cancel: Option<&'a AtomicBool>,
}

impl std::io::Read for CancellableSliceReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            return Err(std::io::Error::other("calculation cancelled"));
        }
        let remaining = &self.bytes[self.position.min(self.bytes.len())..];
        if remaining.is_empty() || buf.is_empty() {
            return Ok(0);
        }
        let count = remaining.len().min(buf.len()).min(CANCEL_IO_CHUNK);
        buf[..count].copy_from_slice(&remaining[..count]);
        self.position += count;
        Ok(count)
    }
}

fn parse_json_with_cancel<T: DeserializeOwned>(
    bytes: &[u8],
    cancel: Option<&AtomicBool>,
) -> Result<T> {
    formats::check_cancel(cancel)?;
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let parsed = serde_json::from_reader(CancellableSliceReader {
        bytes,
        position: 0,
        cancel,
    });
    if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        return Err(PlsError::Cancelled);
    }
    parsed.map_err(|error| PlsError::Data(error.to_string()))
}

/// Reads and parses a JSON file cooperatively: file bytes are read in 64 KiB
/// chunks, then the parser pulls bounded 4 KiB slices from a cancellable
/// reader, so both file I/O and JSON parsing stop when `cancel` is set. A
/// leading UTF-8 BOM is ignored. Legacy one-shot readers remain unchanged
/// where exact legacy error text matters.
pub fn read_json_with_cancel<T: DeserializeOwned>(
    path: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<T> {
    formats::check_cancel(cancel)?;
    let bytes = read_file_bytes_with_cancel(path, cancel)?;
    formats::check_cancel(cancel)?;
    parse_json_with_cancel(&bytes, cancel)
}

fn default_delimiter() -> String {
    ";".to_string()
}

/// A saved model inside the same project (SmartPLS projects can hold several
/// model files such as PLS-SEM models, regression models and CB-SEM models).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NamedModel {
    pub name: String,
    pub model: ModelSpec,
    #[serde(default)]
    pub layout: std::collections::BTreeMap<String, [f32; 2]>,
}

fn default_reliability() -> f64 {
    1.0
}

fn default_indicator_alignment() -> String {
    "Right".to_string()
}

fn default_indicator_sort_order() -> String {
    "Alphabetic".to_string()
}

fn default_margin() -> f64 {
    100.0
}

/// SmartPLS `Latent variable` dialog settings persisted per construct.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConstructSettings {
    #[serde(default)]
    pub caption_in_model: String,
    #[serde(default)]
    pub caption_in_report: String,
    /// Weighting mode label; `Automatic` uses the construct measurement mode.
    #[serde(default)]
    pub weighting_mode: String,
    /// Reliability (1 for reflective constructs, editable for formative).
    #[serde(default = "default_reliability")]
    pub reliability: f64,
    /// Indicator alignment: Right, Left, Top or Bottom.
    #[serde(default = "default_indicator_alignment")]
    pub indicator_alignment: String,
    /// Indicator sort order: Alphabetic or Original.
    #[serde(default = "default_indicator_sort_order")]
    pub indicator_sort_order: String,
    /// Margin around the construct diagram.
    #[serde(default = "default_margin")]
    pub margin: f64,
    #[serde(default)]
    pub folded: bool,
}

impl Default for ConstructSettings {
    fn default() -> Self {
        Self {
            caption_in_model: String::new(),
            caption_in_report: String::new(),
            weighting_mode: "Automatic".to_string(),
            reliability: 1.0,
            indicator_alignment: default_indicator_alignment(),
            indicator_sort_order: default_indicator_sort_order(),
            margin: 100.0,
            folded: false,
        }
    }
}

impl ConstructSettings {
    pub fn display_caption<'a>(&'a self, construct_name: &'a str) -> &'a str {
        if self.caption_in_model.trim().is_empty() {
            construct_name
        } else {
            self.caption_in_model.trim()
        }
    }

    pub fn report_caption(&self, construct_name: &str) -> String {
        if self.caption_in_report.trim().is_empty() {
            construct_name.to_string()
        } else {
            self.caption_in_report.trim().to_string()
        }
    }
}

/// Free-form text comment box placed on the model canvas (logical canvas
/// coordinates, independent from construct captions).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CanvasComment {
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default)]
    pub text: String,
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
    /// Optional custom missing value marker (for example `-99`).
    #[serde(default)]
    pub missing_marker: String,
    /// Decimal separator override: empty = auto, "." or ",".
    #[serde(default)]
    pub decimal_separator: String,
    /// Optional CSV escape character: empty = none, "\\" or "\"".
    #[serde(default)]
    pub escape_character: String,
    /// Text encoding for delimited files: empty/"utf-8", "windows-1252" or "latin-1".
    #[serde(default)]
    pub encoding: String,
    /// Per-indicator scale metadata keyed by displayed indicator name.
    #[serde(default)]
    pub indicator_settings: std::collections::BTreeMap<String, formats::IndicatorSettings>,
    /// Column renames applied after reading the data file (original -> display).
    #[serde(default)]
    pub column_renames: std::collections::BTreeMap<String, String>,
    /// Original data-file column names removed from the dataset.
    #[serde(default)]
    pub removed_columns: Vec<String>,
    /// Optional canvas positions of constructs (GUI layout), keyed by name.
    #[serde(default)]
    pub layout: std::collections::BTreeMap<String, [f32; 2]>,
    /// Additional models saved in the same project; `model` + `layout` are the
    /// currently active model.
    #[serde(default)]
    pub other_models: Vec<NamedModel>,
    /// Per-construct Latent variable dialog/canvas metadata keyed by name.
    #[serde(default)]
    pub construct_settings: std::collections::BTreeMap<String, ConstructSettings>,
    /// Model type per model name (PLS-SEM, CB-SEM, GSCA, PROCESS, REGRESSION).
    #[serde(default)]
    pub model_types: std::collections::BTreeMap<String, String>,
    /// Persistent named user-defined data group sets: group name -> one group
    /// label per dataset row (aligned with the loaded dataset observation order).
    #[serde(default)]
    pub named_groups: std::collections::BTreeMap<String, Vec<f64>>,
    /// Free-form canvas comment boxes.
    #[serde(default)]
    pub canvas_comments: Vec<CanvasComment>,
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
            missing_marker: String::new(),
            decimal_separator: String::new(),
            escape_character: String::new(),
            encoding: "utf-8".to_string(),
            indicator_settings: std::collections::BTreeMap::new(),
            column_renames: std::collections::BTreeMap::new(),
            removed_columns: Vec::new(),
            layout: std::collections::BTreeMap::new(),
            other_models: Vec::new(),
            construct_settings: std::collections::BTreeMap::new(),
            model_types: std::collections::BTreeMap::new(),
            named_groups: std::collections::BTreeMap::new(),
            canvas_comments: Vec::new(),
        }
    }

    /// Saves (or replaces) a named group set. Labels must be non-empty, finite
    /// and contain at least two distinct group values.
    pub fn save_named_group(&mut self, name: &str, labels: Vec<f64>) -> bool {
        let trimmed = name.trim();
        if trimmed.is_empty() || labels.is_empty() || labels.iter().any(|value| !value.is_finite())
        {
            return false;
        }
        let mut first: Option<f64> = None;
        let mut distinct = false;
        for value in &labels {
            match first {
                None => first = Some(*value),
                Some(reference) if (reference - *value).abs() > 1e-9 => distinct = true,
                _ => {}
            }
        }
        if !distinct {
            return false;
        }
        self.named_groups.insert(trimmed.to_string(), labels);
        true
    }

    /// Deletes a named group set; returns true when it existed.
    pub fn delete_named_group(&mut self, name: &str) -> bool {
        self.named_groups.remove(name.trim()).is_some()
    }

    /// Returns the saved labels for a named group set.
    pub fn named_group_labels(&self, name: &str) -> Option<&[f64]> {
        self.named_groups.get(name.trim()).map(Vec::as_slice)
    }

    /// Materialises a named group set as a dataset column `group:<name>` so
    /// MGA, MICOM, CB-SEM MGA and the Data view can use it like any group
    /// column. Returns the column name when the label count matches the dataset.
    pub fn apply_named_group(&self, dataset: &mut Dataset, name: &str) -> Option<String> {
        let labels = self.named_groups.get(name.trim())?;
        if labels.len() != dataset.n_obs() {
            return None;
        }
        let column_name = format!("group:{}", name.trim());
        if let Some(column) = dataset.column_index(&column_name) {
            for (row, label) in dataset.rows.iter_mut().zip(labels) {
                row[column] = *label;
            }
        } else {
            dataset.columns.push(column_name.clone());
            for (row, label) in dataset.rows.iter_mut().zip(labels) {
                row.push(*label);
            }
        }
        Some(column_name)
    }

    /// Creates a new empty active model with a SmartPLS model type label.
    pub fn create_model_with_type(&mut self, name: &str, model_type: &str) -> bool {
        let created = self.create_model(name);
        if created {
            self.model_types
                .insert(name.trim().to_string(), model_type.to_string());
        }
        created
    }

    /// Returns the saved model type for a model name.
    pub fn model_type(&self, name: &str) -> Option<&str> {
        self.model_types.get(name).map(String::as_str)
    }

    /// Returns the saved settings for a construct, if any.
    pub fn construct_settings(&self, name: &str) -> Option<&ConstructSettings> {
        self.construct_settings.get(name)
    }

    /// Names of all models in the project, with the active one first.
    pub fn model_names(&self) -> Vec<String> {
        let mut names = vec![self.model.name.clone()];
        names.extend(self.other_models.iter().map(|entry| entry.name.clone()));
        names
    }

    /// Switches the active model to `name`, keeping the previous one in
    /// `other_models`.
    pub fn switch_model(&mut self, name: &str) -> bool {
        if self.model.name == name {
            return true;
        }
        let Some(index) = self
            .other_models
            .iter()
            .position(|entry| entry.name == name)
        else {
            return false;
        };
        let next = self.other_models.remove(index);
        let previous = NamedModel {
            name: self.model.name.clone(),
            model: self.model.clone(),
            layout: self.layout.clone(),
        };
        self.other_models.push(previous);
        self.model = next.model;
        self.layout = next.layout;
        self.model.name = next.name;
        true
    }

    /// Adds a new empty active model with `name`.
    pub fn create_model(&mut self, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() || self.model_names().iter().any(|existing| existing == name) {
            return false;
        }
        let previous = NamedModel {
            name: self.model.name.clone(),
            model: self.model.clone(),
            layout: self.layout.clone(),
        };
        self.other_models.push(previous);
        self.model = ModelSpec {
            name: name.to_string(),
            constructs: Vec::new(),
            paths: Vec::new(),
        };
        self.layout.clear();
        true
    }

    /// Import options derived from the project's persisted data settings.
    pub fn import_options(&self) -> formats::ImportOptions {
        formats::ImportOptions {
            delimiter: self.delimiter.as_bytes().first().copied().or(Some(b';')),
            missing_strategy: self.missing_strategy,
            missing_marker: if self.missing_marker.trim().is_empty() {
                None
            } else {
                Some(self.missing_marker.clone())
            },
            decimal_separator: match self.decimal_separator.as_str() {
                "." => Some('.'),
                "," => Some(','),
                _ => None,
            },
            escape: match self.escape_character.as_str() {
                "\\" => Some(b'\\'),
                "\"" => Some(b'"'),
                _ => None,
            },
            encoding: if self.encoding.trim().is_empty() {
                formats::TextEncoding::Utf8
            } else {
                formats::TextEncoding::parse(&self.encoding).unwrap_or_default()
            },
        }
    }

    /// Returns the saved scale metadata for an indicator, if any.
    pub fn indicator_settings(&self, indicator: &str) -> Option<&formats::IndicatorSettings> {
        self.indicator_settings.get(indicator)
    }

    /// Applies persisted removals and renames to a freshly read dataset.
    pub fn apply_data_settings(&self, dataset: &mut Dataset) {
        let _ = self.apply_data_settings_with_cancel(dataset, None);
    }

    /// Cancellable variant of `apply_data_settings` (checks per column and
    /// every 4096 rows while rebuilding removed-column datasets).
    pub fn apply_data_settings_with_cancel(
        &self,
        dataset: &mut Dataset,
        cancel: Option<&AtomicBool>,
    ) -> Result<()> {
        formats::check_cancel(cancel)?;
        let mut kept_columns = Vec::new();
        let mut kept_indices = Vec::new();
        for (index, name) in dataset.columns.iter().enumerate() {
            if index % 4096 == 0 {
                formats::check_cancel(cancel)?;
            }
            if !self.removed_columns.contains(name) {
                kept_columns.push(
                    self.column_renames
                        .get(name)
                        .cloned()
                        .unwrap_or_else(|| name.clone()),
                );
                kept_indices.push(index);
            }
        }
        if kept_indices.len() != dataset.columns.len() {
            let mut rows = Vec::with_capacity(dataset.rows.len());
            for (row_index, row) in dataset.rows.iter().enumerate() {
                if row_index % 4096 == 0 {
                    formats::check_cancel(cancel)?;
                }
                rows.push(kept_indices.iter().map(|&index| row[index]).collect());
            }
            dataset.columns = kept_columns;
            dataset.rows = rows;
        } else if !self.column_renames.is_empty() {
            formats::check_cancel(cancel)?;
            dataset.columns = kept_columns;
        }
        Ok(())
    }

    /// Loads a project and its data. Relative data paths resolve against the
    /// project file's folder. Keeps the legacy one-shot JSON read/parse for
    /// exact legacy error semantics; `load_with_cancel` is the cancellable
    /// entry point and produces identical results when active.
    pub fn load(path: &Path) -> Result<(Self, Dataset)> {
        let text = std::fs::read_to_string(path)?;
        let text = text.trim_start_matches('\u{feff}');
        let project: Project =
            serde_json::from_str(text).map_err(|error| PlsError::Data(error.to_string()))?;
        Self::finish_load(path, project, None)
    }

    /// Cooperative-cancellable project load: the project JSON file read is
    /// chunked and its parse runs through a bounded cancellable reader, then
    /// cancellation is threaded into the data reader and data-settings
    /// application.
    pub fn load_with_cancel(path: &Path, cancel: Option<&AtomicBool>) -> Result<(Self, Dataset)> {
        formats::check_cancel(cancel)?;
        let project: Project = read_json_with_cancel(path, cancel)?;
        formats::check_cancel(cancel)?;
        Self::finish_load(path, project, cancel)
    }

    fn finish_load(
        path: &Path,
        project: Project,
        cancel: Option<&AtomicBool>,
    ) -> Result<(Self, Dataset)> {
        let base = path.parent().unwrap_or_else(|| Path::new("."));
        let data_path = base.join(&project.data);
        let mut dataset = formats::read_data_with_options_with_cancel(
            &data_path,
            &project.import_options(),
            cancel,
        )?;
        project.apply_data_settings_with_cancel(&mut dataset, cancel)?;
        formats::check_cancel(cancel)?;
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

// Atomic-write hardening below is adapted from craft-libs `craft-atomic`
// (MIT OR Apache-2.0, https://github.com/storytold/craft-libs): unique
// same-directory staging names, Windows rename retry/backoff for transient
// sharing/lock violations, orphan staging sweeps and Unix folder flush.
// Ported locally to avoid a git-only dependency and keep Sembery's toolchain
// and offline/locked builds self-contained.

const TEMP_SUFFIX: &str = ".sembery_tmp";
const TEMP_STEM_BYTES: usize = 128;
const MAX_RETRY_DELAY_MS: u64 = 200;

/// Retry policy for atomic renames that transiently fail because another
/// process (often an antivirus scanner or search indexer on Windows) holds the
/// destination open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenameRetry {
    /// Retries after the first attempt (0 = no retry).
    pub attempts: u32,
    /// Delay before the first retry in milliseconds; doubles per attempt up to
    /// 200 ms.
    pub first_delay_ms: u64,
}

impl RenameRetry {
    pub const NONE: Self = Self {
        attempts: 0,
        first_delay_ms: 0,
    };

    /// Windows retries a locked rename (7 attempts, 10 ms doubling backoff);
    /// other platforms rely on the OS's normal atomic-replace semantics.
    pub fn platform() -> Self {
        if cfg!(windows) {
            Self {
                attempts: 7,
                first_delay_ms: 10,
            }
        } else {
            Self::NONE
        }
    }
}

/// Generates a unique hidden staging file name beside `file`:
/// `.{file}.{pid}-{n}.sembery_tmp`, cutting `file` to 128 UTF-8 bytes so the
/// name stays within common 255-byte/unit file-name limits.
pub fn temp_name(file: &str) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let end = file
        .char_indices()
        .map(|(index, ch)| index + ch.len_utf8())
        .take_while(|&end| end <= TEMP_STEM_BYTES)
        .last()
        .unwrap_or(0);
    let stem = file.get(..end).unwrap_or_default();
    format!(".{stem}.{}-{n}{TEMP_SUFFIX}", std::process::id())
}

fn is_temp_name(name: &str) -> bool {
    let digits = |text: &str| {
        !text.is_empty()
            && text.bytes().all(|byte| byte.is_ascii_digit())
            && (text == "0" || !text.starts_with('0'))
    };
    let Some((stem, tail)) = name
        .strip_prefix('.')
        .and_then(|rest| rest.strip_suffix(TEMP_SUFFIX))
        .and_then(|rest| rest.rsplit_once('.'))
    else {
        return false;
    };
    let Some((pid, sequence)) = tail.split_once('-') else {
        return false;
    };
    stem.len() <= TEMP_STEM_BYTES
        && digits(pid)
        && digits(sequence)
        && pid.parse::<u32>().is_ok()
        && sequence.parse::<u64>().is_ok()
}

fn is_transient_lock(error: &std::io::Error) -> bool {
    const ERROR_SHARING_VIOLATION: i32 = 32;
    const ERROR_LOCK_VIOLATION: i32 = 33;
    error.kind() == std::io::ErrorKind::PermissionDenied
        || (cfg!(windows)
            && matches!(
                error.raw_os_error(),
                Some(ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION)
            ))
}

/// Retries `rename` with exponential backoff while it fails transiently
/// (`PermissionDenied`, or Windows sharing/lock violation 32/33).
pub fn retry_rename(
    retry: RenameRetry,
    mut rename: impl FnMut() -> std::io::Result<()>,
) -> std::io::Result<()> {
    let mut delay = retry.first_delay_ms.min(MAX_RETRY_DELAY_MS);
    let mut left = retry.attempts;
    loop {
        match rename() {
            Err(error) if is_transient_lock(&error) && left > 0 => {
                left -= 1;
                if delay > 0 {
                    std::thread::sleep(Duration::from_millis(delay));
                }
                delay = delay.saturating_mul(2).min(MAX_RETRY_DELAY_MS);
            }
            result => return result,
        }
    }
}

/// Removes staging files older than `min_age` left behind by an interrupted
/// write in `dir`. Only regular files matching [`temp_name`]'s pattern are
/// touched; subfolders are not searched. Pass an age longer than any single
/// save can take on the target filesystem.
pub fn sweep_temp_files(dir: &Path, min_age: Duration) -> std::io::Result<usize> {
    let now = SystemTime::now();
    let entries = std::fs::read_dir(dir)?;
    let mut removed = 0;
    for entry in entries.flatten() {
        if !entry.file_name().to_str().is_some_and(is_temp_name) {
            continue;
        }
        let Ok(metadata) = std::fs::symlink_metadata(entry.path()) else {
            continue;
        };
        let old = metadata
            .modified()
            .ok()
            .and_then(|modified| now.duration_since(modified).ok())
            .is_some_and(|age| age >= min_age);
        if metadata.is_file() && old && std::fs::remove_file(entry.path()).is_ok() {
            removed += 1;
        }
    }
    Ok(removed)
}

#[cfg(unix)]
fn sync_parent_dir(path: &Path) -> std::io::Result<()> {
    use std::io::ErrorKind;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    match std::fs::File::open(parent).and_then(|dir| dir.sync_all()) {
        Ok(()) => Ok(()),
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::Unsupported | ErrorKind::InvalidInput | ErrorKind::PermissionDenied
            ) =>
        {
            Ok(())
        }
        Err(error) => Err(std::io::Error::new(
            error.kind(),
            format!(
                "saved {} but could not flush folder {}: {error}",
                path.display(),
                parent.display()
            ),
        )),
    }
}

#[cfg(not(unix))]
fn sync_parent_dir(_path: &Path) -> std::io::Result<()> {
    Ok(())
}

/// Replaces `path` with `bytes` atomically via a unique same-directory staging
/// file: write, `sync_all`, then rename with transient-lock retries. On failure
/// the original destination is untouched and the staging file is removed when
/// possible.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    write_atomic_with_retry(path, bytes, RenameRetry::platform())
}

/// [`write_atomic`] with an explicit rename-retry policy (tests and callers
/// that need different backoff).
pub fn write_atomic_with_retry(
    path: &Path,
    bytes: &[u8],
    retry: RenameRetry,
) -> std::io::Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    if let Some(parent) = parent {
        std::fs::create_dir_all(parent)?;
    }
    let (temp_path, mut file) = loop {
        let name = temp_name(&file_name);
        let candidate = match parent {
            Some(parent) => parent.join(&name),
            None => PathBuf::from(&name),
        };
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => break (candidate, file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };
    let result = (|| -> std::io::Result<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        retry_rename(retry, || std::fs::rename(&temp_path, path))?;
        sync_parent_dir(path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temp_path);
    }
    result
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

    fn test_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sembery-io-{label}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn staging_files(dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(TEMP_SUFFIX))
            .collect()
    }

    #[test]
    fn project_models_and_data_settings_round_trip() {
        use pls_core::model::{ConstructSpec, Mode, ModelSpec};
        let spec = ModelSpec {
            name: "pls-sem".into(),
            constructs: vec![ConstructSpec {
                name: "A".into(),
                indicators: vec!["x1".into(), "x2".into()],
                mode: Mode::A,
            }],
            paths: Vec::new(),
        };
        let mut project = Project::new("test", "data.csv", spec);
        assert!(project.create_model_with_type("regression", "REGRESSION"));
        assert_eq!(project.model.name, "regression");
        assert_eq!(project.model_type("regression"), Some("REGRESSION"));
        assert_eq!(project.model_names(), vec!["regression", "pls-sem"]);
        assert!(!project.create_model("pls-sem"));
        assert!(project.switch_model("pls-sem"));
        assert_eq!(project.model.name, "pls-sem");
        assert_eq!(project.model.constructs.len(), 1);
        assert_eq!(project.other_models.len(), 1);

        let mut dataset = Dataset::new(
            vec!["x1".into(), "x2".into()],
            vec![vec![1.0, 2.0], vec![3.0, 4.0]],
        )
        .unwrap();
        project.column_renames.insert("x2".into(), "item_2".into());
        project.removed_columns.push("x1".into());
        project.apply_data_settings(&mut dataset);
        assert_eq!(dataset.columns, vec!["item_2".to_string()]);
        assert_eq!(dataset.rows, vec![vec![2.0], vec![4.0]]);
    }

    #[test]
    fn load_with_cancel_matches_load_and_propagates_cancel() {
        use pls_core::model::{ConstructSpec, Mode, ModelSpec};
        let dir = test_dir("load-cancel");
        let data_path = dir.join("data.csv");
        std::fs::write(&data_path, "x1;x2\n1;2\n3;4\n5;6\n").unwrap();
        let spec = ModelSpec {
            name: "pls-sem".into(),
            constructs: vec![ConstructSpec {
                name: "A".into(),
                indicators: vec!["x1".into(), "x2".into()],
                mode: Mode::A,
            }],
            paths: Vec::new(),
        };
        let project_path = dir.join("project.json");
        let project = Project::new("load-cancel", "data.csv", spec);
        project.save(&project_path).unwrap();

        let (legacy_project, legacy_dataset) = Project::load(&project_path).unwrap();
        let cancel = AtomicBool::new(true);
        assert!(matches!(
            Project::load_with_cancel(&project_path, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        let active = AtomicBool::new(false);
        let (project, dataset) = Project::load_with_cancel(&project_path, Some(&active)).unwrap();
        assert_eq!(project.name, legacy_project.name);
        assert_eq!(dataset.columns, legacy_dataset.columns);
        assert_eq!(dataset.rows, legacy_dataset.rows);

        let mut filtered = dataset.clone();
        project
            .apply_data_settings_with_cancel(&mut filtered, Some(&cancel))
            .unwrap_err();
        let mut legacy_settings = dataset.clone();
        project.apply_data_settings(&mut legacy_settings);
        project
            .apply_data_settings_with_cancel(&mut filtered, None)
            .unwrap();
        assert_eq!(filtered.columns, legacy_settings.columns);
        assert_eq!(filtered.rows, legacy_settings.rows);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancellable_json_reader_checks_parse_slices_and_handles_bom() {
        let payload = vec![b' '; CANCEL_IO_CHUNK * 2 + 17];
        let active = AtomicBool::new(false);
        let mut reader = CancellableSliceReader {
            bytes: &payload,
            position: 0,
            cancel: Some(&active),
        };
        let mut buffer = vec![0_u8; CANCEL_IO_CHUNK * 2];
        assert_eq!(
            std::io::Read::read(&mut reader, &mut buffer).unwrap(),
            CANCEL_IO_CHUNK
        );
        assert_eq!(
            std::io::Read::read(&mut reader, &mut buffer).unwrap(),
            CANCEL_IO_CHUNK
        );
        active.store(true, Ordering::Relaxed);
        assert!(std::io::Read::read(&mut reader, &mut buffer).is_err());

        let text = "\u{feff}{\"name\":\"bom\",\"data\":\"data.csv\",\"model\":{\"name\":\"m\",\"constructs\":[],\"paths\":[]}}";
        let bytes = text.as_bytes();
        let active = AtomicBool::new(false);
        let parsed: Project = parse_json_with_cancel(bytes, Some(&active)).unwrap();
        assert_eq!(parsed.name, "bom");
        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            parse_json_with_cancel::<Project>(bytes, Some(&cancelled)),
            Err(PlsError::Cancelled)
        ));

        let dir = test_dir("json-cancel");
        let path = dir.join("project.json");
        std::fs::write(
            &path,
            format!("\u{feff}{}", serde_json::to_string(&parsed).unwrap()),
        )
        .unwrap();
        let loaded: Project = read_json_with_cancel(&path, Some(&active)).unwrap();
        assert_eq!(loaded.name, "bom");
        assert!(matches!(
            read_json_with_cancel::<Project>(&path, Some(&cancelled)),
            Err(PlsError::Cancelled)
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancellable_file_read_matches_std_and_propagates_cancel() {
        let dir = test_dir("file-read-cancel");
        let path = dir.join("blob.bin");
        let bytes: Vec<u8> = (0..70_000).map(|index| (index % 251) as u8).collect();
        std::fs::write(&path, &bytes).unwrap();
        let active = AtomicBool::new(false);
        assert_eq!(
            read_file_bytes_with_cancel(&path, Some(&active)).unwrap(),
            bytes
        );
        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            read_file_bytes_with_cancel(&path, Some(&cancelled)),
            Err(PlsError::Cancelled)
        ));
        let missing = read_file_bytes_with_cancel(&dir.join("missing.bin"), Some(&active));
        assert!(matches!(missing, Err(PlsError::Io(_))));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn atomic_save_replaces_existing_file_without_leftovers() {
        let dir = test_dir("atomic");
        let path = dir.join("nested").join("project.json");
        write_atomic(&path, b"first").unwrap();
        write_atomic(&path, b"second-longer").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"second-longer");
        let leftovers = staging_files(path.parent().unwrap());
        assert!(
            leftovers.is_empty(),
            "temp files left behind: {leftovers:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn temp_names_are_unique_bounded_and_recognizable() {
        let a = temp_name("project.json");
        let b = temp_name("project.json");
        assert_ne!(a, b);
        assert!(is_temp_name(&a));
        assert!(is_temp_name(&b));
        let long = temp_name(&"x".repeat(300));
        assert!(long.len() <= 255, "temporary name was {} bytes", long.len());
        assert!(is_temp_name(&long));
        assert!(!is_temp_name("project.json"));
        assert!(!is_temp_name(".project.json.12-3.tmp"));
        assert!(!is_temp_name(".project.0x1-2.sembery_tmp"));
        assert!(!is_temp_name(".project.1-01.sembery_tmp"));
    }

    #[test]
    fn retry_rename_backs_off_and_retries_transient_locks() {
        let mut calls = 0;
        retry_rename(
            RenameRetry {
                attempts: 2,
                first_delay_ms: 0,
            },
            || {
                calls += 1;
                if calls <= 2 {
                    Err(std::io::Error::new(
                        std::io::ErrorKind::PermissionDenied,
                        "held by scanner",
                    ))
                } else {
                    Ok(())
                }
            },
        )
        .unwrap();
        assert_eq!(calls, 3);

        let mut calls = 0;
        let error = retry_rename(
            RenameRetry {
                attempts: 1,
                first_delay_ms: 0,
            },
            || {
                calls += 1;
                Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "still held",
                ))
            },
        )
        .unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
        assert_eq!(calls, 2);
    }

    #[cfg(windows)]
    #[test]
    fn retry_rename_treats_windows_sharing_violations_as_transient() {
        for code in [32, 33] {
            let mut calls = 0;
            retry_rename(
                RenameRetry {
                    attempts: 1,
                    first_delay_ms: 0,
                },
                || {
                    calls += 1;
                    if calls == 1 {
                        Err(std::io::Error::from_raw_os_error(code))
                    } else {
                        Ok(())
                    }
                },
            )
            .unwrap();
            assert_eq!(calls, 2);
        }
    }

    #[test]
    fn failed_atomic_write_preserves_destination_and_cleans_staging_file() {
        let dir = test_dir("atomic-fail");
        let destination_dir = dir.join("destination");
        std::fs::create_dir_all(&destination_dir).unwrap();
        // Renaming a file over an existing directory fails; the directory (the
        // "destination") must remain and no staging file may be left behind.
        let _error =
            write_atomic_with_retry(&destination_dir, b"new bytes", RenameRetry::NONE).unwrap_err();
        assert!(destination_dir.is_dir());
        assert!(staging_files(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn windows_locked_destination_retries_until_the_handle_closes() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = test_dir("windows-lock");
        let path = dir.join("project.json");
        write_atomic(&path, b"old bytes").unwrap();
        let handle = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        let releaser = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(80));
            drop(handle);
        });
        write_atomic_with_retry(
            &path,
            b"new bytes",
            RenameRetry {
                attempts: 10,
                first_delay_ms: 10,
            },
        )
        .unwrap();
        releaser.join().unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new bytes");
        assert!(staging_files(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn windows_persistent_lock_leaves_old_destination_and_cleans_temp() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = test_dir("windows-lock-fail");
        let path = dir.join("project.json");
        write_atomic(&path, b"old bytes").unwrap();
        let handle = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        let result = write_atomic_with_retry(
            &path,
            b"new bytes",
            RenameRetry {
                attempts: 1,
                first_delay_ms: 0,
            },
        );
        assert!(result.is_err());
        drop(handle);
        assert_eq!(std::fs::read(&path).unwrap(), b"old bytes");
        assert!(staging_files(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn project_persists_import_metadata_and_scale_settings() {
        use pls_core::model::ModelSpec;
        let dir = test_dir("metadata");
        std::fs::write(dir.join("data.csv"), "x1;x2;x3\n1;2;3\n2;3;4\n3;4;5\n").unwrap();
        let spec = ModelSpec {
            name: "m".into(),
            constructs: Vec::new(),
            paths: Vec::new(),
        };
        let mut project = Project::new("meta", "data.csv", spec);
        project.delimiter = ";".into();
        project.missing_strategy = formats::MissingStrategy::PairwiseDeletion;
        project.missing_marker = "-99".into();
        project.decimal_separator = ",".into();
        project.escape_character = "\\".into();
        project.encoding = "windows-1252".into();
        project.column_renames.insert("x2".into(), "item_2".into());
        project.removed_columns.push("x3".into());
        project.indicator_settings.insert(
            "x1".into(),
            formats::IndicatorSettings::new(formats::ScaleType::Ordinal, Some(1.0), Some(5.0)),
        );
        project.indicator_settings.insert(
            "item_2".into(),
            formats::IndicatorSettings::new(formats::ScaleType::Metric, Some(1.0), Some(7.0)),
        );
        project.construct_settings.insert(
            "A".into(),
            ConstructSettings {
                caption_in_model: "Green Product".into(),
                caption_in_report: "Green Product (report)".into(),
                weighting_mode: "Automatic".into(),
                reliability: 0.95,
                indicator_alignment: "Bottom".into(),
                indicator_sort_order: "Original".into(),
                margin: 120.0,
                folded: true,
            },
        );
        let path = dir.join("project.json");
        project.save(&path).unwrap();
        let (loaded, dataset) = Project::load(&path).unwrap();
        assert_eq!(
            loaded.missing_strategy,
            formats::MissingStrategy::PairwiseDeletion
        );
        assert_eq!(loaded.missing_marker, "-99");
        assert_eq!(loaded.decimal_separator, ",");
        assert_eq!(loaded.escape_character, "\\");
        assert_eq!(loaded.encoding, "windows-1252");
        let options = loaded.import_options();
        assert_eq!(options.escape, Some(b'\\'));
        assert_eq!(options.encoding, formats::TextEncoding::Windows1252);
        assert_eq!(
            loaded.indicator_settings("x1").unwrap(),
            &formats::IndicatorSettings::new(formats::ScaleType::Ordinal, Some(1.0), Some(5.0))
        );
        assert_eq!(
            loaded.indicator_settings("item_2").unwrap().scale_min,
            Some(1.0)
        );
        let settings = loaded.construct_settings("A").unwrap();
        assert_eq!(settings.caption_in_model, "Green Product");
        assert_eq!(settings.caption_in_report, "Green Product (report)");
        assert_eq!(settings.indicator_alignment, "Bottom");
        assert_eq!(settings.indicator_sort_order, "Original");
        assert_eq!(settings.margin, 120.0);
        assert!(settings.folded);
        assert_eq!(settings.display_caption("A"), "Green Product");
        assert_eq!(settings.report_caption("A"), "Green Product (report)");
        assert_eq!(ConstructSettings::default().display_caption("B"), "B");
        assert_eq!(dataset.columns, vec!["x1", "item_2"]);
        // Legacy project JSON without the new fields still loads with defaults.
        let legacy = r#"{"name":"old","data":"data.csv","delimiter":";","model":{"name":"m","constructs":[],"paths":[]}}"#;
        let parsed: Project = serde_json::from_str(legacy).unwrap();
        assert_eq!(parsed.escape_character, "");
        assert_eq!(parsed.encoding, "");
        assert!(parsed.indicator_settings.is_empty());
        assert!(parsed.construct_settings.is_empty());
        assert_eq!(
            parsed.import_options().encoding,
            formats::TextEncoding::Utf8
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sweep_temp_files_removes_only_stale_staging_files() {
        let dir = test_dir("sweep");
        let stale = dir.join(temp_name("project.json"));
        let also_stale = dir.join(temp_name("other.json"));
        let unrelated = dir.join("notes.txt");
        let fake = dir.join(".project.json.12-3.tmp");
        for path in [&stale, &also_stale, &unrelated, &fake] {
            std::fs::write(path, b"x").unwrap();
        }
        assert_eq!(
            sweep_temp_files(&dir, Duration::from_secs(3600)).unwrap(),
            0
        );
        assert!(stale.exists() && also_stale.exists());
        assert_eq!(sweep_temp_files(&dir, Duration::ZERO).unwrap(), 2);
        assert!(!stale.exists() && !also_stale.exists());
        assert!(unrelated.exists() && fake.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn named_group_sets_persist_and_materialise_as_group_column() {
        let dir = test_dir("named_groups");
        std::fs::write(dir.join("data.csv"), "x;y\n1;2\n2;4\n3;6\n4;8\n").unwrap();
        let model = ModelSpec {
            name: "m".into(),
            constructs: vec![],
            paths: vec![],
        };
        let mut project = Project::new("groups", "data.csv", model);
        assert!(!project.save_named_group("", vec![1.0, 2.0]));
        assert!(!project.save_named_group("one", vec![1.0, 1.0, 1.0, 1.0]));
        assert!(!project.save_named_group("nan", vec![1.0, f64::NAN, 2.0, 1.0]));
        assert!(project.save_named_group("split", vec![1.0, 1.0, 2.0, 2.0]));
        assert_eq!(project.named_groups.len(), 1);
        let path = dir.join("project.json");
        project.save(&path).unwrap();
        let (mut loaded, mut dataset) = Project::load(&path).unwrap();
        assert_eq!(
            loaded.named_group_labels("split"),
            Some(&[1.0, 1.0, 2.0, 2.0][..])
        );
        let column = loaded.apply_named_group(&mut dataset, "split").unwrap();
        assert_eq!(column, "group:split");
        assert_eq!(
            dataset.column(dataset.column_index(&column).unwrap()),
            vec![1.0, 1.0, 2.0, 2.0]
        );
        // Re-applying overwrites the same column rather than duplicating it.
        loaded.save_named_group("split", vec![2.0, 2.0, 1.0, 1.0]);
        let column = loaded.apply_named_group(&mut dataset, "split").unwrap();
        assert_eq!(dataset.columns.iter().filter(|c| *c == &column).count(), 1);
        assert_eq!(dataset.column(2), vec![2.0, 2.0, 1.0, 1.0]);
        assert!(loaded.delete_named_group("split"));
        assert!(loaded.named_groups.is_empty());
        // Legacy JSON without named_groups loads with an empty map.
        let legacy = r#"{"name":"old","data":"data.csv","delimiter":";","model":{"name":"m","constructs":[],"paths":[]}}"#;
        let parsed: Project = serde_json::from_str(legacy).unwrap();
        assert!(parsed.named_groups.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
