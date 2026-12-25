//! One-click Web App (.desktop) creator so browser apps (Word Online, WhatsApp,
//! Notion, Figma, Photopea) launch in a clean standalone app window.

use crate::sys::{command_exists, home_dir};
use crate::{PebbleError, Result};
use std::fs;
use std::path::PathBuf;

const CHROMIUM_BROWSERS: &[&str] = &[
    "google-chrome",
    "google-chrome-stable",
    "chromium",
    "chromium-browser",
    "brave-browser",
    "microsoft-edge",
    "vivaldi",
];

/// Create a standalone desktop launcher for a web application.
pub fn create_web_app(name: &str, url: &str) -> Result<String> {
    let clean_name = name.trim();
    if clean_name.is_empty() || !url.starts_with("https://") {
        return Err(PebbleError::InvalidInput(
            "Некоректна назва або HTTPS-адреса вебдодатка".into(),
        ));
    }

    let home = home_dir().ok_or_else(|| PebbleError::InvalidInput("Не знайдено HOME".into()))?;
    let desktop_dir = home.join(".local/share/applications");
    fs::create_dir_all(&desktop_dir)?;

    let slug = slugify(clean_name);
    let desktop_path = desktop_dir.join(format!("pebble-webapp-{slug}.desktop"));

    let exec_line = build_exec_command(url);
    let content = format!(
        "[Desktop Entry]\nType=Application\nName={clean_name}\nComment=Вебдодаток, створений через Pebble\nExec={exec_line}\nIcon=web-browser\nTerminal=false\nCategories=Network;Office;WebBrowser;\nStartupNotify=true\n"
    );

    fs::write(&desktop_path, content)?;
    Ok(format!(
        "Вебдодаток «{clean_name}» додано в меню програм"
    ))
}

/// Check if a Pebble Web App launcher already exists for a given name.
pub fn is_web_app_installed(name: &str) -> bool {
    desktop_file_for(name).map(|p| p.exists()).unwrap_or(false)
}

fn desktop_file_for(name: &str) -> Option<PathBuf> {
    let slug = slugify(name);
    home_dir().map(|h| h.join(format!(".local/share/applications/pebble-webapp-{slug}.desktop")))
}

fn build_exec_command(url: &str) -> String {
    for browser in CHROMIUM_BROWSERS {
        if command_exists(browser) {
            return format!("{browser} --app={url}");
        }
    }
    if command_exists("firefox") {
        return format!("firefox --new-window {url}");
    }
    format!("xdg-open {url}")
}

fn slugify(input: &str) -> String {
    let mut out = String::new();
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "app".into()
    } else {
        trimmed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_clean_slugs() {
        assert_eq!(slugify("Microsoft Word"), "microsoft-word");
        assert_eq!(slugify("Notion (Web)"), "notion-web");
    }
}
