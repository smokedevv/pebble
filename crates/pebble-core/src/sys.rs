//! Shared system helpers, OS/hardware/distro detection, and safe command execution.

use crate::{PebbleError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DistroFamily {
    Ubuntu,
    Mint,
    Debian,
    Fedora,
    Arch,
    OpenSuse,
    Other,
}

impl DistroFamily {
    pub fn package_format_hint(self) -> &'static str {
        match self {
            DistroFamily::Ubuntu | DistroFamily::Mint | DistroFamily::Debian => ".deb",
            DistroFamily::Fedora | DistroFamily::OpenSuse => ".rpm",
            DistroFamily::Arch => "Flatpak / AUR",
            DistroFamily::Other => "Flatpak / .AppImage",
        }
    }

    pub fn app_store_name(self) -> &'static str {
        match self {
            DistroFamily::Ubuntu => "Центр програм Ubuntu (App Center)",
            DistroFamily::Mint => "Менеджер програм (Software Manager)",
            DistroFamily::Debian => "Центр програм GNOME / Discover",
            DistroFamily::Fedora => "Центр програм (GNOME Software / Discover)",
            DistroFamily::Arch => "Discover або Pamac",
            DistroFamily::OpenSuse => "Discover або YaST Software",
            DistroFamily::Other => "системний магазин програм",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DesktopFamily {
    Gnome,
    Kde,
    Cinnamon,
    Xfce,
    Other,
}

impl DesktopFamily {
    pub fn display_name(self) -> &'static str {
        match self {
            DesktopFamily::Gnome => "GNOME",
            DesktopFamily::Kde => "KDE Plasma",
            DesktopFamily::Cinnamon => "Cinnamon",
            DesktopFamily::Xfce => "XFCE",
            DesktopFamily::Other => "Linux Desktop",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistroProfile {
    pub pretty_name: String,
    pub family: DistroFamily,
    pub desktop: DesktopFamily,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemOverview {
    pub distro_name: String,
    pub desktop_env: String,
    pub total_ram_bytes: u64,
    pub available_ram_bytes: u64,
    pub disk_total_bytes: u64,
    pub disk_free_bytes: u64,
}

/// Check if an executable exists in PATH.
pub fn command_exists(bin: &str) -> bool {
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(bin).is_file()))
        .unwrap_or(false)
}

/// Return current user's home directory.
pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// Resolve localized XDG user directories (Downloads/Завантажене, Desktop/Десктоп, etc.)
/// from `~/.config/user-dirs.dirs` so Pebble works across every system language.
pub fn xdg_user_dirs(keys: &[&str]) -> Vec<PathBuf> {
    let Some(home) = home_dir() else {
        return Vec::new();
    };
    let mut dirs = Vec::new();
    if let Ok(content) = fs::read_to_string(home.join(".config/user-dirs.dirs")) {
        for key in keys {
            let prefix = format!("{key}=");
            for line in content.lines() {
                if let Some(rest) = line.trim().strip_prefix(&prefix) {
                    let raw = rest.trim_matches('"');
                    let resolved = if let Some(rel) = raw.strip_prefix("$HOME/") {
                        home.join(rel)
                    } else {
                        PathBuf::from(raw)
                    };
                    if resolved.is_dir() && resolved != home && !dirs.contains(&resolved) {
                        dirs.push(resolved);
                    }
                }
            }
        }
    }
    dirs
}

/// Execute a command and return combined stdout/stderr on success.
pub fn run_command(program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program).args(args).output()?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();

    if output.status.success() {
        Ok(if stdout.is_empty() { stderr } else { stdout })
    } else {
        let msg = if stderr.is_empty() { stdout } else { stderr };
        Err(PebbleError::CommandFailed(format!(
            "{program} failed: {msg}"
        )))
    }
}

/// Execute a privileged command via `pkexec` (native graphical password prompt).
pub fn run_privileged(program: &str, args: &[&str]) -> Result<String> {
    if !command_exists("pkexec") {
        return Err(PebbleError::CommandFailed(
            "У системі не знайдено pkexec для запиту прав адміністратора".into(),
        ));
    }
    let mut full_args = Vec::with_capacity(args.len() + 1);
    full_args.push(program);
    full_args.extend_from_slice(args);
    run_command("pkexec", &full_args)
}

/// Detect distro family and desktop environment for tailored guidance.
pub fn detect_distro_profile() -> DistroProfile {
    let os_release = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let desktop_raw = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    parse_distro_profile(&os_release, &desktop_raw)
}

pub(crate) fn parse_distro_profile(os_release: &str, desktop_raw: &str) -> DistroProfile {
    let pretty_name = parse_os_release_field(os_release, "PRETTY_NAME")
        .unwrap_or_else(|| "Linux".into());
    let id = parse_os_release_field(os_release, "ID")
        .unwrap_or_default()
        .to_ascii_lowercase();
    let id_like = parse_os_release_field(os_release, "ID_LIKE")
        .unwrap_or_default()
        .to_ascii_lowercase();

    let family = if id == "linuxmint" || pretty_name.to_ascii_lowercase().contains("mint") {
        DistroFamily::Mint
    } else if id == "ubuntu" || id == "pop" || id == "zorin" || id_like.contains("ubuntu") {
        DistroFamily::Ubuntu
    } else if id == "debian" || id_like.contains("debian") {
        DistroFamily::Debian
    } else if id == "fedora" || id == "nobara" || id == "bazzite" || id_like.contains("fedora") {
        DistroFamily::Fedora
    } else if id == "arch"
        || id == "manjaro"
        || id == "endeavouros"
        || id == "cachyos"
        || id_like.contains("arch")
    {
        DistroFamily::Arch
    } else if id.contains("suse") || id_like.contains("suse") {
        DistroFamily::OpenSuse
    } else {
        DistroFamily::Other
    };

    let de_lower = desktop_raw.to_ascii_lowercase();
    let desktop = if de_lower.contains("cinnamon") {
        DesktopFamily::Cinnamon
    } else if de_lower.contains("kde") || de_lower.contains("plasma") {
        DesktopFamily::Kde
    } else if de_lower.contains("xfce") {
        DesktopFamily::Xfce
    } else if de_lower.contains("gnome") || de_lower.contains("ubuntu") {
        DesktopFamily::Gnome
    } else {
        DesktopFamily::Other
    };

    DistroProfile {
        pretty_name,
        family,
        desktop,
    }
}

/// Collect a lightweight system overview for the Home dashboard.
pub fn collect_system_overview() -> SystemOverview {
    let profile = detect_distro_profile();
    let (total_ram_bytes, available_ram_bytes) = read_meminfo().unwrap_or((0, 0));
    let (disk_total_bytes, disk_free_bytes) = read_root_disk_usage().unwrap_or((0, 0));

    SystemOverview {
        distro_name: profile.pretty_name,
        desktop_env: profile.desktop.display_name().to_string(),
        total_ram_bytes,
        available_ram_bytes,
        disk_total_bytes,
        disk_free_bytes,
    }
}

pub(crate) fn parse_os_release_field(content: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}=");
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix(&prefix) {
            return Some(rest.trim_matches('"').trim_matches('\'').to_string());
        }
    }
    None
}

fn read_meminfo() -> Option<(u64, u64)> {
    let content = fs::read_to_string("/proc/meminfo").ok()?;
    let mut total_kb = 0u64;
    let mut avail_kb = 0u64;

    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kb = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail_kb = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
        }
    }

    Some((total_kb * 1024, avail_kb * 1024))
}

pub fn read_root_disk_usage() -> Option<(u64, u64)> {
    let output = run_command("df", &["-B1", "--output=size,avail", "/"]).ok()?;
    let line = output.lines().nth(1)?;
    let mut parts = line.split_whitespace();
    let total = parts.next()?.parse::<u64>().ok()?;
    let avail = parts.next()?.parse::<u64>().ok()?;
    Some((total, avail))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_ubuntu_gnome_profile() {
        let sample = "ID=ubuntu\nPRETTY_NAME=\"Ubuntu 26.04.1 LTS\"\n";
        let p = parse_distro_profile(sample, "ubuntu:GNOME");
        assert_eq!(p.family, DistroFamily::Ubuntu);
        assert_eq!(p.desktop, DesktopFamily::Gnome);
        assert_eq!(p.pretty_name, "Ubuntu 26.04.1 LTS");
    }

    #[test]
    fn detects_fedora_kde_profile() {
        let sample = "ID=fedora\nPRETTY_NAME=\"Fedora Linux 42\"\n";
        let p = parse_distro_profile(sample, "KDE");
        assert_eq!(p.family, DistroFamily::Fedora);
        assert_eq!(p.desktop, DesktopFamily::Kde);
    }
}
