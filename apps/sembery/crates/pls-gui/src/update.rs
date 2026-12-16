//! Update check against the project's public GitHub Releases page.
//!
//! The check is a small background HTTPS request using the system `curl`
//! (no extra TLS dependency, no telemetry). Failures are silent for automatic
//! checks and shown with a retry hint for manual checks.

use std::process::Command;
use std::sync::{Arc, Mutex};

const RELEASES_API: &str = "https://api.github.com/repos/berliandro/Sembery/releases/latest";
const RELEASES_PAGE: &str = "https://github.com/berliandro/Sembery/releases/latest";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateInfo {
    pub version: String,
    pub url: String,
    pub published_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum UpdateState {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(UpdateInfo),
    Failed(String),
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

pub fn parse_release_json(body: &str) -> Result<UpdateInfo, String> {
    let value: serde_json::Value = serde_json::from_str(body)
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
    Ok(UpdateInfo {
        version,
        url,
        published_at,
    })
}

fn fetch_latest_release() -> Result<String, String> {
    let mut command = Command::new("curl");
    command.args([
        "-fsSL",
        "--connect-timeout",
        "5",
        "--max-time",
        "10",
        "-A",
        "Sembery-UpdateCheck",
        "-H",
        "Accept: application/vnd.github+json",
        RELEASES_API,
    ]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command
        .output()
        .map_err(|error| format!("Could not start the update check: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "GitHub could not be reached (curl exit code {}).",
            output
                .status
                .code()
                .map(|code| code.to_string())
                .unwrap_or_else(|| "?".into())
        ));
    }
    String::from_utf8(output.stdout).map_err(|_| "Update response was not valid UTF-8.".to_string())
}

/// Runs the blocking check (network); call from a background thread.
pub fn check_blocking(current: &str) -> Result<Option<UpdateInfo>, String> {
    let body = fetch_latest_release()?;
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

#[cfg(test)]
mod tests {
    use super::*;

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
            "tag_name": "v1.3.0",
            "html_url": "https://github.com/berliandro/Sembery/releases/tag/v1.3.0",
            "published_at": "2026-12-20T00:00:00Z"
        }"#;
        let info = parse_release_json(body).unwrap();
        assert_eq!(info.version, "1.3.0");
        assert!(info.url.ends_with("v1.3.0"));
        assert_eq!(info.published_at.as_deref(), Some("2026-12-20T00:00:00Z"));
        assert!(parse_release_json("{}").is_err());
        assert!(parse_release_json("not json").is_err());
    }
}
