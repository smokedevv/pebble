//! One-click system restore points and personal file backups.

use serde::{Deserialize, Serialize};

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

fn command_exists(bin: &str) -> bool {
    std::env::var_os("PATH")
        .map(|paths| {
            std::env::split_paths(&paths).any(|dir| dir.join(bin).is_file())
        })
        .unwrap_or(false)
}
