//! Persistent user preferences (appearance, motion, sound, workspace,
//! updates and remembered window geometry).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use pls_core::PlsError;
use serde::{Deserialize, Serialize};

use crate::i18n::Lang;
use crate::motion::AnimationLevel;
use crate::sounds::SoundEvent;
use crate::theme::ThemeSet;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    // Appearance
    pub theme: ThemeSet,
    pub language: Lang,
    pub ui_scale: f32,
    pub font_scale: f32,
    pub high_contrast: bool,
    // Motion
    pub animation_level: AnimationLevel,
    pub animation_intensity: f32,
    pub animation_speed: f32,
    // Sound
    pub sounds: bool,
    pub sound_tap: Option<String>,
    pub sound_success: Option<String>,
    pub sound_notify: Option<String>,
    pub sound_error: Option<String>,
    // Editor & data
    pub snap_to_grid: bool,
    pub show_grid: bool,
    pub rows_per_page: usize,
    /// User-modified keyboard shortcuts: action name -> combo string
    /// (for example `Ctrl+Shift+S`). Empty = built-in defaults.
    #[serde(default)]
    pub shortcut_overrides: BTreeMap<String, String>,
    // Workspace
    pub workspace_folder: Option<String>,
    #[serde(default)]
    pub recent_workspaces: Vec<String>,
    pub autosave: bool,
    pub reopen_last_project: bool,
    pub restore_window: bool,
    pub auto_update: bool,
    pub update_interval_hours: u32,
    pub last_update_check: Option<u64>,
    // Window geometry (stored in OS logical pixels at 100% zoom)
    pub window_size: Option<[f32; 2]>,
    pub window_position: Option<[f32; 2]>,
    pub window_maximized: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: ThemeSet::Sembery,
            language: Lang::En,
            ui_scale: 1.0,
            font_scale: 1.0,
            high_contrast: false,
            animation_level: AnimationLevel::Balanced,
            animation_intensity: 1.0,
            animation_speed: 1.0,
            sounds: false,
            sound_tap: Some("click_001".into()),
            sound_success: Some("confirmation_001".into()),
            sound_notify: Some("pluck_001".into()),
            sound_error: Some("error_001".into()),
            snap_to_grid: false,
            show_grid: true,
            rows_per_page: 50,
            shortcut_overrides: BTreeMap::new(),
            workspace_folder: None,
            recent_workspaces: Vec::new(),
            autosave: true,
            reopen_last_project: false,
            restore_window: true,
            auto_update: true,
            update_interval_hours: 24,
            last_update_check: None,
            window_size: None,
            window_position: None,
            window_maximized: false,
        }
    }
}

fn round_step(value: f32, step: f32) -> f32 {
    let rounded = (value / step).round() * step;
    (rounded * 1000.0).round() / 1000.0
}

pub const UPDATE_INTERVALS: [u32; 6] = [1, 6, 12, 24, 72, 168];

fn sanitize_update_interval(hours: u32) -> u32 {
    match hours {
        0..=3 => 1,
        4..=9 => 6,
        10..=18 => 12,
        19..=48 => 24,
        49..=120 => 72,
        _ => 168,
    }
}

fn sanitize_sound(event: SoundEvent, value: Option<String>) -> Option<String> {
    match value {
        None => None,
        Some(id) if event.is_valid(&id) => Some(id),
        Some(_) => Some(event.default_id().to_string()),
    }
}

impl Preferences {
    pub fn sanitized(mut self) -> Self {
        self.ui_scale = round_step(self.ui_scale.clamp(0.75, 1.75), 0.01);
        self.font_scale = round_step(self.font_scale.clamp(0.8, 1.4), 0.01);
        self.animation_intensity = round_step(self.animation_intensity.clamp(0.5, 1.5), 0.05);
        self.animation_speed = round_step(self.animation_speed.clamp(0.5, 1.5), 0.05);
        self.sound_tap = sanitize_sound(SoundEvent::Tap, self.sound_tap);
        self.sound_success = sanitize_sound(SoundEvent::Success, self.sound_success);
        self.sound_notify = sanitize_sound(SoundEvent::Notify, self.sound_notify);
        self.sound_error = sanitize_sound(SoundEvent::Error, self.sound_error);
        self.rows_per_page = match self.rows_per_page {
            0..=37 => 25,
            38..=74 => 50,
            _ => 100,
        };
        self.update_interval_hours = sanitize_update_interval(self.update_interval_hours);
        self.shortcut_overrides
            .retain(|action, combo| !action.trim().is_empty() && parse_shortcut(combo).is_some());
        self.window_size = self.window_size.and_then(|size| {
            (size[0].is_finite()
                && size[1].is_finite()
                && size[0] >= 600.0
                && size[1] >= 420.0
                && size[0] <= 16_000.0
                && size[1] <= 16_000.0)
                .then_some([size[0], size[1]])
        });
        self.window_position = self.window_position.and_then(|position| {
            (position[0].is_finite()
                && position[1].is_finite()
                && position[0].abs() <= 100_000.0
                && position[1].abs() <= 100_000.0)
                .then_some([position[0], position[1]])
        });
        self
    }

    pub fn reset_to_defaults(&mut self) {
        let size = self.window_size;
        let position = self.window_position;
        let maximized = self.window_maximized;
        *self = Self::default();
        self.window_size = size;
        self.window_position = position;
        self.window_maximized = maximized;
    }

    pub fn config_dir() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            PathBuf::from(appdata).join("Sembery")
        } else {
            std::env::temp_dir().join("Sembery")
        }
    }

    pub fn config_path() -> PathBuf {
        Self::config_dir().join("preferences.json")
    }

    pub fn logs_dir() -> PathBuf {
        Self::config_dir().join("logs")
    }

    pub fn load() -> Self {
        Self::load_from_path_with_cancel(&Self::config_path(), None).unwrap_or_default()
    }

    /// Cooperative-cancellable preferences loader: reads and parses the JSON
    /// file in chunks/slices through `pls_io::read_json_with_cancel` (BOM
    /// tolerant) and propagates cancellation. Missing files and malformed
    /// preferences keep the legacy default/backup behaviour. Startup
    /// [`Self::load`] stays synchronous; this additive entry point is used by
    /// tests and available to future background callers.
    pub fn load_from_path_with_cancel(
        path: &std::path::Path,
        cancel: Option<&AtomicBool>,
    ) -> pls_core::Result<Self> {
        if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            return Err(PlsError::Cancelled);
        }
        let mut value = match pls_io::read_json_with_cancel::<serde_json::Value>(path, cancel) {
            Ok(value) => value,
            Err(PlsError::Cancelled) => return Err(PlsError::Cancelled),
            Err(PlsError::Io(_)) => return Ok(Self::default()),
            Err(error) => {
                crate::diagnostics::log(
                    "prefs",
                    &format!("preferences file is not valid JSON ({error}); using defaults"),
                );
                Self::backup_corrupt(path);
                return Ok(Self::default());
            }
        };
        // Migrate v1.1 preferences: boolean `animations`, and the
        // old "interface scale" that acted as absolute pixels-per-point
        // (which broke high-DPI monitors). The new zoom is relative to
        // the Windows display scale, so legacy files start at 100%.
        if let Some(object) = value.as_object_mut() {
            if !object.contains_key("animation_level") {
                let legacy_off = object
                    .get("animations")
                    .and_then(|entry| entry.as_bool())
                    .is_some_and(|enabled| !enabled);
                if legacy_off {
                    object.insert(
                        "animation_level".into(),
                        serde_json::Value::String("off".into()),
                    );
                }
                object.insert("ui_scale".into(), serde_json::json!(1.0));
            }
            object.remove("animations");
            // Migrate v1.2/v1.3 `check_updates` to `auto_update`.
            if !object.contains_key("auto_update") {
                if let Some(legacy) = object
                    .get("check_updates")
                    .and_then(|entry| entry.as_bool())
                {
                    object.insert("auto_update".into(), serde_json::Value::Bool(legacy));
                }
            }
            object.remove("check_updates");
        }
        match serde_json::from_value::<Self>(value) {
            Ok(prefs) => Ok(prefs.sanitized()),
            Err(error) => {
                crate::diagnostics::log(
                    "prefs",
                    &format!("preferences file could not be read ({error}); using defaults"),
                );
                Self::backup_corrupt(path);
                Ok(Self::default())
            }
        }
    }

    fn backup_corrupt(path: &std::path::Path) {
        let backup = path.with_extension("corrupt.json");
        let _ = std::fs::copy(path, backup);
    }

    /// Saves atomically through `pls_io::write_atomic` (same-folder staging,
    /// flush, Windows rename retries) and logs failures.
    pub fn save(&self) -> bool {
        let path = Self::config_path();
        let Ok(text) = serde_json::to_string_pretty(self) else {
            return false;
        };
        match pls_io::write_atomic(&path, text.as_bytes()) {
            Ok(()) => true,
            Err(error) => {
                crate::diagnostics::log("prefs", &format!("could not save preferences: {error}"));
                false
            }
        }
    }
}

/// Editable shortcut actions with their built-in defaults.
pub const SHORTCUT_ACTIONS: &[(&str, &str)] = &[
    ("Save", "Ctrl+S"),
    ("Save as", "Ctrl+Shift+S"),
    ("Open project", "Ctrl+O"),
    ("Run calculation", "Ctrl+Enter"),
    ("Keyboard shortcuts", "F1"),
    ("Cancel action or close dialog", "Esc"),
    ("Undo", "Ctrl+Z"),
    ("Redo", "Ctrl+Shift+Z"),
    ("Rename", "F2"),
    ("Edit settings", "Enter"),
    ("Select all", "Ctrl+A"),
    ("Delete", "Delete"),
    ("Duplicate", "Ctrl+D"),
    ("Invert measurement model", "Alt+Q"),
    ("Invert connection", "Alt+R"),
    ("Select next construct", "N"),
    ("Select next connection", "Alt+N"),
    ("Hide indicators", "Alt+X"),
    ("Show indicators", "Alt+C"),
    ("Align top", "Alt+W"),
    ("Align bottom", "Alt+S"),
    ("Align left", "Alt+A"),
    ("Align right", "Alt+D"),
    ("Select tool", "Alt+1"),
    ("Connect tool", "Alt+3"),
    ("Delete tool", "Alt+7"),
    ("Zoom in", "Plus"),
    ("Zoom out", "Minus"),
    ("Zoom reset", "0"),
    ("Fit canvas", "F"),
    ("Toggle fullscreen", "F11"),
    ("Preferences", "Ctrl+Comma"),
];

/// Tab-focus order for the calculation dialog (Setup, Data, Progress tabs,
/// More info, Default settings, Close, Start/Stop). Kept as a deterministic
/// helper so focus cycling is unit-testable without a window.
pub fn cycle_dialog_focus(current: usize, forward: bool, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    if forward {
        (current + 1) % count
    } else if current == 0 {
        count - 1
    } else {
        current - 1
    }
}

/// Parses a shortcut string such as `Ctrl+Shift+S`, `Alt+Q`, `F1` or `Enter`
/// into (ctrl, shift, alt, key).
pub fn parse_shortcut(combo: &str) -> Option<(bool, bool, bool, eframe::egui::Key)> {
    let parts: Vec<&str> = combo
        .split('+')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    if parts.is_empty() {
        return None;
    }
    let mut ctrl = false;
    let mut shift = false;
    let mut alt = false;
    for modifier in &parts[..parts.len() - 1] {
        match modifier.to_lowercase().as_str() {
            "ctrl" | "control" | "cmd" | "command" => ctrl = true,
            "shift" => shift = true,
            "alt" | "option" => alt = true,
            _ => return None,
        }
    }
    let key = shortcut_key(parts[parts.len() - 1])?;
    Some((ctrl, shift, alt, key))
}

fn shortcut_key(name: &str) -> Option<eframe::egui::Key> {
    use eframe::egui::Key;
    let upper = name.trim().to_uppercase();
    let key = match upper.as_str() {
        "A" => Key::A,
        "B" => Key::B,
        "C" => Key::C,
        "D" => Key::D,
        "E" => Key::E,
        "F" => Key::F,
        "G" => Key::G,
        "H" => Key::H,
        "I" => Key::I,
        "J" => Key::J,
        "K" => Key::K,
        "L" => Key::L,
        "M" => Key::M,
        "N" => Key::N,
        "O" => Key::O,
        "P" => Key::P,
        "Q" => Key::Q,
        "R" => Key::R,
        "S" => Key::S,
        "T" => Key::T,
        "U" => Key::U,
        "V" => Key::V,
        "W" => Key::W,
        "X" => Key::X,
        "Y" => Key::Y,
        "Z" => Key::Z,
        "F1" => Key::F1,
        "F2" => Key::F2,
        "F3" => Key::F3,
        "F4" => Key::F4,
        "F5" => Key::F5,
        "F6" => Key::F6,
        "F7" => Key::F7,
        "F8" => Key::F8,
        "F9" => Key::F9,
        "F10" => Key::F10,
        "F11" => Key::F11,
        "F12" => Key::F12,
        "ENTER" | "RETURN" => Key::Enter,
        "ESC" | "ESCAPE" => Key::Escape,
        "DELETE" | "DEL" => Key::Delete,
        "BACKSPACE" => Key::Backspace,
        "SPACE" => Key::Space,
        "TAB" => Key::Tab,
        "COMMA" | "," => Key::Comma,
        "PERIOD" | "." => Key::Period,
        "SLASH" | "/" => Key::Slash,
        "PLUS" => Key::Plus,
        "MINUS" => Key::Minus,
        "EQUALS" | "=" => Key::Equals,
        "1" => Key::Num1,
        "2" => Key::Num2,
        "3" => Key::Num3,
        "4" => Key::Num4,
        "5" => Key::Num5,
        "6" => Key::Num6,
        "7" => Key::Num7,
        "8" => Key::Num8,
        "9" => Key::Num9,
        "0" => Key::Num0,
        "LEFT" => Key::ArrowLeft,
        "RIGHT" => Key::ArrowRight,
        "UP" => Key::ArrowUp,
        "DOWN" => Key::ArrowDown,
        _ => return None,
    };
    Some(key)
}

/// Returns true when the combination matches the current frame's key press.
pub fn shortcut_matches(input: &eframe::egui::InputState, combo: &str) -> bool {
    let Some((ctrl, shift, alt, key)) = parse_shortcut(combo) else {
        return false;
    };
    let modifiers = input.modifiers;
    let ctrl_down = modifiers.ctrl || modifiers.command;
    ctrl_down == ctrl && modifiers.shift == shift && modifiers.alt == alt && input.key_pressed(key)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn sanitize_clamps_and_rounds() {
        let prefs = Preferences {
            ui_scale: 9.0,
            font_scale: 0.1,
            animation_intensity: 4.0,
            animation_speed: 0.0,
            rows_per_page: 3,
            window_size: Some([f32::NAN, 800.0]),
            window_position: Some([10.0, 20.0]),
            ..Preferences::default()
        }
        .sanitized();
        assert_eq!(prefs.ui_scale, 1.75);
        assert_eq!(prefs.font_scale, 0.8);
        assert_eq!(prefs.animation_intensity, 1.5);
        assert_eq!(prefs.animation_speed, 0.5);
        assert_eq!(prefs.rows_per_page, 25);
        assert_eq!(prefs.window_size, None);
        assert_eq!(prefs.window_position, Some([10.0, 20.0]));

        // Interface and text scale keep 1% continuous slider steps.
        let fine = Preferences {
            ui_scale: 1.237,
            font_scale: 1.123,
            ..Preferences::default()
        }
        .sanitized();
        assert!((fine.ui_scale - 1.24).abs() < 1e-5);
        assert!((fine.font_scale - 1.12).abs() < 1e-5);
    }

    #[test]
    fn legacy_animations_flag_migrates_to_level() {
        // Mirrors Preferences::load's value migration.
        let mut value = json!({ "animations": false, "theme": "nightfall" });
        let object = value.as_object_mut().unwrap();
        if !object.contains_key("animation_level") {
            let legacy_off = object
                .get("animations")
                .and_then(|entry| entry.as_bool())
                .is_some_and(|enabled| !enabled);
            if legacy_off {
                object.insert(
                    "animation_level".into(),
                    serde_json::Value::String("off".into()),
                );
            }
        }
        object.remove("animations");
        let prefs: Preferences = serde_json::from_value(value).unwrap();
        assert_eq!(prefs.animation_level, AnimationLevel::Off);
        assert_eq!(prefs.theme, ThemeSet::Nightfall);
    }

    #[test]
    fn legacy_check_updates_migrates_to_auto_update() {
        let mut value = serde_json::json!({ "check_updates": false });
        let object = value.as_object_mut().unwrap();
        if !object.contains_key("auto_update") {
            if let Some(legacy) = object
                .get("check_updates")
                .and_then(|entry| entry.as_bool())
            {
                object.insert("auto_update".into(), serde_json::Value::Bool(legacy));
            }
        }
        object.remove("check_updates");
        let prefs: Preferences = serde_json::from_value::<Preferences>(value)
            .unwrap()
            .sanitized();
        assert!(!prefs.auto_update);
        assert_eq!(prefs.update_interval_hours, 24);
        let prefs = Preferences {
            update_interval_hours: 500,
            ..Preferences::default()
        }
        .sanitized();
        assert_eq!(prefs.update_interval_hours, 168);
    }

    #[test]
    fn sound_selections_validate_per_event() {
        let prefs = Preferences {
            sound_tap: None,
            sound_success: Some("not_a_sound".into()),
            sound_notify: Some("toggle_004".into()),
            sound_error: Some("error_007".into()),
            ..Preferences::default()
        }
        .sanitized();
        assert_eq!(prefs.sound_tap, None);
        assert_eq!(prefs.sound_success.as_deref(), Some("confirmation_001"));
        assert_eq!(prefs.sound_notify.as_deref(), Some("toggle_004"));
        assert_eq!(prefs.sound_error.as_deref(), Some("error_007"));
    }

    #[test]
    fn defaults_and_reset_keep_window_geometry() {
        let mut prefs = Preferences::default();
        assert_eq!(prefs.animation_level, AnimationLevel::Balanced);
        assert_eq!(prefs.ui_scale, 1.0);
        prefs.theme = ThemeSet::Aurora;
        prefs.window_size = Some([1280.0, 800.0]);
        prefs.window_position = Some([40.0, 50.0]);
        prefs.window_maximized = true;
        prefs.reset_to_defaults();
        assert_eq!(prefs.theme, ThemeSet::Sembery);
        assert_eq!(prefs.window_size, Some([1280.0, 800.0]));
        assert_eq!(prefs.window_position, Some([40.0, 50.0]));
        assert!(prefs.window_maximized);
    }

    #[test]
    fn shortcut_actions_are_unique_parseable_and_focus_order_cycles() {
        use std::collections::BTreeSet;
        let mut actions = BTreeSet::new();
        for (action, default_combo) in SHORTCUT_ACTIONS {
            assert!(
                actions.insert(*action),
                "duplicate shortcut action {action}"
            );
            assert!(
                parse_shortcut(default_combo).is_some(),
                "default combo {default_combo} for {action} must parse"
            );
        }
        assert!(SHORTCUT_ACTIONS.len() >= 32);
        assert_eq!(cycle_dialog_focus(0, true, 7), 1);
        assert_eq!(cycle_dialog_focus(6, true, 7), 0);
        assert_eq!(cycle_dialog_focus(0, false, 7), 6);
        assert_eq!(cycle_dialog_focus(2, false, 7), 1);
        assert_eq!(cycle_dialog_focus(0, true, 0), 0);
    }

    #[test]
    fn shortcut_overrides_parse_validate_and_roundtrip() {
        assert_eq!(
            parse_shortcut("Ctrl+Shift+S"),
            Some((true, true, false, eframe::egui::Key::S))
        );
        assert_eq!(
            parse_shortcut("Alt+Q"),
            Some((false, false, true, eframe::egui::Key::Q))
        );
        assert_eq!(
            parse_shortcut("F1"),
            Some((false, false, false, eframe::egui::Key::F1))
        );
        assert_eq!(
            parse_shortcut("Ctrl+Comma"),
            Some((true, false, false, eframe::egui::Key::Comma))
        );
        assert_eq!(parse_shortcut("Ctrl+Nope"), None);
        assert_eq!(parse_shortcut("Hyper+S"), None);
        let mut prefs = Preferences::default();
        prefs
            .shortcut_overrides
            .insert("Save".into(), "Ctrl+Shift+S".into());
        prefs
            .shortcut_overrides
            .insert("Bad".into(), "Ctrl+Nope".into());
        let sanitized = prefs.clone().sanitized();
        assert_eq!(
            sanitized.shortcut_overrides.get("Save").map(String::as_str),
            Some("Ctrl+Shift+S")
        );
        assert!(!sanitized.shortcut_overrides.contains_key("Bad"));
        let json = serde_json::to_value(&sanitized).unwrap();
        let parsed: Preferences = serde_json::from_value(json).unwrap();
        assert_eq!(parsed.shortcut_overrides, sanitized.shortcut_overrides);
        // Legacy preferences without the field load with an empty override map.
        let legacy: Preferences = serde_json::from_value(json!({"theme": "nightfall"})).unwrap();
        assert!(legacy.shortcut_overrides.is_empty());
    }

    #[test]
    fn preferences_load_with_cancel_matches_legacy_and_propagates_cancel() {
        let path = std::env::temp_dir().join(format!(
            "sembery-prefs-cancel-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let saved = Preferences {
            theme: ThemeSet::Aurora,
            animation_level: AnimationLevel::Dynamic,
            ..Preferences::default()
        }
        .sanitized();
        std::fs::write(&path, serde_json::to_string_pretty(&saved).unwrap()).unwrap();
        let active = AtomicBool::new(false);
        let loaded = Preferences::load_from_path_with_cancel(&path, Some(&active)).unwrap();
        assert_eq!(loaded.theme, ThemeSet::Aurora);
        assert_eq!(loaded.animation_level, AnimationLevel::Dynamic);
        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            Preferences::load_from_path_with_cancel(&path, Some(&cancelled)),
            Err(PlsError::Cancelled)
        ));
        // Missing path falls back to defaults like the legacy loader.
        let missing = path.with_extension("missing.json");
        let _ = std::fs::remove_file(&missing);
        let defaults = Preferences::load_from_path_with_cancel(&missing, Some(&active)).unwrap();
        assert_eq!(defaults.theme, ThemeSet::default());
        let _ = std::fs::remove_file(&path);
    }
}
