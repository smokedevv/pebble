//! Self-update check and one-click updater for Pebble via GitHub Releases.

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
    },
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
    let tag = extract_json_string(json, "tag_name").ok_or_else(|| {
        PebbleError::CommandFailed("Не вдалося прочитати версію останнього релізу".into())
    })?;
    let latest = tag.trim_start_matches('v').to_string();
    let release_url = extract_json_string(json, "html_url")
        .unwrap_or_else(|| "https://github.com/smokedevv/pebble/releases".into());

    if is_newer_version(current, &latest) {
        let deb_download_url = extract_deb_url(json);
        Ok(UpdateCheckResult::UpdateAvailable {
            current: current.to_string(),
            latest,
            release_url,
            deb_download_url,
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

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let start = json.find(&needle)? + needle.len();
    let rest = json[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn extract_deb_url(json: &str) -> Option<String> {
    let mut rest = json;
    let needle = "\"browser_download_url\"";
    while let Some(pos) = rest.find(needle) {
        let after = rest[pos + needle.len()..].trim_start();
        if let Some(after) = after.strip_prefix(':').map(str::trim_start) {
            if let Some(after) = after.strip_prefix('"') {
                if let Some(end) = after.find('"') {
                    let url = &after[..end];
                    if url.ends_with(".deb") {
                        return Some(url.to_string());
                    }
                    rest = &after[end + 1..];
                    continue;
                }
            }
        }
        break;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_correctly() {
        assert!(is_newer_version("0.1.0", "0.2.0"));
        assert!(is_newer_version("0.2.0", "1.0.0"));
        assert!(!is_newer_version("0.2.0", "0.2.0"));
        assert!(!is_newer_version("0.3.0", "0.2.9"));
    }

    #[test]
    fn parses_github_release_json() {
        let sample = r#"{
            "tag_name": "v0.3.0",
            "html_url": "https://github.com/smokedevv/pebble/releases/tag/v0.3.0",
            "assets": [
                {"browser_download_url": "https://github.com/smokedevv/pebble/releases/download/v0.3.0/pebble-0.3.0.tar.gz"},
                {"browser_download_url": "https://github.com/smokedevv/pebble/releases/download/v0.3.0/pebble_0.3.0_amd64.deb"}
            ]
        }"#;

        let parsed = parse_release_response(sample, "0.2.0").expect("should parse");
        assert_eq!(
            parsed,
            UpdateCheckResult::UpdateAvailable {
                current: "0.2.0".into(),
                latest: "0.3.0".into(),
                release_url: "https://github.com/smokedevv/pebble/releases/tag/v0.3.0".into(),
                deb_download_url: Some(
                    "https://github.com/smokedevv/pebble/releases/download/v0.3.0/pebble_0.3.0_amd64.deb"
                        .into()
                ),
            }
        );
    }
}
