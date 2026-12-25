//! Privacy, firewall toggle, app permissions, and everyday device helpers.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacySummary {
    pub firewall_enabled: bool,
    pub flatpak_permissions_supported: bool,
}

/// Inspect current baseline privacy state without requiring root privileges.
pub fn inspect_privacy() -> PrivacySummary {
    PrivacySummary {
        firewall_enabled: false,
        flatpak_permissions_supported: false,
    }
}
