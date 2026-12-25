//! Persistent user settings for Pebble (extensible language code & auto-snapshot).

use crate::i18n::normalize_code;
use crate::sys::home_dir;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PebbleSettings {
    #[serde(default = "default_lang")]
    pub language: String,
    #[serde(default)]
    pub auto_snapshot_before_update: bool,
}

fn default_lang() -> String {
    "uk".into()
}

impl Default for PebbleSettings {
    fn default() -> Self {
        Self {
            language: default_lang(),
            auto_snapshot_before_update: false,
        }
    }
}

fn settings_path() -> Option<PathBuf> {
    home_dir().map(|h| h.join(".config/pebble/settings.json"))
}

/// Load persisted Pebble settings, normalizing legacy `"Uk"`/`"En"` codes smoothly.
pub fn load_settings() -> PebbleSettings {
    let Some(path) = settings_path() else {
        return PebbleSettings::default();
    };
    let Ok(data) = fs::read_to_string(path) else {
        return PebbleSettings::default();
    };
    let mut cfg: PebbleSettings = serde_json::from_str(&data).unwrap_or_default();
    cfg.language = normalize_code(&cfg.language);
    cfg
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
