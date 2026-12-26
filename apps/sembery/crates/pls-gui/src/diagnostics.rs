//! Local diagnostics: rotating log file, panic hook/crash flag and helpers to
//! open config/log files. Nothing is ever uploaded; everything stays in
//! `%APPDATA%\\Sembery\\logs`.

use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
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

const TAIL_CHUNK_BYTES: u64 = 8 * 1024;

/// Cooperative-cancellable tail reader: reads the log backwards in 8 KiB
/// chunks until enough trailing lines are available (or the file start is
/// reached), checking cancellation around each chunk. Missing/unreadable logs
/// return an empty string like the legacy wrapper.
fn tail_file_with_cancel(
    path: &Path,
    max_lines: usize,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<String> {
    let cancelled =
        |cancel: Option<&AtomicBool>| cancel.is_some_and(|flag| flag.load(Ordering::Relaxed));
    if cancelled(cancel) {
        return Err(pls_core::PlsError::Cancelled);
    }
    if max_lines == 0 {
        return Ok(String::new());
    }
    let Ok(mut file) = std::fs::File::open(path) else {
        return Ok(String::new());
    };
    let Ok(length) = file.metadata().map(|meta| meta.len()) else {
        return Ok(String::new());
    };
    let mut buffer: Vec<u8> = Vec::new();
    let mut position = length;
    let mut newlines = 0usize;
    while position > 0 && newlines <= max_lines {
        if cancelled(cancel) {
            return Err(pls_core::PlsError::Cancelled);
        }
        let take = TAIL_CHUNK_BYTES.min(position);
        position -= take;
        if file.seek(SeekFrom::Start(position)).is_err() {
            return Ok(String::new());
        }
        let mut chunk = vec![0u8; take as usize];
        if file.read_exact(&mut chunk).is_err() {
            return Ok(String::new());
        }
        if cancelled(cancel) {
            return Err(pls_core::PlsError::Cancelled);
        }
        newlines += chunk.iter().filter(|&&byte| byte == b'\n').count();
        chunk.extend_from_slice(&buffer);
        buffer = chunk;
    }
    // If the read stopped before the file start, drop the leading partial line
    // (it starts at an arbitrary UTF-8 boundary and is not among the last
    // `max_lines` complete lines).
    let bytes = if position > 0 {
        match buffer.iter().position(|&byte| byte == b'\n') {
            Some(index) => &buffer[index + 1..],
            None => &buffer[..],
        }
    } else {
        &buffer[..]
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Ok(String::new());
    };
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(max_lines);
    Ok(lines[start..].join("\n"))
}

/// Reads the last `max_lines` of the local log for the diagnostics view.
pub fn tail(max_lines: usize) -> String {
    tail_with_cancel(max_lines, None).unwrap_or_default()
}

/// Cooperative-cancellable variant of [`tail`] with bounded 8 KiB trailing
/// reads and cancellation propagated between chunks.
pub fn tail_with_cancel(max_lines: usize, cancel: Option<&AtomicBool>) -> pls_core::Result<String> {
    tail_file_with_cancel(&log_path(), max_lines, cancel)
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

    #[test]
    fn cancellable_log_tail_matches_legacy_and_propagates_cancel() {
        let dir = std::env::temp_dir().join(format!(
            "sembery-diagnostics-tail-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("sembery.log");
        let mut content = String::new();
        for index in 0..900 {
            content.push_str(&format!(
                "[2026-12-26 02:00:00Z] [test] line {index} caf\u{e9} payload padding padding padding\n"
            ));
        }
        std::fs::write(&log, &content).unwrap();
        let expected_lines: Vec<&str> = content.lines().collect();
        let expected = expected_lines[expected_lines.len() - 40..].join("\n");
        let active = AtomicBool::new(false);
        let legacy_equivalent = tail_file_with_cancel(&log, 40, None).unwrap();
        let cancellable = tail_file_with_cancel(&log, 40, Some(&active)).unwrap();
        assert_eq!(legacy_equivalent, expected);
        assert_eq!(cancellable, expected);
        assert_eq!(tail_file_with_cancel(&log, 0, Some(&active)).unwrap(), "");
        assert_eq!(
            tail_file_with_cancel(&dir.join("missing.log"), 6, Some(&active)).unwrap(),
            ""
        );
        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            tail_file_with_cancel(&log, 40, Some(&cancelled)),
            Err(pls_core::PlsError::Cancelled)
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
