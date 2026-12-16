//! Local diagnostics: rotating log file, panic hook/crash flag and helpers to
//! open config/log files. Nothing is ever uploaded; everything stays in
//! `%APPDATA%\\Sembery\\logs`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::prefs::Preferences;

const MAX_LOG_BYTES: u64 = 512 * 1024;

pub fn log_path() -> PathBuf {
    Preferences::logs_dir().join("sembery.log")
}

fn crash_flag_path() -> PathBuf {
    Preferences::config_dir().join("crash.flag")
}

/// Formats Unix seconds as `YYYY-MM-DD HH:MM:SSZ` (UTC, civil-from-days).
pub fn format_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (hour, minute, second) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // Howard Hinnant's civil_from_days algorithm.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}Z")
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// Appends a line to the local log, rotating when it grows past 512 KiB.
pub fn log(category: &str, message: &str) {
    let path = log_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(metadata) = std::fs::metadata(&path) {
        if metadata.len() > MAX_LOG_BYTES {
            let rotated = path.with_extension("log.1");
            let _ = std::fs::rename(&path, rotated);
        }
    }
    let clean = message.replace(['\r', '\n'], " ");
    let line = format!("[{}] [{category}] {clean}\n", format_utc(now_secs()));
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = file.write_all(line.as_bytes());
    }
}

/// Installs the panic hook, writes a crash flag for the next start, and logs
/// the session start. Returns a crash notice if the previous run crashed.
pub fn init() -> Option<String> {
    let notice = take_crash_notice();
    std::panic::set_hook(Box::new(|info| {
        let location = info
            .location()
            .map(|location| {
                format!(
                    "{}:{}:{}",
                    location.file(),
                    location.line(),
                    location.column()
                )
            })
            .unwrap_or_else(|| "unknown location".into());
        let message = format!("{info} at {location}");
        log("panic", &message);
        let flag = crash_flag_path();
        if let Some(parent) = flag.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(
            &flag,
            format!(
                "{} | Sembery {} | {message}",
                format_utc(now_secs()),
                env!("CARGO_PKG_VERSION")
            ),
        );
    }));
    log(
        "app",
        &format!(
            "Sembery {} starting on {} {}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH
        ),
    );
    notice
}

fn take_crash_notice() -> Option<String> {
    let flag = crash_flag_path();
    let text = std::fs::read_to_string(&flag).ok()?;
    let _ = std::fs::remove_file(&flag);
    Some(text.trim().to_string())
}

/// Opens a folder or selects a file in the OS file manager.
pub fn reveal_path(path: &Path) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut command = std::process::Command::new("explorer");
        if path.is_file() {
            command.arg(format!("/select,{}", path.display()));
        } else {
            command.arg(path);
        }
        let _ = command.creation_flags(CREATE_NO_WINDOW).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(path).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}

/// Reads the last `max_lines` of the local log for the diagnostics view.
pub fn tail(max_lines: usize) -> String {
    let Ok(text) = std::fs::read_to_string(log_path()) else {
        return String::new();
    };
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\n")
}

/// Standard header included in copied diagnostics.
pub fn header(native_scale: Option<f32>, prefs: &Preferences) -> String {
    format!(
        "Sembery {}\nOS: {} {}\nNative display scale: {}\nInterface zoom: {:.0}%\nFont scale: {:.0}%\nTheme: {} | High contrast: {}\nAnimation: {:?} intensity {:.2} speed {:.2}\nConfig: {}\nLog: {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        native_scale
            .map(|scale| format!("{:.0}%", scale * 100.0))
            .unwrap_or_else(|| "unknown".into()),
        prefs.ui_scale * 100.0,
        prefs.font_scale * 100.0,
        prefs.theme.label(),
        prefs.high_contrast,
        prefs.animation_level,
        prefs.animation_intensity,
        prefs.animation_speed,
        Preferences::config_path().display(),
        log_path().display(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_timestamp_formatting() {
        assert_eq!(format_utc(0), "1970-01-01 00:00:00Z");
        assert_eq!(format_utc(1_700_000_000), "2023-11-14 22:13:20Z");
    }

    #[test]
    fn header_mentions_version_and_paths() {
        let prefs = Preferences::default();
        let header = header(Some(1.5), &prefs);
        assert!(header.contains(env!("CARGO_PKG_VERSION")));
        assert!(header.contains("150%"));
        assert!(header.contains("preferences.json"));
        assert!(header.contains("sembery.log"));
    }
}
