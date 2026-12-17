//! CSV and project-file IO for the Sembery PLS-SEM application.

pub mod formats;
pub mod report;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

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
}
