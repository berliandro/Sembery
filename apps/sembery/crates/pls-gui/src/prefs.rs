//! Persistent user preferences (appearance, motion, sound, workspace,
//! updates and remembered window geometry).

use std::path::PathBuf;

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
    // Workspace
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
        let path = Self::config_path();
        let Ok(text) = std::fs::read_to_string(&path) else {
            return Self::default();
        };
        let text = text.trim_start_matches('\u{feff}');
        match serde_json::from_str::<serde_json::Value>(text) {
            Ok(mut value) => {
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
                    Ok(prefs) => prefs.sanitized(),
                    Err(error) => {
                        crate::diagnostics::log(
                            "prefs",
                            &format!(
                                "preferences file could not be read ({error}); using defaults"
                            ),
                        );
                        Self::backup_corrupt(&path);
                        Self::default()
                    }
                }
            }
            Err(error) => {
                crate::diagnostics::log(
                    "prefs",
                    &format!("preferences file is not valid JSON ({error}); using defaults"),
                );
                Self::backup_corrupt(&path);
                Self::default()
            }
        }
    }

    fn backup_corrupt(path: &std::path::Path) {
        let backup = path.with_extension("corrupt.json");
        let _ = std::fs::copy(path, backup);
    }

    /// Saves atomically (write temp file, then replace) and logs failures.
    pub fn save(&self) -> bool {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            if let Err(error) = std::fs::create_dir_all(parent) {
                crate::diagnostics::log(
                    "prefs",
                    &format!("could not create config folder: {error}"),
                );
                return false;
            }
        }
        let Ok(text) = serde_json::to_string_pretty(self) else {
            return false;
        };
        let temp = path.with_extension("json.tmp");
        if let Err(error) = std::fs::write(&temp, text) {
            crate::diagnostics::log("prefs", &format!("could not write preferences: {error}"));
            return false;
        }
        if let Err(error) = std::fs::rename(&temp, &path) {
            // Some filesystems refuse rename over an existing file; retry with a copy.
            if let Err(copy_error) = std::fs::copy(&temp, &path) {
                crate::diagnostics::log(
                    "prefs",
                    &format!("could not replace preferences ({error}; {copy_error})"),
                );
                let _ = std::fs::remove_file(&temp);
                return false;
            }
            let _ = std::fs::remove_file(&temp);
        }
        true
    }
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
}
