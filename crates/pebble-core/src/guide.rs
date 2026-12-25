//! Interactive beginner guide ("How do I...") for Windows switchers.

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
            answer: "У Linux усі ваші файли лежать у «Домашній папці» (Документи, Завантаження, Зображення). Додаткові диски та флешки з'являються зліва у файловому менеджері.",
            keywords: &["диск", "c:", "d:", "файли", "папки"],
        },
        GuideTopic {
            id: "screenshot",
            question: "Як зробити скріншот?",
            answer: "Натисніть клавішу PrintScreen — відкриється зручний інструмент, де можна обрати область екрана, вікно або весь екран і одразу скопіювати знімок.",
            keywords: &["скріншот", "знімок", "екран", "printscreen"],
        },
        GuideTopic {
            id: "install-apps",
            question: "Як встановлювати програми без терміналу?",
            answer: "Відкрийте розділ «Програми» у Pebble: оберіть потрібну програму з каталогу або виберіть завантажений файл (.deb, .rpm, .AppImage, .flatpakref) кнопкою «Встановити з файлу».",
            keywords: &["програми", "встановити", "exe", "deb", "appimage"],
        },
        GuideTopic {
            id: "keyboard-layout",
            question: "Як перемикати мову клавіатури?",
            answer: "За замовчуванням у Linux часто працює Super (Win) + Пробіл. У налаштуваннях клавіатури можна перемкнути на звичні Alt + Shift або Ctrl + Shift.",
            keywords: &["мова", "розкладка", "клавіатура", "alt+shift", "українська"],
        },
        GuideTopic {
            id: "usb-for-windows",
            question: "Як підготувати флешку, щоб вона відкрилася на Windows?",
            answer: "Формат exFAT або FAT32 читається однаково добре на Linux, Windows, macOS і телевізорах. Перевіряйте підключені флешки в розділі «Захист і Пристрої».",
            keywords: &["флешка", "usb", "windows", "fat32", "exfat"],
        },
        GuideTopic {
            id: "updates-safety",
            question: "Чи безпечно оновлювати систему?",
            answer: "Так. У Pebble перед великим оновленням можна в один клік створити «Точку відновлення», щоб за потреби повернути систему назад за кілька хвилин.",
            keywords: &["оновлення", "безпека", "відновлення", "бекап"],
        },
        GuideTopic {
            id: "no-sound",
            question: "Зник звук — що робити?",
            answer: "Відкрийте розділ «Лікар і Прибирання» та натисніть «Виправити» біля пункту «Звук» — Pebble безпечно перезапустить аудіосистему без перезавантаження комп'ютера.",
            keywords: &["звук", "динаміки", "навушники", "pipewire"],
        },
        GuideTopic {
            id: "copy-paste",
            question: "Чи працюють звичні Ctrl+C та Ctrl+V?",
            answer: "Так! У всіх звичайних програмах (браузер, документи, файли) працюють ті самі Ctrl+C, Ctrl+V, Ctrl+Z і Alt+Tab, що й у Windows.",
            keywords: &["гарячі клавіші", "ctrl+c", "ctrl+v", "копіювати"],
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

    #[test]
    fn empty_query_returns_all_topics() {
        assert_eq!(search_topics("").len(), built_in_topics().len());
    }
}
