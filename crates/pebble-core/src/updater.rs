//! Self-update check, one-click updater, and structured Changelog for Pebble.

use crate::settings::Language;
use crate::sys::{command_exists, run_command, run_privileged};
use crate::{PebbleError, Result};
use serde::Serialize;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const LATEST_RELEASE_API: &str = "https://api.github.com/repos/smokedevv/pebble/releases/latest";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum UpdateCheckResult {
    UpToDate {
        current: String,
    },
    UpdateAvailable {
        current: String,
        latest: String,
        release_url: String,
        deb_download_url: Option<String>,
        release_notes: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct ChangelogEntry {
    pub version: &'static str,
    pub date: &'static str,
    pub title_uk: &'static str,
    pub title_en: &'static str,
    pub highlights_uk: &'static [&'static str],
    pub highlights_en: &'static [&'static str],
}

/// Built-in structured changelog displayed in the Changelog dialog.
pub fn changelog_entries() -> &'static [ChangelogEntry] {
    &[
        ChangelogEntry {
            version: "0.4.0",
            date: "2026-12-25",
            title_uk: "Вебдодатки, онлайн-сумісність, Drag & Drop і UA/EN",
            title_en: "Web Apps, Live Compatibility, Drag & Drop & UA/EN",
            highlights_uk: &[
                "Кнопка «Додати як програму» для вебверсій (Word Online, Excel, Photopea, WhatsApp, Notion, Figma) — створює окремий ярлик у меню.",
                "Онлайн-перевірка у Flathub та ProtonDB для програм та ігор, яких немає у локальній базі.",
                "Drag & Drop файлів (.deb, .rpm, .AppImage, .flatpakref) у вікно «Програми» + відкриття подвійним кліком із файлового менеджера.",
                "Перевірка відеодрайверів (NVIDIA / AMD / Intel) та встановлення шрифтів для Word/Excel в один клік.",
                "Список реальних точок відновлення (Timeshift / Snapper), відкат із підтвердженням та автознімок перед оновленням.",
                "Миттєвий перемикач мови інтерфейсу (Українська / English) та вбудований Журнал оновлень.",
            ],
            highlights_en: &[
                "One-click «Add as App» Web App creator for Word Online, Excel, Photopea, WhatsApp, Notion, and Figma.",
                "Live online lookup on Flathub and ProtonDB for apps and games not in the local database.",
                "Drag & Drop package installation (.deb, .rpm, .AppImage, .flatpakref) and desktop MIME handler integration.",
                "GPU driver health check (NVIDIA / AMD / Intel) and one-click Office-compatible fonts installer.",
                "Real Timeshift / Snapper restore points list, confirmed rollback, and automatic pre-update snapshot toggle.",
                "Instant Ukrainian / English UI language switcher and built-in Changelog dialog.",
            ],
        },
        ChangelogEntry {
            version: "0.3.0",
            date: "2026-12-25",
            title_uk: "Сторінка «Сумісність» та адаптивна база знань",
            title_en: "Compatibility Checker & Distro-Aware Knowledge Base",
            highlights_uk: &[
                "Нова сторінка «Сумісність» («Чи піде на Linux?») для ~50 Windows-програм та ігор зі збереженою історією перевірок.",
                "База знань автоматично підлаштовується під ваш дистрибутив і середовище (Ubuntu/Mint/Fedora/Arch + GNOME/KDE/Cinnamon/XFCE).",
                "Додано окремий розділ «Офіс і документи» про перехід із Microsoft Office.",
            ],
            highlights_en: &[
                "New Compatibility page checking ~50 popular Windows apps and games with persistent history.",
                "Knowledge Base dynamically adapts to your installed Linux distro and desktop environment.",
                "Added dedicated Microsoft Office transition guides (Microsoft 365 Online, ONLYOFFICE, LibreOffice).",
            ],
        },
        ChangelogEntry {
            version: "0.2.0",
            date: "2026-12-25",
            title_uk: "Розумний каталог програм, оновлення Pebble та редизайн",
            title_en: "Smart App Detection, Self-Updater & Responsive Redesign",
            highlights_uk: &[
                "Визначення встановлених програм одразу з Flatpak, Snap, APT та системи зі статусами «Встановити» / «Оновити» / «Актуально».",
                "Перевірка та автооновлення самого Pebble з GitHub Releases.",
                "Оновлений адаптивний дизайн (AdwBreakpoint) і палітра River Stone & Sage.",
            ],
            highlights_en: &[
                "Multi-source app status detection across Flatpak, Snap, APT, and system binaries.",
                "Built-in Pebble update checker and one-click self-updater from GitHub Releases.",
                "Responsive redesign with AdwBreakpoint and River Stone & Sage styling.",
            ],
        },
        ChangelogEntry {
            version: "0.1.0",
            date: "2026-12-25",
            title_uk: "Перший реліз Pebble",
            title_en: "Initial Pebble Release",
            highlights_uk: &[
                "Легкий нативний застосунок на Rust + GTK4 / Libadwaita (~250 КБ).",
                "Базові розділи: Головна, Програми, Лікар і Прибирання, Відновлення і Бекап, Захист і Пристрої, Допомога.",
            ],
            highlights_en: &[
                "Lightweight native Rust + GTK4 / Libadwaita desktop application (~250 KB).",
                "Core sections: Home, Apps, System Doctor & Cleaner, Restore & Backup, Privacy & Devices, Guide.",
            ],
        },
    ]
}

impl ChangelogEntry {
    pub fn title(&self, lang: Language) -> &'static str {
        match lang {
            Language::Uk => self.title_uk,
            Language::En => self.title_en,
        }
    }

    pub fn highlights(&self, lang: Language) -> &'static [&'static str] {
        match lang {
            Language::Uk => self.highlights_uk,
            Language::En => self.highlights_en,
        }
    }
}

/// Check GitHub Releases for a newer version of Pebble.
pub fn check_pebble_update() -> Result<UpdateCheckResult> {
    if !command_exists("curl") {
        return Err(PebbleError::CommandFailed(
            "Для перевірки оновлень потрібен curl".into(),
        ));
    }

    let body = run_command(
        "curl",
        &[
            "-fsSL",
            "--max-time",
            "10",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: Pebble-Updater",
            LATEST_RELEASE_API,
        ],
    )?;

    parse_release_response(&body, CURRENT_VERSION)
}

/// Download and install the latest Pebble `.deb` release using `pkexec apt-get`.
pub fn install_pebble_update(deb_url: &str) -> Result<String> {
    if !deb_url.starts_with("https://github.com/smokedevv/pebble/releases/download/") {
        return Err(PebbleError::InvalidInput(
            "Недовірене посилання для оновлення".into(),
        ));
    }
    if !command_exists("curl") || !command_exists("apt-get") {
        return Err(PebbleError::CommandFailed(
            "Автооновлення .deb підтримується в Ubuntu/Debian/Mint з curl".into(),
        ));
    }

    let tmp_path = "/tmp/pebble-latest.deb";
    run_command("curl", &["-fsSL", "-o", tmp_path, deb_url])?;
    run_privileged("apt-get", &["install", "-y", tmp_path])?;
    let _ = std::fs::remove_file(tmp_path);

    Ok("Pebble оновлено! Перезапустіть програму, щоб застосувати нову версію.".into())
}

pub(crate) fn parse_release_response(json: &str, current: &str) -> Result<UpdateCheckResult> {
    let v: serde_json::Value = serde_json::from_str(json)
        .map_err(|e| PebbleError::CommandFailed(format!("Некоректна відповідь GitHub API: {e}")))?;

    let tag = v
        .get("tag_name")
        .and_then(|t| t.as_str())
        .ok_or_else(|| PebbleError::CommandFailed("Не знайдено tag_name у релізі".into()))?;
    let latest = tag.trim_start_matches('v').to_string();
    let release_url = v
        .get("html_url")
        .and_then(|u| u.as_str())
        .unwrap_or("https://github.com/smokedevv/pebble/releases")
        .to_string();
    let release_notes = v
        .get("body")
        .and_then(|b| b.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    if is_newer_version(current, &latest) {
        let deb_download_url = v
            .get("assets")
            .and_then(|a| a.as_array())
            .and_then(|assets| {
                assets.iter().find_map(|asset| {
                    let url = asset.get("browser_download_url")?.as_str()?;
                    url.ends_with(".deb").then(|| url.to_string())
                })
            });

        Ok(UpdateCheckResult::UpdateAvailable {
            current: current.to_string(),
            latest,
            release_url,
            deb_download_url,
            release_notes,
        })
    } else {
        Ok(UpdateCheckResult::UpToDate {
            current: current.to_string(),
        })
    }
}

/// Compare semantic versions (e.g., "0.1.0" vs "0.2.0").
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    let parse = |v: &str| -> (u64, u64, u64) {
        let clean = v.trim().trim_start_matches('v');
        let mut parts = clean.split('.').map(|p| {
            p.split('-')
                .next()
                .unwrap_or("0")
                .parse::<u64>()
                .unwrap_or(0)
        });
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    };
    parse(latest) > parse(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_correctly() {
        assert!(is_newer_version("0.3.0", "0.4.0"));
        assert!(is_newer_version("0.4.0", "1.0.0"));
        assert!(!is_newer_version("0.4.0", "0.4.0"));
        assert!(!is_newer_version("0.4.0", "0.3.9"));
    }

    #[test]
    fn parses_github_release_json() {
        let sample = r#"{
            "tag_name": "v0.5.0",
            "html_url": "https://github.com/smokedevv/pebble/releases/tag/v0.5.0",
            "body": "New features",
            "assets": [
                {"browser_download_url": "https://github.com/smokedevv/pebble/releases/download/v0.5.0/pebble-0.5.0.tar.gz"},
                {"browser_download_url": "https://github.com/smokedevv/pebble/releases/download/v0.5.0/pebble_0.5.0_amd64.deb"}
            ]
        }"#;

        let parsed = parse_release_response(sample, "0.4.0").expect("should parse");
        assert_eq!(
            parsed,
            UpdateCheckResult::UpdateAvailable {
                current: "0.4.0".into(),
                latest: "0.5.0".into(),
                release_url: "https://github.com/smokedevv/pebble/releases/tag/v0.5.0".into(),
                deb_download_url: Some(
                    "https://github.com/smokedevv/pebble/releases/download/v0.5.0/pebble_0.5.0_amd64.deb"
                        .into()
                ),
                release_notes: Some("New features".into()),
            }
        );
    }

    #[test]
    fn changelog_starts_with_current_version() {
        assert_eq!(changelog_entries()[0].version, CURRENT_VERSION);
    }
}
