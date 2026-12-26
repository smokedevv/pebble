//! Distro- and desktop-adaptive beginner knowledge base, including practical
//! Microsoft Office transition guides.

use crate::sys::{detect_distro_profile, DesktopFamily, DistroFamily, DistroProfile};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct GuideTopic {
    pub id: String,
    pub category: String,
    pub question: String,
    pub answer: String,
    pub keywords: Vec<String>,
}

/// Available guide categories in display order.
pub const GUIDE_CATEGORIES: &[&str] = &[
    "Усі",
    "Як у Windows",
    "Офіс і документи",
    "Основи",
    "Програми та ігри",
    "Файли і флешки",
    "Звук і мережа",
    "Клавіатура",
    "Безпека й оновлення",
];

fn topic(
    id: &str,
    category: &str,
    question: &str,
    answer: impl Into<String>,
    keywords: &[&str],
) -> GuideTopic {
    GuideTopic {
        id: id.into(),
        category: category.into(),
        question: question.into(),
        answer: answer.into(),
        keywords: keywords.iter().map(|s| (*s).to_string()).collect(),
    }
}

/// Build the full knowledge base adapted to the currently running Linux distro & DE.
pub fn built_in_topics() -> Vec<GuideTopic> {
    let profile = detect_distro_profile();
    topics_for_profile(&profile)
}

/// Build topics tailored to a specific distro/desktop profile (also unit-testable).
pub fn topics_for_profile(profile: &DistroProfile) -> Vec<GuideTopic> {
    let distro = &profile.pretty_name;
    let store = profile.family.app_store_name();
    let pkg_fmt = profile.family.package_format_hint();

    let task_manager_tip = match profile.desktop {
        DesktopFamily::Kde => {
            "Натисніть Ctrl + Esc — одразу відкриється «Системний монітор» KDE. Оберіть завислу програму та натисніть «Завершити»."
        }
        DesktopFamily::Cinnamon => {
            "Відкрийте Меню → «Системний монітор» (або натисніть Ctrl + Alt + Esc, щоб клікнути по завислому вікну і примусово його закрити)."
        }
        DesktopFamily::Xfce => {
            "Відкрийте Меню програм → «Диспетчер завдань» (Task Manager), оберіть завислий процес і завершіть його."
        }
        DesktopFamily::Gnome | DesktopFamily::Other => {
            "Натисніть клавішу Super (Win) і введіть «Системний монітор» (System Monitor). Оберіть завислу програму у списку процесів і натисніть «Завершити»."
        }
    };

    let screenshot_tip = match profile.desktop {
        DesktopFamily::Kde => {
            "Натисніть PrintScreen — відкриється Spectacle. Там можна зняти область, вікно, весь екран або записати відео."
        }
        DesktopFamily::Cinnamon => {
            "Натисніть PrintScreen для знімка всього екрана, Alt + PrintScreen для поточного вікна або Shift + PrintScreen для виділеної області."
        }
        DesktopFamily::Xfce => {
            "Натисніть PrintScreen — відкриється утиліта «Знімок екрана» (xfce4-screenshooter) з вибором області або вікна."
        }
        DesktopFamily::Gnome | DesktopFamily::Other => {
            "Натисніть PrintScreen — відкриється вбудована панель GNOME, де можна обрати область, вікно, весь екран або перемкнути на запис відео."
        }
    };

    let dark_theme_tip = match profile.desktop {
        DesktopFamily::Kde => {
            "Відкрийте «Параметри системи» → «Кольори та теми» → оберіть «Breeze Dark». Усі програми включно з Pebble одразу перейдуть у темний режим."
        }
        DesktopFamily::Cinnamon => {
            "Відкрийте «Системні параметри» → «Теми» і перемкніть режим на темний."
        }
        DesktopFamily::Xfce => {
            "Відкрийте «Налаштування» → «Зовнішній вигляд» і виберіть темний стиль інтерфейсу (наприклад, Adwaita-dark)."
        }
        DesktopFamily::Gnome | DesktopFamily::Other => {
            "Відкрийте «Налаштування» → «Зовнішній вигляд» (Appearance) і оберіть «Темний стиль». Більшість програм включно з Pebble підлаштуються автоматично."
        }
    };

    let keyboard_tip = match profile.desktop {
        DesktopFamily::Kde => {
            "У KDE Plasma відкрийте «Параметри системи» → «Клавіатура» → «Розкладки» → «Перемикання розкладки». Там у два кліки можна поставити звичні Alt + Shift або Ctrl + Shift."
        }
        DesktopFamily::Cinnamon => {
            "У Cinnamon відкрийте «Параметри системи» → «Клавіатура» → вкладка «Розкладки» → кнопка «Параметри…» → «Перемикання на іншу розкладку» → оберіть Alt + Shift."
        }
        DesktopFamily::Gnome | DesktopFamily::Other => {
            "У GNOME за замовчуванням працює Super (Win) + Пробіл. Якщо звикли до Alt + Shift, це легко налаштувати в «Налаштування» → «Клавіатура» або через утиліту «Налаштування GNOME» (GNOME Tweaks)."
        }
        DesktopFamily::Xfce => {
            "У XFCE відкрийте «Налаштування» → «Клавіатура» → «Розкладка» і задайте зручну комбінацію (наприклад, Alt + Shift)."
        }
    };

    let install_tip = format!(
        "У {distro} найпростіше ставити програми через розділ «Програми» у Pebble або {store}. Якщо ви завантажили файл із сайту ({pkg_fmt}, .AppImage або .flatpakref) — просто оберіть його через «Встановити з файлу» в Pebble."
    );

    let fonts_tip = match profile.family {
        DistroFamily::Ubuntu | DistroFamily::Mint | DistroFamily::Debian => {
            "Щоб документи Word відкривалися точно як на Windows і текст не «плив», встановіть безкоштовні сумісні шрифти (Liberation / Carlito) або класичні шрифти Microsoft через пакет ttf-mscorefonts-installer. У ONLYOFFICE більшість сумісних шрифтів уже вбудовано."
        }
        DistroFamily::Fedora | DistroFamily::OpenSuse => {
            "Щоб верстка .docx не з'їжджала, переконайтесь, що встановлені шрифти Liberation та Google Carlito (метричний аналог Calibri) — у Fedora вони зазвичай уже є, а ONLYOFFICE підбирає їх автоматично."
        }
        DistroFamily::Arch | DistroFamily::Other => {
            "Для точної сумісності верстки Word встановіть шрифти ttf-liberation і ttf-carlito (метричні аналоги Times New Roman, Arial та Calibri) — документи виглядатимуть так само, як у Windows."
        }
    };

    let update_tip = match profile.family {
        DistroFamily::Ubuntu | DistroFamily::Mint | DistroFamily::Debian => {
            "У вашій системі оновлення проходять через APT, Snap та Flatpak. У Pebble кнопка «Оновити систему» на Головній оновлює все одразу. Перезавантаження потрібне лише після оновлення ядра."
        }
        DistroFamily::Fedora => {
            "У Fedora оновлення встановлюються безпечно через DNF і Flatpak (іноді із перезавантаженням для стабільності). Перед великим оновленням можете зробити точку відновлення в Pebble."
        }
        DistroFamily::Arch => {
            "У дистрибутивах на базі Arch оновлення виходять часто. Перед великим оновленням обов'язково створюйте точку відновлення у розділі «Відновлення і Бекап», щоб завжди мати страховку."
        }
        DistroFamily::OpenSuse | DistroFamily::Other => {
            "Більшість оновлень встановлюються у фоні без перезавантаження. Перед великими змінами створіть точку відновлення в Pebble — тоді завжди можна повернутися назад."
        }
    };

    let win_taskbar_tip = match profile.desktop {
        DesktopFamily::Gnome | DesktopFamily::Other => {
            "У GNOME (Ubuntu / Fedora) за 2 хвилини можна зробити точну панель завдань унизу і меню «Пуск» як у Windows 10/11:\n\n1. Встановіть «Менеджер розширень» (Extension Manager) із Центру програм або Flatpak (`com.mattjakeman.ExtensionManager`).\n2. У вкладці «Огляд» знайдіть і увімкніть **Dash to Panel** — верхня й ліва панелі об'єднаються в одну знайому панель завдань унизу (як у Windows 10/11, із годинником і треєм справа).\n3. Там само встановіть **ArcMenu** — додасть кнопку «Пуск» із пошуком, закріпленими програмами та кнопкою живлення.\n4. У налаштуваннях Dash to Panel можна вирівняти іконки по центру (як у Windows 11) або зліва (як у Windows 10)."
        }
        DesktopFamily::Kde => {
            "KDE Plasma вже виглядає дуже схоже на Windows 10! Щоб наблизити ще більше:\n\n• Клікніть правою кнопкою по нижній панелі → «Увійти в режим редагування» — можна відцентрувати іконки як у Windows 11 або змінити висоту панелі.\n• Клікніть правою кнопкою по кнопці меню зліва → «Показати альтернативи» — можна обрати стиль меню «Пуск» із плитками або класичним списком.\n• У «Параметри системи → Теми» є готові теми оформлення, включно з темами в стилі Windows 10/11."
        }
        DesktopFamily::Cinnamon => {
            "У Linux Mint (Cinnamon) інтерфейс уже максимально близький до класичної Windows 7/10: кнопка меню зліва внизу, список вікон на панелі, трей і годинник справа.\n\nПорада: клікніть правою кнопкою по панелі → «Налаштування панелі», щоб увімкнути групування іконок як у Windows 10/11 або збільшити розмір значків."
        }
        DesktopFamily::Xfce => {
            "У XFCE відкрийте «Налаштування → Панель»: перемістіть панель униз екрана, додайте «Меню Whisker» (зручний пошук як у Пуск) та «Кнопки вікон» із групуванням."
        }
    };

    let win_desktop_tip = match profile.desktop {
        DesktopFamily::Gnome | DesktopFamily::Other => {
            "• Кнопки вікон (згорнути / розгорнути / закрити): у «Налаштування GNOME» (GNOME Tweaks) → «Заголовки вікон» увімкніть кнопки «Згорнути» і «Розгорнути» та розташування «Праворуч» (в Ubuntu вони вже справа).\n• Значки на робочому столі: в Ubuntu розширення Desktop Icons NG (DING) уже працює з коробки — просто перетягніть файли на стіл. У чистій Fedora встановіть розширення «Desktop Icons NG (DING)» через Extension Manager.\n• Подвійний клік у файловому менеджері ввімкнено за замовчуванням."
        }
        DesktopFamily::Kde => {
            "• У KDE кнопки вікон уже справа, як у Windows.\n• Якщо папки відкриваються одним кліком замість подвійного: відкрийте «Параметри системи → Загальна поведінка → Клацання файлів або тек» → оберіть «Вибирати їх» (тоді відкриття стане подвійним кліком, як у Windows!).\n• Файли й ярлики на робочому столі працюють одразу з коробки."
        }
        DesktopFamily::Cinnamon | DesktopFamily::Xfce => {
            "Кнопки вікон (згорнути / розгорнути / закрити), подвійний клік по папках та ярлики на робочому столі у вашому середовищі вже працюють так само, як у Windows."
        }
    };

    vec![
        // --- Як у Windows (Для тих, хто звикає після Windows) ---
        topic(
            "win-taskbar-start",
            "Як у Windows",
            "Як зробити панель завдань унизу і меню «Пуск» як у Windows 10 / 11?",
            win_taskbar_tip,
            &["windows", "віндовс", "пуск", "панель завдань", "taskbar", "dash to panel", "arcmenu", "схоже"],
        ),
        topic(
            "win-buttons-desktop",
            "Як у Windows",
            "Як налаштувати кнопки вікон, ярлики на робочому столі й подвійний клік як у Windows?",
            win_desktop_tip,
            &["windows", "віндовс", "робочий стіл", "ярлики", "кнопки вікон", "подвійний клік", "згорнути"],
        ),
        topic(
            "win-shortcuts-map",
            "Як у Windows",
            "Шпаргалка гарячих клавіш: як у Windows → як у Linux",
            "Більшість комбінацій працюють так само або дуже схоже:\n\n• Копіювати / Вставити / Вирізати: Ctrl+C / Ctrl+V / Ctrl+X (однаково)\n• Закрити вікно: Alt + F4 (однаково)\n• Перемикання вікон: Alt + Tab (однаково)\n• Заблокувати екран: Super (Win) + L (однаково)\n• Згорнути всі вікна (показати стіл): Super (Win) + D\n• Скріншот області (аналог Win+Shift+S): клавіша PrintScreen\n• Панель емодзі (аналог Win+.): Ctrl + . (крапка) або Ctrl + ;\n• Відкрити меню пошуку програм: клавіша Super (Win)\n• Пошук по файлах: відкрийте «Файли» і натисніть Ctrl + F",
            &["windows", "віндовс", "клавіші", "гарячі", "shortcuts", "win+d", "win+e", "емодзі", "шпаргалка"],
        ),
        topic(
            "win-day-one-checklist",
            "Як у Windows",
            "Чек-лист першого дня після Windows: 5 кроків, щоб почуватись як удома",
            "1. Офіс і шрифти: у розділі «Лікар і Прибирання» натисніть «Встановити шрифти» (щоб .docx відкривалися 1-в-1), а в «Програмах» встановіть набір «Офіс і навчання» (ONLYOFFICE + Telegram).\n2. Звична панель: якщо не звикли до панелі зліва — увімкніть Dash to Panel (інструкція в сусідній підказці).\n3. Автозапуск: відкрийте «Програми → Автозапуск програм» і додайте потрібні месенджери або вимкніть зайве.\n4. Вебдодатки: у розділі «Сумісність» додайте Word Online, WhatsApp чи Notion кнопкою «Як програму» — вони відкриватимуться в чистих окремих вікнах.\n5. Страховка: у «Відновлення і Бекап» зробіть першу точку відновлення, щоб не боятися експериментувати!",
            &["windows", "віндовс", "початок", "чек-лист", "новачок", "перехід", "звикнути"],
        ),
        topic(
            "win-alt-shift-lang",
            "Як у Windows",
            "Як повернути перемикання мови на Alt + Shift (або Ctrl + Shift), як у Windows?",
            keyboard_tip.to_string(),
            &["windows", "віндовс", "мова", "розкладка", "alt+shift", "ctrl+shift", "клавіатура"],
        ),

        // --- Офіс і документи (Microsoft Office на Linux) ---
        topic(
            "ms-office-overview",
            "Офіс і документи",
            "Як користуватися Microsoft Office (Word, Excel, PowerPoint) на Linux?",
            "Є 3 зручні способи — без жодних складних налаштувань:\n\n1. У браузері (оригінальний Microsoft Office безкоштовно): відкрийте office.com (Microsoft 365 Online) — там працюють справжні Word, Excel і PowerPoint прямо в браузері.\n2. На комп'ютері офлайн (максимально схожий): встановіть ONLYOFFICE у розділі «Програми» Pebble — інтерфейс із вкладками майже 1-в-1 як у Microsoft Office і найкраща сумісність із .docx / .xlsx / .pptx.\n3. Альтернатива: LibreOffice (часто вже є в системі) або Google Документи / Таблиці у браузері.",
            &["office", "word", "excel", "powerpoint", "ворд", "ексель", "офіс", "microsoft", "docx", "xlsx"],
        ),
        topic(
            "ms-office-web-app",
            "Офіс і документи",
            "Як відкривати Word / Excel онлайн як звичайну програму з ярлика?",
            "Відкрийте office.com або docs.google.com у Chrome / Edge / Brave → натисніть меню (три крапки) → «Транслювати, зберегти й поділитися» → «Установити сторінку як додаток». На робочому столі й у меню з'явиться окремий ярлик, що відкривається без зайвих вкладок браузера.",
            &["веб", "браузер", "office.com", "google docs", "ярлик", "word", "excel", "pwa"],
        ),
        topic(
            "onlyoffice-vs-libreoffice",
            "Офіс і документи",
            "ONLYOFFICE чи LibreOffice — що краще обрати після Windows?",
            "• ONLYOFFICE — найкращий вибір, якщо вам часто надсилають складні файли Word/Excel і потрібен інтерфейс, максимально схожий на Microsoft Office.\n• LibreOffice — потужніший для дуже великих таблиць, баз даних і складних макросів. Порада: у LibreOffice відкрийте «Вигляд → Інтерфейс користувача → З вкладками», і він стане дуже схожим на сучасний Word!",
            &["onlyoffice", "libreoffice", "word", "excel", "порівняння", "аналог"],
        ),
        topic(
            "office-fonts",
            "Офіс і документи",
            "Чому в документі Word інколи з'їжджає форматування (шрифти Windows)?",
            fonts_tip,
            &["шрифти", "times new roman", "calibri", "arial", "docx", "верстка", "word"],
        ),

        // --- Основи ---
        topic(
            "where-is-c-drive",
            "Основи",
            "Де мої диски C: та D:?",
            "У Linux немає букв дисків. Усі особисті файли лежать у «Домашній папці» (Документи, Завантаження, Зображення), а додаткові диски та флешки з'являються зліва у файловому менеджері.",
            &["диск", "c:", "d:", "файли", "папки", "провідник"],
        ),
        topic(
            "screenshot",
            "Основи",
            "Як зробити скріншот або записати відео з екрана?",
            screenshot_tip,
            &["скріншот", "знімок", "екран", "відео", "printscreen"],
        ),
        topic(
            "frozen-app",
            "Основи",
            "Програма зависла — як її закрити (аналог Ctrl+Alt+Del)?",
            task_manager_tip,
            &["зависла", "диспетчер", "завдань", "ctrl+alt+del", "закрити"],
        ),
        topic(
            "sleep-shutdown",
            "Основи",
            "Як швидко заблокувати екран або перевести ПК у сон?",
            "Блокування екрана працює так само, як у Windows — Super (Win) + L. Меню вимкнення, перезавантаження та сну знаходиться у системній панелі.",
            &["сон", "вимкнути", "заблокувати", "win+l", "екран"],
        ),
        topic(
            "dark-theme",
            "Основи",
            "Як увімкнути темну тему для всієї системи?",
            dark_theme_tip,
            &["темна", "світла", "тема", "вигляд", "нічний режим"],
        ),

        // --- Програми та ігри ---
        topic(
            "install-apps",
            "Програми та ігри",
            "Як встановлювати програми без терміналу?",
            install_tip,
            &["програми", "встановити", "exe", "deb", "rpm", "appimage", "flatpak"],
        ),
        topic(
            "check-compat",
            "Програми та ігри",
            "Як дізнатися, чи піде моя Windows-програма або гра на Linux?",
            "Відкрийте розділ «Сумісність» у Pebble і введіть назву програми чи гри (наприклад, Photoshop, AutoCAD, Valorant, CS2) — Pebble одразу покаже, чи є версія для Linux, чи працює через Proton, або підкаже найкращий аналог і збереже результат в історію.",
            &["сумісність", "чи піде", "windows", "exe", "аналоги", "ігри"],
        ),
        topic(
            "what-is-appimage",
            "Програми та ігри",
            "Що таке .AppImage і чому він не відкривається подвійним кліком?",
            "AppImage — це портативна програма в одному файлі. Linux з міркувань безпеки не дозволяє запускати завантажені файли одразу. Оберіть його через «Встановити з файлу» в Pebble — ми самі дамо права запуску і додамо ярлик у меню.",
            &["appimage", "портативна", "запуск", "права"],
        ),
        topic(
            "games-steam",
            "Програми та ігри",
            "Чи можна грати в ігри для Windows на Linux?",
            "Так! Установіть Steam, відкрийте Налаштування Steam → Сумісність → увімкніть Steam Play (Proton) для всіх ігор. Тисячі Windows-ігор запускаються в один клік (окрім окремих онлайн-ігор із ядерним античітом, як-от Valorant чи Fortnite).",
            &["ігри", "steam", "proton", "windows", "геймінг"],
        ),
        topic(
            "uninstall-apps",
            "Програми та ігри",
            "Як повністю видалити непотрібну програму?",
            format!("У розділі «Програми» біля встановлених програм є іконка кошика для швидкого видалення. Для всіх інших програм відкрийте {store} → вкладка «Встановлено»."),
            &["видалити", "програму", "деінсталяція"],
        ),

        // --- Файли і флешки ---
        topic(
            "usb-for-windows",
            "Файли і флешки",
            "Як підготувати флешку, щоб вона відкрилася на Windows і телевізорі?",
            "Обирайте файлову систему exFAT (підтримує файли понад 4 ГБ) або FAT32 (працює навіть на старих телевізорах). Форматувати можна через стандартну програму «Диски» (Disks).",
            &["флешка", "usb", "windows", "fat32", "exfat", "форматування"],
        ),
        topic(
            "safe-eject-usb",
            "Файли і флешки",
            "Чи потрібно «безпечно виймати» флешку?",
            "Так, обов'язково натискайте значок виймання біля флешки у файловому менеджері перед тим, як витягнути її — це гарантує, що всі файли точно дописалися.",
            &["вийняти", "флешка", "безпечно", "usb"],
        ),
        topic(
            "hidden-files",
            "Файли і флешки",
            "Як показати або приховати приховані файли?",
            "У файловому менеджері натисніть Ctrl + H. У Linux прихованими вважаються всі файли та папки, назва яких починається з крапки (наприклад, .config).",
            &["приховані", "файли", "ctrl+h", "крапка"],
        ),
        topic(
            "archives-rar-zip",
            "Файли і флешки",
            "Як відкривати архіви .zip, .rar та .7z?",
            "Натисніть праву кнопку миші по архіву й оберіть «Розпакувати». Якщо .rar не відкривається, достатньо встановити безкоштовний пакунок unrar або 7zip.",
            &["архів", "zip", "rar", "7z", "розпакувати", "winrar"],
        ),
        topic(
            "phone-files",
            "Файли і флешки",
            "Як швидко перекинути фото з телефону на ПК без кабелю?",
            "Установіть LocalSend (є у каталозі Pebble) на ПК і на телефон (Android або iPhone) — файли передаються напряму по домашньому Wi-Fi за секунди, без реєстрації.",
            &["телефон", "android", "iphone", "фото", "wifi", "localsend", "airdrop"],
        ),

        // --- Звук і мережа ---
        topic(
            "no-sound",
            "Звук і мережа",
            "Зник звук або не чути навушники — що робити?",
            "1) Перевірте обраний пристрій виводу у системному меню гучності. 2) Відкрийте «Лікар і Прибирання» у Pebble та натисніть «Виправити» біля пункту «Звук» — це перезапустить аудіосервер без перезавантаження ПК.",
            &["звук", "динаміки", "навушники", "pipewire", "мікрофон"],
        ),
        topic(
            "bluetooth-headphones",
            "Звук і мережа",
            "Погана якість звуку в Bluetooth-навушниках — чому?",
            "Коли активний мікрофон навушників, Bluetooth переходить у режим гарнітури (HFP) з нижчою якістю. У Налаштуваннях звуку змініть профіль навушників на «Висока якість відтворення (A2DP)».",
            &["bluetooth", "навушники", "якість", "a2dp", "мікрофон"],
        ),
        topic(
            "wifi-dropped",
            "Звук і мережа",
            "Відпав Wi-Fi після виходу зі сну",
            "У розділі «Лікар і Прибирання» натисніть «Виправити» біля «Інтернет і Wi-Fi» — Pebble перезапустить мережеву службу за пару секунд.",
            &["wifi", "інтернет", "мережа", "сон", "підключення"],
        ),

        // --- Клавіатура ---
        topic(
            "keyboard-layout",
            "Клавіатура",
            "Як перемикати мову клавіатури (Alt+Shift / Super+Пробіл)?",
            keyboard_tip,
            &["мова", "розкладка", "клавіатура", "alt+shift", "українська"],
        ),
        topic(
            "copy-paste",
            "Клавіатура",
            "Чи працюють звичні Ctrl+C, Ctrl+V та Alt+Tab?",
            "Так! У всіх звичайних програмах (браузер, документи, файли) працюють ті самі Ctrl+C, Ctrl+V, Ctrl+Z, Ctrl+A та Alt+Tab, що й у Windows. Лише в терміналі використовується Ctrl+Shift+C / Ctrl+Shift+V.",
            &["гарячі клавіші", "ctrl+c", "ctrl+v", "alt+tab", "копіювати"],
        ),
        topic(
            "emoji-picker",
            "Клавіатура",
            "Як вставляти емодзі (аналог Win + крапка)?",
            "У більшості програм Linux працює комбінація Ctrl + . (крапка) або Ctrl + ; (крапка з комою) — відкриється панель емодзі.",
            &["емодзі", "смайли", "win+.", "клавіатура"],
        ),

        // --- Безпека й оновлення ---
        topic(
            "antivirus-needed",
            "Безпека й оновлення",
            "Чи потрібен антивірус на Linux?",
            "Для звичайного користування окремий антивірус зазвичай не потрібен: програми ставляться з перевірених джерел, а без пароля адміністратора система не дає змінювати системні файли. Тримайте увімкненим брандмауер у розділі «Захист і Пристрої».",
            &["антивірус", "віруси", "безпека", "захист", "фаєрвол"],
        ),
        topic(
            "updates-safety",
            "Безпека й оновлення",
            "Як правильно оновлювати систему і чи треба перезавантажувати ПК?",
            update_tip,
            &["оновлення", "безпека", "відновлення", "бекап", "перезавантаження"],
        ),
        topic(
            "sudo-password",
            "Безпека й оновлення",
            "Чому система інколи просить мій пароль при встановленні програм?",
            "Це механізм захисту (як UAC у Windows). Введення пароля підтверджує, що саме ви дозволяєте встановити програму або змінити системні файли.",
            &["пароль", "адміністратор", "pkexec", "sudo", "uac"],
        ),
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
    fn adapts_guide_answers_to_distro_and_desktop() {
        let fedora_kde = DistroProfile {
            pretty_name: "Fedora Linux 42".into(),
            family: DistroFamily::Fedora,
            desktop: DesktopFamily::Kde,
        };
        let topics = topics_for_profile(&fedora_kde);
        let install = topics.iter().find(|t| t.id == "install-apps").unwrap();
        assert!(install.answer.contains(".rpm"));
        assert!(install.answer.contains("Fedora Linux 42"));

        let shot = topics.iter().find(|t| t.id == "screenshot").unwrap();
        assert!(shot.answer.contains("Spectacle"));
    }

    #[test]
    fn includes_microsoft_office_guides() {
        let results = search_topics_in_category("Офіс і документи", "word");
        assert!(!results.is_empty());
        assert!(results.iter().any(|t| t.answer.contains("ONLYOFFICE")));
        assert!(results.iter().any(|t| t.answer.contains("office.com")));
    }
}
