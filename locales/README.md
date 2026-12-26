# Переклади Pebble (Crowdin + Веб-студія)

**Pebble** використовує стандартні плоскі JSON-файли в `locales/`, повністю готові для **Crowdin** та онлайн-перекладу.

## 1. Crowdin (основний сайт для перекладу спільнотою)

Перекладати Pebble онлайн можна на офіційній сторінці Crowdin:
👉 **https://crowdin.com/project/pebble**

У корені репозиторію налаштовано [`crowdin.yml`](../crowdin.yml), який синхронізує `/locales/en.json` із перекладами `/locales/%two_letters_code%.json` через Pull Request'и в GitHub.

## 2. Онлайн веб-студія (GitHub Pages)

Також працює живий онлайн-редактор перекладів без реєстрації:
**https://smokedevv.github.io/pebble/translate/**

## 3. Автоматичне завантаження мов у Pebble

У вікні вибору мови всередині Pebble є кнопка **«Оновити мови спільноти»** — вона автоматично завантажує всі нові переклади з `locales/*.json` на GitHub у `~/.local/share/Pebble/locales/` без перевстановлення програми.
