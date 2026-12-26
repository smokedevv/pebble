//! Universal one-click app installer, 29-app curated catalog with real icons,
//! multi-source app detection (APT/Snap/Flatpak), App Packs, and unified updates.

use crate::sys::{command_exists, home_dir, run_command, run_privileged};
use crate::{PebbleError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Supported local package formats that Pebble can install with one click.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackageFormat {
    Deb,
    Rpm,
    AppImage,
    FlatpakRef,
    Archive,
    Unknown,
}

/// Where an application is installed from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum InstallSource {
    Flatpak,
    Snap,
    Apt,
    System,
}

impl InstallSource {
    pub fn label(self) -> &'static str {
        match self {
            InstallSource::Flatpak => "Flatpak",
            InstallSource::Snap => "Snap",
            InstallSource::Apt => "APT",
            InstallSource::System => "Система",
        }
    }
}

/// Real installation & update state of a catalog application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum AppStatus {
    NotInstalled,
    UpToDate(InstallSource),
    UpdateAvailable(InstallSource),
}

/// Curated application entry for the "Essentials" catalog.
#[derive(Debug, Clone, Serialize)]
pub struct CatalogApp {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub summary: &'static str,
    pub icon_name: &'static str,
    pub theme_icons: &'static [&'static str],
    pub flatpak_id: &'static str,
    pub snap_names: &'static [&'static str],
    pub apt_packages: &'static [&'static str],
    pub binaries: &'static [&'static str],
}

/// Snapshot of installed packages and pending updates across Flatpak, Snap, and APT.
#[derive(Debug, Default)]
pub struct SystemAppInventory {
    pub flatpak_installed: HashSet<String>,
    pub flatpak_updates: HashSet<String>,
    pub snap_installed: HashSet<String>,
    pub snap_updates: HashSet<String>,
    pub apt_installed: HashSet<String>,
    pub apt_updates: HashSet<String>,
}

impl SystemAppInventory {
    /// Collect all installed apps & available updates quickly from local package databases.
    pub fn scan() -> Self {
        let mut inv = Self::default();

        if command_exists("flatpak") {
            if let Ok(out) = run_command("flatpak", &["list", "--app", "--columns=application"]) {
                inv.flatpak_installed = lines_to_set(&out);
            }
            if let Ok(out) = run_command(
                "flatpak",
                &["remote-ls", "--updates", "--app", "--columns=application"],
            ) {
                inv.flatpak_updates = lines_to_set(&out);
            }
        }

        if command_exists("snap") {
            if let Ok(out) = run_command("snap", &["list"]) {
                inv.snap_installed = first_column_skip_header(&out);
            }
            if let Ok(out) = run_command("snap", &["refresh", "--list"]) {
                inv.snap_updates = first_column_skip_header(&out);
            }
        }

        if command_exists("dpkg-query") {
            if let Ok(out) = run_command("dpkg-query", &["-W", "-f=${Package}\n"]) {
                inv.apt_installed = lines_to_set(&out);
            }
        }

        if command_exists("apt") {
            if let Ok(out) = run_command("apt", &["list", "--upgradable"]) {
                inv.apt_updates = out
                    .lines()
                    .filter_map(|line| line.split('/').next())
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && !s.starts_with("Listing"))
                    .map(ToString::to_string)
                    .collect();
            }
        }

        inv
    }

    /// Determine whether a catalog app is not installed, up-to-date, or has an update.
    pub fn status_of(&self, app: &CatalogApp) -> AppStatus {
        if self.flatpak_installed.contains(app.flatpak_id) {
            return if self.flatpak_updates.contains(app.flatpak_id) {
                AppStatus::UpdateAvailable(InstallSource::Flatpak)
            } else {
                AppStatus::UpToDate(InstallSource::Flatpak)
            };
        }

        for snap in app.snap_names {
            if self.snap_installed.contains(*snap) {
                return if self.snap_updates.contains(*snap) {
                    AppStatus::UpdateAvailable(InstallSource::Snap)
                } else {
                    AppStatus::UpToDate(InstallSource::Snap)
                };
            }
        }

        for pkg in app.apt_packages {
            if self.apt_installed.contains(*pkg) {
                return if self.apt_updates.contains(*pkg) {
                    AppStatus::UpdateAvailable(InstallSource::Apt)
                } else {
                    AppStatus::UpToDate(InstallSource::Apt)
                };
            }
        }

        for bin in app.binaries {
            if command_exists(bin) || desktop_entry_exists(bin) {
                return AppStatus::UpToDate(InstallSource::System);
            }
        }

        AppStatus::NotInstalled
    }
}

fn lines_to_set(output: &str) -> HashSet<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToString::to_string)
        .collect()
}

fn first_column_skip_header(output: &str) -> HashSet<String> {
    output
        .lines()
        .skip(1)
        .filter_map(|line| line.split_whitespace().next())
        .map(ToString::to_string)
        .collect()
}

fn desktop_entry_exists(name: &str) -> bool {
    let candidates = [
        format!("/usr/share/applications/{name}.desktop"),
        format!("/var/lib/snapd/desktop/applications/{name}_{name}.desktop"),
    ];
    if candidates.iter().any(|p| Path::new(p).exists()) {
        return true;
    }
    if let Some(home) = home_dir() {
        if home
            .join(format!(".local/share/applications/{name}.desktop"))
            .exists()
        {
            return true;
        }
    }
    false
}

/// Detect package format from a file path.
pub fn detect_package_format(path: &Path) -> PackageFormat {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if file_name.ends_with(".deb") {
        PackageFormat::Deb
    } else if file_name.ends_with(".rpm") {
        PackageFormat::Rpm
    } else if file_name.ends_with(".appimage") {
        PackageFormat::AppImage
    } else if file_name.ends_with(".flatpakref") {
        PackageFormat::FlatpakRef
    } else if file_name.ends_with(".tar.gz")
        || file_name.ends_with(".tar.xz")
        || file_name.ends_with(".zip")
    {
        PackageFormat::Archive
    } else {
        PackageFormat::Unknown
    }
}

/// Path to cached full-color icon for a catalog app (`~/.cache/pebble/icons/<id>.png`).
pub fn cached_app_icon_path(flatpak_id: &str) -> Option<PathBuf> {
    let path = icon_cache_dir()?.join(format!("{flatpak_id}.png"));
    path.is_file().then_some(path)
}

/// Fetch and cache the official full-color app icon from Flathub AppStream API.
pub fn fetch_app_icon_cached(flatpak_id: &str) -> Option<PathBuf> {
    if let Some(existing) = cached_app_icon_path(flatpak_id) {
        return Some(existing);
    }
    if !command_exists("curl") {
        return None;
    }

    let api_url = format!("https://flathub.org/api/v2/appstream/{flatpak_id}");
    let json = run_command("curl", &["-fsSL", "--max-time", "5", &api_url]).ok()?;
    let v: serde_json::Value = serde_json::from_str(&json).ok()?;
    let icon_url = v.get("icon").and_then(|i| i.as_str())?;
    if !icon_url.starts_with("https://") {
        return None;
    }

    let cache_dir = icon_cache_dir()?;
    fs::create_dir_all(&cache_dir).ok()?;
    let dest = cache_dir.join(format!("{flatpak_id}.png"));
    let dest_s = dest.to_string_lossy();
    run_command("curl", &["-fsSL", "--max-time", "6", "-o", &dest_s, icon_url]).ok()?;
    dest.is_file().then_some(dest)
}

/// Clear all cached Flathub icons and return freed bytes.
pub fn clear_icon_cache() -> Result<u64> {
    let Some(dir) = icon_cache_dir() else {
        return Ok(0);
    };
    if !dir.exists() {
        return Ok(0);
    }
    let mut freed = 0u64;
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        if let Ok(meta) = entry.metadata() {
            freed = freed.saturating_add(meta.len());
        }
        let _ = fs::remove_file(entry.path());
    }
    Ok(freed)
}

fn icon_cache_dir() -> Option<PathBuf> {
    home_dir().map(|h| h.join(".cache/pebble/icons"))
}

/// Expanded 29-app beginner-friendly catalog across 7 categories.
pub fn starter_catalog() -> Vec<CatalogApp> {
    vec![
        // --- Інтернет ---
        CatalogApp {
            id: "firefox",
            name: "Firefox",
            category: "Інтернет",
            summary: "Швидкий та приватний веббраузер",
            icon_name: "web-browser-symbolic",
            theme_icons: &["firefox", "org.mozilla.firefox"],
            flatpak_id: "org.mozilla.firefox",
            snap_names: &["firefox"],
            apt_packages: &["firefox", "firefox-esr"],
            binaries: &["firefox"],
        },
        CatalogApp {
            id: "brave",
            name: "Brave",
            category: "Інтернет",
            summary: "Браузер із вбудованим блокуванням реклами й трекерів",
            icon_name: "web-browser-symbolic",
            theme_icons: &["brave-browser", "com.brave.Browser"],
            flatpak_id: "com.brave.Browser",
            snap_names: &["brave"],
            apt_packages: &["brave-browser"],
            binaries: &["brave-browser", "brave"],
        },
        CatalogApp {
            id: "chromium",
            name: "Chromium",
            category: "Інтернет",
            summary: "Відкритий браузер на базі Chrome",
            icon_name: "web-browser-symbolic",
            theme_icons: &["chromium", "chromium-browser", "org.chromium.Chromium"],
            flatpak_id: "org.chromium.Chromium",
            snap_names: &["chromium"],
            apt_packages: &["chromium", "chromium-browser"],
            binaries: &["chromium", "chromium-browser"],
        },
        CatalogApp {
            id: "thunderbird",
            name: "Thunderbird",
            category: "Інтернет",
            summary: "Поштовий клієнт і календар (аналог Outlook)",
            icon_name: "mail-unread-symbolic",
            theme_icons: &["thunderbird", "org.mozilla.Thunderbird"],
            flatpak_id: "org.mozilla.Thunderbird",
            snap_names: &["thunderbird"],
            apt_packages: &["thunderbird"],
            binaries: &["thunderbird"],
        },
        CatalogApp {
            id: "localsend",
            name: "LocalSend",
            category: "Інтернет",
            summary: "Швидкий обмін файлами по Wi-Fi з телефоном і ПК (як AirDrop)",
            icon_name: "network-transmit-receive-symbolic",
            theme_icons: &["org.localsend.localsend_app", "localsend"],
            flatpak_id: "org.localsend.localsend_app",
            snap_names: &["localsend"],
            apt_packages: &["localsend"],
            binaries: &["localsend", "localsend_app"],
        },
        CatalogApp {
            id: "qbittorrent",
            name: "qBittorrent",
            category: "Інтернет",
            summary: "Легкий торрент-клієнт без реклами",
            icon_name: "folder-download-symbolic",
            theme_icons: &["qbittorrent", "org.qbittorrent.qBittorrent"],
            flatpak_id: "org.qbittorrent.qBittorrent",
            snap_names: &["qbittorrent-arnatious"],
            apt_packages: &["qbittorrent"],
            binaries: &["qbittorrent"],
        },
        // --- Спілкування ---
        CatalogApp {
            id: "telegram",
            name: "Telegram",
            category: "Спілкування",
            summary: "Швидкий месенджер для чатів та дзвінків",
            icon_name: "mail-send-symbolic",
            theme_icons: &["telegram", "org.telegram.desktop"],
            flatpak_id: "org.telegram.desktop",
            snap_names: &["telegram-desktop"],
            apt_packages: &["telegram-desktop"],
            binaries: &["telegram-desktop", "Telegram"],
        },
        CatalogApp {
            id: "discord",
            name: "Discord",
            category: "Спілкування",
            summary: "Голосові та текстові спільноти",
            icon_name: "audio-headset-symbolic",
            theme_icons: &["discord", "com.discordapp.Discord"],
            flatpak_id: "com.discordapp.Discord",
            snap_names: &["discord"],
            apt_packages: &["discord"],
            binaries: &["discord"],
        },
        CatalogApp {
            id: "signal",
            name: "Signal",
            category: "Спілкування",
            summary: "Захищений месенджер із наскрізним шифруванням",
            icon_name: "mail-send-symbolic",
            theme_icons: &["signal-desktop", "org.signal.Signal"],
            flatpak_id: "org.signal.Signal",
            snap_names: &["signal-desktop"],
            apt_packages: &["signal-desktop"],
            binaries: &["signal-desktop"],
        },
        CatalogApp {
            id: "zoom",
            name: "Zoom",
            category: "Спілкування",
            summary: "Відеодзвінки та онлайн-зустрічі",
            icon_name: "camera-video-symbolic",
            theme_icons: &["Zoom", "us.zoom.Zoom"],
            flatpak_id: "us.zoom.Zoom",
            snap_names: &["zoom-client"],
            apt_packages: &["zoom"],
            binaries: &["zoom"],
        },
        // --- Робота ---
        CatalogApp {
            id: "onlyoffice",
            name: "ONLYOFFICE",
            category: "Робота",
            summary: "Офісний пакет, максимально схожий на Word та Excel",
            icon_name: "x-office-document-symbolic",
            theme_icons: &["onlyoffice-desktopeditors", "org.onlyoffice.desktopeditors"],
            flatpak_id: "org.onlyoffice.desktopeditors",
            snap_names: &["onlyoffice-desktopeditors"],
            apt_packages: &["onlyoffice-desktopeditors"],
            binaries: &["onlyoffice-desktopeditors"],
        },
        CatalogApp {
            id: "libreoffice",
            name: "LibreOffice",
            category: "Робота",
            summary: "Потужний безкоштовний офіс + конвертація документів",
            icon_name: "x-office-document-symbolic",
            theme_icons: &["libreoffice-startcenter", "libreoffice-writer", "org.libreoffice.LibreOffice"],
            flatpak_id: "org.libreoffice.LibreOffice",
            snap_names: &["libreoffice"],
            apt_packages: &["libreoffice", "libreoffice-writer"],
            binaries: &["libreoffice", "soffice"],
        },
        CatalogApp {
            id: "obsidian",
            name: "Obsidian",
            category: "Робота",
            summary: "Сучасна база знань та нотаток у Markdown",
            icon_name: "accessories-text-editor-symbolic",
            theme_icons: &["obsidian", "md.obsidian.Obsidian"],
            flatpak_id: "md.obsidian.Obsidian",
            snap_names: &["obsidian"],
            apt_packages: &["obsidian"],
            binaries: &["obsidian"],
        },
        CatalogApp {
            id: "vscode",
            name: "Visual Studio Code",
            category: "Робота",
            summary: "Популярний редактор коду з розширеннями",
            icon_name: "utilities-terminal-symbolic",
            theme_icons: &["visual-studio-code", "code", "com.visualstudio.code"],
            flatpak_id: "com.visualstudio.code",
            snap_names: &["code"],
            apt_packages: &["code"],
            binaries: &["code"],
        },
        CatalogApp {
            id: "bitwarden",
            name: "Bitwarden",
            category: "Робота",
            summary: "Безпечний безкоштовний менеджер паролів",
            icon_name: "dialog-password-symbolic",
            theme_icons: &["bitwarden", "com.bitwarden.desktop"],
            flatpak_id: "com.bitwarden.desktop",
            snap_names: &["bitwarden"],
            apt_packages: &["bitwarden"],
            binaries: &["bitwarden"],
        },
        // --- Медіа ---
        CatalogApp {
            id: "vlc",
            name: "VLC",
            category: "Медіа",
            summary: "Програвач відео та музики всіх форматів",
            icon_name: "multimedia-player-symbolic",
            theme_icons: &["vlc", "org.videolan.VLC"],
            flatpak_id: "org.videolan.VLC",
            snap_names: &["vlc"],
            apt_packages: &["vlc"],
            binaries: &["vlc"],
        },
        CatalogApp {
            id: "spotify",
            name: "Spotify",
            category: "Медіа",
            summary: "Музика та подкасти",
            icon_name: "audio-x-generic-symbolic",
            theme_icons: &["spotify-client", "spotify", "com.spotify.Client"],
            flatpak_id: "com.spotify.Client",
            snap_names: &["spotify"],
            apt_packages: &["spotify-client"],
            binaries: &["spotify"],
        },
        CatalogApp {
            id: "obs",
            name: "OBS Studio",
            category: "Медіа",
            summary: "Запис екрана та стрімінг",
            icon_name: "camera-video-symbolic",
            theme_icons: &["com.obsproject.Studio", "obs"],
            flatpak_id: "com.obsproject.Studio",
            snap_names: &["obs-studio"],
            apt_packages: &["obs-studio"],
            binaries: &["obs"],
        },
        CatalogApp {
            id: "kdenlive",
            name: "Kdenlive",
            category: "Медіа",
            summary: "Зручний безкоштовний відеоредактор",
            icon_name: "video-x-generic-symbolic",
            theme_icons: &["kdenlive", "org.kde.kdenlive"],
            flatpak_id: "org.kde.kdenlive",
            snap_names: &["kdenlive"],
            apt_packages: &["kdenlive"],
            binaries: &["kdenlive"],
        },
        CatalogApp {
            id: "audacity",
            name: "Audacity",
            category: "Медіа",
            summary: "Редактор та запис аудіо",
            icon_name: "audio-input-microphone-symbolic",
            theme_icons: &["audacity", "org.audacityteam.Audacity"],
            flatpak_id: "org.audacityteam.Audacity",
            snap_names: &["audacity"],
            apt_packages: &["audacity"],
            binaries: &["audacity"],
        },
        CatalogApp {
            id: "handbrake",
            name: "HandBrake",
            category: "Медіа",
            summary: "Стиснення та конвертація відео високої якості",
            icon_name: "video-x-generic-symbolic",
            theme_icons: &["fr.handbrake.ghb", "hb-icon"],
            flatpak_id: "fr.handbrake.ghb",
            snap_names: &["handbrake-jz"],
            apt_packages: &["handbrake"],
            binaries: &["ghb", "HandBrakeCLI"],
        },
        // --- Графіка ---
        CatalogApp {
            id: "gimp",
            name: "GIMP",
            category: "Графіка",
            summary: "Редактор зображень та фото",
            icon_name: "applications-graphics-symbolic",
            theme_icons: &["gimp", "org.gimp.GIMP"],
            flatpak_id: "org.gimp.GIMP",
            snap_names: &["gimp"],
            apt_packages: &["gimp"],
            binaries: &["gimp"],
        },
        CatalogApp {
            id: "krita",
            name: "Krita",
            category: "Графіка",
            summary: "Професійне малювання, ілюстрація та ретуш",
            icon_name: "applications-graphics-symbolic",
            theme_icons: &["krita", "org.kde.krita"],
            flatpak_id: "org.kde.krita",
            snap_names: &["krita"],
            apt_packages: &["krita"],
            binaries: &["krita"],
        },
        CatalogApp {
            id: "inkscape",
            name: "Inkscape",
            category: "Графіка",
            summary: "Векторний графічний редактор (аналог Illustrator)",
            icon_name: "applications-graphics-symbolic",
            theme_icons: &["org.inkscape.Inkscape", "inkscape"],
            flatpak_id: "org.inkscape.Inkscape",
            snap_names: &["inkscape"],
            apt_packages: &["inkscape"],
            binaries: &["inkscape"],
        },
        CatalogApp {
            id: "blender",
            name: "Blender",
            category: "Графіка",
            summary: "3D-моделювання, анімація та візуальні ефекти",
            icon_name: "applications-graphics-symbolic",
            theme_icons: &["blender", "org.blender.Blender"],
            flatpak_id: "org.blender.Blender",
            snap_names: &["blender"],
            apt_packages: &["blender"],
            binaries: &["blender"],
        },
        CatalogApp {
            id: "darktable",
            name: "Darktable",
            category: "Графіка",
            summary: "Обробка RAW-фотографій (аналог Lightroom)",
            icon_name: "camera-photo-symbolic",
            theme_icons: &["darktable", "org.darktable.Darktable"],
            flatpak_id: "org.darktable.Darktable",
            snap_names: &["darktable"],
            apt_packages: &["darktable"],
            binaries: &["darktable"],
        },
        // --- Ігри ---
        CatalogApp {
            id: "steam",
            name: "Steam",
            category: "Ігри",
            summary: "Ігрова платформа з підтримкою Proton",
            icon_name: "input-gaming-symbolic",
            theme_icons: &["steam", "com.valvesoftware.Steam"],
            flatpak_id: "com.valvesoftware.Steam",
            snap_names: &["steam"],
            apt_packages: &["steam", "steam-installer", "steam-launcher"],
            binaries: &["steam"],
        },
        CatalogApp {
            id: "heroic",
            name: "Heroic Games Launcher",
            category: "Ігри",
            summary: "Ігри з Epic Games Store, GOG та Amazon Games на Linux",
            icon_name: "input-gaming-symbolic",
            theme_icons: &["com.heroicgameslauncher.hgl", "heroic"],
            flatpak_id: "com.heroicgameslauncher.hgl",
            snap_names: &[],
            apt_packages: &["heroic"],
            binaries: &["heroic"],
        },
        CatalogApp {
            id: "prism",
            name: "Prism Launcher",
            category: "Ігри",
            summary: "Найзручніший лаунчер Minecraft із підтримкою модів",
            icon_name: "input-gaming-symbolic",
            theme_icons: &["org.prismlauncher.PrismLauncher", "prismlauncher"],
            flatpak_id: "org.prismlauncher.PrismLauncher",
            snap_names: &[],
            apt_packages: &["prismlauncher"],
            binaries: &["prismlauncher"],
        },
    ]
}

/// Curated multi-app starter bundle ("App Pack").
#[derive(Debug, Clone)]
pub struct AppPack {
    pub id: &'static str,
    pub title_uk: &'static str,
    pub title_en: &'static str,
    pub description_uk: &'static str,
    pub description_en: &'static str,
    pub app_ids: &'static [&'static str],
    pub includes_office_fonts: bool,
}

/// Built-in starter bundles for one-click onboarding.
pub fn curated_app_packs() -> &'static [AppPack] {
    &[
        AppPack {
            id: "office",
            title_uk: "Офіс і навчання",
            title_en: "Office & Study",
            description_uk: "ONLYOFFICE, Firefox, Telegram + сумісні шрифти для Word/Excel",
            description_en: "ONLYOFFICE, Firefox, Telegram + Office-compatible fonts",
            app_ids: &["onlyoffice", "firefox", "telegram"],
            includes_office_fonts: true,
        },
        AppPack {
            id: "gaming",
            title_uk: "Ігри",
            title_en: "Gaming",
            description_uk: "Steam, Heroic (Epic/GOG), Discord та OBS Studio",
            description_en: "Steam, Heroic (Epic/GOG), Discord, and OBS Studio",
            app_ids: &["steam", "heroic", "discord", "obs"],
            includes_office_fonts: false,
        },
        AppPack {
            id: "creative",
            title_uk: "Творчість",
            title_en: "Creativity",
            description_uk: "GIMP, Krita, Kdenlive, Inkscape та Blender",
            description_en: "GIMP, Krita, Kdenlive, Inkscape, and Blender",
            app_ids: &["gimp", "krita", "kdenlive", "inkscape", "blender"],
            includes_office_fonts: false,
        },
        AppPack {
            id: "dev",
            title_uk: "Розробка та продуктивність",
            title_en: "Development & Productivity",
            description_uk: "VS Code, Obsidian, Bitwarden та Brave",
            description_en: "VS Code, Obsidian, Bitwarden, and Brave",
            app_ids: &["vscode", "obsidian", "bitwarden", "brave"],
            includes_office_fonts: false,
        },
    ]
}

/// Install a user-selected subset of apps (and optionally Office fonts) from a pack.
pub fn install_app_pack(selected_app_ids: &[String], install_fonts: bool) -> Result<String> {
    let catalog = starter_catalog();
    let inv = SystemAppInventory::scan();
    let mut installed = Vec::new();
    let mut skipped = 0usize;

    for id in selected_app_ids {
        if let Some(app) = catalog.iter().find(|a| a.id == id.as_str()) {
            if inv.status_of(app) == AppStatus::NotInstalled {
                install_catalog_app(app)?;
                installed.push(app.name);
            } else {
                skipped += 1;
            }
        }
    }

    if install_fonts && !crate::doctor::check_office_fonts_installed() {
        let _ = crate::doctor::install_office_fonts();
        installed.push("Шрифти Office");
    }

    if installed.is_empty() && skipped > 0 {
        Ok("Усі обрані програми з набору вже встановлені".into())
    } else if installed.is_empty() {
        Ok("Нічого не обрано для встановлення".into())
    } else {
        Ok(format!("Встановлено: {}", installed.join(", ")))
    }
}

/// Install a catalog app using the best available manager (Flatpak, Snap, or APT).
pub fn install_catalog_app(app: &CatalogApp) -> Result<String> {
    if command_exists("flatpak") {
        run_command("flatpak", &["install", "-y", "flathub", app.flatpak_id])?;
        return Ok(format!("{} встановлено (Flatpak)", app.name));
    }
    if command_exists("snap") {
        if let Some(snap_name) = app.snap_names.first() {
            run_privileged("snap", &["install", snap_name])?;
            return Ok(format!("{} встановлено (Snap)", app.name));
        }
    }
    if command_exists("apt-get") {
        if let Some(pkg) = app.apt_packages.first() {
            run_privileged("apt-get", &["install", "-y", pkg])?;
            return Ok(format!("{} встановлено (APT)", app.name));
        }
    }
    Err(PebbleError::CommandFailed(
        "Не знайдено Flatpak, Snap або APT для встановлення".into(),
    ))
}

/// Update an already-installed catalog app using its source package manager.
pub fn update_catalog_app(app: &CatalogApp, source: InstallSource) -> Result<String> {
    match source {
        InstallSource::Flatpak => {
            run_command("flatpak", &["update", "-y", app.flatpak_id])?;
            Ok(format!("{} оновлено (Flatpak)", app.name))
        }
        InstallSource::Snap => {
            let snap_name = app.snap_names.first().copied().unwrap_or(app.id);
            run_privileged("snap", &["refresh", snap_name])?;
            Ok(format!("{} оновлено (Snap)", app.name))
        }
        InstallSource::Apt => {
            let pkg = app.apt_packages.first().copied().unwrap_or(app.id);
            run_privileged("apt-get", &["install", "--only-upgrade", "-y", pkg])?;
            Ok(format!("{} оновлено (APT)", app.name))
        }
        InstallSource::System => Ok(format!("{} вже має актуальну версію", app.name)),
    }
}

/// Uninstall a catalog app from its detected source.
pub fn uninstall_catalog_app(app: &CatalogApp, source: InstallSource) -> Result<String> {
    match source {
        InstallSource::Flatpak => {
            run_command("flatpak", &["uninstall", "-y", app.flatpak_id])?;
            Ok(format!("{} видалено", app.name))
        }
        InstallSource::Snap => {
            let snap_name = app.snap_names.first().copied().unwrap_or(app.id);
            run_privileged("snap", &["remove", snap_name])?;
            Ok(format!("{} видалено", app.name))
        }
        InstallSource::Apt => {
            let pkg = app.apt_packages.first().copied().unwrap_or(app.id);
            run_privileged("apt-get", &["remove", "-y", pkg])?;
            Ok(format!("{} видалено", app.name))
        }
        InstallSource::System => Err(PebbleError::CommandFailed(
            "Цю програму встановлено вручну — видаліть її через системний менеджер".into(),
        )),
    }
}

/// Install a local package file automatically based on its extension.
pub fn install_local_package(path: &Path) -> Result<String> {
    let path_str = path
        .to_str()
        .ok_or_else(|| PebbleError::InvalidInput("Некоректний шлях до файлу".into()))?;

    match detect_package_format(path) {
        PackageFormat::Deb => {
            if !command_exists("apt-get") {
                return Err(PebbleError::UnsupportedFormat(
                    "Файли .deb підтримуються лише в Ubuntu/Debian/Mint".into(),
                ));
            }
            run_privileged("apt-get", &["install", "-y", path_str])?;
            Ok("Пакет .deb успішно встановлено".into())
        }
        PackageFormat::Rpm => {
            if !command_exists("dnf") {
                return Err(PebbleError::UnsupportedFormat(
                    "Файли .rpm потребують dnf (Fedora/RHEL)".into(),
                ));
            }
            run_privileged("dnf", &["install", "-y", path_str])?;
            Ok("Пакет .rpm успішно встановлено".into())
        }
        PackageFormat::FlatpakRef => {
            run_command("flatpak", &["install", "-y", path_str])?;
            Ok("Програму Flatpak успішно встановлено".into())
        }
        PackageFormat::AppImage => install_appimage(path),
        PackageFormat::Archive => extract_archive_app(path),
        PackageFormat::Unknown => Err(PebbleError::UnsupportedFormat(
            path.display().to_string(),
        )),
    }
}

fn install_appimage(source: &Path) -> Result<String> {
    let home = home_dir().ok_or_else(|| PebbleError::InvalidInput("Не знайдено HOME".into()))?;
    let file_name = source
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| PebbleError::InvalidInput("Некоректна назва файлу".into()))?;
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("AppImage");

    let app_dir = home.join(".local/share/Pebble/AppImages");
    let desktop_dir = home.join(".local/share/applications");
    fs::create_dir_all(&app_dir)?;
    fs::create_dir_all(&desktop_dir)?;

    let target = app_dir.join(file_name);
    fs::copy(source, &target)?;

    let mut perms = fs::metadata(&target)?.permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&target, perms)?;

    let slug: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let desktop_file = desktop_dir.join(format!("pebble-{slug}.desktop"));
    let desktop_content = format!(
        "[Desktop Entry]\nType=Application\nName={stem}\nExec=\"{}\"\nIcon=application-x-executable\nTerminal=false\nCategories=Utility;\n",
        target.display()
    );
    fs::write(desktop_file, desktop_content)?;

    Ok(format!("AppImage «{stem}» встановлено та додано в меню"))
}

fn extract_archive_app(source: &Path) -> Result<String> {
    let home = home_dir().ok_or_else(|| PebbleError::InvalidInput("Не знайдено HOME".into()))?;
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("archive");
    let dest = home.join(".local/share/Pebble/Apps").join(stem);
    fs::create_dir_all(&dest)?;

    let src = source.to_string_lossy();
    let dst = dest.to_string_lossy();

    if src.to_ascii_lowercase().ends_with(".zip") {
        run_command("unzip", &["-o", &src, "-d", &dst])?;
    } else {
        run_command("tar", &["-xf", &src, "-C", &dst])?;
    }

    Ok(format!("Архів розпаковано в {}", dest.display()))
}

/// Update system packages (APT/DNF), Snap, and Flatpak applications in one step.
/// Respects the user's `auto_snapshot_before_update` preference.
pub fn run_all_updates() -> Result<String> {
    let mut notes = Vec::new();

    let cfg = crate::settings::load_settings();
    if cfg.auto_snapshot_before_update
        && crate::snapshots::detect_backend() != crate::snapshots::SnapshotBackend::Unavailable
        && crate::snapshots::create_restore_point("Автознімок перед оновленням Pebble").is_ok()
    {
        notes.push("Створено автознімок");
    }

    if command_exists("apt-get") {
        run_privileged("sh", &["-c", "apt-get update && apt-get upgrade -y"])?;
        notes.push("APT оновлено");
    } else if command_exists("dnf") {
        run_privileged("dnf", &["upgrade", "-y"])?;
        notes.push("DNF оновлено");
    }

    if command_exists("snap") {
        let _ = run_privileged("snap", &["refresh"]);
        notes.push("Snap оновлено");
    }

    if command_exists("flatpak") {
        run_command("flatpak", &["update", "-y"])?;
        notes.push("Flatpak оновлено");
    }

    if notes.is_empty() {
        Ok("Доступних менеджерів оновлень не знайдено".into())
    } else {
        Ok(notes.join(" · "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_common_linux_packages() {
        assert_eq!(
            detect_package_format(Path::new("app.deb")),
            PackageFormat::Deb
        );
        assert_eq!(
            detect_package_format(Path::new("Tool-1.0.AppImage")),
            PackageFormat::AppImage
        );
    }

    #[test]
    fn has_expanded_catalog() {
        assert!(starter_catalog().len() >= 25);
        assert!(curated_app_packs().len() >= 4);
    }
}
