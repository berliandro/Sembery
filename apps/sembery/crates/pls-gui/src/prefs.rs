//! Persistent user preferences (theme, language, motion, sound, accessibility).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::i18n::Lang;
use crate::theme::ThemeSet;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub theme: ThemeSet,
    pub language: Lang,
    pub animations: bool,
    pub sounds: bool,
    pub ui_scale: f32,
    pub font_scale: f32,
    pub high_contrast: bool,
    pub snap_to_grid: bool,
    pub show_grid: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: ThemeSet::Classic,
            language: Lang::En,
            animations: true,
            sounds: false,
            ui_scale: 1.0,
            font_scale: 1.0,
            high_contrast: false,
            snap_to_grid: false,
            show_grid: true,
        }
    }
}

impl Preferences {
    pub fn sanitized(mut self) -> Self {
        self.ui_scale = (self.ui_scale.clamp(0.75, 1.5) * 20.0).round() / 20.0;
        self.font_scale = (self.font_scale.clamp(0.8, 1.4) * 20.0).round() / 20.0;
        self
    }

    pub fn config_path() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            PathBuf::from(appdata)
                .join("Sembery")
                .join("preferences.json")
        } else {
            std::env::temp_dir().join("sembery_preferences.json")
        }
    }

    pub fn load() -> Self {
        std::fs::read_to_string(Self::config_path())
            .ok()
            .and_then(|text| serde_json::from_str::<Self>(&text).ok())
            .unwrap_or_default()
            .sanitized()
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, text);
        }
    }
}
