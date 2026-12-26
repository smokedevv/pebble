//! User feedback, bug reports, and feature suggestions via GitHub Issues
//! (no tokens or accounts required inside Pebble — opens pre-filled issue in browser).

use crate::doctor;
use crate::Result;

pub const ISSUES_LIST_URL: &str = "https://github.com/smokedevv/pebble/issues";
const NEW_ISSUE_BASE: &str = "https://github.com/smokedevv/pebble/issues/new";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedbackKind {
    Suggestion,
    Bug,
    Question,
}

impl FeedbackKind {
    pub const ALL: &'static [FeedbackKind] = &[
        FeedbackKind::Suggestion,
        FeedbackKind::Bug,
        FeedbackKind::Question,
    ];

    pub fn label_uk(self) -> &'static str {
        match self {
            FeedbackKind::Suggestion => "Ідея / пропозиція",
            FeedbackKind::Bug => "Повідомити про помилку",
            FeedbackKind::Question => "Відгук або питання",
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            FeedbackKind::Suggestion => "Feature Suggestion",
            FeedbackKind::Bug => "Bug Report",
            FeedbackKind::Question => "Feedback / Question",
        }
    }

    pub fn github_label(self) -> &'static str {
        match self {
            FeedbackKind::Suggestion => "enhancement",
            FeedbackKind::Bug => "bug",
            FeedbackKind::Question => "feedback",
        }
    }

    pub fn title_prefix(self) -> &'static str {
        match self {
            FeedbackKind::Suggestion => "[Ідея] ",
            FeedbackKind::Bug => "[Помилка] ",
            FeedbackKind::Question => "[Відгук] ",
        }
    }
}

/// Format plain-text feedback body (optionally attaching anonymized system passport).
pub fn format_feedback_body(details: &str, include_system_info: bool) -> String {
    let mut body = details.trim().to_string();
    if include_system_info {
        let report = doctor::generate_support_report();
        if !body.is_empty() {
            body.push_str("\n\n");
        }
        body.push_str("```\n");
        body.push_str(&report);
        body.push_str("\n```");
    }
    body
}

/// Build a pre-filled GitHub New Issue URL with safe percent-encoding.
pub fn build_github_issue_url(
    kind: FeedbackKind,
    title: &str,
    details: &str,
    include_system_info: bool,
) -> String {
    let clean_title = title.trim();
    let full_title = if clean_title.is_empty() {
        kind.title_prefix().trim().to_string()
    } else if clean_title.starts_with('[') {
        clean_title.to_string()
    } else {
        format!("{}{clean_title}", kind.title_prefix())
    };

    let body = format_feedback_body(details, include_system_info);

    format!(
        "{NEW_ISSUE_BASE}?labels={}&title={}&body={}",
        percent_encode(kind.github_label()),
        percent_encode(&full_title),
        percent_encode(&body),
    )
}

/// Open a feedback URL in the user's default web browser.
pub fn open_feedback_url(url: &str) -> Result<()> {
    let _ = std::process::Command::new("xdg-open").arg(url).spawn()?;
    Ok(())
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_encoded_github_issue_url() {
        let url = build_github_issue_url(
            FeedbackKind::Suggestion,
            "Додати таймер вимкнення",
            "Було б зручно ставити таймер на ніч",
            false,
        );
        assert!(url.starts_with("https://github.com/smokedevv/pebble/issues/new?labels=enhancement&title="));
        assert!(url.contains("&body="));
        assert!(!url.contains(' '));
    }
}
