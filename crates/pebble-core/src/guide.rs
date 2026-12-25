//! Interactive beginner guide ("How do I...").

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuideTopic {
    pub id: &'static str,
    pub question: &'static str,
    pub answer: &'static str,
    pub keywords: &'static [&'static str],
}

/// Built-in plain-language tips for users transitioning from Windows to Linux.
pub fn built_in_topics() -> Vec<GuideTopic> {
    vec![
        GuideTopic {
            id: "where-is-c-drive",
            question: "Де мої диски C: та D:?",
            answer: "У Linux усі файли користувача лежать у «Домашній папці» (Документи, Завантаження, Зображення), а додаткові диски та флешки з'являються зліва у файловому менеджері.",
            keywords: &["диск", "c:", "d:", "файли", "папки"],
        },
        GuideTopic {
            id: "screenshot",
            question: "Як зробити скріншот?",
            answer: "Натисніть клавішу PrintScreen — відкриється зручний інструмент, де можна обрати область екрана, вікно або весь екран.",
            keywords: &["скріншот", "знімок", "екран", "printscreen"],
        },
        GuideTopic {
            id: "install-apps",
            question: "Як встановлювати програми без терміналу?",
            answer: "Відкрийте вкладку «Програми» у Pebble: оберіть потрібну програму з каталогу або перетягніть завантажений файл (.deb, .AppImage, .flatpakref) прямо у вікно.",
            keywords: &["програми", "встановити", "exe", "deb", "appimage"],
        },
    ]
}

/// Simple case-insensitive search across beginner guide topics.
pub fn search_topics(query: &str) -> Vec<GuideTopic> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return built_in_topics();
    }

    built_in_topics()
        .into_iter()
        .filter(|topic| {
            topic.question.to_lowercase().contains(&q)
                || topic.answer.to_lowercase().contains(&q)
                || topic.keywords.iter().any(|k| k.to_lowercase().contains(&q))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_topic_by_keyword() {
        let results = search_topics("скріншот");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "screenshot");
    }
}
