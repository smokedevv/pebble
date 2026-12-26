//! Persistent user settings for Pebble (language, theme mode, accent color, behavior).

use crate::i18n::normalize_code;
use crate::sys::home_dir;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AccentColor {
    #[default]
    Sage,
    Ocean,
    Amber,
    Lavender,
    Slate,
}

impl AccentColor {
    pub const ALL: &'static [AccentColor] = &[
        AccentColor::Sage,
        AccentColor::Ocean,
        AccentColor::Amber,
        AccentColor::Lavender,
        AccentColor::Slate,
    ];

    pub fn hex(self) -> (&'static str, &'static str, &'static str, &'static str) {
        // (base, hover, active, light_text)
        match self {
            AccentColor::Sage => ("#2E9E7B", "#35AD87", "#248567", "#3BB28D"),
            AccentColor::Ocean => ("#2F7FD9", "#3D8CE5", "#2469B8", "#62A0EA"),
            AccentColor::Amber => ("#C97C1D", "#DB8C2A", "#AA6613", "#E8A44D"),
            AccentColor::Lavender => ("#7D5CE0", "#8E6FEB", "#6648C4", "#A78BFA"),
            AccentColor::Slate => ("#586B74", "#687D87", "#485961", "#8CA2AD"),
        }
    }

    pub fn label_uk(self) -> &'static str {
        match self {
            AccentColor::Sage => "Шавлія",
            AccentColor::Ocean => "Океан",
            AccentColor::Amber => "Бурштин",
            AccentColor::Lavender => "Лаванда",
            AccentColor::Slate => "Графіт",
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            AccentColor::Sage => "Sage",
            AccentColor::Ocean => "Ocean",
            AccentColor::Amber => "Amber",
            AccentColor::Lavender => "Lavender",
            AccentColor::Slate => "Slate",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PebbleSettings {
    #[serde(default = "default_lang")]
    pub language: String,
    #[serde(default)]
    pub theme_mode: ThemeMode,
    #[serde(default)]
    pub accent_color: AccentColor,
    #[serde(default)]
    pub auto_snapshot_before_update: bool,
    #[serde(default = "default_true")]
    pub check_updates_on_startup: bool,
    #[serde(default = "default_true")]
    pub fetch_app_icons: bool,
}

fn default_lang() -> String {
    "uk".into()
}

fn default_true() -> bool {
    true
}

impl Default for PebbleSettings {
    fn default() -> Self {
        Self {
            language: default_lang(),
            theme_mode: ThemeMode::System,
            accent_color: AccentColor::Sage,
            auto_snapshot_before_update: false,
            check_updates_on_startup: true,
            fetch_app_icons: true,
        }
    }
}

fn settings_path() -> Option<PathBuf> {
    home_dir().map(|h| h.join(".config/pebble/settings.json"))
}

/// Load persisted Pebble settings, normalizing legacy codes smoothly.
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

/// Reset all settings back to defaults.
pub fn reset_settings() -> PebbleSettings {
    let defaults = PebbleSettings::default();
    save_settings(&defaults);
    defaults
}
