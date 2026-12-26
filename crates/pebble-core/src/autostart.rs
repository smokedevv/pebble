//! Autostart Manager — inspect, toggle, add, and remove desktop login apps
//! stored in `~/.config/autostart/*.desktop`.

use crate::sys::home_dir;
use crate::{PebbleError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutostartEntry {
    pub file_name: String,
    pub name: String,
    pub comment: String,
    pub exec: String,
    pub enabled: bool,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopAppEntry {
    pub file_name: String,
    pub name: String,
    pub comment: String,
    pub path: PathBuf,
}

pub fn autostart_dir() -> Option<PathBuf> {
    home_dir().map(|h| h.join(".config/autostart"))
}

/// List all user autostart `.desktop` entries sorted alphabetically.
pub fn list_autostart_entries() -> Vec<AutostartEntry> {
    let Some(dir) = autostart_dir() else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
            continue;
        }
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        if let Some(parsed) = parse_autostart_desktop(&path, &content) {
            out.push(parsed);
        }
    }

    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

pub(crate) fn parse_autostart_desktop(path: &Path, content: &str) -> Option<AutostartEntry> {
    let mut in_desktop_entry = false;
    let mut name = String::new();
    let mut name_uk = String::new();
    let mut comment = String::new();
    let mut comment_uk = String::new();
    let mut exec = String::new();
    let mut hidden = false;
    let mut gnome_enabled = true;

    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_desktop_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            match key {
                "Name" => name = val.to_string(),
                "Name[uk]" => name_uk = val.to_string(),
                "Comment" => comment = val.to_string(),
                "Comment[uk]" => comment_uk = val.to_string(),
                "Exec" => exec = val.to_string(),
                "Hidden" => hidden = val.eq_ignore_ascii_case("true"),
                "X-GNOME-Autostart-enabled" => {
                    gnome_enabled = !val.eq_ignore_ascii_case("false");
                }
                _ => {}
            }
        }
    }

    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("app.desktop")
        .to_string();

    let display_name = if !name_uk.is_empty() {
        name_uk
    } else if !name.is_empty() {
        name
    } else {
        file_name.trim_end_matches(".desktop").to_string()
    };

    let display_comment = if !comment_uk.is_empty() {
        comment_uk
    } else {
        comment
    };

    Some(AutostartEntry {
        file_name,
        name: display_name,
        comment: display_comment,
        exec,
        enabled: !hidden && gnome_enabled,
        path: path.to_path_buf(),
    })
}

/// Enable or disable an autostart `.desktop` entry safely without losing other keys.
pub fn set_autostart_enabled(path: &Path, enabled: bool) -> Result<String> {
    let content = fs::read_to_string(path)?;
    let updated = rewrite_autostart_flags(&content, enabled);
    fs::write(path, updated)?;
    Ok(if enabled {
        "Автозапуск увімкнено".into()
    } else {
        "Автозапуск вимкнено".into()
    })
}

pub(crate) fn rewrite_autostart_flags(content: &str, enabled: bool) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut in_entry = false;
    let mut saw_gnome = false;
    let mut saw_hidden = false;

    for raw in content.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_entry {
                if !saw_gnome {
                    lines.push(format!("X-GNOME-Autostart-enabled={enabled}"));
                }
                if !saw_hidden {
                    lines.push(format!("Hidden={}", !enabled));
                }
                saw_gnome = true;
                saw_hidden = true;
            }
            in_entry = trimmed == "[Desktop Entry]";
            lines.push(raw.to_string());
            continue;
        }
        if in_entry {
            if let Some((k, _)) = trimmed.split_once('=') {
                let key = k.trim();
                if key == "X-GNOME-Autostart-enabled" {
                    lines.push(format!("X-GNOME-Autostart-enabled={enabled}"));
                    saw_gnome = true;
                    continue;
                }
                if key == "Hidden" {
                    lines.push(format!("Hidden={}", !enabled));
                    saw_hidden = true;
                    continue;
                }
            }
        }
        lines.push(raw.to_string());
    }

    if in_entry {
        if !saw_gnome {
            lines.push(format!("X-GNOME-Autostart-enabled={enabled}"));
        }
        if !saw_hidden {
            lines.push(format!("Hidden={}", !enabled));
        }
    }

    let mut out = lines.join("\n");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// Remove a `.desktop` file from `~/.config/autostart`.
pub fn remove_autostart_entry(path: &Path) -> Result<String> {
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok("Програму прибрано з автозапуску".into())
}

/// List user-facing installed desktop applications that can be added to autostart.
pub fn list_installed_desktop_apps() -> Vec<DesktopAppEntry> {
    let mut dirs = vec![
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
        PathBuf::from("/var/lib/snapd/desktop/applications"),
    ];
    if let Some(h) = home_dir() {
        dirs.push(h.join(".local/share/applications"));
        dirs.push(h.join(".local/share/flatpak/exports/share/applications"));
    }

    let mut seen = HashSet::new();
    let mut apps = Vec::new();

    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Ok(content) = fs::read_to_string(&path) else {
                continue;
            };
            if is_hidden_desktop_app(&content) {
                continue;
            }
            let Some(parsed) = parse_autostart_desktop(&path, &content) else {
                continue;
            };
            if parsed.exec.is_empty() || parsed.name.is_empty() {
                continue;
            }
            let key = parsed.name.to_lowercase();
            if seen.insert(key) {
                apps.push(DesktopAppEntry {
                    file_name: parsed.file_name,
                    name: parsed.name,
                    comment: parsed.comment,
                    path,
                });
            }
        }
    }

    apps.sort_by_key(|a| a.name.to_lowercase());
    apps
}

fn is_hidden_desktop_app(content: &str) -> bool {
    let mut in_entry = false;
    for raw in content.lines() {
        let l = raw.trim();
        if l.starts_with('[') && l.ends_with(']') {
            in_entry = l == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            if (key == "NoDisplay" || key == "Hidden") && val.eq_ignore_ascii_case("true") {
                return true;
            }
            if key == "Type" && val != "Application" {
                return true;
            }
        }
    }
    false
}

/// Copy an installed `.desktop` launcher into `~/.config/autostart/` and enable it.
pub fn add_app_to_autostart(source_desktop: &Path) -> Result<AutostartEntry> {
    let dir = autostart_dir()
        .ok_or_else(|| PebbleError::InvalidInput("Не знайдено папку автозапуску".into()))?;
    fs::create_dir_all(&dir)?;

    let file_name = source_desktop
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| PebbleError::InvalidInput("Некоректний .desktop файл".into()))?;

    let content = fs::read_to_string(source_desktop)?;
    let updated = rewrite_autostart_flags(&content, true);
    let dest = dir.join(file_name);
    fs::write(&dest, &updated)?;

    parse_autostart_desktop(&dest, &updated)
        .ok_or_else(|| PebbleError::InvalidInput("Не вдалося прочитати створений ярлик".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_and_parses_autostart_flags() {
        let sample = "[Desktop Entry]\nType=Application\nName=Telegram\nExec=telegram-desktop\n";
        let disabled = rewrite_autostart_flags(sample, false);
        let parsed_off = parse_autostart_desktop(Path::new("telegram.desktop"), &disabled).unwrap();
        assert!(!parsed_off.enabled);
        assert_eq!(parsed_off.name, "Telegram");

        let reenabled = rewrite_autostart_flags(&disabled, true);
        let parsed_on = parse_autostart_desktop(Path::new("telegram.desktop"), &reenabled).unwrap();
        assert!(parsed_on.enabled);
    }
}
