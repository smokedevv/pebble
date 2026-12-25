//! Application & game Linux compatibility checker with persistent local history.

use crate::sys::home_dir;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompatVerdict {
    Native,
    WebApp,
    ProtonOrWine,
    Unsupported,
    Unknown,
}

impl CompatVerdict {
    pub fn label(self) -> &'static str {
        match self {
            CompatVerdict::Native => "Є на Linux",
            CompatVerdict::WebApp => "У браузері",
            CompatVerdict::ProtonOrWine => "Через Proton / Wine",
            CompatVerdict::Unsupported => "Не працює на Linux",
            CompatVerdict::Unknown => "Немає в базі",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatResult {
    pub query: String,
    pub matched_name: String,
    pub category: String,
    pub verdict: CompatVerdict,
    pub summary: String,
    pub alternatives: Vec<String>,
    pub install_hint: Option<String>,
}

struct CompatEntry {
    name: &'static str,
    category: &'static str,
    aliases: &'static [&'static str],
    verdict: CompatVerdict,
    summary: &'static str,
    alternatives: &'static [&'static str],
    install_hint: Option<&'static str>,
}

const DATABASE: &[CompatEntry] = &[
    // --- Office & Productivity ---
    CompatEntry {
        name: "Microsoft Word",
        category: "Офіс",
        aliases: &["word", "ms word", "ворд", "microsoft office", "ms office", "office", "офіс"],
        verdict: CompatVerdict::WebApp,
        summary: "Офіційної настільної версії для Linux немає, але оригінальний Microsoft Word безкоштовно працює у браузері на office.com. Для роботи офлайн найкраще підходить ONLYOFFICE — інтерфейс майже 1-в-1.",
        alternatives: &["ONLYOFFICE (найбільш схожий офлайн)", "Microsoft 365 Online (office.com)", "LibreOffice Writer", "Google Документи"],
        install_hint: Some("ONLYOFFICE можна встановити в один клік у розділі «Програми»."),
    },
    CompatEntry {
        name: "Microsoft Excel",
        category: "Офіс",
        aliases: &["excel", "ms excel", "ексель", "таблиці"],
        verdict: CompatVerdict::WebApp,
        summary: "Повна вебверсія Excel доступна на office.com. Для локальних .xlsx файлів із формулами чудово підходять ONLYOFFICE та LibreOffice Calc.",
        alternatives: &["ONLYOFFICE Spreadsheets", "Microsoft 365 Online (office.com)", "LibreOffice Calc", "Google Таблиці"],
        install_hint: Some("ONLYOFFICE доступний у розділі «Програми»."),
    },
    CompatEntry {
        name: "Microsoft PowerPoint",
        category: "Офіс",
        aliases: &["powerpoint", "ppt", "pptx", "презентації", "паверпоінт"],
        verdict: CompatVerdict::WebApp,
        summary: "Оригінальний PowerPoint працює у браузері (office.com). Для презентацій офлайн у форматі .pptx використовуйте ONLYOFFICE або LibreOffice Impress.",
        alternatives: &["ONLYOFFICE Presentations", "Microsoft 365 Online (office.com)", "Google Презентації", "Canva (у браузері)"],
        install_hint: Some("ONLYOFFICE доступний у розділі «Програми»."),
    },
    CompatEntry {
        name: "Microsoft Outlook",
        category: "Офіс",
        aliases: &["outlook", "аутлук", "пошта"],
        verdict: CompatVerdict::WebApp,
        summary: "Outlook чудово працює у браузері (outlook.live.com). Для настільної пошти з календарем на Linux використовуйте Thunderbird або Evolution.",
        alternatives: &["Thunderbird", "Outlook Web (у браузері)", "Evolution"],
        install_hint: None,
    },
    CompatEntry {
        name: "Microsoft Teams",
        category: "Спілкування",
        aliases: &["teams", "ms teams", "тімс"],
        verdict: CompatVerdict::WebApp,
        summary: "Microsoft офіційно перевела Teams на вебверсію — вона повноцінно працює у Chrome/Edge/Firefox із дзвінками й демонстрацією екрана, а також через клієнт Teams for Linux (Flatpak).",
        alternatives: &["teams.microsoft.com (у браузері)", "Teams for Linux (Flatpak)"],
        install_hint: None,
    },
    CompatEntry {
        name: "OneDrive",
        category: "Хмара",
        aliases: &["onedrive", "ван драйв"],
        verdict: CompatVerdict::WebApp,
        summary: "Офіційного клієнта Microsoft для Linux немає, але хмара працює в браузері, а також підключається прямо у файловий менеджер через «Мережеві облікові записи» (GNOME Online Accounts).",
        alternatives: &["onedrive.live.com (у браузері)", "GNOME Online Accounts (Microsoft 365)", "Nextcloud"],
        install_hint: None,
    },
    CompatEntry {
        name: "Notion",
        category: "Офіс",
        aliases: &["notion", "ноушн"],
        verdict: CompatVerdict::WebApp,
        summary: "Notion працює бездоганно в браузері (можна закріпити як веб-додаток). Якщо потрібні нотатки офлайн із локальними файлами — спробуйте Obsidian.",
        alternatives: &["Notion Web (у браузері)", "Obsidian (нативно на Linux)", "AppFlowy"],
        install_hint: None,
    },
    CompatEntry {
        name: "Obsidian",
        category: "Офіс",
        aliases: &["obsidian", "обсідіан"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційна швидка версія для Linux (.deb, Flatpak, AppImage).",
        alternatives: &[],
        install_hint: Some("Завантажте .deb або AppImage з obsidian.md і встановіть через Pebble."),
    },

    // --- Creative, Design, Video, Audio ---
    CompatEntry {
        name: "Adobe Photoshop",
        category: "Графіка",
        aliases: &["photoshop", "ps", "фотошоп", "adobe photoshop"],
        verdict: CompatVerdict::Unsupported,
        summary: "Adobe офіційно не випускає Photoshop для Linux, а нові версії Creative Cloud нестабільно працюють через Wine. Але є дуже сильні аналоги, зокрема Photopea у браузері (інтерфейс майже 1-в-1 із Photoshop і відкриває .psd).",
        alternatives: &["Photopea (у браузері, відкриває .psd, інтерфейс як Photoshop)", "GIMP (у каталозі Pebble)", "Krita (для малювання та ретуші)"],
        install_hint: Some("GIMP можна встановити прямо в розділі «Програми»."),
    },
    CompatEntry {
        name: "Adobe Illustrator",
        category: "Графіка",
        aliases: &["illustrator", "ілюстратор", "ai"],
        verdict: CompatVerdict::Unsupported,
        summary: "Офіційної версії для Linux немає. Для векторної графіки стандарт на Linux — Inkscape (відкриває .svg, .pdf, .ai), а для UI-дизайну — Figma у браузері.",
        alternatives: &["Inkscape (нативно на Linux)", "Figma (у браузері)", "Penpot"],
        install_hint: None,
    },
    CompatEntry {
        name: "Adobe Premiere Pro",
        category: "Відео",
        aliases: &["premiere", "premiere pro", "прем'єр", "премєр", "монтаж"],
        verdict: CompatVerdict::Unsupported,
        summary: "Adobe Premiere не підтримує Linux. Для професійного монтажу є офіційна версія DaVinci Resolve, а для швидкого домашнього/YouTube-монтажу — Kdenlive або Shotcut.",
        alternatives: &["DaVinci Resolve (професійний, є версія для Linux)", "Kdenlive (дуже зручний і безкоштовний)", "Shotcut"],
        install_hint: None,
    },
    CompatEntry {
        name: "Adobe After Effects",
        category: "Відео",
        aliases: &["after effects", "ae", "афтер ефектс"],
        verdict: CompatVerdict::Unsupported,
        summary: "After Effects не працює на Linux. Для моушн-графіки та VFX використовують DaVinci Resolve (Fusion), Blender або Natron.",
        alternatives: &["DaVinci Resolve Fusion", "Blender (VFX та 3D)", "Friction / Glaxnimate"],
        install_hint: None,
    },
    CompatEntry {
        name: "Adobe Lightroom",
        category: "Фото",
        aliases: &["lightroom", "лайтрум", "raw"],
        verdict: CompatVerdict::Unsupported,
        summary: "Lightroom немає на Linux, проте Darktable і RawTherapee повністю замінюють його для обробки RAW-фотографій.",
        alternatives: &["Darktable (найближчий аналог Lightroom)", "RawTherapee", "digiKam"],
        install_hint: None,
    },
    CompatEntry {
        name: "DaVinci Resolve",
        category: "Відео",
        aliases: &["davinci", "resolve", "давінчі"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційна версія для Linux! Зверніть увагу: безкоштовна версія на Linux не декодує H.264/AAC (краще працювати з ProRes/DNxHD або версією Studio).",
        alternatives: &["Kdenlive (відкриває всі кодеки з коробки)"],
        install_hint: None,
    },
    CompatEntry {
        name: "Figma",
        category: "Дизайн",
        aliases: &["figma", "фігма"],
        verdict: CompatVerdict::WebApp,
        summary: "Figma ідеально працює в браузері (так само швидко, як на Windows/macOS). Є також неофіційний клієнт figma-linux.",
        alternatives: &["figma.com (у браузері)", "Penpot (open-source аналог)"],
        install_hint: None,
    },
    CompatEntry {
        name: "Canva",
        category: "Дизайн",
        aliases: &["canva", "канва"],
        verdict: CompatVerdict::WebApp,
        summary: "Canva повністю працює в будь-якому браузері на Linux.",
        alternatives: &["canva.com"],
        install_hint: None,
    },
    CompatEntry {
        name: "Blender",
        category: "3D",
        aliases: &["blender", "блендер"],
        verdict: CompatVerdict::Native,
        summary: "Blender нативно підтримує Linux і часто рендерить на Linux навіть швидше, ніж на Windows.",
        alternatives: &[],
        install_hint: Some("Доступний у Flatpak, Snap і на blender.org."),
    },
    CompatEntry {
        name: "FL Studio",
        category: "Аудіо",
        aliases: &["fl studio", "фл студіо", "fruity loops"],
        verdict: CompatVerdict::ProtonOrWine,
        summary: "Офіційної збірки для Linux немає, але FL Studio добре запускається через Wine / Bottles. З нативних DAW на Linux є Bitwig Studio, REAPER і LMMS.",
        alternatives: &["REAPER (нативно на Linux)", "Bitwig Studio (нативно)", "LMMS / Ardour"],
        install_hint: None,
    },
    CompatEntry {
        name: "Paint.NET",
        category: "Графіка",
        aliases: &["paint.net", "paint", "пейнт"],
        verdict: CompatVerdict::Unsupported,
        summary: "Paint.NET працює лише на Windows, але на Linux є його прямий клон — Pinta, з майже ідентичним інтерфейсом.",
        alternatives: &["Pinta (прямий аналог Paint.NET)", "Drawing", "GIMP"],
        install_hint: None,
    },

    // --- CAD & Engineering ---
    CompatEntry {
        name: "AutoCAD",
        category: "Інженерія",
        aliases: &["autocad", "автокад", "dwg", "cad"],
        verdict: CompatVerdict::Unsupported,
        summary: "Повна настільна версія AutoCAD не підтримує Linux. Є офіційна вебверсія AutoCAD Web у браузері, а для локального креслення — FreeCAD, LibreCAD і BricsCAD (платний, нативний для Linux).",
        alternatives: &["AutoCAD Web (у браузері)", "FreeCAD (3D та креслення)", "LibreCAD (2D .dxf)", "BricsCAD (нативний DWG CAD)"],
        install_hint: None,
    },
    CompatEntry {
        name: "SolidWorks",
        category: "Інженерія",
        aliases: &["solidworks", "солідворкс"],
        verdict: CompatVerdict::Unsupported,
        summary: "SolidWorks працює лише на Windows. Як альтернативу на Linux використовують Onshape (у браузері — створений авторами SolidWorks) або FreeCAD.",
        alternatives: &["Onshape (у браузері, дуже близький до SolidWorks)", "FreeCAD (нативно)"],
        install_hint: None,
    },

    // --- Browsers, Messengers, Media ---
    CompatEntry {
        name: "Google Chrome",
        category: "Інтернет",
        aliases: &["chrome", "google chrome", "хром"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційна версія Google Chrome для Linux (.deb / .rpm) із синхронізацією закладок та паролів.",
        alternatives: &["Firefox (у каталозі Pebble)", "Chromium", "Brave"],
        install_hint: Some("Завантажте .deb із google.com/chrome і встановіть через Pebble."),
    },
    CompatEntry {
        name: "Telegram",
        category: "Спілкування",
        aliases: &["telegram", "телеграм", "тг"],
        verdict: CompatVerdict::Native,
        summary: "Офіційний настільний клієнт Telegram працює на Linux так само, як на Windows.",
        alternatives: &[],
        install_hint: Some("Встановіть в один клік у розділі «Програми»."),
    },
    CompatEntry {
        name: "Discord",
        category: "Спілкування",
        aliases: &["discord", "діскорд"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційний клієнт Discord для Linux із голосом, відео та демонстрацією екрана.",
        alternatives: &["Vesktop (покращена демонстрація екрана зі звуком на Wayland)"],
        install_hint: Some("Встановіть у розділі «Програми»."),
    },
    CompatEntry {
        name: "Viber",
        category: "Спілкування",
        aliases: &["viber", "вайбер"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційний клієнт Viber для Linux (.deb / .rpm / AppImage / Flatpak).",
        alternatives: &[],
        install_hint: Some("Завантажте .deb або AppImage з viber.com і встановіть через Pebble."),
    },
    CompatEntry {
        name: "WhatsApp",
        category: "Спілкування",
        aliases: &["whatsapp", "вотсап", "ватсап"],
        verdict: CompatVerdict::WebApp,
        summary: "Офіційного нативного додатка для Linux немає, але web.whatsapp.com працює ідеально у браузері (можна закріпити як окремий додаток).",
        alternatives: &["web.whatsapp.com (у браузері)", "ZapZap (обгортка у Flatpak)"],
        install_hint: None,
    },
    CompatEntry {
        name: "Zoom",
        category: "Спілкування",
        aliases: &["zoom", "зум"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційний клієнт Zoom для Linux (.deb, .rpm, Flatpak), а також вебверсія.",
        alternatives: &[],
        install_hint: Some("Завантажте пакет із zoom.us/download і відкрийте в Pebble."),
    },
    CompatEntry {
        name: "Spotify",
        category: "Медіа",
        aliases: &["spotify", "спотіфай", "музика"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційний клієнт Spotify для Linux (Flatpak / Snap / APT) і вебплеєр.",
        alternatives: &["open.spotify.com"],
        install_hint: None,
    },
    CompatEntry {
        name: "OBS Studio",
        category: "Медіа",
        aliases: &["obs", "obs studio", "обс", "стрім"],
        verdict: CompatVerdict::Native,
        summary: "OBS Studio має повну офіційну підтримку Linux (включно з Wayland і PipeWire).",
        alternatives: &[],
        install_hint: Some("Встановіть у розділі «Програми»."),
    },
    CompatEntry {
        name: "VLC",
        category: "Медіа",
        aliases: &["vlc", "плеєр", "відео"],
        verdict: CompatVerdict::Native,
        summary: "VLC працює на Linux нативно й відкриває практично будь-які відео та аудіофайли.",
        alternatives: &["MPV", "Celluloid"],
        install_hint: Some("Встановіть у розділі «Програми»."),
    },

    // --- Everyday Windows Utilities ---
    CompatEntry {
        name: "WinRAR",
        category: "Утиліти",
        aliases: &["winrar", "вінрар", "7zip", "7-zip", "архіватор"],
        verdict: CompatVerdict::Unsupported,
        summary: "WinRAR не потрібен на Linux: система вже вміє відкривати архіви з коробки (правою кнопкою → «Розпакувати»). Для .rar та .7z достатньо вбудованого File Roller або PeaZip.",
        alternatives: &["Вбудований менеджер архівів Linux", "PeaZip (схожий на WinRAR/7-Zip)"],
        install_hint: None,
    },
    CompatEntry {
        name: "Notepad++",
        category: "Утиліти",
        aliases: &["notepad++", "блокнот", "нотепад"],
        verdict: CompatVerdict::Unsupported,
        summary: "Notepad++ написаний під Windows API, але на Linux є його майже точний аналог Notepadqq, а також Kate і VS Code.",
        alternatives: &["Notepadqq (інтерфейс як у Notepad++)", "Kate", "Visual Studio Code"],
        install_hint: None,
    },
    CompatEntry {
        name: "Total Commander",
        category: "Утиліти",
        aliases: &["total commander", "тотал командер", "файловий менеджер"],
        verdict: CompatVerdict::Unsupported,
        summary: "На Linux є Double Commander — майже 1-в-1 двопанельний аналог Total Commander із тими самими гарячими клавішами (F5, F6, F7, F8).",
        alternatives: &["Double Commander (найближчий аналог)", "Krusader"],
        install_hint: None,
    },
    CompatEntry {
        name: "uTorrent / BitTorrent",
        category: "Утиліти",
        aliases: &["utorrent", "bittorrent", "торент", "торрент", "qbittorrent"],
        verdict: CompatVerdict::Native,
        summary: "Замість перевантаженого рекламою uTorrent на Linux (і Windows) стандартом є безкоштовний qBittorrent або легкий Transmission.",
        alternatives: &["qBittorrent (без реклами, нативно)", "Transmission", "Fragments"],
        install_hint: None,
    },
    CompatEntry {
        name: "Visual Studio Code",
        category: "Розробка",
        aliases: &["vscode", "vs code", "visual studio code", "код"],
        verdict: CompatVerdict::Native,
        summary: "VS Code офіційно підтримує Linux (.deb, .rpm, Snap, Flatpak) з усіма розширеннями.",
        alternatives: &["VSCodium", "Zed"],
        install_hint: None,
    },
    CompatEntry {
        name: "CCleaner",
        category: "Утиліти",
        aliases: &["ccleaner", "сіклінер", "очисник"],
        verdict: CompatVerdict::Unsupported,
        summary: "CCleaner призначений для реєстру Windows і не потрібен у Linux. Безпечне очищення кешу та смітника вже вбудоване прямо в Pebble!",
        alternatives: &["Pebble → «Лікар і Прибирання» (вже у вас є)", "BleachBit"],
        install_hint: None,
    },

    // --- Games ---
    CompatEntry {
        name: "Steam",
        category: "Ігри",
        aliases: &["steam", "стім"],
        verdict: CompatVerdict::Native,
        summary: "Steam працює на Linux нативно, а вбудований Proton дозволяє запускати більшість Windows-ігор в один клік.",
        alternatives: &["Heroic Games Launcher (для Epic Games та GOG)", "Lutris"],
        install_hint: Some("Встановіть у розділі «Програми»."),
    },
    CompatEntry {
        name: "Counter-Strike 2 (CS2)",
        category: "Ігри",
        aliases: &["cs2", "csgo", "counter-strike", "кс2", "кс"],
        verdict: CompatVerdict::Native,
        summary: "Counter-Strike 2 має офіційну нативну версію для Linux у Steam (Vulkan).",
        alternatives: &[],
        install_hint: Some("Встановіть Steam у розділі «Програми» та завантажте CS2."),
    },
    CompatEntry {
        name: "Dota 2",
        category: "Ігри",
        aliases: &["dota", "dota 2", "дота", "дота 2"],
        verdict: CompatVerdict::Native,
        summary: "Dota 2 має повну офіційну нативну версію для Linux у Steam.",
        alternatives: &[],
        install_hint: Some("Встановіть через Steam."),
    },
    CompatEntry {
        name: "Minecraft",
        category: "Ігри",
        aliases: &["minecraft", "майнкрафт"],
        verdict: CompatVerdict::Native,
        summary: "Minecraft Java Edition працює на Linux нативно (і часто дає вищий FPS, ніж на Windows). Рекомендуємо офіційний лаунчер або Prism Launcher.",
        alternatives: &["Prism Launcher (найзручніший для модів)"],
        install_hint: None,
    },
    CompatEntry {
        name: "GTA V",
        category: "Ігри",
        aliases: &["gta", "gta 5", "gta v", "гта", "гта 5"],
        verdict: CompatVerdict::ProtonOrWine,
        summary: "Сюжетний режим GTA V чудово працює через Steam Proton. Увага: GTA Online зараз заблокована на Linux через античіт BattlEye.",
        alternatives: &[],
        install_hint: Some("Запускайте через Steam із увімкненим Proton."),
    },
    CompatEntry {
        name: "The Witcher 3 / Cyberpunk 2077",
        category: "Ігри",
        aliases: &["witcher", "відьмак", "cyberpunk", "кіберпанк", "elden ring", "baldurs gate"],
        verdict: CompatVerdict::ProtonOrWine,
        summary: "Ці ігри мають рейтинг Platinum/Gold у ProtonDB і чудово працюють на Linux через Steam Proton або Heroic Launcher (GOG).",
        alternatives: &[],
        install_hint: Some("Увімкніть Steam Play (Proton) у налаштуваннях Steam."),
    },
    CompatEntry {
        name: "Valorant",
        category: "Ігри",
        aliases: &["valorant", "валорант"],
        verdict: CompatVerdict::Unsupported,
        summary: "Valorant не працює на Linux через античіт Riot Vanguard, який вимагає доступ до ядра Windows.",
        alternatives: &["Counter-Strike 2 (нативно на Linux)", "Overwatch 2 (через Proton)", "Apex Legends"],
        install_hint: None,
    },
    CompatEntry {
        name: "League of Legends",
        category: "Ігри",
        aliases: &["lol", "league of legends", "ліга легенд", "лол"],
        verdict: CompatVerdict::Unsupported,
        summary: "League of Legends не працює на Linux після додавання античіту Riot Vanguard.",
        alternatives: &["Dota 2 (нативно на Linux)"],
        install_hint: None,
    },
    CompatEntry {
        name: "Fortnite",
        category: "Ігри",
        aliases: &["fortnite", "фортнайт"],
        verdict: CompatVerdict::Unsupported,
        summary: "Epic Games не дозволяє запуск Fortnite локально на Linux через Easy Anti-Cheat. Проте в нього можна грати через хмарний геймінг (Xbox Cloud Gaming / GeForce NOW) прямо у браузері.",
        alternatives: &["GeForce NOW / Xbox Cloud Gaming (у браузері)"],
        install_hint: None,
    },
    CompatEntry {
        name: "Roblox",
        category: "Ігри",
        aliases: &["roblox", "роблокс"],
        verdict: CompatVerdict::ProtonOrWine,
        summary: "Офіційного Windows-клієнта на Wine заблоковано, але на Linux можна грати через Sober (запускає Android-версію Roblox нативно з високим FPS).",
        alternatives: &["Sober (Flatpak — найкращий спосіб для Linux)"],
        install_hint: None,
    },
    CompatEntry {
        name: "1С:Підприємство / BAS",
        category: "Бізнес",
        aliases: &["1c", "1с", "bas", "бухгалтерія", "medoc", "медок"],
        verdict: CompatVerdict::WebApp,
        summary: "Для сучасних версій 1С/BAS існує вебклієнт у браузері та нативний клієнт для Linux. Якщо використовуєте хмарну версію — вона працює у будь-якому браузері.",
        alternatives: &["Вебклієнт у браузері", "Odoo / Dilovod (хмарні альтернативи)"],
        install_hint: None,
    },
];

/// Popular quick-check suggestions shown as chips on the Compatibility page.
pub const QUICK_SUGGESTIONS: &[&str] = &[
    "Word / Excel",
    "Photoshop",
    "AutoCAD",
    "Valorant",
    "CS2",
    "Notion",
    "WinRAR",
];

/// Check compatibility of an app or game name against the curated Linux database.
pub fn check_compatibility(raw_query: &str) -> CompatResult {
    let clean = raw_query.trim();
    let q = clean.to_lowercase();

    // 1. Exact alias or name match first
    if let Some(entry) = DATABASE.iter().find(|e| {
        e.name.to_lowercase() == q || e.aliases.iter().any(|a| a.to_lowercase() == q)
    }) {
        return entry_to_result(clean, entry);
    }

    // 2. Partial substring match on name or aliases
    if let Some(entry) = DATABASE.iter().find(|e| {
        e.name.to_lowercase().contains(&q)
            || q.contains(&e.name.to_lowercase())
            || e.aliases
                .iter()
                .any(|a| a.to_lowercase().contains(&q) || (a.len() >= 3 && q.contains(a)))
    }) {
        return entry_to_result(clean, entry);
    }

    CompatResult {
        query: clean.to_string(),
        matched_name: clean.to_string(),
        category: "Інше".into(),
        verdict: CompatVerdict::Unknown,
        summary: format!(
            "Програми «{clean}» ще немає в локальній базі Pebble. Порада: 1) перевірте, чи є у неї вебверсія в браузері; 2) для ігор подивіться рейтинг на protondb.com; 3) для програм — пошукайте Linux-аналог на alternativeto.net."
        ),
        alternatives: vec![
            "Пошук аналогів: alternativeto.net".into(),
            "Сумісність ігор: protondb.com".into(),
        ],
        install_hint: None,
    }
}

fn entry_to_result(query: &str, entry: &CompatEntry) -> CompatResult {
    CompatResult {
        query: query.to_string(),
        matched_name: entry.name.to_string(),
        category: entry.category.to_string(),
        verdict: entry.verdict,
        summary: entry.summary.to_string(),
        alternatives: entry.alternatives.iter().map(|s| (*s).to_string()).collect(),
        install_hint: entry.install_hint.map(ToString::to_string),
    }
}

fn history_file_path() -> Option<PathBuf> {
    home_dir().map(|h| h.join(".local/share/Pebble/compat_history.json"))
}

/// Load persisted check history (most recent first).
pub fn load_history() -> Vec<CompatResult> {
    let Some(path) = history_file_path() else {
        return Vec::new();
    };
    let Ok(data) = fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&data).unwrap_or_default()
}

/// Save a checked app at the top of persistent history (deduplicated, max 30 entries).
pub fn record_history(result: &CompatResult) -> Vec<CompatResult> {
    let mut history = load_history();
    let key = result.matched_name.to_lowercase();
    history.retain(|item| item.matched_name.to_lowercase() != key);
    history.insert(0, result.clone());
    history.truncate(30);
    save_history(&history);
    history
}

/// Remove a single item from history by matched name.
pub fn remove_history_item(matched_name: &str) -> Vec<CompatResult> {
    let mut history = load_history();
    let key = matched_name.to_lowercase();
    history.retain(|item| item.matched_name.to_lowercase() != key);
    save_history(&history);
    history
}

/// Clear all saved compatibility check history.
pub fn clear_history() {
    save_history(&[]);
}

fn save_history(history: &[CompatResult]) {
    let Some(path) = history_file_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(history) {
        let _ = fs::write(path, json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_cyrillic_and_latin_queries() {
        let word = check_compatibility("ворд");
        assert_eq!(word.matched_name, "Microsoft Word");
        assert_eq!(word.verdict, CompatVerdict::WebApp);

        let ps = check_compatibility("Фотошоп");
        assert_eq!(ps.matched_name, "Adobe Photoshop");
        assert_eq!(ps.verdict, CompatVerdict::Unsupported);
        assert!(ps.alternatives.iter().any(|a| a.contains("Photopea")));

        let cs = check_compatibility("кс2");
        assert_eq!(cs.verdict, CompatVerdict::Native);
    }

    #[test]
    fn unknown_app_returns_helpful_fallback() {
        let res = check_compatibility("SuperRareApp999");
        assert_eq!(res.verdict, CompatVerdict::Unknown);
        assert!(res.summary.contains("SuperRareApp999"));
    }
}
