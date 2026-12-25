//! Application & game Linux compatibility checker with local curated DB,
//! live Flathub & ProtonDB online lookup, Web App URLs, and persistent history.

use crate::sys::{command_exists, home_dir, run_command};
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

    pub fn label_en(self) -> &'static str {
        match self {
            CompatVerdict::Native => "Native on Linux",
            CompatVerdict::WebApp => "Web App",
            CompatVerdict::ProtonOrWine => "Via Proton / Wine",
            CompatVerdict::Unsupported => "Not supported",
            CompatVerdict::Unknown => "Not in database",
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
    #[serde(default)]
    pub web_app_url: Option<String>,
    #[serde(default)]
    pub web_app_label: Option<String>,
}

struct CompatEntry {
    name: &'static str,
    category: &'static str,
    aliases: &'static [&'static str],
    verdict: CompatVerdict,
    summary: &'static str,
    alternatives: &'static [&'static str],
    install_hint: Option<&'static str>,
    web_app_url: Option<&'static str>,
    web_app_label: Option<&'static str>,
}

const DATABASE: &[CompatEntry] = &[
    // --- Office & Productivity ---
    CompatEntry {
        name: "Microsoft Word",
        category: "Офіс",
        aliases: &["word", "ms word", "ворд", "microsoft office", "ms office", "office", "офіс"],
        verdict: CompatVerdict::WebApp,
        summary: "Офіційної настільної версії для Linux немає, але оригінальний Microsoft Word безкоштовно працює у браузері на office.com (можна додати як окрему програму кнопкою нижче). Для роботи офлайн найкраще підходить ONLYOFFICE.",
        alternatives: &["ONLYOFFICE (найбільш схожий офлайн)", "Microsoft 365 Online (office.com)", "LibreOffice Writer", "Google Документи"],
        install_hint: Some("ONLYOFFICE можна встановити в один клік у розділі «Програми»."),
        web_app_url: Some("https://www.office.com/launch/word"),
        web_app_label: Some("Microsoft Word Online"),
    },
    CompatEntry {
        name: "Microsoft Excel",
        category: "Офіс",
        aliases: &["excel", "ms excel", "ексель", "таблиці"],
        verdict: CompatVerdict::WebApp,
        summary: "Повна вебверсія Excel доступна на office.com і може запускатися як окремий вебдодаток. Для локальних .xlsx файлів із формулами чудово підходять ONLYOFFICE та LibreOffice Calc.",
        alternatives: &["ONLYOFFICE Spreadsheets", "Microsoft 365 Online (office.com)", "LibreOffice Calc", "Google Таблиці"],
        install_hint: Some("ONLYOFFICE доступний у розділі «Програми»."),
        web_app_url: Some("https://www.office.com/launch/excel"),
        web_app_label: Some("Microsoft Excel Online"),
    },
    CompatEntry {
        name: "Microsoft PowerPoint",
        category: "Офіс",
        aliases: &["powerpoint", "ppt", "pptx", "презентації", "паверпоінт"],
        verdict: CompatVerdict::WebApp,
        summary: "Оригінальний PowerPoint працює у браузері (office.com). Для презентацій офлайн у форматі .pptx використовуйте ONLYOFFICE або LibreOffice Impress.",
        alternatives: &["ONLYOFFICE Presentations", "Microsoft 365 Online (office.com)", "Google Презентації", "Canva (у браузері)"],
        install_hint: Some("ONLYOFFICE доступний у розділі «Програми»."),
        web_app_url: Some("https://www.office.com/launch/powerpoint"),
        web_app_label: Some("Microsoft PowerPoint Online"),
    },
    CompatEntry {
        name: "Microsoft Outlook",
        category: "Офіс",
        aliases: &["outlook", "аутлук", "пошта"],
        verdict: CompatVerdict::WebApp,
        summary: "Outlook чудово працює як вебдодаток (outlook.live.com). Для настільної пошти з календарем на Linux використовуйте Thunderbird або Evolution.",
        alternatives: &["Thunderbird", "Outlook Web (у браузері)", "Evolution"],
        install_hint: None,
        web_app_url: Some("https://outlook.live.com"),
        web_app_label: Some("Outlook"),
    },
    CompatEntry {
        name: "Microsoft Teams",
        category: "Спілкування",
        aliases: &["teams", "ms teams", "тімс"],
        verdict: CompatVerdict::WebApp,
        summary: "Microsoft офіційно перевела Teams на вебверсію — вона повноцінно працює на Linux із дзвінками й демонстрацією екрана.",
        alternatives: &["teams.microsoft.com (вебдодаток)", "Teams for Linux (Flatpak)"],
        install_hint: None,
        web_app_url: Some("https://teams.microsoft.com"),
        web_app_label: Some("Microsoft Teams"),
    },
    CompatEntry {
        name: "OneDrive",
        category: "Хмара",
        aliases: &["onedrive", "ван драйв"],
        verdict: CompatVerdict::WebApp,
        summary: "Хмара OneDrive працює в браузері або підключається прямо у файловий менеджер через «Мережеві облікові записи» (GNOME Online Accounts).",
        alternatives: &["onedrive.live.com", "GNOME Online Accounts (Microsoft 365)", "Nextcloud"],
        install_hint: None,
        web_app_url: Some("https://onedrive.live.com"),
        web_app_label: Some("OneDrive"),
    },
    CompatEntry {
        name: "Notion",
        category: "Офіс",
        aliases: &["notion", "ноушн"],
        verdict: CompatVerdict::WebApp,
        summary: "Notion бездоганно працює як окремий вебдодаток. Якщо потрібні нотатки офлайн із локальними файлами — спробуйте Obsidian.",
        alternatives: &["Notion Web", "Obsidian (нативно на Linux)", "AppFlowy"],
        install_hint: None,
        web_app_url: Some("https://www.notion.so"),
        web_app_label: Some("Notion"),
    },
    CompatEntry {
        name: "Obsidian",
        category: "Офіс",
        aliases: &["obsidian", "обсідіан"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційна швидка версія для Linux (.deb, Flatpak, AppImage).",
        alternatives: &[],
        install_hint: Some("Завантажте .deb або AppImage з obsidian.md і перетягніть у вікно «Програми»."),
        web_app_url: None,
        web_app_label: None,
    },

    // --- Creative, Design, Video, Audio ---
    CompatEntry {
        name: "Adobe Photoshop",
        category: "Графіка",
        aliases: &["photoshop", "ps", "фотошоп", "adobe photoshop"],
        verdict: CompatVerdict::Unsupported,
        summary: "Adobe офіційно не випускає Photoshop для Linux. Найближча заміна з майже ідентичним інтерфейсом і підтримкою .psd — Photopea (можна додати як окрему програму кнопкою нижче), а для офлайн-роботи — GIMP або Krita.",
        alternatives: &["Photopea (інтерфейс 1-в-1 із Photoshop, відкриває .psd)", "GIMP (у каталозі Pebble)", "Krita"],
        install_hint: Some("GIMP можна встановити прямо в розділі «Програми»."),
        web_app_url: Some("https://www.photopea.com"),
        web_app_label: Some("Photopea"),
    },
    CompatEntry {
        name: "Adobe Illustrator",
        category: "Графіка",
        aliases: &["illustrator", "ілюстратор"],
        verdict: CompatVerdict::Unsupported,
        summary: "Офіційної версії для Linux немає. Для векторної графіки стандарт на Linux — Inkscape (відкриває .svg, .pdf, .ai), а для UI-дизайну — Figma.",
        alternatives: &["Inkscape (нативно на Linux)", "Figma (вебдодаток)", "Penpot"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Adobe Premiere Pro",
        category: "Відео",
        aliases: &["premiere", "premiere pro", "прем'єр", "премєр", "монтаж"],
        verdict: CompatVerdict::Unsupported,
        summary: "Adobe Premiere не підтримує Linux. Для професійного монтажу є офіційна версія DaVinci Resolve, а для швидкого домашнього/YouTube-монтажу — Kdenlive або Shotcut.",
        alternatives: &["DaVinci Resolve (професійний, є версія для Linux)", "Kdenlive (зручний і безкоштовний)", "Shotcut"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Adobe After Effects",
        category: "Відео",
        aliases: &["after effects", "афтер ефектс"],
        verdict: CompatVerdict::Unsupported,
        summary: "After Effects не працює на Linux. Для моушн-графіки та VFX використовують DaVinci Resolve (Fusion), Blender або Friction.",
        alternatives: &["DaVinci Resolve Fusion", "Blender (VFX та 3D)", "Friction"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Adobe Lightroom",
        category: "Фото",
        aliases: &["lightroom", "лайтрум", "raw"],
        verdict: CompatVerdict::Unsupported,
        summary: "Lightroom немає на Linux, проте Darktable і RawTherapee повністю замінюють його для обробки RAW-фотографій.",
        alternatives: &["Darktable (найближчий аналог Lightroom)", "RawTherapee", "digiKam"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "DaVinci Resolve",
        category: "Відео",
        aliases: &["davinci", "resolve", "давінчі"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційна версія для Linux! Безкоштовна версія на Linux не декодує H.264/AAC (краще працювати з ProRes/DNxHD або версією Studio).",
        alternatives: &["Kdenlive (відкриває всі кодеки з коробки)"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Figma",
        category: "Дизайн",
        aliases: &["figma", "фігма"],
        verdict: CompatVerdict::WebApp,
        summary: "Figma ідеально працює на Linux як вебдодаток — так само швидко, як на Windows/macOS.",
        alternatives: &["figma.com", "Penpot (open-source аналог)"],
        install_hint: None,
        web_app_url: Some("https://www.figma.com"),
        web_app_label: Some("Figma"),
    },
    CompatEntry {
        name: "Canva",
        category: "Дизайн",
        aliases: &["canva", "канва"],
        verdict: CompatVerdict::WebApp,
        summary: "Canva повністю працює в браузері або як окремий вебдодаток на Linux.",
        alternatives: &["canva.com"],
        install_hint: None,
        web_app_url: Some("https://www.canva.com"),
        web_app_label: Some("Canva"),
    },
    CompatEntry {
        name: "Blender",
        category: "3D",
        aliases: &["blender", "блендер"],
        verdict: CompatVerdict::Native,
        summary: "Blender нативно підтримує Linux і часто рендерить на Linux навіть швидше, ніж на Windows.",
        alternatives: &[],
        install_hint: Some("Доступний у Flatpak, Snap і на blender.org."),
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "FL Studio",
        category: "Аудіо",
        aliases: &["fl studio", "фл студіо", "fruity loops"],
        verdict: CompatVerdict::ProtonOrWine,
        summary: "Офіційної збірки для Linux немає, але FL Studio добре запускається через Wine / Bottles. З нативних DAW на Linux є Bitwig Studio, REAPER і LMMS.",
        alternatives: &["REAPER (нативно на Linux)", "Bitwig Studio (нативно)", "LMMS / Ardour"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Paint.NET",
        category: "Графіка",
        aliases: &["paint.net", "paint", "пейнт"],
        verdict: CompatVerdict::Unsupported,
        summary: "Paint.NET працює лише на Windows, але на Linux є його прямий клон — Pinta, з майже ідентичним інтерфейсом.",
        alternatives: &["Pinta (прямий аналог Paint.NET)", "Drawing", "GIMP"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },

    // --- CAD & Engineering ---
    CompatEntry {
        name: "AutoCAD",
        category: "Інженерія",
        aliases: &["autocad", "автокад", "dwg", "cad"],
        verdict: CompatVerdict::Unsupported,
        summary: "Повна настільна версія AutoCAD не підтримує Linux. Проте є офіційна вебверсія AutoCAD Web у браузері, а для локального креслення — FreeCAD, LibreCAD і BricsCAD.",
        alternatives: &["AutoCAD Web (офіційна вебверсія)", "FreeCAD (3D та креслення)", "LibreCAD (2D .dxf)", "BricsCAD (нативний DWG CAD)"],
        install_hint: None,
        web_app_url: Some("https://web.autocad.com"),
        web_app_label: Some("AutoCAD Web"),
    },
    CompatEntry {
        name: "SolidWorks",
        category: "Інженерія",
        aliases: &["solidworks", "солідворкс"],
        verdict: CompatVerdict::Unsupported,
        summary: "SolidWorks працює лише на Windows. Як альтернативу на Linux використовують Onshape (у браузері — створений авторами SolidWorks) або FreeCAD.",
        alternatives: &["Onshape (у браузері, дуже близький до SolidWorks)", "FreeCAD (нативно)"],
        install_hint: None,
        web_app_url: Some("https://cad.onshape.com"),
        web_app_label: Some("Onshape CAD"),
    },

    // --- Browsers, Messengers, Media ---
    CompatEntry {
        name: "Google Chrome",
        category: "Інтернет",
        aliases: &["chrome", "google chrome", "хром"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційна версія Google Chrome для Linux (.deb / .rpm) із синхронізацією закладок та паролів.",
        alternatives: &["Firefox (у каталозі Pebble)", "Chromium", "Brave"],
        install_hint: Some("Завантажте .deb із google.com/chrome і перетягніть у вікно «Програми»."),
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Telegram",
        category: "Спілкування",
        aliases: &["telegram", "телеграм", "тг"],
        verdict: CompatVerdict::Native,
        summary: "Офіційний настільний клієнт Telegram працює на Linux так само, як на Windows.",
        alternatives: &[],
        install_hint: Some("Встановіть в один клік у розділі «Програми»."),
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Discord",
        category: "Спілкування",
        aliases: &["discord", "діскорд"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційний клієнт Discord для Linux із голосом, відео та демонстрацією екрана.",
        alternatives: &["Vesktop (покращена демонстрація екрана зі звуком на Wayland)"],
        install_hint: Some("Встановіть у розділі «Програми»."),
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Viber",
        category: "Спілкування",
        aliases: &["viber", "вайбер"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційний клієнт Viber для Linux (.deb / .rpm / AppImage / Flatpak).",
        alternatives: &[],
        install_hint: Some("Завантажте .deb або AppImage з viber.com і перетягніть у Pebble."),
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "WhatsApp",
        category: "Спілкування",
        aliases: &["whatsapp", "вотсап", "ватсап"],
        verdict: CompatVerdict::WebApp,
        summary: "Офіційного нативного додатка для Linux немає, але WhatsApp Web ідеально працює як окремий вебдодаток.",
        alternatives: &["WhatsApp Web", "ZapZap (Flatpak)"],
        install_hint: None,
        web_app_url: Some("https://web.whatsapp.com"),
        web_app_label: Some("WhatsApp"),
    },
    CompatEntry {
        name: "Zoom",
        category: "Спілкування",
        aliases: &["zoom", "зум"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційний клієнт Zoom для Linux (.deb, .rpm, Flatpak), а також вебверсія.",
        alternatives: &[],
        install_hint: Some("Завантажте пакет із zoom.us/download і відкрийте в Pebble."),
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Spotify",
        category: "Медіа",
        aliases: &["spotify", "спотіфай", "музика"],
        verdict: CompatVerdict::Native,
        summary: "Є офіційний клієнт Spotify для Linux (Flatpak / Snap / APT) і вебплеєр.",
        alternatives: &["open.spotify.com"],
        install_hint: None,
        web_app_url: Some("https://open.spotify.com"),
        web_app_label: Some("Spotify Web"),
    },
    CompatEntry {
        name: "OBS Studio",
        category: "Медіа",
        aliases: &["obs", "obs studio", "обс", "стрім"],
        verdict: CompatVerdict::Native,
        summary: "OBS Studio має повну офіційну підтримку Linux (включно з Wayland і PipeWire).",
        alternatives: &[],
        install_hint: Some("Встановіть у розділі «Програми»."),
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "VLC",
        category: "Медіа",
        aliases: &["vlc", "плеєр", "відео"],
        verdict: CompatVerdict::Native,
        summary: "VLC працює на Linux нативно й відкриває практично будь-які відео та аудіофайли.",
        alternatives: &["MPV", "Celluloid"],
        install_hint: Some("Встановіть у розділі «Програми»."),
        web_app_url: None,
        web_app_label: None,
    },

    // --- Everyday Windows Utilities ---
    CompatEntry {
        name: "WinRAR",
        category: "Утиліти",
        aliases: &["winrar", "вінрар", "7zip", "7-zip", "архіватор"],
        verdict: CompatVerdict::Unsupported,
        summary: "WinRAR не потрібен на Linux: система вже вміє відкривати архіви з коробки (правою кнопкою → «Розпакувати»). Для .rar та .7z достатньо вбудованого менеджера архівів або PeaZip.",
        alternatives: &["Вбудований менеджер архівів Linux", "PeaZip (схожий на WinRAR/7-Zip)"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Notepad++",
        category: "Утиліти",
        aliases: &["notepad++", "блокнот", "нотепад"],
        verdict: CompatVerdict::Unsupported,
        summary: "Notepad++ написаний під Windows API, але на Linux є його майже точний аналог Notepadqq, а також Kate і VS Code.",
        alternatives: &["Notepadqq (інтерфейс як у Notepad++)", "Kate", "Visual Studio Code"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Total Commander",
        category: "Утиліти",
        aliases: &["total commander", "тотал командер", "файловий менеджер"],
        verdict: CompatVerdict::Unsupported,
        summary: "На Linux є Double Commander — майже 1-в-1 двопанельний аналог Total Commander із тими самими гарячими клавішами (F5, F6, F7, F8).",
        alternatives: &["Double Commander (найближчий аналог)", "Krusader"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "uTorrent / BitTorrent",
        category: "Утиліти",
        aliases: &["utorrent", "bittorrent", "торент", "торрент", "qbittorrent"],
        verdict: CompatVerdict::Native,
        summary: "Замість перевантаженого рекламою uTorrent на Linux стандартом є безкоштовний qBittorrent або легкий Transmission.",
        alternatives: &["qBittorrent (без реклами, нативно)", "Transmission", "Fragments"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Visual Studio Code",
        category: "Розробка",
        aliases: &["vscode", "vs code", "visual studio code", "код"],
        verdict: CompatVerdict::Native,
        summary: "VS Code офіційно підтримує Linux (.deb, .rpm, Snap, Flatpak) з усіма розширеннями.",
        alternatives: &["VSCodium", "Zed"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "CCleaner",
        category: "Утиліти",
        aliases: &["ccleaner", "сіклінер", "очисник"],
        verdict: CompatVerdict::Unsupported,
        summary: "CCleaner призначений для реєстру Windows і не потрібен у Linux. Безпечне очищення кешу та смітника вже вбудоване прямо в Pebble!",
        alternatives: &["Pebble → «Лікар і Прибирання» (вже у вас є)", "BleachBit"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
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
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Counter-Strike 2 (CS2)",
        category: "Ігри",
        aliases: &["cs2", "csgo", "counter-strike", "кс2", "кс"],
        verdict: CompatVerdict::Native,
        summary: "Counter-Strike 2 має офіційну нативну версію для Linux у Steam (Vulkan).",
        alternatives: &[],
        install_hint: Some("Встановіть Steam у розділі «Програми» та завантажте CS2."),
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Dota 2",
        category: "Ігри",
        aliases: &["dota", "dota 2", "дота", "дота 2"],
        verdict: CompatVerdict::Native,
        summary: "Dota 2 має повну офіційну нативну версію для Linux у Steam.",
        alternatives: &[],
        install_hint: Some("Встановіть через Steam."),
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Minecraft",
        category: "Ігри",
        aliases: &["minecraft", "майнкрафт"],
        verdict: CompatVerdict::Native,
        summary: "Minecraft Java Edition працює на Linux нативно (і часто дає вищий FPS, ніж на Windows). Рекомендуємо офіційний лаунчер або Prism Launcher.",
        alternatives: &["Prism Launcher (найзручніший для модів)"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "GTA V",
        category: "Ігри",
        aliases: &["gta", "gta 5", "gta v", "гта", "гта 5"],
        verdict: CompatVerdict::ProtonOrWine,
        summary: "Сюжетний режим GTA V чудово працює через Steam Proton. Увага: GTA Online заблокована на Linux через античіт BattlEye.",
        alternatives: &[],
        install_hint: Some("Запускайте через Steam із увімкненим Proton."),
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "The Witcher 3 / Cyberpunk 2077",
        category: "Ігри",
        aliases: &["witcher", "відьмак", "cyberpunk", "кіберпанк", "elden ring", "baldurs gate"],
        verdict: CompatVerdict::ProtonOrWine,
        summary: "Ці ігри мають рейтинг Platinum/Gold у ProtonDB і чудово працюють на Linux через Steam Proton або Heroic Launcher (GOG).",
        alternatives: &[],
        install_hint: Some("Увімкніть Steam Play (Proton) у налаштуваннях Steam."),
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Valorant",
        category: "Ігри",
        aliases: &["valorant", "валорант"],
        verdict: CompatVerdict::Unsupported,
        summary: "Valorant не працює на Linux через античіт Riot Vanguard, який вимагає доступ до ядра Windows.",
        alternatives: &["Counter-Strike 2 (нативно на Linux)", "Overwatch 2 (через Proton)"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "League of Legends",
        category: "Ігри",
        aliases: &["lol", "league of legends", "ліга легенд", "лол"],
        verdict: CompatVerdict::Unsupported,
        summary: "League of Legends не працює на Linux після додавання античіту Riot Vanguard.",
        alternatives: &["Dota 2 (нативно на Linux)"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "Fortnite",
        category: "Ігри",
        aliases: &["fortnite", "фортнайт"],
        verdict: CompatVerdict::Unsupported,
        summary: "Epic Games не дозволяє запуск Fortnite локально на Linux через Easy Anti-Cheat. Проте в нього можна грати через хмарний геймінг (Xbox Cloud Gaming / GeForce NOW) прямо у браузері.",
        alternatives: &["GeForce NOW / Xbox Cloud Gaming (у браузері)"],
        install_hint: None,
        web_app_url: Some("https://www.xbox.com/play"),
        web_app_label: Some("Xbox Cloud Gaming"),
    },
    CompatEntry {
        name: "Roblox",
        category: "Ігри",
        aliases: &["roblox", "роблокс"],
        verdict: CompatVerdict::ProtonOrWine,
        summary: "Офіційного Windows-клієнта на Wine заблоковано, але на Linux можна грати через Sober (запускає Android-версію Roblox нативно з високим FPS).",
        alternatives: &["Sober (Flatpak — найкращий спосіб для Linux)"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
    CompatEntry {
        name: "1С:Підприємство / BAS",
        category: "Бізнес",
        aliases: &["1c", "1с", "bas", "бухгалтерія", "medoc", "медок"],
        verdict: CompatVerdict::WebApp,
        summary: "Для сучасних версій 1С/BAS існує вебклієнт у браузері та нативний клієнт для Linux. Хмарна версія працює у будь-якому браузері.",
        alternatives: &["Вебклієнт у браузері", "Odoo / Dilovod (хмарні альтернативи)"],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
    },
];

/// Popular quick-check suggestions shown as chips on the Compatibility page.
pub const QUICK_SUGGESTIONS: &[&str] = &[
    "Word",
    "Photoshop",
    "WhatsApp",
    "AutoCAD",
    "Valorant",
    "CS2",
    "Notion",
];

/// Fast local check against the curated database.
pub fn check_compatibility(raw_query: &str) -> CompatResult {
    if let Some(local) = find_local_entry(raw_query) {
        return local;
    }
    unknown_fallback(raw_query.trim())
}

/// Full compatibility check: local curated database first, then live lookup
/// on Flathub (native Linux apps) and Steam + ProtonDB (Windows games via Proton).
pub fn check_compatibility_online(raw_query: &str) -> CompatResult {
    let clean = raw_query.trim();
    if let Some(local) = find_local_entry(clean) {
        return local;
    }

    if !command_exists("curl") {
        return unknown_fallback(clean);
    }

    // 1. Check Flathub for a native Linux Flatpak application
    if let Some(flathub_res) = query_flathub(clean) {
        return flathub_res;
    }

    // 2. Check Steam + ProtonDB for game compatibility rating
    if let Some(proton_res) = query_protondb(clean) {
        return proton_res;
    }

    unknown_fallback(clean)
}

fn find_local_entry(raw_query: &str) -> Option<CompatResult> {
    let clean = raw_query.trim();
    let q = clean.to_lowercase();

    if let Some(entry) = DATABASE
        .iter()
        .find(|e| e.name.to_lowercase() == q || e.aliases.iter().any(|a| a.to_lowercase() == q))
    {
        return Some(entry_to_result(clean, entry));
    }

    DATABASE
        .iter()
        .find(|e| {
            e.name.to_lowercase().contains(&q)
                || q.contains(&e.name.to_lowercase())
                || e.aliases
                    .iter()
                    .any(|a| a.to_lowercase().contains(&q) || (a.len() >= 3 && q.contains(a)))
        })
        .map(|entry| entry_to_result(clean, entry))
}

fn query_flathub(query: &str) -> Option<CompatResult> {
    let payload = serde_json::json!({ "query": query }).to_string();
    let out = run_command(
        "curl",
        &[
            "-fsSL",
            "--max-time",
            "6",
            "-X",
            "POST",
            "-H",
            "Content-Type: application/json",
            "-d",
            &payload,
            "https://flathub.org/api/v2/search",
        ],
    )
    .ok()?;

    parse_flathub_response(query, &out)
}

pub(crate) fn parse_flathub_response(query: &str, json: &str) -> Option<CompatResult> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let hits = v.get("hits")?.as_array()?;
    let q_low = query.to_lowercase();

    let best = hits.iter().find(|hit| {
        let name = hit
            .get("name")
            .and_then(|n| n.as_str())
            .unwrap_or_default()
            .to_lowercase();
        name == q_low || name.contains(&q_low) || q_low.contains(&name)
    })?;

    let name = best.get("name")?.as_str()?.to_string();
    let app_id = best.get("app_id").and_then(|s| s.as_str()).unwrap_or("");
    let summary = best
        .get("summary")
        .and_then(|s| s.as_str())
        .unwrap_or("Знайдено нативний застосунок у Flathub");

    Some(CompatResult {
        query: query.to_string(),
        matched_name: name.clone(),
        category: "Flathub".into(),
        verdict: CompatVerdict::Native,
        summary: format!(
            "Знайдено на Flathub! {summary}. Ця програма має офіційний або спільнотний пакунок Flatpak для Linux."
        ),
        alternatives: vec![format!("Сторінка Flathub: https://flathub.org/apps/{app_id}")],
        install_hint: (!app_id.is_empty()).then(|| format!("Команда: flatpak install flathub {app_id}")),
        web_app_url: None,
        web_app_label: None,
    })
}

fn query_protondb(query: &str) -> Option<CompatResult> {
    let encoded = url_encode(query);
    let steam_url = format!(
        "https://store.steampowered.com/api/storesearch/?term={encoded}&l=english&cc=US"
    );
    let steam_json = run_command("curl", &["-fsSL", "--max-time", "6", &steam_url]).ok()?;
    let (appid, game_name) = parse_steam_search(&steam_json)?;

    let proton_url = format!("https://www.protondb.com/api/v1/reports/summaries/{appid}.json");
    let proton_json = run_command("curl", &["-fsSL", "--max-time", "6", &proton_url]).ok()?;
    parse_protondb_summary(query, &game_name, appid, &proton_json)
}

pub(crate) fn parse_steam_search(json: &str) -> Option<(u64, String)> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let first = v.get("items")?.as_array()?.first()?;
    let id = first.get("id")?.as_u64()?;
    let name = first.get("name")?.as_str()?.to_string();
    Some((id, name))
}

pub(crate) fn parse_protondb_summary(
    query: &str,
    game_name: &str,
    appid: u64,
    json: &str,
) -> Option<CompatResult> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let tier = v.get("tier")?.as_str()?.to_lowercase();

    let (verdict, tier_label, desc) = match tier.as_str() {
        "native" => (
            CompatVerdict::Native,
            "Native",
            "Гра має нативну версію для Linux у Steam.",
        ),
        "platinum" => (
            CompatVerdict::ProtonOrWine,
            "Platinum",
            "Рейтинг ProtonDB: Platinum — працює ідеально з коробки через Steam Proton без додаткових налаштувань.",
        ),
        "gold" => (
            CompatVerdict::ProtonOrWine,
            "Gold",
            "Рейтинг ProtonDB: Gold — працює чудово через Steam Proton (інколи потрібні мінімальні налаштування).",
        ),
        "silver" => (
            CompatVerdict::ProtonOrWine,
            "Silver",
            "Рейтинг ProtonDB: Silver — запускається через Proton, можливі дрібні нюанси.",
        ),
        "bronze" => (
            CompatVerdict::ProtonOrWine,
            "Bronze",
            "Рейтинг ProtonDB: Bronze — запускається, але може працювати нестабільно.",
        ),
        "borked" => (
            CompatVerdict::Unsupported,
            "Borked",
            "Рейтинг ProtonDB: Borked — наразі гра не запускається на Linux (часто через античіт).",
        ),
        _ => return None,
    };

    Some(CompatResult {
        query: query.to_string(),
        matched_name: game_name.to_string(),
        category: format!("Ігри · ProtonDB ({tier_label})"),
        verdict,
        summary: desc.to_string(),
        alternatives: vec![format!("Деталі на ProtonDB: https://www.protondb.com/app/{appid}")],
        install_hint: Some("Увімкніть Steam Play (Proton) у налаштуваннях Steam.".into()),
        web_app_url: None,
        web_app_label: None,
    })
}

fn url_encode(input: &str) -> String {
    let mut out = String::new();
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(b as char),
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn unknown_fallback(clean: &str) -> CompatResult {
    CompatResult {
        query: clean.to_string(),
        matched_name: clean.to_string(),
        category: "Інше".into(),
        verdict: CompatVerdict::Unknown,
        summary: format!(
            "Програму «{clean}» не знайдено ні в локальній базі, ні на Flathub/ProtonDB. Порада: перевірте, чи є у неї вебверсія в браузері, або знайдіть Linux-аналог на alternativeto.net."
        ),
        alternatives: vec![
            "Пошук аналогів: alternativeto.net".into(),
            "Сумісність ігор: protondb.com".into(),
        ],
        install_hint: None,
        web_app_url: None,
        web_app_label: None,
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
        web_app_url: entry.web_app_url.map(ToString::to_string),
        web_app_label: entry.web_app_label.map(ToString::to_string),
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
    fn matches_cyrillic_and_latin_with_webapp_urls() {
        let word = check_compatibility("ворд");
        assert_eq!(word.matched_name, "Microsoft Word");
        assert_eq!(word.verdict, CompatVerdict::WebApp);
        assert!(word.web_app_url.as_deref().unwrap().contains("office.com"));

        let ps = check_compatibility("Фотошоп");
        assert_eq!(ps.matched_name, "Adobe Photoshop");
        assert_eq!(ps.verdict, CompatVerdict::Unsupported);
        assert_eq!(ps.web_app_url.as_deref(), Some("https://www.photopea.com"));
    }

    #[test]
    fn parses_flathub_and_protondb_json() {
        let fh = r#"{"hits":[{"name":"Krita","app_id":"org.kde.krita","summary":"Digital Painting"}]}"#;
        let res = parse_flathub_response("Krita", fh).unwrap();
        assert_eq!(res.verdict, CompatVerdict::Native);
        assert_eq!(res.matched_name, "Krita");

        let pb = r#"{"tier":"platinum","score":0.95}"#;
        let game = parse_protondb_summary("Hades", "Hades", 1145360, pb).unwrap();
        assert_eq!(game.verdict, CompatVerdict::ProtonOrWine);
        assert!(game.summary.contains("Platinum"));
    }
}
