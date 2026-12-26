//! System Doctor — plain-language diagnostics (network, audio, GPU drivers,
//! disk, packages, Office fonts), safe auto-fixes, and battery health.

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

/// Run real lightweight health checks across network, audio, GPU, disk, and packages.
pub fn run_quick_checkup() -> Vec<HealthCheck> {
    vec![
        check_network(),
        check_audio(),
        check_gpu_driver(),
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

fn check_gpu_driver() -> HealthCheck {
    let lspci_out = run_command("lspci", &[]).unwrap_or_default();
    let modules = fs::read_to_string("/proc/modules").unwrap_or_default();
    evaluate_gpu_driver(&lspci_out, &modules)
}

pub(crate) fn evaluate_gpu_driver(lspci_out: &str, modules: &str) -> HealthCheck {
    let gpu_lines: Vec<&str> = lspci_out
        .lines()
        .filter(|l| {
            let low = l.to_ascii_lowercase();
            low.contains("vga") || low.contains("3d controller") || low.contains("display controller")
        })
        .collect();

    let combined = gpu_lines.join(" | ");
    let low = combined.to_ascii_lowercase();
    let has_nvidia_mod = modules.lines().any(|l| l.starts_with("nvidia "));

    if low.contains("nvidia") {
        if has_nvidia_mod {
            HealthCheck {
                id: "gpu".into(),
                title: "Відеодрайвер (NVIDIA)".into(),
                status: HealthStatus::Healthy,
                message: "Пропрієтарний драйвер NVIDIA активний і працює коректно".into(),
                can_autofix: false,
            }
        } else {
            HealthCheck {
                id: "gpu".into(),
                title: "Відеодрайвер (NVIDIA)".into(),
                status: HealthStatus::Warning,
                message: "Виявлено відеокарту NVIDIA без офіційного драйвера — для ігор і плавності варто встановити рекомендований драйвер".into(),
                can_autofix: command_exists("ubuntu-drivers"),
            }
        }
    } else if low.contains("amd") || low.contains("radeon") {
        HealthCheck {
            id: "gpu".into(),
            title: "Відеодрайвер (AMD)".into(),
            status: HealthStatus::Healthy,
            message: "Драйвер AMD (amdgpu / Mesa) вбудований у систему і працює з коробки".into(),
            can_autofix: false,
        }
    } else if low.contains("intel") {
        HealthCheck {
            id: "gpu".into(),
            title: "Відеодрайвер (Intel)".into(),
            status: HealthStatus::Healthy,
            message: "Графіка Intel (Mesa) працює з коробки без додаткових драйверів".into(),
            can_autofix: false,
        }
    } else {
        HealthCheck {
            id: "gpu".into(),
            title: "Відеодрайвер".into(),
            status: HealthStatus::Healthy,
            message: "Графічний адаптер працює зі стандартним системним драйвером".into(),
            can_autofix: false,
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

/// Check whether Office-compatible metric fonts (Carlito / Liberation) are installed.
pub fn check_office_fonts_installed() -> bool {
    if command_exists("fc-list") {
        if let Ok(out) = run_command("fc-list", &[":", "family"]) {
            let low = out.to_ascii_lowercase();
            return low.contains("carlito") && low.contains("liberation");
        }
    }
    Path::new("/usr/share/fonts/truetype/crosextra").exists()
}

/// Install free metric-compatible Office fonts (Calibri/Cambria/Times/Arial equivalents).
pub fn install_office_fonts() -> Result<String> {
    if command_exists("apt-get") {
        run_privileged(
            "apt-get",
            &[
                "install",
                "-y",
                "fonts-crosextra-carlito",
                "fonts-crosextra-caladea",
                "fonts-liberation",
            ],
        )?;
        Ok("Сумісні шрифти для документів Word/Excel встановлено".into())
    } else if command_exists("dnf") {
        run_privileged(
            "dnf",
            &[
                "install",
                "-y",
                "google-carlito-fonts",
                "google-crosextra-caladea-fonts",
                "liberation-fonts",
            ],
        )?;
        Ok("Сумісні шрифти для документів Word/Excel встановлено".into())
    } else if command_exists("pacman") {
        run_privileged(
            "pacman",
            &["-S", "--noconfirm", "ttf-carlito", "ttf-caladea", "ttf-liberation"],
        )?;
        Ok("Сумісні шрифти для документів Word/Excel встановлено".into())
    } else {
        Err(PebbleError::CommandFailed(
            "Не знайдено підтримуваний пакетний менеджер для встановлення шрифтів".into(),
        ))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ErrorExplanation {
    pub title: String,
    pub explanation: String,
    pub fix_id: Option<&'static str>,
    pub fix_label: Option<&'static str>,
}

/// Translate cryptic Linux error text into plain human language with optional one-click fix.
pub fn translate_linux_error(raw: &str) -> ErrorExplanation {
    let low = raw.trim().to_lowercase();

    if low.contains("could not get lock")
        || low.contains("/var/lib/dpkg/lock")
        || low.contains("apt/lists/lock")
    {
        return ErrorExplanation {
            title: "Менеджер оновлень зараз зайнятий іншою програмою".into(),
            explanation: "У фоні вже встановлюється оновлення (або попередній процес закрився аварійно і залишив файл блокування). Зачекайте 1–2 хвилини або натисніть кнопку нижче, щоб безпечно завершити налаштування пакетів.".into(),
            fix_id: Some("packages"),
            fix_label: Some("Відновити стан пакетів"),
        };
    }

    if low.contains("dpkg was interrupted")
        || low.contains("dpkg --configure -a")
        || low.contains("unmet dependencies")
        || low.contains("broken packages")
        || low.contains("held broken")
    {
        return ErrorExplanation {
            title: "Незавершене встановлення або конфлікт пакетів".into(),
            explanation: "Одне з попередніх оновлень обірвалося посередині (наприклад, вимкнули ПК або зник інтернет). Це легко лікується автоматичним доналаштуванням пакетів.".into(),
            fix_id: Some("packages"),
            fix_label: Some("Виправити пакети"),
        };
    }

    if low.contains("permission denied")
        || low.contains("are you root")
        || low.contains("operation not permitted")
    {
        return ErrorExplanation {
            title: "Недостатньо прав доступу".into(),
            explanation: "Програма намагалася змінити системний файл або запустити завантажений файл без дозволу. Для завантажених .AppImage просто перетягніть їх у розділ «Програми» в Pebble — ми самі виставимо потрібні права.".into(),
            fix_id: None,
            fix_label: None,
        };
    }

    if low.contains("no space left on device") {
        return ErrorExplanation {
            title: "На диску закінчилося вільне місце".into(),
            explanation: "Система не може записати тимчасові файли. Скористайтеся блоками «Безпечне прибирання диска» та «Що з'їло місце?» нижче, щоб звільнити гігабайти без ризику.".into(),
            fix_id: None,
            fix_label: None,
        };
    }

    if low.contains("temporary failure in name resolution")
        || low.contains("could not resolve")
        || low.contains("network is unreachable")
    {
        return ErrorExplanation {
            title: "Проблема з інтернетом або DNS".into(),
            explanation: "Комп'ютер не може достукатися до сервера (зник Wi-Fi або зависла мережева служба). Спробуйте перезапустити мережевий модуль кнопкою нижче.".into(),
            fix_id: Some("network"),
            fix_label: Some("Перезапустити мережу"),
        };
    }

    if low.contains("unable to locate package") || low.contains("404  not found") {
        return ErrorExplanation {
            title: "Пакет не знайдено або список програм застарів".into(),
            explanation: "Система ще не оновила індекс доступних програм або в назві є друкарська помилка. Натисніть «Оновити систему» на Головній або встановіть програму через каталог Pebble.".into(),
            fix_id: None,
            fix_label: None,
        };
    }

    if low.contains("pipewire")
        || low.contains("pulseaudio")
        || low.contains("alsa")
        || low.contains("audio")
    {
        return ErrorExplanation {
            title: "Збій аудіосервера".into(),
            explanation: "Звукова служба зависла (часто після сну або підключення Bluetooth-навушників). Перезапуск аудіосервера зазвичай миттєво повертає звук.".into(),
            fix_id: Some("audio"),
            fix_label: Some("Перезапустити звук"),
        };
    }

    ErrorExplanation {
        title: "Невідома системна помилка".into(),
        explanation: "Цього тексту ще немає в офлайн-довіднику Pebble. Порада: натисніть «Скопіювати звіт» нижче і надішліть його разом із текстом помилки другу або в чат підтримки Linux — це одразу дасть їм усю потрібну технічну інформацію.".into(),
        fix_id: None,
        fix_label: None,
    }
}

/// Generate a clean, anonymized system passport safe to share in chats/forums.
pub fn generate_support_report() -> String {
    let overview = crate::sys::collect_system_overview();
    let kernel = fs::read_to_string("/proc/sys/kernel/osrelease")
        .unwrap_or_else(|_| "unknown".into())
        .trim()
        .to_string();
    let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into());
    let gpu = run_command("lspci", &[])
        .unwrap_or_default()
        .lines()
        .find(|l| {
            let low = l.to_ascii_lowercase();
            low.contains("vga") || low.contains("3d controller")
        })
        .map(|l| l.split(": ").nth(1).unwrap_or(l).trim().to_string())
        .unwrap_or_else(|| "Unknown GPU".into());

    let ram = if overview.total_ram_bytes > 0 {
        format_bytes(overview.total_ram_bytes)
    } else {
        "Unknown".into()
    };
    let disk = if overview.disk_total_bytes > 0 {
        format!(
            "{} вільно з {}",
            format_bytes(overview.disk_free_bytes),
            format_bytes(overview.disk_total_bytes)
        )
    } else {
        "Unknown".into()
    };
    let audio = if std::env::var("XDG_RUNTIME_DIR")
        .map(|d| Path::new(&d).join("pipewire-0").exists())
        .unwrap_or(false)
    {
        "PipeWire"
    } else {
        "PulseAudio / ALSA"
    };

    format!(
        "=== Pebble System Report (v{}) ===\nOS: {}\nKernel: {}\nDesktop: {} ({})\nGPU: {}\nRAM: {}\nDisk (/): {}\nAudio: {}",
        crate::updater::CURRENT_VERSION,
        overview.distro_name,
        kernel,
        overview.desktop_env,
        session,
        gpu,
        ram,
        disk,
        audio
    )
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
        "gpu" => {
            if command_exists("ubuntu-drivers") {
                run_privileged("ubuntu-drivers", &["install"])?;
                Ok("Рекомендований драйвер NVIDIA встановлено — перезавантажте ПК".into())
            } else {
                Err(PebbleError::CommandFailed(
                    "Автовстановлення драйвера NVIDIA підтримується в Ubuntu/Mint через ubuntu-drivers".into(),
                ))
            }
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

/// Play a brief left/right stereo speaker test sound.
pub fn test_speakers() -> Result<String> {
    if command_exists("speaker-test") {
        let _ = run_command("speaker-test", &["-t", "wav", "-c", "2", "-l", "1"]);
        return Ok("Тест динаміків (лівий / правий) завершено".into());
    }

    let sample_sounds = [
        "/usr/share/sounds/freedesktop/stereo/complete.oga",
        "/usr/share/sounds/freedesktop/stereo/bell.oga",
        "/usr/share/sounds/ubuntu/stereo/bell.ogg",
    ];
    for sound in sample_sounds {
        if Path::new(sound).exists() {
            if command_exists("pw-play") {
                run_command("pw-play", &[sound])?;
                return Ok("Тестовий сигнал відтворено".into());
            }
            if command_exists("paplay") {
                run_command("paplay", &[sound])?;
                return Ok("Тестовий сигнал відтворено".into());
            }
        }
    }

    Err(PebbleError::CommandFailed(
        "Не знайдено утиліт для тесту звуку (speaker-test, pw-play або paplay)".into(),
    ))
}

/// Record 3 seconds from the default microphone and play it right back so the user can verify voice clarity.
pub fn test_microphone_loopback() -> Result<String> {
    let tmp = "/tmp/pebble-mic-test.wav";
    let _ = fs::remove_file(tmp);

    if command_exists("arecord") && command_exists("aplay") {
        run_command("arecord", &["-d", "3", "-f", "cd", "-q", tmp])?;
        run_command("aplay", &["-q", tmp])?;
        let _ = fs::remove_file(tmp);
        return Ok("Тест мікрофона завершено (запис 3 сек + відтворення)".into());
    }

    if command_exists("pw-record") && command_exists("pw-play") {
        let _ = run_command("timeout", &["3", "pw-record", tmp]);
        if Path::new(tmp).exists() {
            run_command("pw-play", &[tmp])?;
            let _ = fs::remove_file(tmp);
            return Ok("Тест мікрофона завершено (PipeWire)".into());
        }
    }

    Err(PebbleError::CommandFailed(
        "Для тесту мікрофона потрібен arecord/aplay (alsa-utils) або pw-record/pw-play".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_nvidia_driver_states() {
        let lspci = "01:00.0 VGA compatible controller: NVIDIA Corporation GeForce RTX 4060\n";
        let loaded = evaluate_gpu_driver(lspci, "nvidia 65536000 12 - Live 0x0\n");
        assert_eq!(loaded.status, HealthStatus::Healthy);

        let nouveau = evaluate_gpu_driver(lspci, "nouveau 2800000 1 - Live 0x0\n");
        assert_eq!(nouveau.status, HealthStatus::Warning);
    }

    #[test]
    fn translates_common_linux_errors() {
        let lock = translate_linux_error("E: Could not get lock /var/lib/dpkg/lock-frontend");
        assert_eq!(lock.fix_id, Some("packages"));

        let dns = translate_linux_error("Temporary failure in name resolution");
        assert_eq!(dns.fix_id, Some("network"));
    }
}
