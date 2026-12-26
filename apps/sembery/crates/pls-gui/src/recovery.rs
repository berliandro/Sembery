//! Crash-safe recovery drafts.
//!
//! Autosave never overwrites the user's project file. Instead it writes a
//! small JSON snapshot into `%APPDATA%\Sembery\recovery` using an atomic
//! temp-file + rename. If the app exits unexpectedly, the next launch offers
//! those drafts for recovery; an explicit Save or a clean close removes them.
//!
//! This follows the desktop convention of separating recovery/autosave copies
//! from the authored document (cf. Krita's autosave files and Microsoft
//! Office's AutoRecover files): the project on disk changes only on Save.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use pls_core::{Dataset, PlsError};
use pls_io::Project;
use pls_io::formats::{ImportOptions, read_data_with_options_with_cancel};
use serde::{Deserialize, Serialize};

pub const SNAPSHOT_VERSION: u32 = 1;

fn default_version() -> u32 {
    SNAPSHOT_VERSION
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecoverySnapshot {
    #[serde(default = "default_version")]
    pub version: u32,
    /// The project path this draft belongs to, if the project was saved before.
    #[serde(default)]
    pub source_path: Option<String>,
    /// Folder used to resolve a relative `project.data` path.
    #[serde(default)]
    pub project_dir: Option<String>,
    pub saved_at_unix: u64,
    pub project: Project,
}

#[derive(Clone, Debug)]
pub struct RecoveryEntry {
    pub path: PathBuf,
    pub snapshot: RecoverySnapshot,
}

pub fn recovery_dir(config_dir: &Path) -> PathBuf {
    config_dir.join("recovery")
}

pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn path_identity(path: &Path) -> String {
    let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let text = canonical.to_string_lossy().replace('\\', "/");
    if cfg!(windows) {
        text.to_lowercase()
    } else {
        text
    }
}

/// Stable file stem for a project. Saved projects hash their path so repeated
/// autosaves replace the same draft; unsaved/imported projects hash their
/// name, data path and folder.
pub fn snapshot_key(
    project_file: Option<&Path>,
    project: &Project,
    project_dir: Option<&Path>,
) -> String {
    if let Some(path) = project_file {
        let identity = format!("saved:{}", path_identity(path));
        format!("p-{:016x}", fnv1a(identity.as_bytes()))
    } else {
        let dir = project_dir.map(path_identity).unwrap_or_default();
        let identity = format!("unsaved:{}|{}|{}", project.name, project.data, dir);
        format!("u-{:016x}", fnv1a(identity.as_bytes()))
    }
}

pub fn snapshot_path(
    config_dir: &Path,
    project_file: Option<&Path>,
    project: &Project,
    project_dir: Option<&Path>,
) -> PathBuf {
    recovery_dir(config_dir).join(format!(
        "{}.json",
        snapshot_key(project_file, project, project_dir)
    ))
}

impl RecoverySnapshot {
    pub fn new(project: Project, project_file: Option<&Path>, project_dir: Option<&Path>) -> Self {
        Self {
            version: SNAPSHOT_VERSION,
            source_path: project_file.map(|path| path.display().to_string()),
            project_dir: project_dir.map(|path| path.display().to_string()),
            saved_at_unix: now_unix(),
            project,
        }
    }

    pub fn key(&self) -> String {
        snapshot_key(
            self.source_path.as_deref().map(Path::new),
            &self.project,
            self.project_dir.as_deref().map(Path::new),
        )
    }

    pub fn path_in(&self, config_dir: &Path) -> PathBuf {
        recovery_dir(config_dir).join(format!("{}.json", self.key()))
    }

    /// Atomically writes the draft into the recovery folder.
    pub fn write(&self, config_dir: &Path) -> std::io::Result<PathBuf> {
        let path = self.path_in(config_dir);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(self)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        pls_io::write_atomic(&path, text.as_bytes())?;
        Ok(path)
    }

    /// Reloads the project's dataset relative to the recorded folder.
    #[allow(dead_code)]
    pub fn load_project_dataset(&self) -> Result<(Project, Dataset), String> {
        self.load_project_dataset_with_cancel(None)
    }

    /// Cooperative-cancellable variant of [`Self::load_project_dataset`]:
    /// reads the draft's data file through the cancellable reader and checks
    /// cancellation during missing-value finalization. Legacy wrapper semantics
    /// are preserved when `cancel` is unset.
    pub fn load_project_dataset_with_cancel(
        &self,
        cancel: Option<&AtomicBool>,
    ) -> Result<(Project, Dataset), String> {
        if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            return Err(PlsError::Cancelled.to_string());
        }
        let base = self
            .project_dir
            .as_deref()
            .map(PathBuf::from)
            .or_else(|| {
                self.source_path
                    .as_deref()
                    .map(Path::new)
                    .and_then(Path::parent)
                    .map(Path::to_path_buf)
            })
            .unwrap_or_else(|| PathBuf::from("."));
        let data_path = base.join(&self.project.data);
        let delimiter = self
            .project
            .delimiter
            .as_bytes()
            .first()
            .copied()
            .unwrap_or(b';');
        let dataset = read_data_with_options_with_cancel(
            &data_path,
            &ImportOptions {
                delimiter: Some(delimiter),
                missing_strategy: self.project.missing_strategy,
                ..Default::default()
            },
            cancel,
        )
        .map_err(|error| error.to_string())?;
        Ok((self.project.clone(), dataset))
    }
}

#[allow(dead_code)]
pub fn read_snapshot(path: &Path) -> Option<RecoverySnapshot> {
    read_snapshot_with_cancel(path, None).ok().flatten()
}

/// Cooperative-cancellable variant of [`read_snapshot`]: reads and parses the
/// draft JSON through `pls_io::read_json_with_cancel`. Malformed or
/// unsupported-version drafts return `Ok(None)`; cancellation returns
/// `Err(PlsError::Cancelled)`.
pub fn read_snapshot_with_cancel(
    path: &Path,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Option<RecoverySnapshot>> {
    match pls_io::read_json_with_cancel::<RecoverySnapshot>(path, cancel) {
        Ok(snapshot) => {
            if snapshot.version > SNAPSHOT_VERSION {
                Ok(None)
            } else {
                Ok(Some(snapshot))
            }
        }
        Err(PlsError::Cancelled) => Err(PlsError::Cancelled),
        Err(_) => Ok(None),
    }
}

/// All valid drafts in the recovery folder, newest first.
#[allow(dead_code)]
pub fn scan(config_dir: &Path) -> Vec<RecoveryEntry> {
    scan_with_cancel(config_dir, None).unwrap_or_default()
}

/// Cooperative-cancellable variant of [`scan`]: checks cancellation per
/// directory entry and while reading each draft snapshot; cancellation aborts
/// the scan with `Err(PlsError::Cancelled)` instead of returning partial
/// results. Broken drafts and unreadable folders are skipped like the legacy
/// wrapper.
pub fn scan_with_cancel(
    config_dir: &Path,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Vec<RecoveryEntry>> {
    if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        return Err(PlsError::Cancelled);
    }
    let dir = recovery_dir(config_dir);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let mut found: Vec<RecoveryEntry> = Vec::new();
    for entry in entries.filter_map(|entry| entry.ok()) {
        if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            return Err(PlsError::Cancelled);
        }
        let path = entry.path();
        if !path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
        {
            continue;
        }
        if let Some(snapshot) = read_snapshot_with_cancel(&path, cancel)? {
            found.push(RecoveryEntry { path, snapshot });
        }
    }
    found.sort_by(|a, b| {
        b.snapshot
            .saved_at_unix
            .cmp(&a.snapshot.saved_at_unix)
            .then_with(|| a.path.cmp(&b.path))
    });
    Ok(found)
}

pub fn remove_snapshot(path: &Path) {
    let _ = std::fs::remove_file(path);
}

#[cfg(test)]
mod tests {
    use super::*;
    use pls_core::ModelSpec;

    fn demo_spec() -> ModelSpec {
        ModelSpec {
            name: "demo".into(),
            constructs: Vec::new(),
            paths: Vec::new(),
        }
    }

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sembery-recovery-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn snapshot_roundtrip_keeps_draft_out_of_project_file_and_scans() {
        let dir = temp_dir("roundtrip");
        let config = dir.join("config");
        let project_path = dir.join("project.json");
        let data_path = dir.join("data.csv");
        std::fs::write(&data_path, "x;y\n1;2\n3;4\n").unwrap();
        let project = Project::new("demo", "data.csv", demo_spec());
        project.save(&project_path).unwrap();

        let snapshot = RecoverySnapshot::new(project.clone(), Some(&project_path), Some(&dir));
        let path = snapshot.write(&config).unwrap();
        assert!(path.is_file());
        assert_eq!(path, snapshot.path_in(&config));
        // The authored project file is untouched by writing a draft.
        let on_disk: Project =
            serde_json::from_str(&std::fs::read_to_string(&project_path).unwrap()).unwrap();
        assert_eq!(on_disk.name, "demo");

        let entries = scan(&config);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, path);
        assert_eq!(entries[0].snapshot.project.name, "demo");
        assert_eq!(
            entries[0].snapshot.source_path.as_deref(),
            Some(project_path.to_string_lossy().as_ref())
        );
        let (recovered, dataset) = entries[0].snapshot.load_project_dataset().unwrap();
        assert_eq!(recovered.name, "demo");
        assert_eq!(dataset.n_obs(), 2);
        assert_eq!(dataset.n_vars(), 2);

        // Overwriting the draft is atomic and leaves no temp file behind.
        let mut updated = project.clone();
        updated.name = "updated".into();
        let second = RecoverySnapshot::new(updated, Some(&project_path), Some(&dir));
        second.write(&config).unwrap();
        let entries = scan(&config);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].snapshot.project.name, "updated");
        let leftovers = std::fs::read_dir(recovery_dir(&config))
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .ends_with(".sembery_tmp")
            })
            .count();
        assert_eq!(leftovers, 0);

        remove_snapshot(&path);
        assert!(scan(&config).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scan_orders_newest_first_and_ignores_broken_files() {
        let dir = temp_dir("order");
        let config = dir.join("config");
        std::fs::create_dir_all(recovery_dir(&config)).unwrap();
        std::fs::write(recovery_dir(&config).join("broken.json"), "{nope").unwrap();
        for (name, stamp) in [("old", 10u64), ("new", 50), ("mid", 30)] {
            let project = Project::new(name, "data.csv", demo_spec());
            let snapshot = RecoverySnapshot {
                version: SNAPSHOT_VERSION,
                source_path: Some(format!("C:/fake/{name}.json")),
                project_dir: Some("C:/fake".into()),
                saved_at_unix: stamp,
                project,
            };
            snapshot.write(&config).unwrap();
        }
        let entries = scan(&config);
        let names: Vec<&str> = entries
            .iter()
            .map(|entry| entry.snapshot.project.name.as_str())
            .collect();
        assert_eq!(names, vec!["new", "mid", "old"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unsaved_projects_get_their_own_stable_key() {
        let a = Project::new("import", "C:/data/a.csv", demo_spec());
        let b = Project::new("import", "C:/data/b.csv", demo_spec());
        let dir = Path::new("C:/data");
        assert_eq!(
            snapshot_key(None, &a, Some(dir)),
            snapshot_key(None, &a, Some(dir))
        );
        assert_ne!(
            snapshot_key(None, &a, Some(dir)),
            snapshot_key(None, &b, Some(dir))
        );
        assert!(snapshot_key(None, &a, Some(dir)).starts_with("u-"));
        assert!(snapshot_key(Some(Path::new("C:/p.json")), &a, Some(dir)).starts_with("p-"));
    }

    #[test]
    fn recovery_snapshot_parser_never_panics_on_damaged_json() {
        let project = Project::new("demo", "data.csv", demo_spec());
        let snapshot = RecoverySnapshot::new(project, None, Some(Path::new("C:/data")));
        let seed = serde_json::to_vec(&snapshot).unwrap();
        pls_testkit::hostile::hammer("recovery snapshot", &seed, 400, |data| {
            let _ = serde_json::from_slice::<RecoverySnapshot>(data);
        });
    }

    #[test]
    fn cancellable_recovery_scan_and_dataset_load_match_legacy_and_propagate_cancel() {
        let dir = temp_dir("cancel");
        let config = dir.join("config");
        let project_path = dir.join("project.json");
        let data_path = dir.join("data.csv");
        std::fs::write(&data_path, "x;y\n1;2\n3;4\n").unwrap();
        let project = Project::new("demo", "data.csv", demo_spec());
        project.save(&project_path).unwrap();
        let snapshot = RecoverySnapshot::new(project, Some(&project_path), Some(&dir));
        let path = snapshot.write(&config).unwrap();

        let legacy_entries = scan(&config);
        let active = AtomicBool::new(false);
        let entries = scan_with_cancel(&config, Some(&active)).unwrap();
        assert_eq!(entries.len(), legacy_entries.len());
        assert_eq!(entries[0].path, path);
        assert_eq!(entries[0].snapshot.project.name, "demo");

        let (legacy_project, legacy_dataset) = snapshot.load_project_dataset().unwrap();
        let (loaded_project, dataset) = snapshot
            .load_project_dataset_with_cancel(Some(&active))
            .unwrap();
        assert_eq!(loaded_project.name, legacy_project.name);
        assert_eq!(dataset.columns, legacy_dataset.columns);
        assert_eq!(dataset.rows, legacy_dataset.rows);

        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            scan_with_cancel(&config, Some(&cancelled)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            read_snapshot_with_cancel(&path, Some(&cancelled)),
            Err(PlsError::Cancelled)
        ));
        let error = snapshot
            .load_project_dataset_with_cancel(Some(&cancelled))
            .unwrap_err();
        assert!(error.contains("calculation cancelled"), "{error}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
