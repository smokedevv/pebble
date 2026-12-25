use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::snapshots;

pub fn build_page(window: &adw::ApplicationWindow, toast_overlay: &adw::ToastOverlay) -> gtk::Widget {
    let (scroll, content) = page_container();

    let backend = snapshots::detect_backend();
    let backend_desc = match backend {
        snapshots::SnapshotBackend::Timeshift => "Активний механізм знімків: Timeshift",
        snapshots::SnapshotBackend::Snapper => "Активний механізм знімків: Snapper",
        snapshots::SnapshotBackend::Unavailable => {
            "Для системних точок відновлення встановіть Timeshift або Snapper"
        }
    };

    let restore_group = adw::PreferencesGroup::builder()
        .title("Точки відновлення системи")
        .description(backend_desc)
        .build();

    let label_row = adw::EntryRow::builder()
        .title("Назва точки (наприклад, «Перед оновленням»)")
        .build();
    restore_group.add(&label_row);

    let create_row = adw::ActionRow::builder()
        .title("Зберегти поточний стан системи")
        .subtitle("Дозволить повернути систему назад, якщо щось піде не так")
        .build();

    let create_btn = gtk::Button::builder()
        .label("Створити точку зараз")
        .valign(gtk::Align::Center)
        .css_classes(["suggested-action"])
        .build();

    let label_entry = label_row.clone();
    let overlay_snap = toast_overlay.clone();
    create_btn.connect_clicked(move |btn| {
        let label = label_entry.text().to_string();
        btn.set_sensitive(false);
        show_toast(&overlay_snap, "Створення точки відновлення...");
        let btn_clone = btn.clone();
        let overlay = overlay_snap.clone();
        gtk::glib::MainContext::default().spawn_local(async move {
            let res =
                gtk::gio::spawn_blocking(move || snapshots::create_restore_point(&label)).await;
            btn_clone.set_sensitive(true);
            match res {
                Ok(Ok(msg)) => show_toast(&overlay, &msg),
                Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                Err(_) => show_toast(&overlay, "Операцію перервано"),
            }
        });
    });

    create_row.add_suffix(&create_btn);
    restore_group.add(&create_row);
    content.append(&restore_group);

    let backup_group = adw::PreferencesGroup::builder()
        .title("Резервна копія особистих файлів")
        .description("Швидке копіювання Документів, Зображень та Робочого столу на флешку або інший диск")
        .build();

    let backup_row = adw::ActionRow::builder()
        .title("Зробити копію моїх файлів")
        .subtitle("Оберіть папку на зовнішньому диску або флешці")
        .build();

    let backup_btn = gtk::Button::builder()
        .label("Обрати папку…")
        .valign(gtk::Align::Center)
        .build();

    let win_clone = window.clone();
    let overlay_bkp = toast_overlay.clone();
    backup_btn.connect_clicked(move |_| {
        let dialog = gtk::FileDialog::builder()
            .title("Оберіть папку для збереження копії")
            .build();
        let overlay = overlay_bkp.clone();
        dialog.select_folder(Some(&win_clone), gtk::gio::Cancellable::NONE, move |res| {
            if let Ok(folder) = res {
                if let Some(path) = folder.path() {
                    show_toast(&overlay, "Копіювання особистих файлів...");
                    let overlay_done = overlay.clone();
                    gtk::glib::MainContext::default().spawn_local(async move {
                        let out =
                            gtk::gio::spawn_blocking(move || snapshots::backup_personal_files(&path))
                                .await;
                        match out {
                            Ok(Ok(msg)) => show_toast(&overlay_done, &msg),
                            Ok(Err(err)) => show_toast(&overlay_done, &format!("Помилка: {err}")),
                            Err(_) => show_toast(&overlay_done, "Копіювання перервано"),
                        }
                    });
                }
            }
        });
    });

    backup_row.add_suffix(&backup_btn);
    backup_group.add(&backup_row);
    content.append(&backup_group);

    scroll.upcast()
}
