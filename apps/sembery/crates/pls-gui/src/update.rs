//! Update check, verified staging and one-click self-updater against the
//! project's public GitHub Releases page.
//!
//! Checking uses the system `curl` (no extra TLS dependency, no telemetry).
//! Updates are downloaded from the release assets, verified against
//! `SHA256SUMS.txt`, extracted safely and swapped into the writable app folder
//! by a small helper copy of the executable after the app exits. Installers put
//! the app under `%LOCALAPPDATA%\\Programs\\Sembery`, so no elevation (UAC) is
//! needed.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;

const RELEASES_API: &str = "https://api.github.com/repos/berliandro/Sembery/releases/latest";
const RELEASES_PAGE: &str = "https://github.com/berliandro/Sembery/releases/latest";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateInfo {
    pub version: String,
    pub url: String,
    pub published_at: Option<String>,
    pub asset_name: Option<String>,
    pub zip_url: Option<String>,
    pub sums_url: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum UpdateState {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(UpdateInfo),
    Downloading(String),
    Verifying(String),
    Ready(UpdateInfo, PathBuf),
    Applying(String),
    Failed(String),
}

impl UpdateState {
    pub fn is_busy(&self) -> bool {
        matches!(
            self,
            UpdateState::Checking
                | UpdateState::Downloading(_)
                | UpdateState::Verifying(_)
                | UpdateState::Applying(_)
        )
    }
}

/// Parses `v1.2.0` / `1.2.0` into numeric components (pre-release suffixes ignored).
pub fn parse_version(text: &str) -> Vec<u64> {
    let trimmed = text.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+', ' ']).next().unwrap_or_default();
    core.split('.')
        .map(|part| {
            part.trim()
                .chars()
                .take_while(|ch| ch.is_ascii_digit())
                .collect::<String>()
                .parse::<u64>()
                .unwrap_or(0)
        })
        .collect()
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let mut latest_parts = parse_version(latest);
    let mut current_parts = parse_version(current);
    let length = latest_parts.len().max(current_parts.len());
    latest_parts.resize(length, 0);
    current_parts.resize(length, 0);
    latest_parts > current_parts
}

fn find_asset_url(value: &Value, predicate: impl Fn(&str) -> bool) -> Option<(String, String)> {
    value.get("assets")?.as_array()?.iter().find_map(|asset| {
        let name = asset.get("name")?.as_str()?;
        if !predicate(name) {
            return None;
        }
        let url = asset.get("browser_download_url")?.as_str()?;
        Some((name.to_string(), url.to_string()))
    })
}

pub fn parse_release_json(body: &str) -> Result<UpdateInfo, String> {
    let value: Value = serde_json::from_str(body)
        .map_err(|error| format!("Unexpected update response: {error}"))?;
    let tag = value
        .get("tag_name")
        .and_then(|entry| entry.as_str())
        .filter(|tag| !tag.trim().is_empty())
        .ok_or_else(|| "Update response did not include a release tag.".to_string())?;
    let version = tag.trim().trim_start_matches(['v', 'V']).to_string();
    let url = value
        .get("html_url")
        .and_then(|entry| entry.as_str())
        .unwrap_or(RELEASES_PAGE)
        .to_string();
    let published_at = value
        .get("published_at")
        .and_then(|entry| entry.as_str())
        .map(ToString::to_string);
    let (asset_name, zip_url) = find_asset_url(&value, |name| {
        name.starts_with("sembery-")
            && name.ends_with("-windows-x86_64.zip")
            && name.len() > "sembery--windows-x86_64.zip".len()
    })
    .map(|(name, url)| (Some(name), Some(url)))
    .unwrap_or((None, None));
    let sums_url = find_asset_url(&value, |name| name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        .map(|(_, url)| url);
    Ok(UpdateInfo {
        version,
        url,
        published_at,
        asset_name,
        zip_url,
        sums_url,
    })
}

fn curl_base() -> Command {
    let mut command = Command::new("curl");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn curl_stdout(url: &str, max_time_secs: u64) -> Result<String, String> {
    let mut command = curl_base();
    command.args([
        "-fsSL",
        "--connect-timeout",
        "8",
        "--max-time",
        &max_time_secs.to_string(),
        "-A",
        "Sembery-Updater",
        "-H",
        "Accept: application/vnd.github+json",
        url,
    ]);
    let output = command
        .output()
        .map_err(|error| format!("Could not start curl: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "Request failed (curl exit code {}).",
            output
                .status
                .code()
                .map(|code| code.to_string())
                .unwrap_or_else(|| "?".into())
        ));
    }
    String::from_utf8(output.stdout).map_err(|_| "Server response was not valid UTF-8.".to_string())
}

fn curl_to_file(url: &str, path: &Path, max_time_secs: u64) -> Result<(), String> {
    let mut command = curl_base();
    command.args([
        "-fsSL",
        "--retry",
        "2",
        "--connect-timeout",
        "10",
        "--max-time",
        &max_time_secs.to_string(),
        "-A",
        "Sembery-Updater",
        "-o",
        &path.display().to_string(),
        url,
    ]);
    let output = command
        .output()
        .map_err(|error| format!("Could not start curl: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "Download failed (curl exit code {}): {}",
            output
                .status
                .code()
                .map(|code| code.to_string())
                .unwrap_or_else(|| "?".into()),
            stderr.trim()
        ));
    }
    Ok(())
}

/// Runs the blocking update check (network); call from a background thread.
pub fn check_blocking(current: &str) -> Result<Option<UpdateInfo>, String> {
    let body = curl_stdout(RELEASES_API, 15)
        .map_err(|error| format!("GitHub could not be reached: {error}"))?;
    let info = parse_release_json(&body)?;
    if is_newer(&info.version, current) {
        Ok(Some(info))
    } else {
        Ok(None)
    }
}

/// Spawns a background update check and writes the result into `slot`.
pub fn check_async(current: &str, slot: Arc<Mutex<UpdateState>>) {
    if let Ok(mut guard) = slot.lock() {
        if guard.is_busy() {
            return;
        }
        *guard = UpdateState::Checking;
    }
    let current = current.to_string();
    std::thread::spawn(move || {
        let state = match check_blocking(&current) {
            Ok(Some(info)) => UpdateState::Available(info),
            Ok(None) => UpdateState::UpToDate,
            Err(error) => UpdateState::Failed(error),
        };
        if let Ok(mut guard) = slot.lock() {
            *guard = state;
        }
    });
}

pub fn updates_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        PathBuf::from(local).join("Sembery").join("updates")
    } else {
        std::env::temp_dir().join("Sembery").join("updates")
    }
}

fn safe_version(version: &str) -> String {
    let cleaned: String = version
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_'))
        .collect();
    if cleaned.is_empty() {
        "latest".into()
    } else {
        cleaned
    }
}

// --- SHA-256 (pure Rust, no extra dependency) ------------------------------

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256_hex(data: &[u8]) -> String {
    let mut hash: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in padded.chunks_exact(64) {
        let mut words = [0u32; 64];
        for (index, word) in words.iter_mut().take(16).enumerate() {
            let start = index * 4;
            *word = u32::from_be_bytes([
                chunk[start],
                chunk[start + 1],
                chunk[start + 2],
                chunk[start + 3],
            ]);
        }
        for index in 16..64 {
            let s0 = words[index - 15].rotate_right(7)
                ^ words[index - 15].rotate_right(18)
                ^ (words[index - 15] >> 3);
            let s1 = words[index - 2].rotate_right(17)
                ^ words[index - 2].rotate_right(19)
                ^ (words[index - 2] >> 10);
            words[index] = words[index - 16]
                .wrapping_add(s0)
                .wrapping_add(words[index - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = hash;
        for index in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[index])
                .wrapping_add(words[index]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        let deltas = [a, b, c, d, e, f, g, h];
        for (slot, delta) in hash.iter_mut().zip(deltas) {
            *slot = slot.wrapping_add(delta);
        }
    }
    hash.iter().map(|word| format!("{word:08x}")).collect()
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file =
        File::open(path).map_err(|error| format!("Could not open {}: {error}", path.display()))?;
    let mut data = Vec::new();
    file.read_to_end(&mut data)
        .map_err(|error| format!("Could not read {}: {error}", path.display()))?;
    Ok(sha256_hex(&data))
}

/// Parses a `SHA256SUMS.txt` style file and returns the lower-case hash for `file_name`.
pub fn parse_sums_for(text: &str, file_name: &str) -> Option<String> {
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        if hash.len() != 64 || !hash.chars().all(|ch| ch.is_ascii_hexdigit()) {
            continue;
        }
        let Some(name) = parts.next() else {
            continue;
        };
        let name = name.trim_start_matches('*');
        if name.eq_ignore_ascii_case(file_name) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn extract_zip(zip_path: &Path, destination: &Path) -> Result<(), String> {
    let file =
        File::open(zip_path).map_err(|error| format!("Could not open update archive: {error}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|error| format!("Update archive is not a valid zip file: {error}"))?;
    let mut total_written: u64 = 0;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("Could not read zip entry: {error}"))?;
        let Some(enclosed) = entry.enclosed_name() else {
            return Err("Update archive contains an unsafe path.".into());
        };
        let relative: PathBuf = enclosed.to_path_buf();
        if relative.as_os_str().is_empty()
            || relative
                .components()
                .any(|component| !matches!(component, Component::Normal(_)))
        {
            return Err("Update archive contains an unsafe path.".into());
        }
        let output_path = destination.join(&relative);
        if entry.is_dir() {
            fs::create_dir_all(&output_path)
                .map_err(|error| format!("Could not create update folder: {error}"))?;
            continue;
        }
        total_written = total_written.saturating_add(entry.size());
        if total_written > 350 * 1024 * 1024 {
            return Err("Update archive is larger than expected.".into());
        }
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not create update folder: {error}"))?;
        }
        let mut output = File::create(&output_path)
            .map_err(|error| format!("Could not write extracted file: {error}"))?;
        std::io::copy(&mut entry, &mut output)
            .map_err(|error| format!("Could not extract update file: {error}"))?;
    }
    Ok(())
}

fn verify_and_extract_into(
    zip_path: &Path,
    sums_text: &str,
    asset_name: &str,
    staging_dir: &Path,
) -> Result<PathBuf, String> {
    let expected = parse_sums_for(sums_text, asset_name)
        .ok_or_else(|| format!("SHA256SUMS.txt does not list {asset_name}."))?;
    let actual = sha256_file(zip_path)?;
    if !actual.eq_ignore_ascii_case(&expected) {
        let _ = fs::remove_file(zip_path);
        return Err(format!(
            "SHA-256 checksum mismatch for {asset_name} (expected {expected}, got {actual}). Update aborted."
        ));
    }
    let app_dir = staging_dir.join("app");
    if app_dir.exists() {
        fs::remove_dir_all(&app_dir)
            .map_err(|error| format!("Could not reset update folder: {error}"))?;
    }
    fs::create_dir_all(&app_dir)
        .map_err(|error| format!("Could not create update folder: {error}"))?;
    extract_zip(zip_path, &app_dir)?;
    for required in ["sembery-gui.exe", "sembery.exe"] {
        if !app_dir.join(required).is_file() {
            return Err(format!("Update archive is missing {required}."));
        }
    }
    Ok(app_dir)
}

fn stage_update(
    info: &UpdateInfo,
    progress: &mut dyn FnMut(UpdateState),
) -> Result<PathBuf, String> {
    stage_update_into(info, &updates_dir(), progress)
}

fn stage_update_into(
    info: &UpdateInfo,
    root: &Path,
    progress: &mut dyn FnMut(UpdateState),
) -> Result<PathBuf, String> {
    let Some(asset_name) = info.asset_name.clone() else {
        return Err("The latest release does not include the Windows zip asset.".into());
    };
    let Some(zip_url) = info.zip_url.clone() else {
        return Err("The latest release does not include a Windows zip download URL.".into());
    };
    let Some(sums_url) = info.sums_url.clone() else {
        return Err("The latest release does not include SHA256SUMS.txt.".into());
    };
    let staging_dir = root.join(format!("v{}", safe_version(&info.version)));
    if staging_dir.exists() {
        fs::remove_dir_all(&staging_dir)
            .map_err(|error| format!("Could not clean old update files: {error}"))?;
    }
    fs::create_dir_all(&staging_dir)
        .map_err(|error| format!("Could not create update folder: {error}"))?;
    progress(UpdateState::Downloading(info.version.clone()));
    let sums_text = curl_stdout(&sums_url, 20)
        .map_err(|error| format!("Could not download SHA256SUMS.txt: {error}"))?;
    let zip_path = staging_dir.join("update.zip");
    curl_to_file(&zip_url, &zip_path, 300)
        .map_err(|error| format!("Could not download the update: {error}"))?;
    progress(UpdateState::Verifying(info.version.clone()));
    let result = verify_and_extract_into(&zip_path, &sums_text, &asset_name, &staging_dir);
    let _ = fs::remove_file(&zip_path);
    match result {
        Ok(app_dir) => {
            crate::diagnostics::log(
                "update",
                &format!(
                    "staged v{} at {} (SHA-256 verified against {asset_name})",
                    info.version,
                    app_dir.display()
                ),
            );
            Ok(app_dir)
        }
        Err(error) => {
            let _ = fs::remove_dir_all(&staging_dir);
            crate::diagnostics::log("update", &format!("staging failed: {error}"));
            Err(error)
        }
    }
}

/// Downloads, verifies and extracts an update in a background thread, keeping
/// `slot` updated with Downloading / Verifying / Ready / Failed states.
pub fn stage_async(info: UpdateInfo, slot: Arc<Mutex<UpdateState>>) {
    if let Ok(guard) = slot.lock() {
        if guard.is_busy() {
            return;
        }
    }
    let version = info.version.clone();
    let slot_for_progress = Arc::clone(&slot);
    std::thread::spawn(move || {
        let mut progress = |state: UpdateState| {
            if let Ok(mut guard) = slot_for_progress.lock() {
                // Only move through download/verify progress states here.
                if matches!(
                    state,
                    UpdateState::Downloading(_) | UpdateState::Verifying(_)
                ) {
                    *guard = state;
                }
            }
            crate::diagnostics::log("update", &format!("staging v{version}"));
        };
        let result = stage_update(&info, &mut progress);
        if let Ok(mut guard) = slot.lock() {
            *guard = match result {
                Ok(staged_dir) => UpdateState::Ready(info, staged_dir),
                Err(error) => UpdateState::Failed(error),
            };
        }
    });
}

// --- Helper process: wait for the app to exit, swap files, relaunch --------

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|argument| argument == flag)
        .and_then(|index| args.get(index + 1))
        .cloned()
}

#[cfg(target_os = "windows")]
fn wait_for_pid(pid: u32) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(desired_access: u32, inherit_handle: i32, process_id: u32) -> isize;
        fn WaitForSingleObject(handle: isize, milliseconds: u32) -> u32;
        fn CloseHandle(handle: isize) -> i32;
    }
    const SYNCHRONIZE: u32 = 0x0010_0000;
    unsafe {
        let handle = OpenProcess(SYNCHRONIZE, 0, pid);
        if handle != 0 {
            WaitForSingleObject(handle, 30_000);
            CloseHandle(handle);
        }
    }
    std::thread::sleep(Duration::from_millis(300));
}

#[cfg(not(target_os = "windows"))]
fn wait_for_pid(_pid: u32) {
    std::thread::sleep(Duration::from_millis(1200));
}

#[cfg(target_os = "windows")]
fn show_error_message(message: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, flags: u32) -> i32;
    }
    let body: Vec<u16> = format!(
        "Sembery could not finish updating:\n\n{message}\n\nYour previous version was kept if the file swap had not completed."
    )
    .encode_utf16()
    .chain(std::iter::once(0))
    .collect();
    let caption: Vec<u16> = "Sembery update"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        MessageBoxW(0, body.as_ptr(), caption.as_ptr(), 0x10);
    }
}

#[cfg(not(target_os = "windows"))]
fn show_error_message(message: &str) {
    eprintln!("Sembery update failed: {message}");
}

fn collect_relative_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    fn walk(root: &Path, current: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
        let entries = fs::read_dir(current)
            .map_err(|error| format!("Could not read {}: {error}", current.display()))?;
        for entry in entries {
            let entry = entry.map_err(|error| format!("Could not read update files: {error}"))?;
            let path = entry.path();
            let file_type = entry
                .file_type()
                .map_err(|error| format!("Could not inspect update files: {error}"))?;
            if file_type.is_dir() {
                walk(root, &path, out)?;
            } else if file_type.is_file() {
                let relative = path
                    .strip_prefix(root)
                    .map_err(|_| "Invalid staged path.".to_string())?
                    .to_path_buf();
                if relative
                    .components()
                    .any(|component| !matches!(component, Component::Normal(_)))
                {
                    return Err("Staged update contains an unsafe path.".into());
                }
                out.push(relative);
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(root, root, &mut files)?;
    files.sort();
    Ok(files)
}

fn swap_staged_files_with_backup(
    staged_dir: &Path,
    target_dir: &Path,
    backup_dir: &Path,
) -> Result<(), String> {
    let files = collect_relative_files(staged_dir)?;
    if !files
        .iter()
        .any(|path| path == Path::new("sembery-gui.exe"))
    {
        return Err("Staged update does not contain sembery-gui.exe.".into());
    }
    if backup_dir.exists() {
        let _ = fs::remove_dir_all(backup_dir);
    }
    fs::create_dir_all(backup_dir)
        .map_err(|error| format!("Could not create backup folder: {error}"))?;
    let mut existed: HashMap<PathBuf, bool> = HashMap::new();
    for relative in &files {
        let destination = target_dir.join(relative);
        let present = destination.is_file();
        existed.insert(relative.clone(), present);
        if present {
            let backup = backup_dir.join(relative);
            if let Some(parent) = backup.parent() {
                fs::create_dir_all(parent)
                    .map_err(|error| format!("Could not create backup folder: {error}"))?;
            }
            fs::copy(&destination, &backup)
                .map_err(|error| format!("Could not back up {}: {error}", destination.display()))?;
        }
    }
    let mut replaced: Vec<PathBuf> = Vec::new();
    let rollback = |replaced: &[PathBuf], existed: &HashMap<PathBuf, bool>| {
        for relative in replaced.iter().rev() {
            let destination = target_dir.join(relative);
            if existed.get(relative).copied().unwrap_or(false) {
                let backup = backup_dir.join(relative);
                let _ = fs::copy(&backup, &destination);
            } else {
                let _ = fs::remove_file(&destination);
            }
        }
    };
    for relative in &files {
        let source = staged_dir.join(relative);
        let destination = target_dir.join(relative);
        if let Some(parent) = destination.parent() {
            if let Err(error) = fs::create_dir_all(parent) {
                rollback(&replaced, &existed);
                return Err(format!("Could not create {}: {error}", parent.display()));
            }
        }
        let file_name = destination
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("file");
        let temp = destination.with_file_name(format!(".{file_name}.sembery-new"));
        let _ = fs::remove_file(&temp);
        if let Err(error) = fs::copy(&source, &temp) {
            rollback(&replaced, &existed);
            return Err(format!(
                "Could not stage {}: {error}",
                destination.display()
            ));
        }
        let mut last_error = None;
        let mut moved = false;
        for _ in 0..25 {
            match fs::rename(&temp, &destination) {
                Ok(()) => {
                    moved = true;
                    break;
                }
                Err(error) => {
                    last_error = Some(error);
                    std::thread::sleep(Duration::from_millis(120));
                }
            }
        }
        if !moved {
            let _ = fs::remove_file(&temp);
            rollback(&replaced, &existed);
            return Err(format!(
                "Could not replace {}: {}",
                destination.display(),
                last_error
                    .map(|error| error.to_string())
                    .unwrap_or_else(|| "unknown error".into())
            ));
        }
        replaced.push(relative.clone());
    }
    let _ = fs::remove_dir_all(backup_dir);
    Ok(())
}

#[cfg(test)]
fn swap_staged_files_for_test(
    staged_dir: &Path,
    target_dir: &Path,
    backup_dir: &Path,
) -> Result<(), String> {
    swap_staged_files_with_backup(staged_dir, target_dir, backup_dir)
}

/// Spawns a helper copy of the current executable that waits for this process
/// to exit, swaps the verified staged files into the app folder, and relaunches
/// the new version (optionally reopening `project`).
pub fn spawn_apply_helper(
    staged_dir: &Path,
    version: &str,
    project: Option<&Path>,
) -> Result<(), String> {
    if !staged_dir.join("sembery-gui.exe").is_file() {
        return Err("The staged update is incomplete. Run Check now again.".into());
    }
    let current = std::env::current_exe()
        .map_err(|error| format!("Could not locate the running executable: {error}"))?;
    let target_dir = current
        .parent()
        .ok_or_else(|| "Could not determine the install folder.".to_string())?
        .to_path_buf();
    // Fail early (before closing the app) if the app folder is not writable.
    let probe = target_dir.join(format!(".sembery-update-probe-{}", std::process::id()));
    match fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&probe)
    {
        Ok(file) => {
            drop(file);
            let _ = fs::remove_file(&probe);
        }
        Err(error) => {
            return Err(format!(
                "Sembery cannot write to its install folder ({}). Install Sembery with the per-user installer (no admin needed) or move it to a writable folder. Details: {error}",
                target_dir.display()
            ));
        }
    }
    let helper_dir = updates_dir();
    fs::create_dir_all(&helper_dir)
        .map_err(|error| format!("Could not prepare the updater folder: {error}"))?;
    let helper_path = helper_dir.join("sembery-updater.exe");
    let _ = fs::remove_file(&helper_path);
    fs::copy(&current, &helper_path)
        .map_err(|error| format!("Could not prepare the update helper: {error}"))?;
    let absolute_project =
        project.map(|path| fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()));
    let mut command = Command::new(&helper_path);
    command
        .arg("--apply-update")
        .arg("--staged")
        .arg(staged_dir)
        .arg("--target")
        .arg(&target_dir)
        .arg("--pid")
        .arg(std::process::id().to_string())
        .arg("--version")
        .arg(version);
    if let Some(project) = absolute_project {
        command.arg("--project").arg(project);
    }
    command.current_dir(&target_dir);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
        .spawn()
        .map_err(|error| format!("Could not start the update helper: {error}"))?;
    crate::diagnostics::log(
        "update",
        &format!(
            "update helper launched for v{version}: staged {} -> {}",
            staged_dir.display(),
            target_dir.display()
        ),
    );
    Ok(())
}

/// Entry point for the copied helper process (`--apply-update`).
pub fn run_apply_update_cli(args: &[String]) -> i32 {
    let staged = arg_value(args, "--staged").map(PathBuf::from);
    let target = arg_value(args, "--target").map(PathBuf::from);
    let pid = arg_value(args, "--pid").and_then(|value| value.parse::<u32>().ok());
    let version = arg_value(args, "--version").unwrap_or_else(|| "update".into());
    let project = arg_value(args, "--project").map(PathBuf::from);
    crate::diagnostics::log("update", &format!("helper started for v{version}"));
    let result = (|| -> Result<(), String> {
        let staged = staged.ok_or_else(|| "Missing --staged path.".to_string())?;
        let target = target.ok_or_else(|| "Missing --target path.".to_string())?;
        let pid = pid.ok_or_else(|| "Missing --pid value.".to_string())?;
        wait_for_pid(pid);
        let backup = updates_dir().join(format!("backup-{pid}"));
        swap_staged_files_with_backup(&staged, &target, &backup)?;
        let _ = fs::remove_dir_all(&staged);
        let new_exe = target.join("sembery-gui.exe");
        let mut command = Command::new(&new_exe);
        if let Some(project) = project {
            command.arg("--project").arg(project);
        }
        command.current_dir(&target);
        command.spawn().map_err(|error| {
            format!("Files were updated but Sembery could not relaunch: {error}")
        })?;
        crate::diagnostics::log(
            "update",
            &format!(
                "update to v{version} applied in {} and relaunched",
                target.display()
            ),
        );
        Ok(())
    })();
    match result {
        Ok(()) => 0,
        Err(error) => {
            crate::diagnostics::log("update", &format!("helper failed: {error}"));
            show_error_message(&error);
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sembery-update-test-{}-{}-{}",
            name,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn version_comparison() {
        assert!(is_newer("v1.2.0", "1.1.0"));
        assert!(is_newer("1.10.0", "1.9.9"));
        assert!(!is_newer("v1.2.0", "1.2.0"));
        assert!(!is_newer("1.1.0", "1.2.0"));
        assert!(is_newer("v2", "1.99.99"));
        assert!(!is_newer("garbage", "1.0.0"));
        assert_eq!(parse_version("v1.2.3-beta.1"), vec![1, 2, 3]);
    }

    #[test]
    fn release_json_parsing() {
        let body = r#"{
            "tag_name": "v1.4.0",
            "html_url": "https://github.com/berliandro/Sembery/releases/tag/v1.4.0",
            "published_at": "2026-12-20T00:00:00Z",
            "assets": [
                {"name": "sembery-v1.4.0-windows-x86_64.zip", "browser_download_url": "https://example.test/sembery.zip"},
                {"name": "SHA256SUMS.txt", "browser_download_url": "https://example.test/SHA256SUMS.txt"},
                {"name": "sembery-v1.4.0-windows-x86_64-setup.exe", "browser_download_url": "https://example.test/setup.exe"}
            ]
        }"#;
        let info = parse_release_json(body).unwrap();
        assert_eq!(info.version, "1.4.0");
        assert!(info.url.ends_with("v1.4.0"));
        assert_eq!(info.published_at.as_deref(), Some("2026-12-20T00:00:00Z"));
        assert_eq!(
            info.asset_name.as_deref(),
            Some("sembery-v1.4.0-windows-x86_64.zip")
        );
        assert_eq!(
            info.zip_url.as_deref(),
            Some("https://example.test/sembery.zip")
        );
        assert_eq!(
            info.sums_url.as_deref(),
            Some("https://example.test/SHA256SUMS.txt")
        );
        assert!(parse_release_json("{}").is_err());
        assert!(parse_release_json("not json").is_err());
    }

    #[test]
    fn sha256_matches_known_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn sums_parser_reads_expected_asset() {
        let sums = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  sembery-v1.4.0-windows-x86_64.zip\nbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb *SHA256SUMS.txt\n";
        assert_eq!(
            parse_sums_for(sums, "sembery-v1.4.0-windows-x86_64.zip").as_deref(),
            Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        );
        assert_eq!(parse_sums_for(sums, "missing.zip"), None);
    }

    #[test]
    fn verified_zip_is_extracted_and_bad_hash_is_rejected() {
        let root = temp_test_dir("verify");
        let zip_path = root.join("update.zip");
        {
            let file = File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            writer.start_file("sembery.exe", options).unwrap();
            writer.write_all(b"cli-binary").unwrap();
            writer.start_file("sembery-gui.exe", options).unwrap();
            writer.write_all(b"gui-binary").unwrap();
            writer
                .start_file("examples/corporate_reputation/project.json", options)
                .unwrap();
            writer.write_all(b"{}").unwrap();
            writer.finish().unwrap();
        }
        let hash = sha256_file(&zip_path).unwrap();
        let asset = "sembery-v9.9.9-windows-x86_64.zip";
        let sums = format!("{hash}  {asset}\n");
        let staging = root.join("staging");
        fs::create_dir_all(&staging).unwrap();
        let app_dir =
            verify_and_extract_into(&zip_path, &sums, asset, &staging).expect("valid zip");
        assert_eq!(
            fs::read(app_dir.join("sembery-gui.exe")).unwrap(),
            b"gui-binary"
        );
        assert_eq!(
            fs::read(app_dir.join("examples/corporate_reputation/project.json")).unwrap(),
            b"{}"
        );
        // Now corrupt the sums; the archive must be rejected and deleted.
        let bad_sums = format!("{}  {asset}\n", "0".repeat(64));
        let zip_copy = root.join("bad.zip");
        fs::copy(&zip_path, &zip_copy).unwrap();
        let error = verify_and_extract_into(&zip_copy, &bad_sums, asset, &staging)
            .expect_err("bad hash must fail");
        assert!(error.contains("checksum mismatch"));
        assert!(!zip_copy.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn stage_update_downloads_verifies_and_extracts_from_local_urls() {
        let root = temp_test_dir("stage");
        let zip_path = root.join("sembery-v9.9.9-windows-x86_64.zip");
        {
            let file = File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            writer.start_file("sembery.exe", options).unwrap();
            writer.write_all(b"cli").unwrap();
            writer.start_file("sembery-gui.exe", options).unwrap();
            writer.write_all(b"gui").unwrap();
            writer.finish().unwrap();
        }
        let hash = sha256_file(&zip_path).unwrap();
        let asset = "sembery-v9.9.9-windows-x86_64.zip";
        let sums_path = root.join("SHA256SUMS.txt");
        fs::write(&sums_path, format!("{hash}  {asset}\n")).unwrap();
        let file_url =
            |path: &Path| format!("file:///{}", path.display().to_string().replace('\\', "/"));
        let info = UpdateInfo {
            version: "9.9.9".into(),
            url: "https://example.test/release".into(),
            published_at: None,
            asset_name: Some(asset.into()),
            zip_url: Some(file_url(&zip_path)),
            sums_url: Some(file_url(&sums_path)),
        };
        let updates_root = root.join("updates");
        let mut states = Vec::new();
        let mut progress = |state: UpdateState| states.push(state);
        let app_dir = stage_update_into(&info, &updates_root, &mut progress).expect("staged");
        assert!(matches!(states.first(), Some(UpdateState::Downloading(_))));
        assert!(matches!(states.last(), Some(UpdateState::Verifying(_))));
        assert_eq!(fs::read(app_dir.join("sembery-gui.exe")).unwrap(), b"gui");
        assert_eq!(fs::read(app_dir.join("sembery.exe")).unwrap(), b"cli");
        assert!(!updates_root.join("v9.9.9").join("update.zip").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn staged_files_replace_target_and_leave_no_temp_files() {
        let root = temp_test_dir("swap");
        let staged = root.join("staged");
        let target = root.join("target");
        let backup = root.join("backup");
        fs::create_dir_all(staged.join("examples")).unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::write(staged.join("sembery.exe"), b"new-cli").unwrap();
        fs::write(staged.join("sembery-gui.exe"), b"new-gui").unwrap();
        fs::write(staged.join("examples/readme.txt"), b"new-example").unwrap();
        fs::write(target.join("sembery.exe"), b"old-cli").unwrap();
        fs::write(target.join("sembery-gui.exe"), b"old-gui").unwrap();
        fs::write(target.join("user-note.txt"), b"keep-me").unwrap();
        swap_staged_files_for_test(&staged, &target, &backup).unwrap();
        assert_eq!(fs::read(target.join("sembery.exe")).unwrap(), b"new-cli");
        assert_eq!(
            fs::read(target.join("sembery-gui.exe")).unwrap(),
            b"new-gui"
        );
        assert_eq!(
            fs::read(target.join("examples/readme.txt")).unwrap(),
            b"new-example"
        );
        assert_eq!(fs::read(target.join("user-note.txt")).unwrap(), b"keep-me");
        assert!(!target.join(".sembery-gui.exe.sembery-new").exists());
        assert!(!backup.exists());
        let _ = fs::remove_dir_all(&root);
    }
}
