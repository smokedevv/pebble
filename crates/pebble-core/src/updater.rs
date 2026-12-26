//! Self-update check, one-click updater, and named Changelog releases for Pebble.

use crate::i18n::Locale;
use crate::sys::{command_exists, run_command, run_privileged};
use crate::{PebbleError, Result};
use serde::Serialize;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const CURRENT_CODENAME_UK: &str = "Нефрит";
pub const CURRENT_CODENAME_EN: &str = "Jade";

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
    pub codename_uk: &'static str,
    pub codename_en: &'static str,
    pub date: &'static str,
    pub title_uk: &'static str,
    pub title_en: &'static str,
    pub highlights_uk: &'static [&'static str],
    pub highlights_en: &'static [&'static str],
}

/// Built-in structured changelog with named stone/mineral release codenames.
pub fn changelog_entries() -> &'static [ChangelogEntry] {
    &[
        ChangelogEntry {
            version: "0.7.1",
            codename_uk: "Нефрит",
            codename_en: "Jade",
            date: "2026-12-26",
            title_uk: "Зворотній відгук та пропозиції, гайд «Як у Windows» і 7 мов",
            title_en: "Feedback & Suggestions, Windows-to-Linux Look Guide & 7 Languages",
            highlights_uk: &[
                "Новий діалог «Зворотній відгук та пропозиції» (у «Допомозі», «Налаштуваннях» і внизу бокової панелі): обирайте тип (ідея, помилка, відгук), додавайте анонімізовану інфу про ПК і надсилайте на GitHub в один клік.",
                "Новий розділ у «Допомозі» — «Як у Windows»: покрокові гайди для GNOME, KDE, Cinnamon та XFCE, як зробити панель завдань унизу й меню «Пуск», кнопки вікон, ярлики, Alt+Shift, шпаргалка гарячих клавіш і чек-лист першого дня.",
                "Вбудована підтримка польської мови (Polski) + файли перекладів спільноти (fr, de, sk, es) на Crowdin.",
            ],
            highlights_en: &[
                "New Feedback & Suggestions dialog (in Guide, Settings, and sidebar footer): pick suggestion, bug, or feedback, optionally attach anonymized system info, and open a pre-filled GitHub issue in one click.",
                "New «Like Windows» category in Guide: desktop-aware steps for GNOME, KDE, Cinnamon, and XFCE to get a bottom taskbar & Start menu, window buttons, shortcuts cheat sheet, Alt+Shift layout switch, and Day-1 checklist.",
                "Built-in Polish translation (Polski) plus French, German, Slovak, and Spanish community locales on Crowdin.",
            ],
        },
        ChangelogEntry {
            version: "0.7.0",
            codename_uk: "Смарагд",
            codename_en: "Emerald",
            date: "2026-12-26",
            title_uk: "Моноліт на Головній, автозапуск, стиснення файлів, флешки й тест звуку",
            title_en: "Monolith Home Redesign, Startup Manager, File Compressor, USB Tools & Audio Test",
            highlights_uk: &[
                "Редизайн Головної зі скульптурним монолітом: м'яке смарагдове / бурштинове / багряне дихання в тріщинах залежно від стану системи, клік для миттєвої діагностики та збалансована 3-колонкова панель показників.",
                "Менеджер автозапуску в «Програмах»: перемикайте або додавайте програми, які стартують разом із ПК (~/.config/autostart).",
                "Стиснення файлів у «Файли і Конвертер»: стиснення відео під ліміт Discord (10 МБ) і Telegram (25 МБ), стиснення PDF-сканів та оптимізація фото локально.",
                "Робота з флешками у «Захист і Пристрої»: відкрити, безпечно витягти (udisksctl) та очистити / відформатувати в exFAT або FAT32 із підтвердженням.",
                "Швидкий тест динаміків і мікрофона (3-секундний запис + відтворення) та очищення залишкових пакетів APT + Flatpak у «Лікар і Прибирання».",
            ],
            highlights_en: &[
                "Redesigned Home with a photorealistic basalt monolith breathing emerald, amber, or crimson with live system health, click-to-recheck inline diagnostics, and a balanced 3-column vitals strip.",
                "Startup Applications manager in Apps: toggle, remove, or add desktop apps to ~/.config/autostart.",
                "Local File Compressor in Files & Converter: shrink videos for Discord (10 MB) or Telegram (25 MB), compress PDF scans, and optimize photos offline.",
                "USB Flash Drive actions in Privacy & Devices: open, safely eject (udisksctl), and confirmed exFAT / FAT32 formatting.",
                "Quick Speaker & 3-second Microphone loopback test plus leftover APT + Flatpak dependency cleanup in Doctor & Cleaner.",
            ],
        },
        ChangelogEntry {
            version: "0.6.0",
            codename_uk: "Опал",
            codename_en: "Opal",
            date: "2026-12-26",
            title_uk: "Налаштування та теми, 29 програм із кольоровими іконками, конвертер медіа",
            title_en: "Settings & Themes, 29 Apps with Real Icons, Multi-Mode Converter",
            highlights_uk: &[
                "Новий розділ «Налаштування»: перемикання теми (Системна / Світла / Темна), 5 акцентних палітр (Шавлія, Океан, Бурштин, Лаванда, Графіт), мови, автоперевірка оновлень та очищення кешу.",
                "Розширений конвертер у «Файли і Конвертер»: окремі розділи Фото, Відео (включно з .gif та витяганням .mp3), Аудіо та Документи (PDF/DOCX/ODT).",
                "Базу каталогу розширено до 29 перевірених програм (Brave, VS Code, Obsidian, Spotify, Krita, Blender, Heroic, Prism Launcher, Bitwarden тощо) + підтягування справжніх кольорових іконок із системи та Flathub.",
            ],
            highlights_en: &[
                "New Settings section: System/Light/Dark theme switcher, 5 accent palettes (Sage, Ocean, Amber, Lavender, Slate), update preferences, and cache controls.",
                "Expanded Files & Converter with Photos, Video (including GIF & MP3 extraction), Audio, and Documents tabs.",
                "Expanded catalog to 29 essential apps with real full-color icons resolved from your desktop theme and Flathub cache.",
            ],
        },
        ChangelogEntry {
            version: "0.5.2",
            codename_uk: "Кварц",
            codename_en: "Quartz",
            date: "2026-12-26",
            title_uk: "Виправлення конфлікту пакета Ubuntu та підтримка XDG-папок",
            title_en: "Ubuntu Package Name Conflict Fix & XDG User Dirs",
            highlights_uk: &[
                "Системний .deb-пакет перейменовано на pebble-linux, щоб Ubuntu apt upgrade більше ніколи не перезаписував Pebble стороннім пакетом pebble 2.6.0.",
                "Виправлено кодування опису в Центрі програм Ubuntu (без знаків питання).",
                "Додано автоматичне читання локалізованих папок (~/.config/user-dirs.dirs: Завантажене, Десктоп тощо) для пошуку великих файлів і бекапу.",
            ],
            highlights_en: &[
                "Renamed Debian package to pebble-linux to avoid conflict with Ubuntu's unrelated pebble 2.6.0 ACME server package.",
                "Fixed ASCII description encoding in Ubuntu App Center.",
                "Added automatic XDG user-dirs.dirs support for localized Downloads/Desktop folders.",
            ],
        },
        ChangelogEntry {
            version: "0.5.1",
            codename_uk: "Кварц",
            codename_en: "Quartz",
            date: "2026-12-26",
            title_uk: "Метадані AppStream, іконки та автосинхронізація Crowdin",
            title_en: "AppStream Metadata, Icons & Crowdin Locale Sync",
            highlights_uk: &[
                "Повна підтримка AppStream (metainfo.xml) та PNG-іконки (64/128/256px) — тепер Pebble красиво відображається в Центрі програм Ubuntu (іконка, видавець, ліцензія MIT, дата, опис українською).",
                "Додано crowdin.yml, живий сайт перекладів на GitHub Pages і кнопку «Оновити мови спільноти» прямо в Pebble.",
            ],
            highlights_en: &[
                "Full AppStream metainfo.xml and crisp PNG icons (64/128/256px) for rich software center listings (icon, publisher, MIT license, release date, localized description).",
                "Added crowdin.yml, live GitHub Pages translation studio, and one-click Community Language Sync inside Pebble.",
            ],
        },
        ChangelogEntry {
            version: "0.5.0",
            codename_uk: "Кварц",
            codename_en: "Quartz",
            date: "2026-12-25",
            title_uk: "Інструменти на щодень, паки програм і переклади спільноти",
            title_en: "Everyday File Tools, App Packs & Community Translations",
            highlights_uk: &[
                "Нова вкладка «Файли і Конвертер»: локальна зміна розширень (.heic/.webp/.png/.jpg/.pdf), очищення GPS/EXIF з фото та об'єднання PDF.",
                "Готові набори програм («Паки»): Офіс і навчання, Ігри, Творчість із вибором галочками.",
                "Перевірка файлів перед відкриттям: локальний ClamAV + SHA-256 перевірка на VirusTotal без завантаження самого файлу.",
                "Топ-10 найбільших файлів («Що з'їло місце?»), Перекладач помилок людською мовою та «Звіт для допомоги» в один клік.",
                "Дозволи Flatpak-програм як на смартфоні та тумблер «Не давати екрану гаснути» (Caffeine) на Головній.",
                "Відкрита система JSON-перекладів + імпорт власної мови в Pebble + веб-студія перекладів для спільноти.",
            ],
            highlights_en: &[
                "New Files & Converter tab: local format conversion (.heic/.webp/.png/.jpg/.pdf), photo GPS/EXIF stripping, and PDF merging.",
                "Curated App Packs (Office & Study, Gaming, Creativity) with selectable checkboxes.",
                "Pre-open File Safety Scanner: local ClamAV scan + SHA-256 hash lookup on VirusTotal without uploading your file.",
                "Top 10 Large Files finder, offline Linux Error Translator, and one-click anonymized Support Passport.",
                "Smartphone-style Flatpak app permission switches and Keep Screen Awake (Caffeine) toggle on Home.",
                "Open JSON community translations with one-click .json import and an online Translate Studio.",
            ],
        },
        ChangelogEntry {
            version: "0.4.0",
            codename_uk: "Міст",
            codename_en: "Bridge",
            date: "2026-12-25",
            title_uk: "Вебдодатки, онлайн-сумісність, Drag & Drop і UA/EN",
            title_en: "Web Apps, Live Compatibility, Drag & Drop & UA/EN",
            highlights_uk: &[
                "Кнопка «Додати як програму» для вебверсій (Word Online, Excel, Photopea, WhatsApp, Notion, Figma).",
                "Онлайн-перевірка у Flathub та ProtonDB для програм та ігор, яких немає у локальній базі.",
                "Drag & Drop файлів у вікно «Програми» + відкриття .deb / .AppImage подвійним кліком.",
                "Перевірка відеодрайверів (NVIDIA / AMD / Intel) та шрифти для Office в один клік.",
                "Список реальних точок відновлення (Timeshift / Snapper), відкат із підтвердженням та автознімок перед оновленням.",
            ],
            highlights_en: &[
                "One-click «Add as App» Web App creator for Word Online, Excel, Photopea, WhatsApp, Notion, and Figma.",
                "Live online lookup on Flathub and ProtonDB for apps and games.",
                "Drag & Drop package installation and desktop MIME handler integration.",
                "GPU driver health check and one-click Office-compatible fonts installer.",
                "Real Timeshift / Snapper restore points list, confirmed rollback, and pre-update auto-snapshot.",
            ],
        },
        ChangelogEntry {
            version: "0.3.0",
            codename_uk: "Компас",
            codename_en: "Compass",
            date: "2026-12-25",
            title_uk: "Сторінка «Сумісність» та адаптивна база знань",
            title_en: "Compatibility Checker & Distro-Aware Knowledge Base",
            highlights_uk: &[
                "Нова сторінка «Сумісність» для ~50 Windows-програм та ігор зі збереженою історією перевірок.",
                "База знань автоматично підлаштовується під встановлений дистрибутив і робоче середовище.",
                "Окремий розділ «Офіс і документи» про перехід із Microsoft Office.",
            ],
            highlights_en: &[
                "New Compatibility page checking ~50 popular Windows apps and games with persistent history.",
                "Knowledge Base adapts dynamically to your installed Linux distro and desktop.",
                "Dedicated Microsoft Office transition guides.",
            ],
        },
        ChangelogEntry {
            version: "0.2.0",
            codename_uk: "Тиха течія",
            codename_en: "Calm Current",
            date: "2026-12-25",
            title_uk: "Розумний каталог програм, оновлення Pebble та редизайн",
            title_en: "Smart App Detection, Self-Updater & Responsive Redesign",
            highlights_uk: &[
                "Визначення встановлених програм із Flatpak, Snap, APT та системи зі статусами «Встановити» / «Оновити» / «Актуально».",
                "Перевірка та автооновлення самого Pebble з GitHub Releases.",
                "Адаптивний дизайн (AdwBreakpoint) і палітра River Stone & Sage.",
            ],
            highlights_en: &[
                "Multi-source app status detection across Flatpak, Snap, APT, and system binaries.",
                "Built-in Pebble self-updater from GitHub Releases.",
                "Responsive redesign with AdwBreakpoint and River Stone & Sage palette.",
            ],
        },
        ChangelogEntry {
            version: "0.1.0",
            codename_uk: "Перший камінець",
            codename_en: "First Stone",
            date: "2026-12-25",
            title_uk: "Перший реліз Pebble",
            title_en: "Initial Pebble Release",
            highlights_uk: &[
                "Легкий нативний застосунок на Rust + GTK4 / Libadwaita (~250 КБ).",
                "Базові 6 розділів турботи про систему.",
            ],
            highlights_en: &[
                "Lightweight native Rust + GTK4 / Libadwaita desktop application (~250 KB).",
                "Core 6 Linux care sections.",
            ],
        },
    ]
}

impl ChangelogEntry {
    pub fn codename(&self, locale: &Locale) -> &'static str {
        locale.pick(self.codename_uk, self.codename_en)
    }

    pub fn title(&self, locale: &Locale) -> &'static str {
        locale.pick(self.title_uk, self.title_en)
    }

    pub fn highlights(&self, locale: &Locale) -> &'static [&'static str] {
        if locale.is_uk() {
            self.highlights_uk
        } else {
            self.highlights_en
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

/// Compare semantic versions (e.g., "0.4.0" vs "0.5.0").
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
    fn changelog_starts_with_current_version_and_codename() {
        let latest = &changelog_entries()[0];
        assert_eq!(latest.version, CURRENT_VERSION);
        assert_eq!(latest.codename_uk, CURRENT_CODENAME_UK);
    }
}
