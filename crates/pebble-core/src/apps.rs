//! Universal one-click app installer and curated beginner catalog.

use serde::{Deserialize, Serialize};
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
            summary: "Швидкий та приватний веббраузер",
            flatpak_id: "org.mozilla.firefox",
        },
        CatalogApp {
            id: "telegram",
            name: "Telegram",
            summary: "Месенджер для спілкування",
            flatpak_id: "org.telegram.desktop",
        },
        CatalogApp {
            id: "onlyoffice",
            name: "ONLYOFFICE",
            summary: "Редактор документів, сумісний із Word та Excel",
            flatpak_id: "org.onlyoffice.desktopeditors",
        },
        CatalogApp {
            id: "vlc",
            name: "VLC",
            summary: "Програвач відео та музики всіх форматів",
            flatpak_id: "org.videolan.VLC",
        },
        CatalogApp {
            id: "steam",
            name: "Steam",
            summary: "Ігрова платформа",
            flatpak_id: "com.valvesoftware.Steam",
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_common_linux_packages() {
        assert_eq!(detect_package_format(Path::new("app.deb")), PackageFormat::Deb);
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
