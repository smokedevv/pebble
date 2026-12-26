//! Extensible JSON localization engine supporting built-in locales (uk, en)
//! plus user-imported community language packs in `~/.local/share/Pebble/locales/`.

use crate::sys::{command_exists, home_dir, run_command};
use crate::{PebbleError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const BUILTIN_UK: &str = include_str!("../../../locales/uk.json");
const BUILTIN_EN: &str = include_str!("../../../locales/en.json");
const BUILTIN_PL: &str = include_str!("../../../locales/pl.json");

pub const TRANSLATION_PORTAL_URL: &str = "https://crowdin.com/project/pebble";
pub const TRANSLATION_REPO_URL: &str =
    "https://github.com/smokedevv/pebble/tree/main/locales";
const LOCALES_API_URL: &str =
    "https://api.github.com/repos/smokedevv/pebble/contents/locales";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageInfo {
    pub code: String,
    pub name: String,
    pub author: String,
    pub built_in: bool,
}

#[derive(Debug, Clone)]
pub struct Locale {
    pub code: String,
    pub name: String,
    strings: HashMap<String, String>,
    fallback_en: HashMap<String, String>,
    fallback_uk: HashMap<String, String>,
}

impl Locale {
    /// Load a locale by code (e.g. `"uk"`, `"en"`, `"pl"`), falling back cleanly.
    pub fn load(code: &str) -> Self {
        let norm = normalize_code(code);
        let uk_map = parse_map(BUILTIN_UK).unwrap_or_default();
        let en_map = parse_map(BUILTIN_EN).unwrap_or_default();

        let strings = if norm == "uk" {
            uk_map.clone()
        } else if norm == "en" {
            en_map.clone()
        } else if norm == "pl" {
            parse_map(BUILTIN_PL).unwrap_or_else(|| en_map.clone())
        } else if let Some(custom) = load_custom_map(&norm) {
            custom
        } else {
            uk_map.clone()
        };

        let name = strings
            .get("meta.name")
            .cloned()
            .unwrap_or_else(|| norm.to_uppercase());

        Self {
            code: norm,
            name,
            strings,
            fallback_en: en_map,
            fallback_uk: uk_map,
        }
    }

    /// Translate a key from the active JSON pack, falling back to `en` then `uk`.
    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        if let Some(v) = self.strings.get(key) {
            if !v.is_empty() {
                return v.as_str();
            }
        }
        if self.code != "uk" {
            if let Some(v) = self.fallback_en.get(key) {
                return v.as_str();
            }
        }
        if let Some(v) = self.fallback_uk.get(key) {
            return v.as_str();
        }
        key
    }

    /// Inline fallback helper for strings not yet moved to JSON keys.
    pub fn pick<'a>(&self, uk: &'a str, en: &'a str) -> &'a str {
        if self.code == "uk" {
            uk
        } else {
            en
        }
    }

    pub fn is_uk(&self) -> bool {
        self.code == "uk"
    }

    pub fn badge_code(&self) -> String {
        if self.code == "uk" {
            "UA".into()
        } else {
            self.code.to_uppercase()
        }
    }
}

/// List built-in languages plus any custom `.json` language packs installed by the user.
pub fn list_available_languages() -> Vec<LanguageInfo> {
    let mut langs = vec![
        LanguageInfo {
            code: "uk".into(),
            name: "Українська".into(),
            author: "Pebble Team".into(),
            built_in: true,
        },
        LanguageInfo {
            code: "en".into(),
            name: "English".into(),
            author: "Pebble Team".into(),
            built_in: true,
        },
        LanguageInfo {
            code: "pl".into(),
            name: "Polski".into(),
            author: "Pebble Team".into(),
            built_in: true,
        },
    ];

    if let Some(dir) = custom_locales_dir() {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Some(map) = parse_map(&content) {
                        let code = map
                            .get("meta.code")
                            .cloned()
                            .or_else(|| {
                                path.file_stem()
                                    .and_then(|s| s.to_str())
                                    .map(ToString::to_string)
                            })
                            .unwrap_or_default()
                            .to_lowercase();
                        if code.is_empty() || langs.iter().any(|l| l.code == code) {
                            continue;
                        }
                        let name = map
                            .get("meta.name")
                            .cloned()
                            .unwrap_or_else(|| code.to_uppercase());
                        let author = map
                            .get("meta.author")
                            .cloned()
                            .unwrap_or_else(|| "Community".into());
                        langs.push(LanguageInfo {
                            code,
                            name,
                            author,
                            built_in: false,
                        });
                    }
                }
            }
        }
    }

    langs
}

/// Validate and import a user/community `.json` translation file into Pebble.
pub fn import_locale_file(source: &Path) -> Result<LanguageInfo> {
    let content = fs::read_to_string(source)?;
    let map = parse_map(&content).ok_or_else(|| {
        PebbleError::InvalidInput("Файл має бути коректним JSON-словником перекладу".into())
    })?;

    let raw_code = map
        .get("meta.code")
        .cloned()
        .or_else(|| {
            source
                .file_stem()
                .and_then(|s| s.to_str())
                .map(ToString::to_string)
        })
        .ok_or_else(|| PebbleError::InvalidInput("У файлі не вказано meta.code мови".into()))?;

    let code: String = raw_code
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if code.is_empty() {
        return Err(PebbleError::InvalidInput("Некоректний код мови".into()));
    }

    let name = map
        .get("meta.name")
        .cloned()
        .unwrap_or_else(|| code.to_uppercase());
    let author = map
        .get("meta.author")
        .cloned()
        .unwrap_or_else(|| "Community".into());

    let dir = custom_locales_dir()
        .ok_or_else(|| PebbleError::InvalidInput("Не знайдено папку HOME".into()))?;
    fs::create_dir_all(&dir)?;
    fs::write(dir.join(format!("{code}.json")), content)?;

    Ok(LanguageInfo {
        code,
        name,
        author,
        built_in: false,
    })
}

/// Download any community/Crowdin `.json` language packs merged into `smokedevv/pebble/locales/`.
pub fn sync_community_locales() -> Result<usize> {
    if !command_exists("curl") {
        return Err(PebbleError::CommandFailed(
            "Для завантаження перекладів потрібен curl".into(),
        ));
    }

    let list_json = run_command(
        "curl",
        &[
            "-fsSL",
            "--max-time",
            "10",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: Pebble-i18n",
            LOCALES_API_URL,
        ],
    )?;

    let entries: Vec<serde_json::Value> = serde_json::from_str(&list_json)
        .map_err(|e| PebbleError::CommandFailed(format!("Помилка відповіді GitHub: {e}")))?;

    let dir = custom_locales_dir()
        .ok_or_else(|| PebbleError::InvalidInput("Не знайдено папку HOME".into()))?;
    fs::create_dir_all(&dir)?;

    let mut downloaded = 0usize;
    for entry in entries {
        let Some(name) = entry.get("name").and_then(|n| n.as_str()) else {
            continue;
        };
        if !name.ends_with(".json") || name == "uk.json" || name == "en.json" {
            continue;
        }
        let Some(dl_url) = entry.get("download_url").and_then(|u| u.as_str()) else {
            continue;
        };
        if let Ok(content) = run_command("curl", &["-fsSL", "--max-time", "10", dl_url]) {
            if parse_map(&content).is_some() && fs::write(dir.join(name), content).is_ok() {
                downloaded += 1;
            }
        }
    }

    Ok(downloaded)
}

pub fn normalize_code(code: &str) -> String {
    match code.trim().to_lowercase().as_str() {
        "uk" | "ua" => "uk".into(),
        "en" => "en".into(),
        other if !other.is_empty() => other.to_string(),
        _ => "uk".into(),
    }
}

fn custom_locales_dir() -> Option<PathBuf> {
    home_dir().map(|h| h.join(".local/share/Pebble/locales"))
}

fn load_custom_map(code: &str) -> Option<HashMap<String, String>> {
    let path = custom_locales_dir()?.join(format!("{code}.json"));
    let content = fs::read_to_string(path).ok()?;
    parse_map(&content)
}

fn parse_map(json: &str) -> Option<HashMap<String, String>> {
    serde_json::from_str::<HashMap<String, String>>(json).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_builtin_uk_and_en_locales() {
        let uk = Locale::load("uk");
        assert_eq!(uk.t("nav.home"), "Головна");
        assert_eq!(uk.badge_code(), "UA");

        let en = Locale::load("en");
        assert_eq!(en.t("nav.home"), "Home");
        assert_eq!(en.badge_code(), "EN");

        let pl = Locale::load("pl");
        assert_eq!(pl.t("nav.home"), "Start");
        assert_eq!(pl.badge_code(), "PL");
    }

    #[test]
    fn normalizes_legacy_language_codes() {
        assert_eq!(normalize_code("Uk"), "uk");
        assert_eq!(normalize_code("En"), "en");
        assert_eq!(normalize_code("PL"), "pl");
    }
}
