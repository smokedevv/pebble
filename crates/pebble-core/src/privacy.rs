//! Privacy, firewall toggle, connected USB drives, and everyday device helpers.

use crate::cleaner::format_bytes;
use crate::sys::{command_exists, run_privileged};
use crate::{PebbleError, Result};
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacySummary {
    pub firewall_installed: bool,
    pub firewall_enabled: bool,
    pub flatpak_available: bool,
    pub kdeconnect_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbDrive {
    pub device_name: String,
    pub model: String,
    pub size_human: String,
}

/// Inspect current baseline privacy and device helper state without root.
pub fn inspect_privacy() -> PrivacySummary {
    let firewall_installed = command_exists("ufw");
    let firewall_enabled = fs::read_to_string("/etc/ufw/ufw.conf")
        .map(|content| content.lines().any(|l| l.trim() == "ENABLED=yes"))
        .unwrap_or(false);

    PrivacySummary {
        firewall_installed,
        firewall_enabled,
        flatpak_available: command_exists("flatpak"),
        kdeconnect_available: command_exists("kdeconnect-cli"),
    }
}

/// Enable or disable the system firewall (`ufw`) via graphical elevation.
pub fn set_firewall_enabled(enabled: bool) -> Result<String> {
    if !command_exists("ufw") {
        return Err(PebbleError::CommandFailed(
            "Брандмауер UFW не встановлено в системі".into(),
        ));
    }
    let arg = if enabled { "enable" } else { "disable" };
    run_privileged("ufw", &["--force", arg])?;
    Ok(if enabled {
        "Брандмауер увімкнено".into()
    } else {
        "Брандмауер вимкнено".into()
    })
}

/// List connected removable USB block devices from `/sys/block`.
pub fn list_usb_drives() -> Vec<UsbDrive> {
    let mut drives = Vec::new();
    let Ok(entries) = fs::read_dir("/sys/block") else {
        return drives;
    };

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("loop") || name.starts_with("ram") || name.starts_with("zram") {
            continue;
        }
        let base = entry.path();
        let removable = fs::read_to_string(base.join("removable"))
            .unwrap_or_default()
            .trim()
            .to_string();
        if removable != "1" {
            continue;
        }

        let sectors: u64 = fs::read_to_string(base.join("size"))
            .unwrap_or_default()
            .trim()
            .parse()
            .unwrap_or(0);
        if sectors == 0 {
            continue;
        }

        let model = fs::read_to_string(base.join("device/model"))
            .unwrap_or_else(|_| "USB-накопичувач".into())
            .trim()
            .to_string();

        drives.push(UsbDrive {
            device_name: name,
            model,
            size_human: format_bytes(sectors * 512),
        });
    }

    drives
}
