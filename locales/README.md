# Переклади Pebble (Crowdin + Веб-студія)

**Pebble** використовує стандартні плоскі JSON-файли в `locales/`, повністю готові для **Crowdin** та онлайн-перекладу.

## 1. Crowdin (для спільноти — рекомендовано)

У корені репозиторію вже налаштовано [`crowdin.yml`](../crowdin.yml), який синхронізує вихідний файл `/locales/en.json` із перекладами `/locales/%two_letters_code%.json`.

### Як підключити проєкт на Crowdin (за 2 хвилини, безкоштовно для Open Source):
1. Подайте заявку на безкоштовний **Crowdin Open Source** план на [crowdin.com/page/open-source-project-setup-request](https://crowdin.com/page/open-source-project-setup-request) (репозиторій `smokedevv/pebble`, ліцензія MIT).
2. У створеному проєкті на Crowdin відкрийте **Integrations → GitHub → Connect repository → `smokedevv/pebble`**.
3. Crowdin автоматично підхопить `crowdin.yml`, завантажить `locales/en.json` і створюватиме Pull Request'и з новими мовами (`locales/pl.json`, `locales/de.json`, `locales/es.json` тощо).

## 2. Онлайн веб-студія (GitHub Pages)

Також працює живий онлайн-редактор перекладів без реєстрації:
**https://smokedevv.github.io/pebble/translate/**

## 3. Автоматичне завантаження мов у Pebble

У вікні вибору мови всередині Pebble є кнопка **«Оновити мови спільноти»** — вона автоматично завантажує всі нові переклади з `locales/*.json` на GitHub у `~/.local/share/Pebble/locales/` без перевстановлення програми.
