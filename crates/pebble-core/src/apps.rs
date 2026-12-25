//! Universal one-click app installer, multi-source app detection (APT/Snap/Flatpak),
//! smart Install/Update/UpToDate states, and unified system updates.

use crate::sys::{command_exists, home_dir, run_command, run_privileged};
use crate::{PebbleError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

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

/// Default beginner-friendly starter catalog.
pub fn starter_catalog() -> Vec<CatalogApp> {
    vec![
        CatalogApp {
            id: "firefox",
            name: "Firefox",
            category: "Інтернет",
            summary: "Швидкий та приватний веббраузер",
            icon_name: "web-browser-symbolic",
            flatpak_id: "org.mozilla.firefox",
            snap_names: &["firefox"],
            apt_packages: &["firefox", "firefox-esr"],
            binaries: &["firefox"],
        },
        CatalogApp {
            id: "telegram",
            name: "Telegram",
            category: "Спілкування",
            summary: "Месенджер для чатів та дзвінків",
            icon_name: "mail-send-symbolic",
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
            flatpak_id: "com.discordapp.Discord",
            snap_names: &["discord"],
            apt_packages: &["discord"],
            binaries: &["discord"],
        },
        CatalogApp {
            id: "onlyoffice",
            name: "ONLYOFFICE",
            category: "Робота",
            summary: "Редактор документів, сумісний із Word та Excel",
            icon_name: "x-office-document-symbolic",
            flatpak_id: "org.onlyoffice.desktopeditors",
            snap_names: &["onlyoffice-desktopeditors"],
            apt_packages: &["onlyoffice-desktopeditors"],
            binaries: &["onlyoffice-desktopeditors"],
        },
        CatalogApp {
            id: "vlc",
            name: "VLC",
            category: "Медіа",
            summary: "Програвач відео та музики всіх форматів",
            icon_name: "multimedia-player-symbolic",
            flatpak_id: "org.videolan.VLC",
            snap_names: &["vlc"],
            apt_packages: &["vlc"],
            binaries: &["vlc"],
        },
        CatalogApp {
            id: "obs",
            name: "OBS Studio",
            category: "Медіа",
            summary: "Запис екрана та стрімінг",
            icon_name: "camera-video-symbolic",
            flatpak_id: "com.obsproject.Studio",
            snap_names: &["obs-studio"],
            apt_packages: &["obs-studio"],
            binaries: &["obs"],
        },
        CatalogApp {
            id: "gimp",
            name: "GIMP",
            category: "Робота",
            summary: "Редактор зображень та фото",
            icon_name: "applications-graphics-symbolic",
            flatpak_id: "org.gimp.GIMP",
            snap_names: &["gimp"],
            apt_packages: &["gimp"],
            binaries: &["gimp"],
        },
        CatalogApp {
            id: "kdenlive",
            name: "Kdenlive",
            category: "Медіа",
            summary: "Зручний безкоштовний відеоредактор",
            icon_name: "video-x-generic-symbolic",
            flatpak_id: "org.kde.kdenlive",
            snap_names: &["kdenlive"],
            apt_packages: &["kdenlive"],
            binaries: &["kdenlive"],
        },
        CatalogApp {
            id: "inkscape",
            name: "Inkscape",
            category: "Робота",
            summary: "Векторний графічний редактор (аналог Illustrator)",
            icon_name: "applications-graphics-symbolic",
            flatpak_id: "org.inkscape.Inkscape",
            snap_names: &["inkscape"],
            apt_packages: &["inkscape"],
            binaries: &["inkscape"],
        },
        CatalogApp {
            id: "steam",
            name: "Steam",
            category: "Ігри",
            summary: "Ігрова платформа з підтримкою Proton",
            icon_name: "input-gaming-symbolic",
            flatpak_id: "com.valvesoftware.Steam",
            snap_names: &["steam"],
            apt_packages: &["steam", "steam-installer", "steam-launcher"],
            binaries: &["steam"],
        },
        CatalogApp {
            id: "localsend",
            name: "LocalSend",
            category: "Інтернет",
            summary: "Швидкий обмін файлами по Wi-Fi (як AirDrop)",
            icon_name: "network-transmit-receive-symbolic",
            flatpak_id: "org.localsend.localsend_app",
            snap_names: &["localsend"],
            apt_packages: &["localsend"],
            binaries: &["localsend", "localsend_app"],
        },
    ]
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
            description_uk: "Steam (із Proton), Discord та OBS Studio для запису кліпів",
            description_en: "Steam (with Proton), Discord, and OBS Studio",
            app_ids: &["steam", "discord", "obs"],
            includes_office_fonts: false,
        },
        AppPack {
            id: "creative",
            title_uk: "Творчість",
            title_en: "Creativity",
            description_uk: "GIMP для фото, Kdenlive для монтажу відео та Inkscape для вектору",
            description_en: "GIMP photo editor, Kdenlive video editor, and Inkscape vector design",
            app_ids: &["gimp", "kdenlive", "inkscape"],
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
        assert_eq!(
            detect_package_format(Path::new("archive.tar.gz")),
            PackageFormat::Archive
        );
        assert_eq!(
            detect_package_format(Path::new("notes.txt")),
            PackageFormat::Unknown
        );
    }

    #[test]
    fn detects_snap_and_update_status() {
        let mut inv = SystemAppInventory::default();
        inv.snap_installed.insert("firefox".into());
        inv.snap_updates.insert("firefox".into());

        let firefox = starter_catalog()
            .into_iter()
            .find(|a| a.id == "firefox")
            .unwrap();
        assert_eq!(
            inv.status_of(&firefox),
            AppStatus::UpdateAvailable(InstallSource::Snap)
        );
    }
}
