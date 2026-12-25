//! Universal one-click app installer, Flatpak catalog, and unified updates.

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

/// Curated application entry for the "Essentials" catalog.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogApp {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub summary: &'static str,
    pub flatpak_id: &'static str,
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
            flatpak_id: "org.mozilla.firefox",
        },
        CatalogApp {
            id: "telegram",
            name: "Telegram",
            category: "Спілкування",
            summary: "Месенджер для чатів та дзвінків",
            flatpak_id: "org.telegram.desktop",
        },
        CatalogApp {
            id: "discord",
            name: "Discord",
            category: "Спілкування",
            summary: "Голосові та текстові спільноти",
            flatpak_id: "com.discordapp.Discord",
        },
        CatalogApp {
            id: "onlyoffice",
            name: "ONLYOFFICE",
            category: "Робота",
            summary: "Редактор документів, сумісний із Word та Excel",
            flatpak_id: "org.onlyoffice.desktopeditors",
        },
        CatalogApp {
            id: "vlc",
            name: "VLC",
            category: "Медіа",
            summary: "Програвач відео та музики всіх форматів",
            flatpak_id: "org.videolan.VLC",
        },
        CatalogApp {
            id: "obs",
            name: "OBS Studio",
            category: "Медіа",
            summary: "Запис екрана та стрімінг",
            flatpak_id: "com.obsproject.Studio",
        },
        CatalogApp {
            id: "gimp",
            name: "GIMP",
            category: "Графіка",
            summary: "Потужний редактор зображень",
            flatpak_id: "org.gimp.GIMP",
        },
        CatalogApp {
            id: "steam",
            name: "Steam",
            category: "Ігри",
            summary: "Ігрова платформа з підтримкою Proton",
            flatpak_id: "com.valvesoftware.Steam",
        },
        CatalogApp {
            id: "localsend",
            name: "LocalSend",
            category: "Обмін файлами",
            summary: "Швидке передавання файлів по Wi-Fi (як AirDrop)",
            flatpak_id: "org.localsend.localsend_app",
        },
    ]
}

/// Return set of installed Flatpak application IDs.
pub fn installed_flatpak_ids() -> HashSet<String> {
    if !command_exists("flatpak") {
        return HashSet::new();
    }
    run_command("flatpak", &["list", "--app", "--columns=application"])
        .map(|out| {
            out.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Install a catalog app using Flatpak (Flathub).
pub fn install_catalog_app(flatpak_id: &str) -> Result<String> {
    if !command_exists("flatpak") {
        return Err(PebbleError::CommandFailed(
            "Flatpak не встановлено. Встановіть flatpak для роботи каталогу.".into(),
        ));
    }
    run_command("flatpak", &["install", "-y", "flathub", flatpak_id])
}

/// Uninstall a Flatpak application.
pub fn uninstall_catalog_app(flatpak_id: &str) -> Result<String> {
    if !command_exists("flatpak") {
        return Err(PebbleError::CommandFailed("Flatpak не встановлено.".into()));
    }
    run_command("flatpak", &["uninstall", "-y", flatpak_id])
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

/// Update both system packages and Flatpak applications in one step.
pub fn run_all_updates() -> Result<String> {
    let mut notes = Vec::new();

    if command_exists("apt-get") {
        run_privileged("sh", &["-c", "apt-get update && apt-get upgrade -y"])?;
        notes.push("Системні пакети (APT) оновлено");
    } else if command_exists("dnf") {
        run_privileged("dnf", &["upgrade", "-y"])?;
        notes.push("Системні пакети (DNF) оновлено");
    }

    if command_exists("flatpak") {
        run_command("flatpak", &["update", "-y"])?;
        notes.push("Програми Flatpak оновлено");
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
}
