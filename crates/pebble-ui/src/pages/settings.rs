use crate::i18n::SharedLocale;
use crate::pages::{page_container, show_toast};
use crate::theme;
use crate::window::{populate_window, show_feedback_dialog, show_language_dialog};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::settings::{self, AccentColor, ThemeMode};
use pebble_core::{apps, cleaner, compat, feedback};

pub fn build_page(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
) -> gtk::Widget {
    let (scroll, content) = page_container();
    let cfg = settings::load_settings();

    // 1. Appearance (Theme Mode + Accent Color)
    let appearance_group = adw::PreferencesGroup::builder()
        .title(loc.pick("Зовнішній вигляд і теми", "Appearance & Themes"))
        .description(loc.pick(
            "Налаштуйте світлу або темну тему та акцентний колір Pebble",
            "Customize light/dark mode and Pebble's accent color",
        ))
        .build();

    // Theme Mode row
    let mode_row = adw::ActionRow::builder()
        .title(loc.pick("Тема оформлення", "Color Scheme"))
        .subtitle(loc.pick(
            "За замовчуванням підлаштовується під систему",
            "Follows your Linux desktop theme by default",
        ))
        .build();

    let mode_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .valign(gtk::Align::Center)
        .css_classes(["linked"])
        .build();

    let mut mode_btns: Vec<(ThemeMode, gtk::Button)> = Vec::new();
    for (mode, label) in [
        (ThemeMode::System, loc.pick("Системна", "System")),
        (ThemeMode::Light, loc.pick("Світла", "Light")),
        (ThemeMode::Dark, loc.pick("Темна", "Dark")),
    ] {
        let btn = gtk::Button::with_label(label);
        if cfg.theme_mode == mode {
            btn.add_css_class("suggested-action");
        }
        mode_box.append(&btn);
        mode_btns.push((mode, btn));
    }

    let all_mode_btns = mode_btns.clone();
    for (mode, btn) in mode_btns {
        let siblings = all_mode_btns.clone();
        btn.connect_clicked(move |_| {
            let mut s = settings::load_settings();
            s.theme_mode = mode;
            settings::save_settings(&s);
            theme::apply_theme(s.theme_mode, s.accent_color);
            for (m, b) in &siblings {
                if *m == mode {
                    b.add_css_class("suggested-action");
                } else {
                    b.remove_css_class("suggested-action");
                }
            }
        });
    }
    mode_row.add_suffix(&mode_box);
    appearance_group.add(&mode_row);

    // Accent Color row
    let accent_row = adw::ActionRow::builder()
        .title(loc.pick("Акцентний колір", "Accent Color"))
        .subtitle(loc.pick(
            "Колір кнопок, активних фільтрів і прогрес-барів",
            "Color for primary buttons, active chips, and progress bars",
        ))
        .build();

    let accent_flow = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(6)
        .row_spacing(6)
        .valign(gtk::Align::Center)
        .min_children_per_line(3)
        .max_children_per_line(5)
        .build();

    let mut accent_btns: Vec<(AccentColor, gtk::Button)> = Vec::new();
    for accent in AccentColor::ALL {
        let btn = gtk::Button::builder()
            .label(loc.pick(accent.label_uk(), accent.label_en()))
            .css_classes(if cfg.accent_color == *accent {
                vec!["pebble-chip", "suggested-action"]
            } else {
                vec!["pebble-chip", "flat"]
            })
            .build();
        accent_flow.insert(&btn, -1);
        accent_btns.push((*accent, btn));
    }

    let all_accent_btns = accent_btns.clone();
    for (accent, btn) in accent_btns {
        let siblings = all_accent_btns.clone();
        btn.connect_clicked(move |_| {
            let mut s = settings::load_settings();
            s.accent_color = accent;
            settings::save_settings(&s);
            theme::apply_theme(s.theme_mode, s.accent_color);
            for (a, b) in &siblings {
                if *a == accent {
                    b.remove_css_class("flat");
                    b.add_css_class("suggested-action");
                } else {
                    b.remove_css_class("suggested-action");
                    b.add_css_class("flat");
                }
            }
        });
    }
    accent_row.add_suffix(&accent_flow);
    appearance_group.add(&accent_row);

    // Language shortcut row
    let lang_row = adw::ActionRow::builder()
        .title(loc.pick("Мова інтерфейсу", "Interface Language"))
        .subtitle(format!("{} ({})", loc.name, loc.badge_code()))
        .build();
    let lang_btn = gtk::Button::builder()
        .label(loc.pick("Змінити…", "Manage…"))
        .valign(gtk::Align::Center)
        .build();
    {
        let win_c = window.clone();
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        lang_btn.connect_clicked(move |_| show_language_dialog(&win_c, &ov_c, &loc_c));
    }
    lang_row.add_suffix(&lang_btn);
    appearance_group.add(&lang_row);
    content.append(&appearance_group);

    // 2. Behavior & Updates
    let behavior_group = adw::PreferencesGroup::builder()
        .title(loc.pick("Поведінка та оновлення", "Behavior & Updates"))
        .build();

    let startup_upd = adw::SwitchRow::builder()
        .title(loc.pick(
            "Перевіряти оновлення Pebble при запуску",
            "Check for Pebble updates on startup",
        ))
        .subtitle(loc.pick(
            "Тиха фонова перевірка нових релізів на GitHub",
            "Quiet background check for new GitHub Releases",
        ))
        .active(cfg.check_updates_on_startup)
        .build();
    startup_upd.connect_active_notify(|r| {
        let mut s = settings::load_settings();
        s.check_updates_on_startup = r.is_active();
        settings::save_settings(&s);
    });
    behavior_group.add(&startup_upd);

    let icons_sw = adw::SwitchRow::builder()
        .title(loc.pick(
            "Завантажувати кольорові іконки програм із Flathub",
            "Fetch full-color app icons from Flathub",
        ))
        .subtitle(loc.pick(
            "Іконки кешуються локально в ~/.cache/pebble/icons",
            "Icons are cached locally in ~/.cache/pebble/icons",
        ))
        .active(cfg.fetch_app_icons)
        .build();
    icons_sw.connect_active_notify(|r| {
        let mut s = settings::load_settings();
        s.fetch_app_icons = r.is_active();
        settings::save_settings(&s);
    });
    behavior_group.add(&icons_sw);

    let auto_snap = adw::SwitchRow::builder()
        .title(loc.pick(
            "Автознімок перед оновленням системи",
            "Auto-snapshot before system updates",
        ))
        .subtitle(loc.pick(
            "Створює точку відновлення Timeshift/Snapper перед оновленням",
            "Creates a Timeshift/Snapper restore point before updating",
        ))
        .active(cfg.auto_snapshot_before_update)
        .build();
    auto_snap.connect_active_notify(|r| {
        let mut s = settings::load_settings();
        s.auto_snapshot_before_update = r.is_active();
        settings::save_settings(&s);
    });
    behavior_group.add(&auto_snap);
    content.append(&behavior_group);

    // 3. Data, Cache & Reset
    let data_group = adw::PreferencesGroup::builder()
        .title(loc.pick("Дані та скидання", "Data & Reset"))
        .build();

    let clear_icons_row = adw::ActionRow::builder()
        .title(loc.pick("Очистити кеш іконок програм", "Clear App Icon Cache"))
        .subtitle("~/.cache/pebble/icons")
        .build();
    let clear_icons_btn = gtk::Button::builder()
        .label(loc.t("common.clean"))
        .valign(gtk::Align::Center)
        .build();
    {
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        clear_icons_btn.connect_clicked(move |_| match apps::clear_icon_cache() {
            Ok(bytes) => show_toast(
                &ov_c,
                &format!(
                    "{}: {}",
                    loc_c.pick("Кеш іконок очищено", "Icon cache cleared"),
                    cleaner::format_bytes(bytes)
                ),
            ),
            Err(err) => show_toast(&ov_c, &format!("{err}")),
        });
    }
    clear_icons_row.add_suffix(&clear_icons_btn);
    data_group.add(&clear_icons_row);

    let clear_hist_row = adw::ActionRow::builder()
        .title(loc.pick(
            "Очистити історію перевірок сумісності",
            "Clear Compatibility Check History",
        ))
        .subtitle("~/.local/share/Pebble/compat_history.json")
        .build();
    let clear_hist_btn = gtk::Button::builder()
        .label(loc.t("common.clean"))
        .valign(gtk::Align::Center)
        .build();
    {
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        clear_hist_btn.connect_clicked(move |_| {
            compat::clear_history();
            show_toast(
                &ov_c,
                loc_c.pick("Історію перевірок очищено", "Compatibility history cleared"),
            );
        });
    }
    clear_hist_row.add_suffix(&clear_hist_btn);
    data_group.add(&clear_hist_row);

    let reset_row = adw::ActionRow::builder()
        .title(loc.pick("Скинути налаштування Pebble", "Reset Pebble Settings"))
        .subtitle(loc.pick(
            "Поверне тему, акцент, мову та перемикачі до стандартних значень",
            "Restores theme, accent, language, and switches to defaults",
        ))
        .build();
    let reset_btn = gtk::Button::builder()
        .label(loc.pick("Скинути", "Reset"))
        .valign(gtk::Align::Center)
        .css_classes(["destructive-action"])
        .build();
    {
        let win_c = window.clone();
        reset_btn.connect_clicked(move |_| {
            let defaults = settings::reset_settings();
            theme::apply_theme(defaults.theme_mode, defaults.accent_color);
            populate_window(&win_c, &defaults.language, None);
        });
    }
    reset_row.add_suffix(&reset_btn);
    data_group.add(&reset_row);
    content.append(&data_group);

    // 4. Feedback & Feature Suggestions
    let fb_group = adw::PreferencesGroup::builder()
        .title(loc.pick("Зворотній відгук та пропозиції", "Feedback & Suggestions"))
        .description(loc.pick(
            "Маєте ідею нової функції або знайшли помилку? Напишіть розробнику напряму",
            "Have a feature idea or found a bug? Send it directly to the developer",
        ))
        .build();

    let fb_row = adw::ActionRow::builder()
        .title(loc.pick("Надіслати відгук або ідею", "Send Feedback or Idea"))
        .subtitle(loc.pick(
            "Відкриває заповнену форму на GitHub із можливістю додати коротку інфу про ПК",
            "Opens a pre-filled GitHub form with optional anonymized system info",
        ))
        .build();
    let fb_btn = gtk::Button::builder()
        .label(loc.pick("Написати…", "Write…"))
        .valign(gtk::Align::Center)
        .css_classes(["suggested-action"])
        .build();
    {
        let win_c = window.clone();
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        fb_btn.connect_clicked(move |_| show_feedback_dialog(&win_c, &ov_c, &loc_c));
    }
    fb_row.add_suffix(&fb_btn);
    fb_group.add(&fb_row);

    let issues_row = adw::ActionRow::builder()
        .title(loc.pick("Усі пропозиції та обговорення", "Browse All Issues & Ideas"))
        .subtitle(feedback::ISSUES_LIST_URL)
        .build();
    let issues_btn = gtk::Button::builder()
        .label(loc.pick("Відкрити", "Open"))
        .valign(gtk::Align::Center)
        .build();
    issues_btn.connect_clicked(|_| {
        let _ = feedback::open_feedback_url(feedback::ISSUES_LIST_URL);
    });
    issues_row.add_suffix(&issues_btn);
    fb_group.add(&issues_row);
    content.append(&fb_group);

    scroll.upcast()
}
