# Pebble

[![Crowdin](https://img.shields.io/badge/Crowdin-Translate-2E9E7B?logo=crowdin&logoColor=white)](https://crowdin.com/project/pebble)
[![GitHub Release](https://img.shields.io/github/v/release/smokedevv/pebble?color=2E9E7B&label=Release)](https://github.com/smokedevv/pebble/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Pebble** — легкий нативний застосунок на **Rust + GTK4 / Libadwaita**, який робить щоденне користування Linux простим і зрозумілим навіть для людей без технічного досвіду.

> Мінімум місця на диску, мінімум оперативної пам'яті, жодного страху перед терміналом.

## Основні розділи

1. **Головна** — скульптурний моноліт стану системи (смарагд / бурштин / багряний), швидка діагностика по кліку, 3-колонкова панель показників, режим фільму та перевірка оновлень Pebble.
2. **Програми** — універсальний інсталятор (`.deb`, `.rpm`, `.AppImage`, `.flatpakref`, архіви), менеджер автозапуску, готові набори й каталог із 29 програм зі справжніми кольоровими іконками.
3. **Сумісність** — перевірка, чи піде Windows-програма або гра на Linux (локальна база + Flathub і ProtonDB), вебдодатки в один клік та історія перевірок.
4. **Файли і Конвертер** — локальний конвертер (Фото, Відео, Аудіо, Документи), стиснення відео під Discord/Telegram, стиснення PDF/фото, очищення GPS-метаданих та об'єднання PDF.
5. **Лікар і Прибирання** — діагностика мережі, звуку, відеодрайвера та пакетів, тест динаміків і мікрофона, перекладач помилок, шрифти Office, очищення кешу/залишків APT+Flatpak і топ-10 великих файлів.
6. **Відновлення і Бекап** — точки відновлення системи (Timeshift / Snapper) з відкатом і автознімком + копії особистих файлів.
7. **Захист і Пристрої** — перевірка файлів (ClamAV + SHA-256 / VirusTotal), брандмауер, дозволи Flatpak-програм і робота з флешками (відкрити, безпечно витягти, exFAT/FAT32).
8. **Допомога** — інтерактивна база знань, адаптована під встановлений дистрибутив і робоче середовище (включно з переходом із Microsoft Office).
9. **Налаштування** — світла/темна/системна тема, 5 акцентних палітр, вибір мови (**Українська**, **English**, **Polski** + спільнота) та кеш.

## Архітектура

Проєкт організований як Cargo Workspace:

- `crates/pebble-core` — уся системна логіка на чистому Rust без прив'язки до UI (легко тестувати та використовувати повторно).
- `crates/pebble-ui` — нативний легкий інтерфейс на GTK4 + Libadwaita.

## Швидке встановлення (без Rust)

Завантажте готовий `.deb` пакет зі сторінки [GitHub Releases](https://github.com/smokedevv/pebble/releases) та встановіть його в один клік або командою:

```bash
sudo apt install ./pebble-linux_0.7.0_amd64.deb
```

Після встановлення **Pebble** з'явиться у меню програм із власною іконкою. Історію версій дивіться у [CHANGELOG.md](CHANGELOG.md) або прямо в інтерфейсі Pebble (кнопка «Журнал змін»).

## Переклад і додавання власної мови

Перекладати Pebble онлайн можна на **Crowdin** (основна платформа спільноти) або через легку веб-студію без реєстрації:

- 🌍 **Crowdin:** https://crowdin.com/project/pebble
- 🛠 **Веб-студія (.json):** https://smokedevv.github.io/pebble/translate/

Нові переклади з Crowdin автоматично підтягуються в Pebble кнопкою **«Оновити мови спільноти»** у вікні вибору мови (детальніше в [locales/README.md](locales/README.md)).

## Збірка з вихідного коду (Ubuntu / Debian)

```bash
# 1. Встановіть Rust (якщо ще не встановлено)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 2. Встановіть системні бібліотеки GTK4 + Libadwaita та компілятор
sudo apt update
sudo apt install -y build-essential pkg-config libgtk-4-dev libadwaita-1-dev

# 3. Запустіть Pebble
cargo run -p pebble-ui
```

Для релізної збірки з мінімальним розміром бінарника:

```bash
cargo build --release -p pebble-ui
```

## Ліцензія

MIT — див. [LICENSE](LICENSE).
