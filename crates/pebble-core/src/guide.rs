//! Expanded beginner knowledge base ("How do I...") for Windows switchers.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct GuideTopic {
    pub id: &'static str,
    pub category: &'static str,
    pub question: &'static str,
    pub answer: &'static str,
    pub keywords: &'static [&'static str],
}

/// Available guide categories in display order.
pub const GUIDE_CATEGORIES: &[&str] = &[
    "Усі",
    "Основи",
    "Програми та ігри",
    "Файли і флешки",
    "Звук і мережа",
    "Клавіатура",
    "Безпека й оновлення",
];

/// Built-in plain-language tips for users transitioning from Windows to Linux.
pub fn built_in_topics() -> Vec<GuideTopic> {
    vec![
        // Основи
        GuideTopic {
            id: "where-is-c-drive",
            category: "Основи",
            question: "Де мої диски C: та D:?",
            answer: "У Linux немає букв дисків. Усі особисті файли лежать у «Домашній папці» (Документи, Завантаження, Зображення), а додаткові диски та флешки з'являються зліва у файловому менеджері.",
            keywords: &["диск", "c:", "d:", "файли", "папки", "провідник"],
        },
        GuideTopic {
            id: "screenshot",
            category: "Основи",
            question: "Як зробити скріншот або записати відео з екрана?",
            answer: "Натисніть клавішу PrintScreen — відкриється вбудоване меню, де можна вибрати область, вікно, весь екран або перемкнути на запис відео.",
            keywords: &["скріншот", "знімок", "екран", "відео", "printscreen"],
        },
        GuideTopic {
            id: "frozen-app",
            category: "Основи",
            question: "Програма зависла — як її закрити (аналог Ctrl+Alt+Del)?",
            answer: "Натисніть Super (Win) і введіть «Системний монітор» (System Monitor). Знайдіть завислу програму у списку процесів, натисніть праву кнопку миші та оберіть «Завершити».",
            keywords: &["зависла", "диспетчер", "завдань", "ctrl+alt+del", "закрити"],
        },
        GuideTopic {
            id: "sleep-shutdown",
            category: "Основи",
            question: "Як швидко заблокувати екран або перевести ПК у сон?",
            answer: "Блокування екрана — Super (Win) + L. Меню вимкнення, перезавантаження та сну знаходиться у верхньому правому куті екрана.",
            keywords: &["сон", "вимкнути", "заблокувати", "win+l", "екран"],
        },
        GuideTopic {
            id: "dark-theme",
            category: "Основи",
            question: "Як увімкнути темну тему для всієї системи?",
            answer: "Відкрийте системні «Налаштування» → «Зовнішній вигляд» (Appearance) і оберіть «Темний стиль». Більшість програм, включно з Pebble, одразу підлаштуються.",
            keywords: &["темна", "світла", "тема", "вигляд", "нічний режим"],
        },
        // Програми та ігри
        GuideTopic {
            id: "install-apps",
            category: "Програми та ігри",
            question: "Як встановлювати програми без терміналу?",
            answer: "Відкрийте розділ «Програми» у Pebble: оберіть програму з каталогу або натисніть «Обрати файл…» для завантажених .deb, .rpm, .AppImage чи .flatpakref.",
            keywords: &["програми", "встановити", "exe", "deb", "appimage", "flatpak"],
        },
        GuideTopic {
            id: "what-is-appimage",
            category: "Програми та ігри",
            question: "Що таке .AppImage і чому він не відкривається подвійним кліком?",
            answer: "AppImage — це портативна програма в одному файлі. Linux з міркувань безпеки не дає запускати завантажені файли одразу. У Pebble просто відкрийте його через «Встановити з файлу» — ми самі дамо права і додамо ярлик у меню.",
            keywords: &["appimage", "портативна", "запуск", "права"],
        },
        GuideTopic {
            id: "office-word-excel",
            category: "Програми та ігри",
            question: "У чому відкривати файли Word (.docx) та Excel (.xlsx)?",
            answer: "Найкраща сумісність із документами Microsoft Office у ONLYOFFICE (є в каталозі Pebble) та LibreOffice. Також завжди працюють Google Документи й Office Online у браузері.",
            keywords: &["word", "excel", "docx", "xlsx", "офіс", "onlyoffice", "libreoffice"],
        },
        GuideTopic {
            id: "games-steam",
            category: "Програми та ігри",
            question: "Чи можна грати в ігри для Windows на Linux?",
            answer: "Так! Установіть Steam, відкрийте Налаштування Steam → Сумісність → увімкніть Steam Play (Proton) для всіх ігор. Тисячі Windows-ігор запускаються в один клік.",
            keywords: &["ігри", "steam", "proton", "windows", "геймінг"],
        },
        GuideTopic {
            id: "uninstall-apps",
            category: "Програми та ігри",
            question: "Як повністю видалити непотрібну програму?",
            answer: "У розділі «Програми» біля встановлених програм є кнопка видалення, або відкрийте системний «Центр програм» → вкладка «Встановлено».",
            keywords: &["видалити", "програму", "деінсталяція"],
        },
        // Файли і флешки
        GuideTopic {
            id: "usb-for-windows",
            category: "Файли і флешки",
            question: "Як підготувати флешку, щоб вона відкрилася на Windows і телевізорі?",
            answer: "Обирайте файлову систему exFAT (підтримує файли понад 4 ГБ) або FAT32 (працює навіть на старих телевізорах). Форматувати можна через стандартну програму «Диски» (Disks).",
            keywords: &["флешка", "usb", "windows", "fat32", "exfat", "форматування"],
        },
        GuideTopic {
            id: "safe-eject-usb",
            category: "Файли і флешки",
            question: "Чи потрібно «безпечно виймати» флешку?",
            answer: "Так, обов'язково натискайте значок виймання (⏏) біля флешки у файловому менеджері перед тим, як витягнути її — це гарантує, що всі файли точно дописалися.",
            keywords: &["вийняти", "флешка", "безпечно", "usb"],
        },
        GuideTopic {
            id: "hidden-files",
            category: "Файли і флешки",
            question: "Як показати або приховати приховані файли?",
            answer: "У файловому менеджері натисніть Ctrl + H. У Linux прихованими вважаються всі файли та папки, назва яких починається з крапки (наприклад, .config).",
            keywords: &["приховані", "файли", "ctrl+h", "крапка"],
        },
        GuideTopic {
            id: "archives-rar-zip",
            category: "Файли і флешки",
            question: "Як відкривати архіви .zip, .rar та .7z?",
            answer: "Натисніть праву кнопку миші по архіву й оберіть «Розпакувати». Якщо .rar не відкривається, достатньо встановити безкоштовний пакунок unrar або 7zip.",
            keywords: &["архів", "zip", "rar", "7z", "розпакувати"],
        },
        GuideTopic {
            id: "phone-files",
            category: "Файли і флешки",
            question: "Як швидко перекинути фото з телефону на ПК без кабелю?",
            answer: "Установіть LocalSend (є у каталозі Pebble) на ПК і на телефон (Android або iPhone) — файли передаються напряму по домашньому Wi-Fi за секунди.",
            keywords: &["телефон", "android", "iphone", "фото", "wifi", "localsend", "airdrop"],
        },
        // Звук і мережа
        GuideTopic {
            id: "no-sound",
            category: "Звук і мережа",
            question: "Зник звук або не чути навушники — що робити?",
            answer: "1) Перевірте обраний пристрій виводу у верхньому правому меню. 2) Відкрийте «Лікар і Прибирання» у Pebble та натисніть «Виправити» біля пункту «Звук» — це перезапустить аудіосервер без перезавантаження ПК.",
            keywords: &["звук", "динаміки", "навушники", "pipewire", "мікрофон"],
        },
        GuideTopic {
            id: "bluetooth-headphones",
            category: "Звук і мережа",
            question: "Погана якість звуку в Bluetooth-навушниках — чому?",
            answer: "Якщо увімкнено мікрофон навушників, Bluetooth переходить у режим гарнітури (HFP) з нижчою якістю. У Налаштуваннях звуку змініть профіль навушників на «Висока якість відтворення (A2DP)».",
            keywords: &["bluetooth", "навушники", "якість", "a2dp", "мікрофон"],
        },
        GuideTopic {
            id: "wifi-dropped",
            category: "Звук і мережа",
            question: "Відпав Wi-Fi після виходу зі сну",
            answer: "У розділі «Лікар і Прибирання» натисніть «Виправити» біля «Інтернет і Wi-Fi» — Pebble перезапустить мережеву службу за пару секунд.",
            keywords: &["wifi", "інтернет", "мережа", "сон", "підключення"],
        },
        // Клавіатура
        GuideTopic {
            id: "keyboard-layout",
            category: "Клавіатура",
            question: "Як перемикати мову клавіатури (Alt+Shift / Super+Пробіл)?",
            answer: "За замовчуванням у GNOME мова перемикається через Super (Win) + Пробіл. Якщо звикли до Alt + Shift, це легко змінити в «Налаштування» → «Клавіатура» → «Комбінації клавіш» або через GNOME Tweaks.",
            keywords: &["мова", "розкладка", "клавіатура", "alt+shift", "українська"],
        },
        GuideTopic {
            id: "copy-paste",
            category: "Клавіатура",
            question: "Чи працюють звичні Ctrl+C, Ctrl+V та Alt+Tab?",
            answer: "Так! У всіх звичайних програмах (браузер, документи, файли) працюють ті самі Ctrl+C, Ctrl+V, Ctrl+Z, Ctrl+A та Alt+Tab, що й у Windows. Лише в терміналі використовується Ctrl+Shift+C / Ctrl+Shift+V.",
            keywords: &["гарячі клавіші", "ctrl+c", "ctrl+v", "alt+tab", "копіювати"],
        },
        GuideTopic {
            id: "emoji-picker",
            category: "Клавіатура",
            question: "Як вставляти емодзі (аналог Win + крапка)?",
            answer: "У більшості програм Linux працює комбінація Ctrl + . (крапка) або Ctrl + ; (крапка з комою) — відкриється панель емодзі.",
            keywords: &["емодзі", "смайли", "win+.", "клавіатура"],
        },
        // Безпека й оновлення
        GuideTopic {
            id: "antivirus-needed",
            category: "Безпека й оновлення",
            question: "Чи потрібен антивірус на Linux?",
            answer: "Для звичайного користування окремий антивірус зазвичай не потрібен: програми ставляться з перевірених репозиторіїв, а без пароля адміністратора система не дає змінювати системні файли. Просто тримайте увімкненим брандмауер у розділі «Захист і Пристрої».",
            keywords: &["антивірус", "віруси", "безпека", "захист", "фаєрвол"],
        },
        GuideTopic {
            id: "updates-safety",
            category: "Безпека й оновлення",
            question: "Чи безпечно оновлювати систему і чи треба перезавантажувати ПК?",
            answer: "Більшість оновлень у Linux встановлюються у фоні без перезавантаження. Перезапуск потрібен лише після оновлення ядра. Перед великими змінами створіть точку відновлення в Pebble — тоді завжди можна відкотитись назад.",
            keywords: &["оновлення", "безпека", "відновлення", "бекап", "перезавантаження"],
        },
        GuideTopic {
            id: "sudo-password",
            category: "Безпека й оновлення",
            question: "Чому система інколи просить мій пароль при встановленні програм?",
            answer: "Це механізм захисту (як UAC у Windows, коли екран темніє). Введення пароля підтверджує, що саме ви дозволяєте змінити системні файли або встановити програму.",
            keywords: &["пароль", "адміністратор", "pkexec", "sudo", "uac"],
        },
    ]
}

/// Filter topics by category ("Усі" matches all) and search query.
pub fn search_topics_in_category(category: &str, query: &str) -> Vec<GuideTopic> {
    let q = query.trim().to_lowercase();
    built_in_topics()
        .into_iter()
        .filter(|topic| category == "Усі" || category.is_empty() || topic.category == category)
        .filter(|topic| {
            q.is_empty()
                || topic.question.to_lowercase().contains(&q)
                || topic.answer.to_lowercase().contains(&q)
                || topic.category.to_lowercase().contains(&q)
                || topic.keywords.iter().any(|k| k.to_lowercase().contains(&q))
        })
        .collect()
}

/// Simple case-insensitive search across all beginner guide topics.
pub fn search_topics(query: &str) -> Vec<GuideTopic> {
    search_topics_in_category("Усі", query)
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
    fn filters_by_category() {
        let results = search_topics_in_category("Клавіатура", "");
        assert!(results.len() >= 3);
        assert!(results.iter().all(|t| t.category == "Клавіатура"));
    }

    #[test]
    fn has_expanded_knowledge_base() {
        assert!(built_in_topics().len() >= 20);
    }
}
