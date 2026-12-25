use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::{cleaner, doctor};

pub fn build_page(toast_overlay: &adw::ToastOverlay) -> gtk::Widget {
    let (scroll, content) = page_container();

    // 1. Health checkup section
    let health_group = adw::PreferencesGroup::builder()
        .title("Лікар системи")
        .description("Зрозуміла діагностика без терміналу та безпечне автовиправлення")
        .build();

    for check in doctor::run_quick_checkup() {
        let row = adw::ActionRow::builder()
            .title(&check.title)
            .subtitle(&check.message)
            .build();

        let (pill_text, pill_class) = match check.status {
            doctor::HealthStatus::Healthy => ("Добре", "pebble-pill-healthy"),
            doctor::HealthStatus::Warning => ("Увага", "pebble-pill-warning"),
            doctor::HealthStatus::Issue => ("Проблема", "pebble-pill-issue"),
        };

        let pill = gtk::Label::builder()
            .label(pill_text)
            .valign(gtk::Align::Center)
            .css_classes([pill_class])
            .build();
        row.add_suffix(&pill);

        if check.can_autofix {
            let fix_btn = gtk::Button::builder()
                .label("Виправити")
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
                        Ok(Err(err)) => show_toast(&overlay, &format!("Не вдалося: {err}")),
                        Err(_) => show_toast(&overlay, "Операцію перервано"),
                    }
                });
            });
            row.add_suffix(&fix_btn);
        }

        health_group.add(&row);
    }
    content.append(&health_group);

    // 2. Battery & Power profile section
    let power_group = adw::PreferencesGroup::builder()
        .title("Батарея та живлення")
        .build();

    if let Some(bat) = doctor::read_battery_info() {
        let health_str = bat
            .health_percent
            .map(|h| format!(" · Здоров'я акумулятора: {h}%"))
            .unwrap_or_default();
        let subtitle = format!("Заряд: {}% ({}){}", bat.capacity_percent, bat.status, health_str);
        power_group.add(
            &adw::ActionRow::builder()
                .title("Батарея ноутбука")
                .subtitle(&subtitle)
                .build(),
        );
    }

    let active_profile = doctor::get_power_profile();
    let profile_row = adw::ActionRow::builder()
        .title("Режим продуктивності")
        .subtitle("Баланс між тишею, автономністю та швидкістю")
        .build();

    let profiles_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .valign(gtk::Align::Center)
        .css_classes(["linked"])
        .build();

    for (label, profile) in [
        ("Економія", doctor::PowerProfile::PowerSaver),
        ("Звичайний", doctor::PowerProfile::Balanced),
        ("Максимум", doctor::PowerProfile::Performance),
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
                    Err(_) => show_toast(&overlay, "Помилка зміни режиму"),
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
        .title("Безпечне прибирання диска")
        .description("Видаляє лише тимчасові файли та кеш — ваші документи залишаються недоторканими")
        .build();

    for cat in cleaner::scan_categories() {
        let subtitle = format!(
            "{} · Можна звільнити: {}",
            cat.description,
            cleaner::format_bytes(cat.estimated_bytes)
        );
        let row = adw::ActionRow::builder()
            .title(cat.title)
            .subtitle(&subtitle)
            .build();

        let btn = gtk::Button::builder()
            .label("Очистити")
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
                        row_ref.set_subtitle(&format!("Очищено! Звільнено: {freed_str}"));
                        show_toast(&overlay, &format!("{cat_title}: звільнено {freed_str}"));
                    }
                    Ok(Err(err)) => show_toast(&overlay, &format!("Помилка очищення: {err}")),
                    Err(_) => show_toast(&overlay, "Очищення перервано"),
                }
            });
        });

        row.add_suffix(&btn);
        clean_group.add(&row);
    }

    content.append(&clean_group);
    scroll.upcast()
}
