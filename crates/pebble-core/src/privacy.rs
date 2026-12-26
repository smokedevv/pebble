//! Privacy, firewall toggle, pre-open File Safety Scanner (SHA-256 + ClamAV + VirusTotal),
//! smartphone-style Flatpak app permissions, and connected USB drives.

use crate::cleaner::format_bytes;
use crate::sys::{command_exists, run_command, run_privileged};
use crate::{PebbleError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacySummary {
    pub firewall_installed: bool,
    pub firewall_enabled: bool,
    pub flatpak_available: bool,
    pub kdeconnect_available: bool,
    pub clamav_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbDrive {
    pub device_name: String,
    pub partition_dev: Option<String>,
    pub mount_point: Option<String>,
    pub model: String,
    pub size_human: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsbFsType {
    ExFat,
    Fat32,
}

impl UsbFsType {
    pub fn label(self) -> &'static str {
        match self {
            UsbFsType::ExFat => "exFAT",
            UsbFsType::Fat32 => "FAT32",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ScanVerdict {
    Clean,
    ThreatDetected,
    HashOnly,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileScanReport {
    pub file_name: String,
    pub size_human: String,
    pub sha256: String,
    pub virustotal_url: String,
    pub verdict: ScanVerdict,
    pub summary: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlatpakPerm {
    HomeFiles,
    Network,
    Devices,
    Audio,
}

#[derive(Debug, Clone, Serialize)]
pub struct FlatpakAppPerms {
    pub app_id: String,
    pub name: String,
    pub home_files: bool,
    pub network: bool,
    pub devices: bool,
    pub audio: bool,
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
        clamav_available: command_exists("clamscan"),
    }
}

/// Compute SHA-256 hash and run local ClamAV check (if installed) without uploading the file.
pub fn scan_file_safety(path: &Path) -> Result<FileScanReport> {
    let meta = fs::metadata(path)?;
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file")
        .to_string();
    let size_human = format_bytes(meta.len());
    let path_s = path.to_string_lossy();

    let sha_out = run_command("sha256sum", &[&path_s])?;
    let sha256 = sha_out
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string();
    let virustotal_url = format!("https://www.virustotal.com/gui/file/{sha256}");

    if command_exists("clamscan") {
        let output = std::process::Command::new("clamscan")
            .args(["--no-summary", &path_s])
            .output()?;
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if output.status.code() == Some(1) {
            return Ok(FileScanReport {
                file_name,
                size_human,
                sha256,
                virustotal_url,
                verdict: ScanVerdict::ThreatDetected,
                summary: format!("УВАГА! ClamAV виявив загрозу: {stdout}"),
            });
        } else if output.status.success() {
            return Ok(FileScanReport {
                file_name,
                size_human,
                sha256,
                virustotal_url,
                verdict: ScanVerdict::Clean,
                summary: "Локальна перевірка ClamAV: загроз не виявлено. За бажанням перевірте хеш на VirusTotal.".into(),
            });
        }
    }

    Ok(FileScanReport {
        file_name,
        size_human,
        sha256,
        virustotal_url,
        verdict: ScanVerdict::HashOnly,
        summary: "Пораховано SHA-256 відбиток файлу (сам файл нікуди не завантажується). Натисніть «Перевірити на VirusTotal», щоб побачити репутацію файлу по хешу.".into(),
    })
}

/// List installed Flatpak apps and their effective smartphone-style permissions.
pub fn list_flatpak_app_permissions() -> Vec<FlatpakAppPerms> {
    if !command_exists("flatpak") {
        return Vec::new();
    }
    let Ok(out) = run_command("flatpak", &["list", "--app", "--columns=application,name"]) else {
        return Vec::new();
    };

    let mut apps = Vec::new();
    for line in out.lines() {
        let mut parts = line.split('\t');
        let app_id = parts.next().unwrap_or("").trim().to_string();
        if app_id.is_empty() {
            continue;
        }
        let name = parts
            .next()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&app_id)
            .to_string();

        let overrides = run_command("flatpak", &["override", "--user", "--show", &app_id])
            .unwrap_or_default();
        let perms = parse_flatpak_overrides(&overrides);

        apps.push(FlatpakAppPerms {
            app_id,
            name,
            home_files: perms.0,
            network: perms.1,
            devices: perms.2,
            audio: perms.3,
        });
    }
    apps
}

pub(crate) fn parse_flatpak_overrides(text: &str) -> (bool, bool, bool, bool) {
    let mut home_files = true;
    let mut network = true;
    let mut devices = true;
    let mut audio = true;

    for line in text.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("filesystems=") {
            if rest.contains("!home") {
                home_files = false;
            }
        } else if let Some(rest) = l.strip_prefix("shared=") {
            if rest.contains("!network") {
                network = false;
            }
        } else if let Some(rest) = l.strip_prefix("devices=") {
            if rest.contains("!all") {
                devices = false;
            }
        } else if let Some(rest) = l.strip_prefix("sockets=") {
            if rest.contains("!pulseaudio") {
                audio = false;
            }
        }
    }

    (home_files, network, devices, audio)
}

/// Toggle a specific permission for a Flatpak app using `flatpak override --user`.
pub fn set_flatpak_permission(app_id: &str, perm: FlatpakPerm, allow: bool) -> Result<String> {
    if !command_exists("flatpak") {
        return Err(PebbleError::CommandFailed("Flatpak не встановлено".into()));
    }

    let flag = match (perm, allow) {
        (FlatpakPerm::HomeFiles, true) => "--filesystem=home",
        (FlatpakPerm::HomeFiles, false) => "--nofilesystem=home",
        (FlatpakPerm::Network, true) => "--share=network",
        (FlatpakPerm::Network, false) => "--unshare=network",
        (FlatpakPerm::Devices, true) => "--device=all",
        (FlatpakPerm::Devices, false) => "--nodevice=all",
        (FlatpakPerm::Audio, true) => "--socket=pulseaudio",
        (FlatpakPerm::Audio, false) => "--nosocket=pulseaudio",
    };

    run_command("flatpak", &["override", "--user", flag, app_id])?;
    Ok(if allow {
        "Дозвіл надано (перезапустіть програму)".into()
    } else {
        "Дозвіл обмежено (перезапустіть програму)".into()
    })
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

/// List connected removable USB block devices from `/sys/block` + `/proc/mounts`.
pub fn list_usb_drives() -> Vec<UsbDrive> {
    let mut drives = Vec::new();
    let Ok(entries) = fs::read_dir("/sys/block") else {
        return drives;
    };
    let mounts = fs::read_to_string("/proc/mounts").unwrap_or_default();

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

        let (partition_dev, mount_point) = find_usb_mount(&name, &mounts);

        drives.push(UsbDrive {
            device_name: name,
            partition_dev,
            mount_point,
            model,
            size_human: format_bytes(sectors * 512),
        });
    }

    drives
}

pub(crate) fn find_usb_mount(dev_name: &str, mounts_text: &str) -> (Option<String>, Option<String>) {
    let prefix = format!("/dev/{dev_name}");
    for line in mounts_text.lines() {
        let mut parts = line.split_whitespace();
        let dev = parts.next().unwrap_or("");
        let mnt = parts.next().unwrap_or("");
        if dev == prefix || dev.starts_with(&prefix) {
            let unescaped = mnt.replace("\\040", " ");
            return (Some(dev.to_string()), Some(unescaped));
        }
    }
    (None, None)
}

/// Open a mounted USB drive in the default file manager.
pub fn open_usb_drive(mount_point: &str) -> Result<()> {
    let _ = std::process::Command::new("xdg-open")
        .arg(mount_point)
        .spawn()?;
    Ok(())
}

/// Safely unmount and power-off a removable USB drive using `udisksctl`.
pub fn eject_usb_drive(device_name: &str, partition_dev: Option<&str>) -> Result<String> {
    if !is_safe_block_name(device_name) {
        return Err(PebbleError::InvalidInput("Некоректна назва пристрою".into()));
    }
    if !command_exists("udisksctl") {
        return Err(PebbleError::CommandFailed(
            "Для безпечного витягання потрібен udisks2 (udisksctl)".into(),
        ));
    }

    if let Some(part) = partition_dev {
        let _ = run_command("udisksctl", &["unmount", "-b", part]);
    }
    let dev_path = format!("/dev/{device_name}");
    run_command("udisksctl", &["power-off", "-b", &dev_path])?;
    Ok("Флешку безпечно витягнуто — можна від'єднувати".into())
}

/// Safely format a removable USB drive as exFAT or FAT32 (requires explicit user confirmation in UI).
pub fn format_usb_drive(device_name: &str, fs_type: UsbFsType, label: &str) -> Result<String> {
    if !is_safe_block_name(device_name) {
        return Err(PebbleError::InvalidInput("Некоректна назва пристрою".into()));
    }
    let rem_path = format!("/sys/block/{device_name}/removable");
    let removable = fs::read_to_string(&rem_path).unwrap_or_default();
    if removable.trim() != "1" {
        return Err(PebbleError::InvalidInput(
            "Захист: форматувати дозволено лише знімні USB-накопичувачі".into(),
        ));
    }

    let clean_label: String = label
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(11)
        .collect();
    let final_label = if clean_label.is_empty() {
        "PEBBLE_USB".to_string()
    } else {
        clean_label.to_uppercase()
    };

    let target_part = if Path::new(&format!("/dev/{device_name}1")).exists() {
        format!("/dev/{device_name}1")
    } else {
        format!("/dev/{device_name}")
    };

    let mkfs_cmd = match fs_type {
        UsbFsType::ExFat => {
            if !command_exists("mkfs.exfat") {
                return Err(PebbleError::CommandFailed(
                    "Для форматування в exFAT потрібен пакет exfatprogs".into(),
                ));
            }
            format!("umount /dev/{device_name}* 2>/dev/null || true; mkfs.exfat -n {final_label} {target_part}")
        }
        UsbFsType::Fat32 => {
            if !command_exists("mkfs.vfat") {
                return Err(PebbleError::CommandFailed(
                    "Для форматування в FAT32 потрібен пакет dosfstools".into(),
                ));
            }
            format!("umount /dev/{device_name}* 2>/dev/null || true; mkfs.vfat -F 32 -n {final_label} {target_part}")
        }
    };

    run_privileged("sh", &["-c", &mkfs_cmd])?;
    Ok(format!(
        "Флешку відформатовано у {} ({final_label})",
        fs_type.label()
    ))
}

fn is_safe_block_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 16
        && name.chars().all(|c| c.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_flatpak_override_restrictions() {
        let sample = "[Context]\nshared=!network;\nfilesystems=!home;\ndevices=!all;\nsockets=!pulseaudio;\n";
        assert_eq!(parse_flatpak_overrides(sample), (false, false, false, false));
    }

    #[test]
    fn finds_usb_mount_point_with_spaces() {
        let mounts = "/dev/sdb1 /media/user/My\\040USB vfat rw 0 0\n";
        let (part, mnt) = find_usb_mount("sdb", mounts);
        assert_eq!(part.as_deref(), Some("/dev/sdb1"));
        assert_eq!(mnt.as_deref(), Some("/media/user/My USB"));
    }
}
