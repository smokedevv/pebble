use crate::i18n::tr;
use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::settings::Language;
use pebble_core::{cleaner, doctor};

pub fn build_page(toast_overlay: &adw::ToastOverlay, lang: Language) -> gtk::Widget {
    let (scroll, content) = page_container();

    // 1. Health checkup section (includes GPU driver check)
    let health_group = adw::PreferencesGroup::builder()
        .title(tr(lang, "Лікар системи", "System Doctor"))
        .description(tr(
            lang,
            "Зрозуміла діагностика мережі, звуку, відеодрайвера та пакетів без терміналу",
            "Plain-language network, audio, GPU driver, and package diagnostics without terminal",
        ))
        .build();

    for check in doctor::run_quick_checkup() {
        let row = adw::ActionRow::builder()
            .title(&check.title)
            .subtitle(&check.message)
            .build();

        let (pill_text, pill_class) = match check.status {
            doctor::HealthStatus::Healthy => (tr(lang, "Добре", "Good"), "pebble-pill-healthy"),
            doctor::HealthStatus::Warning => {
                (tr(lang, "Увага", "Warning"), "pebble-pill-warning")
            }
            doctor::HealthStatus::Issue => (tr(lang, "Проблема", "Issue"), "pebble-pill-issue"),
        };

        row.add_suffix(
            &gtk::Label::builder()
                .label(pill_text)
                .valign(gtk::Align::Center)
                .css_classes([pill_class])
                .build(),
        );

        if check.can_autofix {
            let fix_btn = gtk::Button::builder()
                .label(tr(lang, "Виправити", "Fix"))
                .valign(gtk::Align::Center)
                .css_classes(["suggested-action"])
                .build();
            let check_id = check.id.clone();
            let overlay_fix = toast_overlay.clone();
            fix_btn.connect_clicked(move |btn| {
                btn.set_sensitive(false);
                let id = check_id.clone();
                let btn_clone = btn.clone();
                let overlay = overlay_fix.clone();
                gtk::glib::MainContext::default().spawn_local(async move {
                    let res = gtk::gio::spawn_blocking(move || doctor::fix_issue(&id)).await;
                    btn_clone.set_sensitive(true);
                    match res {
                        Ok(Ok(msg)) => show_toast(&overlay, &msg),
                        Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                        Err(_) => show_toast(&overlay, tr(lang, "Операцію перервано", "Cancelled")),
                    }
                });
            });
            row.add_suffix(&fix_btn);
        }

        health_group.add(&row);
    }

    // One-click Office-compatible fonts row
    let fonts_installed = doctor::check_office_fonts_installed();
    let fonts_row = adw::ActionRow::builder()
        .title(tr(
            lang,
            "Шрифти для документів Office (Word / Excel)",
            "Office-Compatible Fonts (Word / Excel)",
        ))
        .subtitle(if fonts_installed {
            tr(
                lang,
                "Сумісні шрифти Carlito та Liberation встановлені — верстка .docx не з'їжджатиме",
                "Carlito & Liberation metric-compatible fonts are installed",
            )
        } else {
            tr(
                lang,
                "Встановіть сумісні шрифти, щоб документи Word відкривалися 1-в-1 без зміщення тексту",
                "Install free metric-compatible fonts so .docx files match Windows layout",
            )
        })
        .build();

    if fonts_installed {
        fonts_row.add_suffix(
            &gtk::Label::builder()
                .label(tr(lang, "Встановлено", "Installed"))
                .valign(gtk::Align::Center)
                .css_classes(["pebble-pill-healthy"])
                .build(),
        );
    } else {
        let font_btn = gtk::Button::builder()
            .label(tr(lang, "Встановити шрифти", "Install Fonts"))
            .valign(gtk::Align::Center)
            .css_classes(["suggested-action"])
            .build();
        let overlay_f = toast_overlay.clone();
        let row_f = fonts_row.clone();
        font_btn.connect_clicked(move |btn| {
            btn.set_sensitive(false);
            btn.set_label(tr(lang, "Встановлення…", "Installing…"));
            show_toast(
                &overlay_f,
                tr(
                    lang,
                    "Встановлення сумісних шрифтів Office...",
                    "Installing Office-compatible fonts...",
                ),
            );
            let b_c = btn.clone();
            let r_c = row_f.clone();
            let ov = overlay_f.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(doctor::install_office_fonts).await;
                match res {
                    Ok(Ok(msg)) => {
                        b_c.set_label(tr(lang, "Встановлено", "Installed"));
                        b_c.remove_css_class("suggested-action");
                        r_c.set_subtitle(&msg);
                        show_toast(&ov, &msg);
                    }
                    Ok(Err(err)) => {
                        b_c.set_sensitive(true);
                        b_c.set_label(tr(lang, "Встановити шрифти", "Install Fonts"));
                        show_toast(&ov, &format!("{err}"));
                    }
                    Err(_) => {
                        b_c.set_sensitive(true);
                        b_c.set_label(tr(lang, "Встановити шрифти", "Install Fonts"));
                    }
                }
            });
        });
        fonts_row.add_suffix(&font_btn);
    }
    health_group.add(&fonts_row);
    content.append(&health_group);

    // 2. Battery & Power profile section
    let power_group = adw::PreferencesGroup::builder()
        .title(tr(lang, "Батарея та живлення", "Battery & Power"))
        .build();

    if let Some(bat) = doctor::read_battery_info() {
        let health_str = bat
            .health_percent
            .map(|h| format!(" · {}: {h}%", tr(lang, "Здоров'я", "Health")))
            .unwrap_or_default();
        let subtitle = format!(
            "{}: {}% ({}){}",
            tr(lang, "Заряд", "Charge"),
            bat.capacity_percent,
            bat.status,
            health_str
        );
        power_group.add(
            &adw::ActionRow::builder()
                .title(tr(lang, "Батарея ноутбука", "Laptop Battery"))
                .subtitle(&subtitle)
                .build(),
        );
    }

    let active_profile = doctor::get_power_profile();
    let profile_row = adw::ActionRow::builder()
        .title(tr(lang, "Режим продуктивності", "Performance Mode"))
        .subtitle(tr(
            lang,
            "Баланс між тишею, автономністю та швидкістю",
            "Balance battery life, noise, and speed",
        ))
        .build();

    let profiles_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .valign(gtk::Align::Center)
        .css_classes(["linked"])
        .build();

    for (label, profile) in [
        (tr(lang, "Економія", "Saver"), doctor::PowerProfile::PowerSaver),
        (tr(lang, "Звичайний", "Balanced"), doctor::PowerProfile::Balanced),
        (tr(lang, "Максимум", "Max"), doctor::PowerProfile::Performance),
    ] {
        let btn = gtk::Button::with_label(label);
        if active_profile == Some(profile) {
            btn.add_css_class("suggested-action");
        }
        let overlay_p = toast_overlay.clone();
        btn.connect_clicked(move |_| {
            let overlay = overlay_p.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res =
                    gtk::gio::spawn_blocking(move || doctor::set_power_profile(profile)).await;
                match res {
                    Ok(Ok(msg)) => show_toast(&overlay, &msg),
                    Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                    Err(_) => show_toast(&overlay, tr(lang, "Помилка зміни режиму", "Failed")),
                }
            });
        });
        profiles_box.append(&btn);
    }
    profile_row.add_suffix(&profiles_box);
    power_group.add(&profile_row);
    content.append(&power_group);

    // 3. Safe Disk Cleaner section
    let clean_group = adw::PreferencesGroup::builder()
        .title(tr(lang, "Безпечне прибирання диска", "Safe Disk Cleaner"))
        .description(tr(
            lang,
            "Видаляє лише тимчасові файли та кеш — ваші документи залишаються недоторканими",
            "Removes only cache and trash — your personal files stay untouched",
        ))
        .build();

    for cat in cleaner::scan_categories() {
        let subtitle = format!(
            "{} · {}: {}",
            cat.description,
            tr(lang, "Можна звільнити", "Can free"),
            cleaner::format_bytes(cat.estimated_bytes)
        );
        let row = adw::ActionRow::builder()
            .title(cat.title)
            .subtitle(&subtitle)
            .build();

        let btn = gtk::Button::builder()
            .label(tr(lang, "Очистити", "Clean"))
            .valign(gtk::Align::Center)
            .build();

        let cat_id = cat.id;
        let cat_title = cat.title;
        let row_clone = row.clone();
        let overlay_c = toast_overlay.clone();

        btn.connect_clicked(move |button| {
            button.set_sensitive(false);
            let btn_clone = button.clone();
            let row_ref = row_clone.clone();
            let overlay = overlay_c.clone();

            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(move || cleaner::clean_category(cat_id)).await;
                btn_clone.set_sensitive(true);
                match res {
                    Ok(Ok(freed)) => {
                        let freed_str = cleaner::format_bytes(freed);
                        row_ref.set_subtitle(&format!(
                            "{}: {freed_str}",
                            tr(lang, "Очищено! Звільнено", "Cleaned! Freed")
                        ));
                        show_toast(&overlay, &format!("{cat_title}: {freed_str}"));
                    }
                    Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                    Err(_) => show_toast(&overlay, tr(lang, "Очищення перервано", "Cancelled")),
                }
            });
        });

        row.add_suffix(&btn);
        clean_group.add(&row);
    }

    content.append(&clean_group);
    scroll.upcast()
}
