//! Safe disk cleaner — cache, trash, old kernels, and large files.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanableCategory {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub estimated_bytes: u64,
    pub safe_by_default: bool,
}

/// Return default cleanup categories shown in the Cleaner section.
pub fn default_categories() -> Vec<CleanableCategory> {
    vec![
        CleanableCategory {
            id: "trash",
            title: "Смітник",
            description: "Видалені файли, які ще займають місце на диску",
            estimated_bytes: 0,
            safe_by_default: true,
        },
        CleanableCategory {
            id: "pkg_cache",
            title: "Кеш інсталяторів",
            description: "Тимчасові файли після встановлення та оновлення програм",
            estimated_bytes: 0,
            safe_by_default: true,
        },
        CleanableCategory {
            id: "thumbnails",
            title: "Кеш мініатюр",
            description: "Старі ескізи зображень і відео (створяться заново автоматично)",
            estimated_bytes: 0,
            safe_by_default: true,
        },
    ]
}
