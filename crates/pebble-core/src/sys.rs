//! Shared system helpers, OS/hardware info, and safe command execution.

use crate::{PebbleError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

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

/// Collect a lightweight system overview for the Home dashboard.
pub fn collect_system_overview() -> SystemOverview {
    let distro_name = read_distro_name().unwrap_or_else(|| "Linux".into());
    let desktop_env = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "Desktop".into());
    let (total_ram_bytes, available_ram_bytes) = read_meminfo().unwrap_or((0, 0));
    let (disk_total_bytes, disk_free_bytes) = read_root_disk_usage().unwrap_or((0, 0));

    SystemOverview {
        distro_name,
        desktop_env,
        total_ram_bytes,
        available_ram_bytes,
        disk_total_bytes,
        disk_free_bytes,
    }
}

fn read_distro_name() -> Option<String> {
    let content = fs::read_to_string("/etc/os-release").ok()?;
    parse_os_release_pretty_name(&content)
}

pub(crate) fn parse_os_release_pretty_name(content: &str) -> Option<String> {
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
            return Some(rest.trim_matches('"').to_string());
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
    fn parses_pretty_name_from_os_release() {
        let sample = "NAME=\"Ubuntu\"\nPRETTY_NAME=\"Ubuntu 24.04.1 LTS\"\n";
        assert_eq!(
            parse_os_release_pretty_name(sample).as_deref(),
            Some("Ubuntu 24.04.1 LTS")
        );
    }
}
