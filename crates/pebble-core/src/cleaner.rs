//! Safe disk cleaner — trash, thumbnails, and package cache analysis & cleanup.

use crate::sys::{command_exists, home_dir, run_command, run_privileged};
use crate::{PebbleError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LargeFile {
    pub path: PathBuf,
    pub name: String,
    pub size_bytes: u64,
    pub size_human: String,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrphanSummary {
    pub apt_count: usize,
    pub apt_bytes: u64,
    pub flatpak_unused_count: usize,
}

/// Scan leftover dependencies from uninstalled APT packages and unused Flatpak runtimes.
pub fn scan_orphan_packages() -> OrphanSummary {
    let (apt_count, apt_bytes) = if command_exists("apt-get") {
        let out = run_command("apt-get", &["--dry-run", "autoremove"]).unwrap_or_default();
        parse_apt_autoremove_dry_run(&out)
    } else {
        (0, 0)
    };

    let flatpak_unused_count = if command_exists("flatpak") {
        let out = run_command("flatpak", &["uninstall", "--unused", "--assumeno"])
            .unwrap_or_default();
        parse_flatpak_unused_count(&out)
    } else {
        0
    };

    OrphanSummary {
        apt_count,
        apt_bytes,
        flatpak_unused_count,
    }
}

pub(crate) fn parse_apt_autoremove_dry_run(out: &str) -> (usize, u64) {
    let mut count = 0usize;
    let mut bytes = 0u64;
    for line in out.lines() {
        let l = line.trim();
        if l.starts_with("Remv ") {
            count += 1;
        } else if l.contains("disk space will be freed") || l.contains("буде звільнено") {
            // Try to parse e.g. "After this operation, 42.3 MB disk space will be freed."
            let tokens: Vec<&str> = l.split_whitespace().collect();
            for win in tokens.windows(2) {
                if let Ok(val) = win[0].replace(',', ".").parse::<f64>() {
                    let unit = win[1].to_lowercase();
                    if unit.starts_with("gb") || unit.starts_with("гб") {
                        bytes = (val * 1024.0 * 1024.0 * 1024.0) as u64;
                        break;
                    } else if unit.starts_with("mb") || unit.starts_with("мб") {
                        bytes = (val * 1024.0 * 1024.0) as u64;
                        break;
                    } else if unit.starts_with("kb") || unit.starts_with("кб") {
                        bytes = (val * 1024.0) as u64;
                        break;
                    }
                }
            }
        }
    }
    (count, bytes)
}

pub(crate) fn parse_flatpak_unused_count(out: &str) -> usize {
    out.lines()
        .filter(|l| {
            let t = l.trim();
            t.starts_with("1.")
                || t.starts_with("2.")
                || t.starts_with("3.")
                || t.starts_with("4.")
                || t.starts_with("5.")
                || t.starts_with("6.")
                || t.starts_with("7.")
                || t.starts_with("8.")
                || t.starts_with("9.")
        })
        .count()
}

/// Safely remove unused dependencies from deleted APT packages and unused Flatpak runtimes.
pub fn clean_orphan_packages() -> Result<String> {
    let mut actions = Vec::new();
    if command_exists("apt-get") {
        run_privileged("apt-get", &["autoremove", "-y"])?;
        actions.push("APT");
    } else if command_exists("dnf") {
        run_privileged("dnf", &["autoremove", "-y"])?;
        actions.push("DNF");
    }

    if command_exists("flatpak") && run_command("flatpak", &["uninstall", "--unused", "-y"]).is_ok() {
        actions.push("Flatpak");
    }

    if actions.is_empty() {
        Ok("Непотрібних пакетів не знайдено".into())
    } else {
        Ok(format!(
            "Залишкові пакети очищено ({})",
            actions.join(" + ")
        ))
    }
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

/// Find the largest non-hidden files in user Downloads, Videos, Documents, Desktop.
pub fn find_largest_files(limit: usize) -> Vec<LargeFile> {
    let Some(home) = home_dir() else {
        return Vec::new();
    };
    let mut roots = crate::sys::xdg_user_dirs(&[
        "XDG_DOWNLOAD_DIR",
        "XDG_VIDEOS_DIR",
        "XDG_DOCUMENTS_DIR",
        "XDG_DESKTOP_DIR",
    ]);
    for fallback in [
        "Downloads",
        "Завантажене",
        "Завантаження",
        "Videos",
        "Відео",
        "Documents",
        "Документи",
        "Desktop",
        "Десктоп",
    ] {
        let p = home.join(fallback);
        if p.is_dir() && !roots.contains(&p) {
            roots.push(p);
        }
    }

    let mut files = Vec::new();
    for root in roots {
        if root.is_dir() {
            collect_large_files(&root, 0, &mut files);
        }
    }

    files.sort_by_key(|a| std::cmp::Reverse(a.size_bytes));
    files.truncate(limit);
    files
}

fn collect_large_files(dir: &Path, depth: u8, out: &mut Vec<LargeFile>) {
    if depth > 4 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_file() {
            let size = meta.len();
            if size >= 5 * 1024 * 1024 {
                out.push(LargeFile {
                    path,
                    name,
                    size_bytes: size,
                    size_human: format_bytes(size),
                });
            }
        } else if meta.is_dir() {
            collect_large_files(&path, depth + 1, out);
        }
    }
}

/// Safely move a file to the system Trash (recoverable!).
pub fn move_file_to_trash(path: &Path) -> Result<String> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("файл")
        .to_string();
    let path_s = path.to_string_lossy();

    if command_exists("gio") {
        run_command("gio", &["trash", &path_s])?;
        return Ok(format!("«{name}» переміщено в смітник"));
    }

    let trash = trash_dir().ok_or_else(|| PebbleError::InvalidInput("Не знайдено смітник".into()))?;
    fs::create_dir_all(&trash)?;
    let dest = trash.join(&name);
    fs::rename(path, dest)?;
    Ok(format!("«{name}» переміщено в смітник"))
}

/// Open the containing folder of a file in the default Linux file manager.
pub fn reveal_in_file_manager(path: &Path) -> Result<()> {
    let parent = path.parent().unwrap_or(path);
    let parent_s = parent.to_string_lossy();
    let _ = std::process::Command::new("xdg-open")
        .arg(parent_s.as_ref())
        .spawn()?;
    Ok(())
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

    #[test]
    fn parses_apt_autoremove_output() {
        let sample = "Remv libfoo1 [1.0]\nRemv libbar2 [2.1]\nAfter this operation, 48.5 MB disk space will be freed.\n";
        let (count, bytes) = parse_apt_autoremove_dry_run(sample);
        assert_eq!(count, 2);
        assert!(bytes > 45 * 1024 * 1024);
    }
}
