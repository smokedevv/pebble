use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::{apps, cleaner, doctor, snapshots, sys};

pub fn build_page(toast_overlay: &adw::ToastOverlay) -> gtk::Widget {
    let (scroll, content) = page_container();

    let overview = sys::collect_system_overview();
    let checks = doctor::run_quick_checkup();
    let issues = checks
        .iter()
        .filter(|c| c.status != doctor::HealthStatus::Healthy)
        .count();

    let (hero_title, hero_desc, hero_icon) = if issues == 0 {
        (
            "Система в чудовому стані",
            "Усі основні перевірки пройдені. Ви можете оновити програми або створити точку відновлення в один клік.",
            "emblem-ok-symbolic",
        )
    } else {
        (
            "Є кілька порад для системи",
            "Перегляньте розділ «Лікар і Прибирання», щоб швидко й безпечно виправити дрібні зауваження.",
            "dialog-warning-symbolic",
        )
    };

    let status_page = adw::StatusPage::builder()
        .icon_name(hero_icon)
        .title(hero_title)
        .description(hero_desc)
        .vexpand(false)
        .build();

    let actions_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .halign(gtk::Align::Center)
        .build();

    let update_btn = gtk::Button::builder()
        .label("Оновити все")
        .css_classes(["suggested-action", "pill"])
        .build();

    let overlay_upd = toast_overlay.clone();
    update_btn.connect_clicked(move |btn| {
        btn.set_sensitive(false);
        show_toast(&overlay_upd, "Запуск оновлення системи та програм...");
        let btn_clone = btn.clone();
        let overlay = overlay_upd.clone();
        gtk::glib::MainContext::default().spawn_local(async move {
            let res = gtk::gio::spawn_blocking(apps::run_all_updates).await;
            btn_clone.set_sensitive(true);
            match res {
                Ok(Ok(msg)) => show_toast(&overlay, &msg),
                Ok(Err(err)) => show_toast(&overlay, &format!("Не вдалося оновити: {err}")),
                Err(_) => show_toast(&overlay, "Фонове завдання перервано"),
            }
        });
    });

    let snap_btn = gtk::Button::builder()
        .label("Створити точку відновлення")
        .css_classes(["pill"])
        .build();

    let overlay_snap = toast_overlay.clone();
    snap_btn.connect_clicked(move |btn| {
        btn.set_sensitive(false);
        show_toast(&overlay_snap, "Створення точки відновлення...");
        let btn_clone = btn.clone();
        let overlay = overlay_snap.clone();
        gtk::glib::MainContext::default().spawn_local(async move {
            let res = gtk::gio::spawn_blocking(|| {
                snapshots::create_restore_point("Швидка точка Pebble")
            })
            .await;
            btn_clone.set_sensitive(true);
            match res {
                Ok(Ok(msg)) => show_toast(&overlay, &msg),
                Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                Err(_) => show_toast(&overlay, "Фонове завдання перервано"),
            }
        });
    });

    actions_box.append(&update_btn);
    actions_box.append(&snap_btn);
    status_page.set_child(Some(&actions_box));
    content.append(&status_page);

    let sys_group = adw::PreferencesGroup::builder()
        .title("Ваш комп'ютер")
        .description("Коротке зведення без зайвих технічних деталей")
        .build();

    sys_group.add(
        &adw::ActionRow::builder()
            .title("Операційна система")
            .subtitle(&overview.distro_name)
            .build(),
    );
    sys_group.add(
        &adw::ActionRow::builder()
            .title("Робоче середовище")
            .subtitle(&overview.desktop_env)
            .build(),
    );

    if overview.total_ram_bytes > 0 {
        let used = overview
            .total_ram_bytes
            .saturating_sub(overview.available_ram_bytes);
        let ram_text = format!(
            "Зайнято {} із {}",
            cleaner::format_bytes(used),
            cleaner::format_bytes(overview.total_ram_bytes)
        );
        sys_group.add(
            &adw::ActionRow::builder()
                .title("Оперативна пам'ять")
                .subtitle(&ram_text)
                .build(),
        );
    }

    if overview.disk_total_bytes > 0 {
        let disk_text = format!(
            "Вільно {} із {}",
            cleaner::format_bytes(overview.disk_free_bytes),
            cleaner::format_bytes(overview.disk_total_bytes)
        );
        sys_group.add(
            &adw::ActionRow::builder()
                .title("Основний диск")
                .subtitle(&disk_text)
                .build(),
        );
    }

    content.append(&sys_group);
    scroll.upcast()
}
