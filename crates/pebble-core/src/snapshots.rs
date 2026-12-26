//! One-click system restore points (list, create, rollback) and personal folder backups.

use crate::sys::{command_exists, home_dir, run_command, run_privileged};
use crate::{PebbleError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnapshotBackend {
    Timeshift,
    Snapper,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestorePoint {
    pub id: String,
    pub created_at: String,
    pub label: String,
    pub automatic: bool,
}

/// Detect which snapshot backend is available on the host.
pub fn detect_backend() -> SnapshotBackend {
    if command_exists("timeshift") {
        SnapshotBackend::Timeshift
    } else if command_exists("snapper") {
        SnapshotBackend::Snapper
    } else {
        SnapshotBackend::Unavailable
    }
}

/// Read existing restore points without forcing a password prompt if readable.
pub fn list_restore_points() -> Vec<RestorePoint> {
    match detect_backend() {
        SnapshotBackend::Timeshift => {
            if let Some(local) = read_timeshift_snapshots_dir(Path::new("/timeshift/snapshots")) {
                if !local.is_empty() {
                    return local;
                }
            }
            if let Ok(out) = run_command("timeshift", &["--list"]) {
                return parse_timeshift_list(&out);
            }
            Vec::new()
        }
        SnapshotBackend::Snapper => {
            if let Ok(out) = run_command("snapper", &["list"]) {
                return parse_snapper_list(&out);
            }
            Vec::new()
        }
        SnapshotBackend::Unavailable => Vec::new(),
    }
}

/// Fetch restore points using elevated privileges when user clicks Refresh.
pub fn list_restore_points_privileged() -> Result<Vec<RestorePoint>> {
    match detect_backend() {
        SnapshotBackend::Timeshift => {
            let out = run_privileged("timeshift", &["--list"])?;
            Ok(parse_timeshift_list(&out))
        }
        SnapshotBackend::Snapper => {
            let out = run_privileged("snapper", &["list"])?;
            Ok(parse_snapper_list(&out))
        }
        SnapshotBackend::Unavailable => Err(PebbleError::CommandFailed(
            "Timeshift або Snapper не встановлено".into(),
        )),
    }
}

fn read_timeshift_snapshots_dir(dir: &Path) -> Option<Vec<RestorePoint>> {
    let entries = fs::read_dir(dir).ok()?;
    let mut points = Vec::new();
    for entry in entries.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let id = entry.file_name().to_string_lossy().to_string();
        let info_path = entry.path().join("info.json");
        let (label, automatic) = fs::read_to_string(info_path)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .map(|v| {
                let comment = v
                    .get("comments")
                    .and_then(|c| c.as_str())
                    .unwrap_or("Точка відновлення")
                    .to_string();
                let tags = v.get("tags").and_then(|t| t.as_str()).unwrap_or("");
                let auto = !tags.contains('O');
                (
                    if comment.trim().is_empty() {
                        "Точка відновлення".into()
                    } else {
                        comment
                    },
                    auto,
                )
            })
            .unwrap_or_else(|| ("Точка відновлення".into(), false));

        points.push(RestorePoint {
            created_at: id.replace('_', " "),
            id,
            label,
            automatic,
        });
    }
    points.sort_by(|a, b| b.id.cmp(&a.id));
    Some(points)
}

pub(crate) fn parse_timeshift_list(output: &str) -> Vec<RestorePoint> {
    let mut points = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        // Format: "0    >  2026-12-25_18-30-00  O     Comment here"
        if parts.len() >= 4 && parts[1] == ">" {
            let id = parts[2].to_string();
            let tags = parts[3];
            let comment = if parts.len() > 4 {
                parts[4..].join(" ")
            } else {
                "Точка відновлення".into()
            };
            points.push(RestorePoint {
                created_at: id.replace('_', " "),
                id,
                label: comment,
                automatic: !tags.contains('O'),
            });
        }
    }
    points.reverse();
    points
}

pub(crate) fn parse_snapper_list(output: &str) -> Vec<RestorePoint> {
    let mut points = Vec::new();
    for line in output.lines().skip(2) {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        if cols.len() >= 7 {
            let id = cols[0].trim_end_matches('*').trim().to_string();
            if id.is_empty() || id == "0" || !id.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            let created_at = cols[3].to_string();
            let desc = if cols[6].is_empty() {
                "Знімок Snapper".into()
            } else {
                cols[6].to_string()
            };
            points.push(RestorePoint {
                id,
                created_at,
                label: desc,
                automatic: cols[1] == "pre" || cols[1] == "post",
            });
        }
    }
    points.reverse();
    points
}

/// Create a new system restore point using Timeshift or Snapper.
pub fn create_restore_point(label: &str) -> Result<String> {
    let clean_label = if label.trim().is_empty() {
        "Точка відновлення Pebble"
    } else {
        label.trim()
    };

    match detect_backend() {
        SnapshotBackend::Timeshift => {
            run_privileged("timeshift", &["--create", "--comments", clean_label])?;
            Ok(format!("Точку відновлення «{clean_label}» створено"))
        }
        SnapshotBackend::Snapper => {
            run_privileged("snapper", &["create", "--description", clean_label])?;
            Ok(format!("Знімок Snapper «{clean_label}» створено"))
        }
        SnapshotBackend::Unavailable => Err(PebbleError::CommandFailed(
            "Встановіть Timeshift або Snapper для створення точок відновлення системи".into(),
        )),
    }
}

/// Roll back the system to a specific snapshot ID.
pub fn restore_snapshot(snapshot_id: &str) -> Result<String> {
    let id = snapshot_id.trim();
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(PebbleError::InvalidInput(
            "Некоректний ідентифікатор знімка".into(),
        ));
    }

    match detect_backend() {
        SnapshotBackend::Timeshift => {
            run_privileged(
                "timeshift",
                &["--restore", "--snapshot", id, "--skip-grub", "--yes"],
            )?;
            Ok(format!(
                "Систему відновлено до {id} — перезавантажте комп'ютер"
            ))
        }
        SnapshotBackend::Snapper => {
            let range = format!("{id}..0");
            run_privileged("snapper", &["undochange", &range])?;
            Ok(format!(
                "Зміни відкочено до знімка #{id} — перезавантажте комп'ютер"
            ))
        }
        SnapshotBackend::Unavailable => Err(PebbleError::CommandFailed(
            "Timeshift або Snapper не встановлено".into(),
        )),
    }
}

/// Back up user Documents, Pictures, and Desktop into a chosen destination directory.
pub fn backup_personal_files(destination: &Path) -> Result<String> {
    let home = home_dir().ok_or_else(|| PebbleError::InvalidInput("Не знайдено HOME".into()))?;
    let backup_root = destination.join("Pebble-Backup");
    fs::create_dir_all(&backup_root)?;

    let mut sources = crate::sys::xdg_user_dirs(&[
        "XDG_DOCUMENTS_DIR",
        "XDG_PICTURES_DIR",
        "XDG_DESKTOP_DIR",
    ]);
    for folder in [
        "Documents",
        "Pictures",
        "Desktop",
        "Документи",
        "Зображення",
        "Десктоп",
    ] {
        let p = home.join(folder);
        if p.is_dir() && !sources.contains(&p) {
            sources.push(p);
        }
    }

    let mut copied = Vec::new();
    for src in sources {
        if command_exists("rsync") {
            let src_s = src.to_string_lossy();
            let dst_s = backup_root.to_string_lossy();
            run_command("rsync", &["-a", &src_s, &dst_s])?;
            if let Some(name) = src.file_name().and_then(|n| n.to_str()) {
                copied.push(name.to_string());
            }
        }
    }

    if copied.is_empty() {
        Ok(format!(
            "Папку для бекапу створено в {}, але стандартних папок для копіювання не знайдено",
            backup_root.display()
        ))
    } else {
        Ok(format!(
            "Збережено папки ({}) у {}",
            copied.join(", "),
            backup_root.display()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_timeshift_output() {
        let sample = "\
Num     Name                 Tags  Description
------------------------------------------------------------------------------
0    >  2026-12-24_12-00-00  D     Daily backup
1    >  2026-12-25_18-30-00  O     Перед оновленням";
        let pts = parse_timeshift_list(sample);
        assert_eq!(pts.len(), 2);
        assert_eq!(pts[0].id, "2026-12-25_18-30-00");
        assert_eq!(pts[0].label, "Перед оновленням");
        assert!(!pts[0].automatic);
        assert!(pts[1].automatic);
    }

    #[test]
    fn parses_snapper_output() {
        let sample = "\
 # | Type   | Pre # | Date                     | User | Cleanup | Description
---+--------+-------+--------------------------+------+---------+----------------
0  | single |       |                          | root |         | current
12 | single |       | 2026-12-25 18:00:00      | root | number  | Before update";
        let pts = parse_snapper_list(sample);
        assert_eq!(pts.len(), 1);
        assert_eq!(pts[0].id, "12");
        assert_eq!(pts[0].label, "Before update");
    }
}
