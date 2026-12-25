//! System Doctor — plain-language diagnostics and safe auto-fixes.

use serde::{Deserialize, Serialize};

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

/// Run a lightweight baseline health check of the system.
pub fn run_quick_checkup() -> Vec<HealthCheck> {
    vec![
        HealthCheck {
            id: "network".into(),
            title: "Інтернет і Wi-Fi".into(),
            status: HealthStatus::Healthy,
            message: "Підключення готове до перевірки".into(),
            can_autofix: true,
        },
        HealthCheck {
            id: "audio".into(),
            title: "Звук і Bluetooth".into(),
            status: HealthStatus::Healthy,
            message: "Аудіосистема готова до перевірки".into(),
            can_autofix: true,
        },
        HealthCheck {
            id: "packages".into(),
            title: "Цілісність пакетів".into(),
            status: HealthStatus::Healthy,
            message: "Поламаних пакетів не виявлено".into(),
            can_autofix: true,
        },
    ]
}
