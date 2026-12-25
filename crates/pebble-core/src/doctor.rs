//! System Doctor — plain-language diagnostics, safe auto-fixes, and battery health.

use crate::cleaner::format_bytes;
use crate::sys::{command_exists, read_root_disk_usage, run_command, run_privileged};
use crate::{PebbleError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthStatus {
    Healthy,
    Warning,
    Issue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheck {
    pub id: String,
    pub title: String,
    pub status: HealthStatus,
    pub message: String,
    pub can_autofix: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryInfo {
    pub capacity_percent: u8,
    pub status: String,
    pub health_percent: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerProfile {
    PowerSaver,
    Balanced,
    Performance,
}

impl PowerProfile {
    pub fn as_cli_str(self) -> &'static str {
        match self {
            PowerProfile::PowerSaver => "power-saver",
            PowerProfile::Balanced => "balanced",
            PowerProfile::Performance => "performance",
        }
    }
}

/// Run real lightweight health checks across network, audio, disk, and packages.
pub fn run_quick_checkup() -> Vec<HealthCheck> {
    vec![
        check_network(),
        check_audio(),
        check_disk_space(),
        check_package_health(),
    ]
}

fn check_network() -> HealthCheck {
    let online = fs::read_dir("/sys/class/net")
        .ok()
        .map(|entries| {
            entries.flatten().any(|entry| {
                let name = entry.file_name();
                if name == "lo" {
                    return false;
                }
                let state = fs::read_to_string(entry.path().join("operstate")).unwrap_or_default();
                state.trim() == "up"
            })
        })
        .unwrap_or(false);

    if online {
        HealthCheck {
            id: "network".into(),
            title: "Інтернет і Wi-Fi".into(),
            status: HealthStatus::Healthy,
            message: "Мережеве підключення активне".into(),
            can_autofix: false,
        }
    } else {
        HealthCheck {
            id: "network".into(),
            title: "Інтернет і Wi-Fi".into(),
            status: HealthStatus::Warning,
            message: "Активної мережі не виявлено — можна перезапустити мережевий модуль".into(),
            can_autofix: command_exists("nmcli"),
        }
    }
}

fn check_audio() -> HealthCheck {
    let audio_ok = run_command("pactl", &["info"]).is_ok()
        || std::env::var("XDG_RUNTIME_DIR")
            .map(|dir| Path::new(&dir).join("pipewire-0").exists())
            .unwrap_or(false);

    if audio_ok {
        HealthCheck {
            id: "audio".into(),
            title: "Звук".into(),
            status: HealthStatus::Healthy,
            message: "Аудіосервер працює нормально".into(),
            can_autofix: false,
        }
    } else {
        HealthCheck {
            id: "audio".into(),
            title: "Звук".into(),
            status: HealthStatus::Issue,
            message: "Аудіосервер не відповідає — можна безпечно перезапустити звук".into(),
            can_autofix: true,
        }
    }
}

fn check_disk_space() -> HealthCheck {
    match read_root_disk_usage() {
        Some((total, free)) if total > 0 => {
            let free_pct = (free as f64 / total as f64) * 100.0;
            let free_str = format_bytes(free);
            if free_pct < 5.0 {
                HealthCheck {
                    id: "disk".into(),
                    title: "Місце на диску".into(),
                    status: HealthStatus::Issue,
                    message: format!("Критично мало місця: вільно лише {free_str}"),
                    can_autofix: false,
                }
            } else if free_pct < 15.0 {
                HealthCheck {
                    id: "disk".into(),
                    title: "Місце на диску".into(),
                    status: HealthStatus::Warning,
                    message: format!("Залишилось {free_str} — радимо запустити очищення нижче"),
                    can_autofix: false,
                }
            } else {
                HealthCheck {
                    id: "disk".into(),
                    title: "Місце на диску".into(),
                    status: HealthStatus::Healthy,
                    message: format!("Вільно {free_str} ({free_pct:.0}%)"),
                    can_autofix: false,
                }
            }
        }
        _ => HealthCheck {
            id: "disk".into(),
            title: "Місце на диску".into(),
            status: HealthStatus::Healthy,
            message: "Не вдалося отримати дані про диск".into(),
            can_autofix: false,
        },
    }
}

fn check_package_health() -> HealthCheck {
    if !command_exists("dpkg") {
        return HealthCheck {
            id: "packages".into(),
            title: "Цілісність пакетів".into(),
            status: HealthStatus::Healthy,
            message: "Помилок менеджменту пакетів не виявлено".into(),
            can_autofix: false,
        };
    }

    match run_command("dpkg", &["--audit"]) {
        Ok(out) if out.trim().is_empty() => HealthCheck {
            id: "packages".into(),
            title: "Цілісність пакетів".into(),
            status: HealthStatus::Healthy,
            message: "Поламаних або недоналаштованих пакетів немає".into(),
            can_autofix: false,
        },
        _ => HealthCheck {
            id: "packages".into(),
            title: "Цілісність пакетів".into(),
            status: HealthStatus::Issue,
            message: "Знайдено незавершені оновлення пакетів".into(),
            can_autofix: true,
        },
    }
}

/// Apply a safe, predefined repair for a known check ID.
pub fn fix_issue(check_id: &str) -> Result<String> {
    match check_id {
        "audio" => {
            if run_command(
                "systemctl",
                &[
                    "--user",
                    "restart",
                    "pipewire",
                    "pipewire-pulse",
                    "wireplumber",
                ],
            )
            .is_ok()
            {
                Ok("Аудіосистему (PipeWire) перезапущено".into())
            } else {
                run_command("pulseaudio", &["-k"])?;
                Ok("Аудіосистему (PulseAudio) перезапущено".into())
            }
        }
        "network" => {
            run_command("nmcli", &["networking", "off"])?;
            run_command("nmcli", &["networking", "on"])?;
            Ok("Мережевий модуль перезапущено".into())
        }
        "packages" => {
            run_privileged("sh", &["-c", "dpkg --configure -a && apt-get -f install -y"])?;
            Ok("Пакети відновлено та налаштовано".into())
        }
        other => Err(PebbleError::InvalidInput(format!(
            "Невідома дія ремонту: {other}"
        ))),
    }
}

/// Read laptop battery capacity and wear health from `/sys/class/power_supply`.
pub fn read_battery_info() -> Option<BatteryInfo> {
    let entries = fs::read_dir("/sys/class/power_supply").ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("BAT") {
            continue;
        }
        let base = entry.path();
        let capacity = fs::read_to_string(base.join("capacity"))
            .ok()?
            .trim()
            .parse::<u8>()
            .ok()?;
        let status = fs::read_to_string(base.join("status"))
            .unwrap_or_else(|_| "Unknown".into())
            .trim()
            .to_string();

        let full = read_u64_file(&base.join("energy_full"))
            .or_else(|| read_u64_file(&base.join("charge_full")));
        let design = read_u64_file(&base.join("energy_full_design"))
            .or_else(|| read_u64_file(&base.join("charge_full_design")));

        let health_percent = match (full, design) {
            (Some(f), Some(d)) if d > 0 => Some(((f as f64 / d as f64) * 100.0).min(100.0) as u8),
            _ => None,
        };

        return Some(BatteryInfo {
            capacity_percent: capacity,
            status,
            health_percent,
        });
    }
    None
}

fn read_u64_file(path: &Path) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// Read active power profile via `powerprofilesctl`.
pub fn get_power_profile() -> Option<PowerProfile> {
    let out = run_command("powerprofilesctl", &["get"]).ok()?;
    match out.trim() {
        "power-saver" => Some(PowerProfile::PowerSaver),
        "balanced" => Some(PowerProfile::Balanced),
        "performance" => Some(PowerProfile::Performance),
        _ => None,
    }
}

/// Switch power profile via `powerprofilesctl`.
pub fn set_power_profile(profile: PowerProfile) -> Result<String> {
    run_command("powerprofilesctl", &["set", profile.as_cli_str()])?;
    Ok(format!("Режим живлення змінено на {}", profile.as_cli_str()))
}
