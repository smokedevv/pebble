<div align="center">
  <img src="assets/icons/io.github.smokedevv.Pebble.svg" width="84" height="84" alt="Pebble logo" />

  <h1>Pebble</h1>

  <p>
    <strong>Легкий нативний центр турботи про Linux без терміналу.</strong><br />
    Написано на Rust + GTK4 / Libadwaita — 591 КБ замість важких Electron-комбайнів.
  </p>

  <p>
    <a href="https://github.com/smokedevv/pebble/releases/latest">
      <img src="https://img.shields.io/github/v/release/smokedevv/pebble?color=2E9E7B&label=Release&style=flat-square" alt="Latest Release" />
    </a>
    <a href="https://smokedevv.github.io/pebble/">
      <img src="https://img.shields.io/badge/Website-smokedevv.github.io%2Fpebble-2E9E7B?style=flat-square" alt="Website" />
    </a>
    <a href="https://crowdin.com/project/pebble">
      <img src="https://img.shields.io/badge/Crowdin-7%20languages-2E9E7B?logo=crowdin&logoColor=white&style=flat-square" alt="Crowdin" />
    </a>
    <a href="https://github.com/smokedevv/pebble/actions/workflows/ci.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/smokedevv/pebble/ci.yml?label=CI&style=flat-square" alt="CI Status" />
    </a>
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/License-MIT-3B4252?style=flat-square" alt="MIT License" />
    </a>
  </p>

  <p>
    <a href="https://smokedevv.github.io/pebble/"><strong>Сайт проєкту</strong></a>
    &nbsp;·&nbsp;
    <a href="https://github.com/smokedevv/pebble/releases/download/v0.7.0/pebble-linux_0.7.0_amd64.deb"><strong>Завантажити .deb (591 КБ)</strong></a>
    &nbsp;·&nbsp;
    <a href="CHANGELOG.md"><strong>Журнал змін</strong></a>
    &nbsp;·&nbsp;
    <a href="https://crowdin.com/project/pebble"><strong>Перекласти</strong></a>
  </p>

  <br />

  <img src="assets/preview.png" width="880" alt="Інтерфейс Pebble v0.7.0 «Смарагд»" />
</div>

<br />

## Навіщо Pebble

Більшість щоденних задач на Linux — встановити `.AppImage`, перевірити чи піде гра, стиснути відео під Discord, прибрати GPS із фото, відформатувати флешку під Windows або зрозуміти помилку `dpkg` — досі змушують новачків шукати команди в Google.

**Pebble** збирає все це в одному швидкому, рідному для GNOME / Ubuntu вікні без реклами, телеметрії та зайвого шуму.

| Показник | Pebble |
| :--- | :--- |
| **Розмір пакета** | ~591 КБ (`.deb`), без Electron і веб-рушіїв |
| **Приватність** | 100% локально, відкритий код MIT, жодної телеметрії |
| **Оновлення** | Вбудована перевірка GitHub Releases та оновлення в один клік |
| **Мови** | Українська, English, Polski, Deutsch, Français, Español, Slovenčina |

---

## Можливості

| Розділ | Що вміє |
| :--- | :--- |
| **Головна** | Скульптурний моноліт стану системи (смарагд / бурштин / багряний), швидка діагностика по кліку, 3-колонкова панель показників і режим фільму (`systemd-inhibit`). |
| **Програми** | Drag & Drop інсталятор (`.deb`, `.rpm`, `.AppImage`, `.flatpakref`), менеджер автозапуску (`~/.config/autostart`), 4 готові набори програм і каталог із 29 програм зі справжніми кольоровими іконками. |
| **Сумісність** | Перевірка Windows-програм та ігор (локальна база + живий пошук у Flathub і ProtonDB), створення вебдодатків (Word Online, Figma, Photopea) як окремих вікон та історія перевірок. |
| **Файли і Конвертер** | Локальна конвертація Фото, Відео, Аудіо та Документів; стиснення відео під Discord (10 МБ) і Telegram (25 МБ); стиснення й об'єднання PDF; очищення GPS/EXIF-метаданих. |
| **Лікар і Прибирання** | Діагностика мережі, звуку, відеодрайвера й пакетів, тест динаміків і мікрофона (3с запис із прослуховуванням), перекладач помилок, шрифти Office, топ-10 великих файлів і очищення хвостів APT + Flatpak. |
| **Відновлення і Бекап** | Реальні точки відновлення (Timeshift / Snapper) з відкатом і автознімком перед оновленням, плюс резервні копії особистих папок. |
| **Захист і Пристрої** | Сканер файлів перед відкриттям (ClamAV + SHA-256 / VirusTotal), брандмауер UFW, дозволи Flatpak-програм як на смартфоні та робота з флешками (відкрити, безпечно витягти, exFAT / FAT32). |
| **Допомога** | Інтерактивна база знань, що автоматично підлаштовується під ваш дистрибутив і робоче середовище (включно з переходом із Microsoft Office). |
| **Налаштування** | Системна / Світла / Темна тема, 5 акцентних палітр, вибір і синхронізація мов спільноти, автоперевірка оновлень та керування кешем. |

---

## Встановлення

### Ubuntu, Linux Mint, Debian, Pop!_OS (`.deb`)

Завантажте останній пакет зі сторінки [GitHub Releases](https://github.com/smokedevv/pebble/releases/latest) і відкрийте подвійним кліком або встановіть командою:

```bash
sudo apt install ./pebble-linux_0.7.0_amd64.deb
```

Після встановлення **Pebble** з'явиться в меню програм і надалі зможе оновлюватися самостійно прямо з інтерфейсу.

### Інші дистрибутиви Linux (`.tar.gz`)

Готовий бінарник доступний у [GitHub Releases](https://github.com/smokedevv/pebble/releases/latest) (`pebble-0.7.0-linux-x86_64.tar.gz`). Потрібні лише системні бібліотеки `gtk4` та `libadwaita`.

<details>
<summary><strong>Збірка з вихідного коду (для розробників)</strong></summary>

```bash
# 1. Встановіть Rust (якщо ще не встановлено)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 2. Встановіть системні бібліотеки GTK4 та Libadwaita (Ubuntu / Debian)
sudo apt update
sudo apt install -y build-essential pkg-config libgtk-4-dev libadwaita-1-dev

# 3. Запустіть або зберіть релізний бінарник
cargo run -p pebble-ui
cargo build --release -p pebble-ui
```

</details>

---

## Переклади та спільнота

Допомогти з перекладом Pebble на вашу мову можна онлайн:

- **Crowdin (основна платформа):** [crowdin.com/project/pebble](https://crowdin.com/project/pebble)
- **Веб-студія (.json без реєстрації):** [smokedevv.github.io/pebble/translate](https://smokedevv.github.io/pebble/translate/)

Нові переклади з Crowdin автоматично підтягуються в Pebble кнопкою **«Оновити мови спільноти»** у вікні вибору мови (детальніше у [locales/README.md](locales/README.md)).

---

## Архітектура

```text
pebble/
├── crates/
│   ├── pebble-core/   # Уся системна логіка на чистому Rust (без залежності від GUI)
│   └── pebble-ui/     # Нативний інтерфейс GTK4 + Libadwaita
├── locales/           # Відкриті JSON-пакети локалізації (uk, en, pl, de, fr, es, sk)
├── assets/            # Іконки, .desktop, AppStream metainfo.xml
└── web/               # Сайт проєкту та веб-студія перекладу (GitHub Pages)
```

---

<div align="center">
  <p>
    Поширюється під ліцензією <a href="LICENSE">MIT</a> ·
    <a href="CHANGELOG.md">Історія версій</a> ·
    <a href="https://github.com/smokedevv/pebble/issues">Повідомити про помилку</a>
  </p>
</div>
