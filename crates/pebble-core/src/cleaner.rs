//! Safe disk cleaner — trash, thumbnails, and package cache analysis & cleanup.

use crate::sys::{command_exists, home_dir, run_privileged};
use crate::{PebbleError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanableCategory {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub estimated_bytes: u64,
    pub safe_by_default: bool,
}

/// Scan default safe cleanup categories and compute their real sizes on disk.
pub fn scan_categories() -> Vec<CleanableCategory> {
    let trash_bytes = trash_dir().map(|p| dir_size(&p)).unwrap_or(0);
    let thumb_bytes = thumbnails_dir().map(|p| dir_size(&p)).unwrap_or(0);
    let apt_bytes = dir_size(Path::new("/var/cache/apt/archives"));

    vec![
        CleanableCategory {
            id: "trash",
            title: "Смітник",
            description: "Видалені файли, які ще займають місце на диску",
            estimated_bytes: trash_bytes,
            safe_by_default: true,
        },
        CleanableCategory {
            id: "thumbnails",
            title: "Кеш мініатюр",
            description: "Старі ескізи зображень і відео (створяться заново автоматично)",
            estimated_bytes: thumb_bytes,
            safe_by_default: true,
        },
        CleanableCategory {
            id: "pkg_cache",
            title: "Кеш інсталяторів",
            description: "Тимчасові файли після встановлення та оновлення програм",
            estimated_bytes: apt_bytes,
            safe_by_default: true,
        },
    ]
}

/// Backward-compatible alias returning scanned categories.
pub fn default_categories() -> Vec<CleanableCategory> {
    scan_categories()
}

/// Safely clean a specific category and return approximate freed bytes.
pub fn clean_category(id: &str) -> Result<u64> {
    match id {
        "trash" => {
            let dir = trash_dir()
                .ok_or_else(|| PebbleError::InvalidInput("Не знайдено папку смітника".into()))?;
            let before = dir_size(&dir);
            clear_dir_contents(&dir)?;
            if let Some(info_dir) = home_dir().map(|h| h.join(".local/share/Trash/info")) {
                let _ = clear_dir_contents(&info_dir);
            }
            Ok(before)
        }
        "thumbnails" => {
            let dir = thumbnails_dir()
                .ok_or_else(|| PebbleError::InvalidInput("Не знайдено кеш мініатюр".into()))?;
            let before = dir_size(&dir);
            clear_dir_contents(&dir)?;
            Ok(before)
        }
        "pkg_cache" => {
            let before = dir_size(Path::new("/var/cache/apt/archives"));
            if command_exists("apt-get") {
                run_privileged("apt-get", &["clean"])?;
                Ok(before)
            } else if command_exists("dnf") {
                run_privileged("dnf", &["clean", "all"])?;
                Ok(before)
            } else {
                Ok(0)
            }
        }
        other => Err(PebbleError::InvalidInput(format!(
            "Невідома категорія очищення: {other}"
        ))),
    }
}

/// Format bytes into human-readable Ukrainian units.
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} ГБ", b / GB)
    } else if b >= MB {
        format!("{:.1} МБ", b / MB)
    } else if b >= KB {
        format!("{:.0} КБ", b / KB)
    } else {
        format!("{bytes} Б")
    }
}

fn trash_dir() -> Option<PathBuf> {
    home_dir().map(|h| h.join(".local/share/Trash/files"))
}

fn thumbnails_dir() -> Option<PathBuf> {
    home_dir().map(|h| h.join(".cache/thumbnails"))
}

fn dir_size(path: &Path) -> u64 {
    if !path.exists() {
        return 0;
    }
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if let Ok(meta) = fs::symlink_metadata(&p) {
                if meta.is_file() {
                    total = total.saturating_add(meta.len());
                } else if meta.is_dir() {
                    total = total.saturating_add(dir_size(&p));
                }
            }
        }
    }
    total
}

fn clear_dir_contents(path: &Path) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let p = entry.path();
        if p.is_dir() {
            fs::remove_dir_all(&p)?;
        } else {
            fs::remove_file(&p)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes_in_ukrainian() {
        assert_eq!(format_bytes(512), "512 Б");
        assert_eq!(format_bytes(2048), "2 КБ");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 МБ");
        assert_eq!(format_bytes(2 * 1024 * 1024 * 1024), "2.0 ГБ");
    }
}
