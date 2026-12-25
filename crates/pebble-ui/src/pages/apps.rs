use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::apps;

pub fn build_page(window: &adw::ApplicationWindow, toast_overlay: &adw::ToastOverlay) -> gtk::Widget {
    let (scroll, content) = page_container();

    let local_group = adw::PreferencesGroup::builder()
        .title("Універсальний інсталятор")
        .description(
            "Оберіть завантажений файл (.deb, .rpm, .AppImage, .flatpakref або архів) — Pebble встановить його автоматично.",
        )
        .build();

    let pick_row = adw::ActionRow::builder()
        .title("Встановити програму з файлу")
        .subtitle("Підтримує популярні формати Linux без команд у терміналі")
        .build();

    let pick_btn = gtk::Button::builder()
        .label("Обрати файл…")
        .valign(gtk::Align::Center)
        .css_classes(["suggested-action"])
        .build();

    let win_clone = window.clone();
    let overlay_pick = toast_overlay.clone();
    pick_btn.connect_clicked(move |_| {
        let dialog = gtk::FileDialog::builder()
            .title("Оберіть файл інсталятора")
            .build();
        let overlay = overlay_pick.clone();
        dialog.open(Some(&win_clone), gtk::gio::Cancellable::NONE, move |res| {
            if let Ok(file) = res {
                if let Some(path) = file.path() {
                    show_toast(&overlay, "Встановлення файлу...");
                    let overlay_done = overlay.clone();
                    gtk::glib::MainContext::default().spawn_local(async move {
                        let out =
                            gtk::gio::spawn_blocking(move || apps::install_local_package(&path))
                                .await;
                        match out {
                            Ok(Ok(msg)) => show_toast(&overlay_done, &msg),
                            Ok(Err(err)) => show_toast(&overlay_done, &format!("Помилка: {err}")),
                            Err(_) => show_toast(&overlay_done, "Встановлення перервано"),
                        }
                    });
                }
            }
        });
    });

    pick_row.add_suffix(&pick_btn);
    local_group.add(&pick_row);
    content.append(&local_group);

    let catalog_group = adw::PreferencesGroup::builder()
        .title("Базовий каталог програм")
        .description("Перевірені програми на щодень (встановлюються через Flatpak)")
        .build();

    let installed = apps::installed_flatpak_ids();

    for app in apps::starter_catalog() {
        let is_installed = installed.contains(app.flatpak_id);
        let subtitle = format!("{} · {}", app.category, app.summary);
        let row = adw::ActionRow::builder()
            .title(app.name)
            .subtitle(&subtitle)
            .build();

        let btn = gtk::Button::builder()
            .label(if is_installed {
                "Видалити"
            } else {
                "Встановити"
            })
            .valign(gtk::Align::Center)
            .css_classes([if is_installed {
                "destructive-action"
            } else {
                "suggested-action"
            }])
            .build();

        let flatpak_id = app.flatpak_id.to_string();
        let app_name = app.name.to_string();
        let overlay_app = toast_overlay.clone();

        btn.connect_clicked(move |button| {
            let currently_remove = button.label().as_deref() == Some("Видалити");
            button.set_sensitive(false);
            show_toast(
                &overlay_app,
                &if currently_remove {
                    format!("Видалення {app_name}...")
                } else {
                    format!("Встановлення {app_name}...")
                },
            );

            let id = flatpak_id.clone();
            let name = app_name.clone();
            let btn_clone = button.clone();
            let overlay = overlay_app.clone();

            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(move || {
                    if currently_remove {
                        apps::uninstall_catalog_app(&id)
                    } else {
                        apps::install_catalog_app(&id)
                    }
                })
                .await;

                btn_clone.set_sensitive(true);
                match res {
                    Ok(Ok(_)) => {
                        if currently_remove {
                            btn_clone.set_label("Встановити");
                            btn_clone.remove_css_class("destructive-action");
                            btn_clone.add_css_class("suggested-action");
                            show_toast(&overlay, &format!("{name} видалено"));
                        } else {
                            btn_clone.set_label("Видалити");
                            btn_clone.remove_css_class("suggested-action");
                            btn_clone.add_css_class("destructive-action");
                            show_toast(&overlay, &format!("{name} успішно встановлено"));
                        }
                    }
                    Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                    Err(_) => show_toast(&overlay, "Операцію перервано"),
                }
            });
        });

        row.add_suffix(&btn);
        catalog_group.add(&row);
    }

    content.append(&catalog_group);
    scroll.upcast()
}
