//! Persistent user settings for Pebble (UI language & auto-snapshot preference).

use crate::sys::home_dir;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    Uk,
    En,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Language::Uk => "UA",
            Language::En => "EN",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Language::Uk => Language::En,
            Language::En => Language::Uk,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PebbleSettings {
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub auto_snapshot_before_update: bool,
}

impl Default for PebbleSettings {
    fn default() -> Self {
        Self {
            language: Language::Uk,
            auto_snapshot_before_update: false,
        }
    }
}

fn settings_path() -> Option<PathBuf> {
    home_dir().map(|h| h.join(".config/pebble/settings.json"))
}

/// Load persisted Pebble settings, falling back to defaults cleanly.
pub fn load_settings() -> PebbleSettings {
    let Some(path) = settings_path() else {
        return PebbleSettings::default();
    };
    let Ok(data) = fs::read_to_string(path) else {
        return PebbleSettings::default();
    };
    serde_json::from_str(&data).unwrap_or_default()
}

/// Save Pebble settings to `~/.config/pebble/settings.json`.
pub fn save_settings(settings: &PebbleSettings) {
    let Some(path) = settings_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(path, json);
    }
}
