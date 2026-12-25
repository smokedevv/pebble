//! One-click system restore points and personal folder backups.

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

#[derive(Debug, Clone, Serialize, Deserialize)]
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

/// Back up user Documents, Pictures, and Desktop into a chosen destination directory.
pub fn backup_personal_files(destination: &Path) -> Result<String> {
    let home = home_dir().ok_or_else(|| PebbleError::InvalidInput("Не знайдено HOME".into()))?;
    let backup_root = destination.join("Pebble-Backup");
    fs::create_dir_all(&backup_root)?;

    let folders = ["Documents", "Pictures", "Desktop", "Документи", "Зображення"];
    let mut copied = Vec::new();

    for folder in folders {
        let src = home.join(folder);
        if !src.is_dir() {
            continue;
        }
        if command_exists("rsync") {
            let src_s = src.to_string_lossy();
            let dst_s = backup_root.to_string_lossy();
            run_command("rsync", &["-a", &src_s, &dst_s])?;
            copied.push(folder);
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
