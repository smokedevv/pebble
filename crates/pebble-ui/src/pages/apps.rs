use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::apps::{self, AppStatus, InstallSource, SystemAppInventory};
use std::cell::RefCell;
use std::rc::Rc;

const APP_CATEGORIES: &[&str] = &[
    "Усі",
    "Інтернет",
    "Спілкування",
    "Робота",
    "Медіа",
    "Ігри",
];

pub fn build_page(window: &adw::ApplicationWindow, toast_overlay: &adw::ToastOverlay) -> gtk::Widget {
    let (scroll, content) = page_container();

    // 1. Universal local file installer
    let local_group = adw::PreferencesGroup::builder()
        .title("Універсальний інсталятор")
        .description(
            "Оберіть завантажений файл (.deb, .rpm, .AppImage, .flatpakref або архів) — Pebble встановить його автоматично.",
        )
        .build();

    let pick_row = adw::ActionRow::builder()
        .title("Встановити програму з файлу")
        .subtitle("Працює без команд у терміналі та додає ярлик у меню")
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

    // 2. Catalog header + search + category chips
    let catalog_header = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .build();

    let catalog_title = gtk::Label::builder()
        .label("Базовий каталог програм")
        .xalign(0.0)
        .hexpand(true)
        .css_classes(["heading"])
        .build();

    let refresh_btn = gtk::Button::builder()
        .icon_name("view-refresh-symbolic")
        .tooltip_text("Перевірити встановлені програми та оновлення")
        .css_classes(["flat"])
        .build();

    catalog_header.append(&catalog_title);
    catalog_header.append(&refresh_btn);
    content.append(&catalog_header);

    let search = gtk::SearchEntry::builder()
        .placeholder_text("Пошук програми...")
        .hexpand(true)
        .build();
    content.append(&search);

    let chips_flow = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(6)
        .row_spacing(6)
        .min_children_per_line(2)
        .max_children_per_line(6)
        .build();

    let list_box = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();

    let inventory: Rc<RefCell<SystemAppInventory>> =
        Rc::new(RefCell::new(SystemAppInventory::default()));
    let active_category: Rc<RefCell<String>> = Rc::new(RefCell::new("Усі".into()));
    let active_query: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let chip_buttons: Rc<RefCell<Vec<(String, gtk::Button)>>> = Rc::new(RefCell::new(Vec::new()));

    for cat in APP_CATEGORIES {
        let chip = gtk::Button::builder()
            .label(*cat)
            .css_classes(if *cat == "Усі" {
                vec!["pebble-chip", "pebble-chip-active"]
            } else {
                vec!["pebble-chip", "flat"]
            })
            .build();

        let cat_name = (*cat).to_string();
        let active_cat_ref = active_category.clone();
        let active_q_ref = active_query.clone();
        let inv_ref = inventory.clone();
        let list_ref = list_box.clone();
        let overlay_ref = toast_overlay.clone();
        let chips_ref = chip_buttons.clone();

        chip.connect_clicked(move |_| {
            *active_cat_ref.borrow_mut() = cat_name.clone();
            for (name, btn) in chips_ref.borrow().iter() {
                if name == &cat_name {
                    btn.remove_css_class("flat");
                    btn.add_css_class("pebble-chip-active");
                } else {
                    btn.remove_css_class("pebble-chip-active");
                    btn.add_css_class("flat");
                }
            }
            render_catalog(
                &list_ref,
                &inv_ref.borrow(),
                &active_cat_ref.borrow(),
                &active_q_ref.borrow(),
                &overlay_ref,
            );
        });

        chip_buttons.borrow_mut().push(((*cat).to_string(), chip.clone()));
        chips_flow.insert(&chip, -1);
    }
    content.append(&chips_flow);

    // Loading state while scanning APT/Snap/Flatpak in background
    let loading_row = adw::ActionRow::builder()
        .title("Перевірка встановлених програм…")
        .subtitle("Скануємо Flatpak, Snap та APT")
        .build();
    list_box.append(&loading_row);
    content.append(&list_box);

    // Initial background scan
    trigger_scan(
        &list_box,
        &inventory,
        &active_category,
        &active_query,
        toast_overlay,
        &refresh_btn,
        false,
    );

    // Refresh button handler
    {
        let list_ref = list_box.clone();
        let inv_ref = inventory.clone();
        let cat_ref = active_category.clone();
        let q_ref = active_query.clone();
        let overlay_ref = toast_overlay.clone();
        refresh_btn.connect_clicked(move |btn| {
            trigger_scan(&list_ref, &inv_ref, &cat_ref, &q_ref, &overlay_ref, btn, true);
        });
    }

    // Live search handler
    {
        let list_ref = list_box.clone();
        let inv_ref = inventory.clone();
        let cat_ref = active_category.clone();
        let q_ref = active_query.clone();
        let overlay_ref = toast_overlay.clone();
        search.connect_search_changed(move |entry| {
            *q_ref.borrow_mut() = entry.text().to_string();
            render_catalog(
                &list_ref,
                &inv_ref.borrow(),
                &cat_ref.borrow(),
                &q_ref.borrow(),
                &overlay_ref,
            );
        });
    }

    scroll.upcast()
}

fn trigger_scan(
    list_box: &gtk::ListBox,
    inventory: &Rc<RefCell<SystemAppInventory>>,
    active_category: &Rc<RefCell<String>>,
    active_query: &Rc<RefCell<String>>,
    toast_overlay: &adw::ToastOverlay,
    refresh_btn: &gtk::Button,
    notify_done: bool,
) {
    refresh_btn.set_sensitive(false);
    let list_ref = list_box.clone();
    let inv_ref = inventory.clone();
    let cat_ref = active_category.clone();
    let q_ref = active_query.clone();
    let overlay_ref = toast_overlay.clone();
    let btn_ref = refresh_btn.clone();

    gtk::glib::MainContext::default().spawn_local(async move {
        let scanned = gtk::gio::spawn_blocking(SystemAppInventory::scan).await;
        btn_ref.set_sensitive(true);
        if let Ok(inv) = scanned {
            *inv_ref.borrow_mut() = inv;
            render_catalog(
                &list_ref,
                &inv_ref.borrow(),
                &cat_ref.borrow(),
                &q_ref.borrow(),
                &overlay_ref,
            );
            if notify_done {
                show_toast(&overlay_ref, "Список програм оновлено");
            }
        }
    });
}

fn render_catalog(
    list_box: &gtk::ListBox,
    inv: &SystemAppInventory,
    category: &str,
    query: &str,
    toast_overlay: &adw::ToastOverlay,
) {
    while let Some(child) = list_box.first_child() {
        list_box.remove(&child);
    }

    let q = query.trim().to_lowercase();
    let apps_list: Vec<_> = apps::starter_catalog()
        .into_iter()
        .filter(|app| category == "Усі" || app.category == category)
        .filter(|app| {
            q.is_empty()
                || app.name.to_lowercase().contains(&q)
                || app.summary.to_lowercase().contains(&q)
                || app.category.to_lowercase().contains(&q)
        })
        .collect();

    if apps_list.is_empty() {
        list_box.append(
            &adw::ActionRow::builder()
                .title("Програм не знайдено")
                .subtitle("Спробуйте змінити фільтр або пошуковий запит")
                .build(),
        );
        return;
    }

    for app in apps_list {
        let status = inv.status_of(&app);
        let subtitle = match status {
            AppStatus::NotInstalled => format!("{} · {}", app.category, app.summary),
            AppStatus::UpToDate(src) => {
                format!("{} · {} ({})", app.summary, "Встановлено", src.label())
            }
            AppStatus::UpdateAvailable(src) => {
                format!("{} · Доступне оновлення ({})", app.summary, src.label())
            }
        };

        let row = adw::ActionRow::builder()
            .title(app.name)
            .subtitle(&subtitle)
            .build();

        let icon = gtk::Image::builder()
            .icon_name(app.icon_name)
            .pixel_size(20)
            .valign(gtk::Align::Center)
            .css_classes(["dim-label"])
            .build();
        row.add_prefix(&icon);

        let controls = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(8)
            .valign(gtk::Align::Center)
            .build();

        match status {
            AppStatus::NotInstalled => {
                let btn = gtk::Button::builder().label("Встановити").build();
                let app_clone = app.clone();
                let overlay_c = toast_overlay.clone();
                let row_c = row.clone();
                btn.connect_clicked(move |b| {
                    b.set_sensitive(false);
                    b.set_label("Встановлення…");
                    show_toast(&overlay_c, &format!("Встановлення {}...", app_clone.name));
                    let app_bg = app_clone.clone();
                    let b_c = b.clone();
                    let r_c = row_c.clone();
                    let ov = overlay_c.clone();
                    gtk::glib::MainContext::default().spawn_local(async move {
                        let res =
                            gtk::gio::spawn_blocking(move || apps::install_catalog_app(&app_bg))
                                .await;
                        match res {
                            Ok(Ok(msg)) => {
                                b_c.set_label("Актуально");
                                b_c.set_sensitive(false);
                                r_c.set_subtitle(&msg);
                                show_toast(&ov, &msg);
                            }
                            Ok(Err(err)) => {
                                b_c.set_sensitive(true);
                                b_c.set_label("Встановити");
                                show_toast(&ov, &format!("{err}"));
                            }
                            Err(_) => {
                                b_c.set_sensitive(true);
                                b_c.set_label("Встановити");
                            }
                        }
                    });
                });
                controls.append(&btn);
            }
            AppStatus::UpdateAvailable(src) => {
                let btn = gtk::Button::builder()
                    .label("Оновити")
                    .css_classes(["suggested-action"])
                    .build();
                let app_clone = app.clone();
                let overlay_c = toast_overlay.clone();
                let row_c = row.clone();
                btn.connect_clicked(move |b| {
                    b.set_sensitive(false);
                    b.set_label("Оновлення…");
                    show_toast(&overlay_c, &format!("Оновлення {}...", app_clone.name));
                    let app_bg = app_clone.clone();
                    let b_c = b.clone();
                    let r_c = row_c.clone();
                    let ov = overlay_c.clone();
                    gtk::glib::MainContext::default().spawn_local(async move {
                        let res = gtk::gio::spawn_blocking(move || {
                            apps::update_catalog_app(&app_bg, src)
                        })
                        .await;
                        match res {
                            Ok(Ok(msg)) => {
                                b_c.set_label("Актуально");
                                b_c.remove_css_class("suggested-action");
                                b_c.set_sensitive(false);
                                r_c.set_subtitle(&msg);
                                show_toast(&ov, &msg);
                            }
                            Ok(Err(err)) => {
                                b_c.set_sensitive(true);
                                b_c.set_label("Оновити");
                                show_toast(&ov, &format!("{err}"));
                            }
                            Err(_) => {
                                b_c.set_sensitive(true);
                                b_c.set_label("Оновити");
                            }
                        }
                    });
                });
                controls.append(&btn);
            }
            AppStatus::UpToDate(src) => {
                let pill = gtk::Label::builder()
                    .label("Актуально")
                    .css_classes(["pebble-pill-healthy"])
                    .build();
                controls.append(&pill);

                if src != InstallSource::System {
                    let remove_btn = gtk::Button::builder()
                        .icon_name("user-trash-symbolic")
                        .tooltip_text(format!("Видалити {}", app.name))
                        .css_classes(["flat"])
                        .build();
                    let app_clone = app.clone();
                    let overlay_c = toast_overlay.clone();
                    let pill_c = pill.clone();
                    let row_c = row.clone();
                    remove_btn.connect_clicked(move |b| {
                        b.set_sensitive(false);
                        show_toast(&overlay_c, &format!("Видалення {}...", app_clone.name));
                        let app_bg = app_clone.clone();
                        let b_c = b.clone();
                        let p_c = pill_c.clone();
                        let r_c = row_c.clone();
                        let ov = overlay_c.clone();
                        gtk::glib::MainContext::default().spawn_local(async move {
                            let res = gtk::gio::spawn_blocking(move || {
                                apps::uninstall_catalog_app(&app_bg, src)
                            })
                            .await;
                            match res {
                                Ok(Ok(msg)) => {
                                    p_c.set_label("Видалено");
                                    p_c.remove_css_class("pebble-pill-healthy");
                                    p_c.add_css_class("dim-label");
                                    b_c.set_visible(false);
                                    r_c.set_subtitle(&msg);
                                    show_toast(&ov, &msg);
                                }
                                Ok(Err(err)) => {
                                    b_c.set_sensitive(true);
                                    show_toast(&ov, &format!("{err}"));
                                }
                                Err(_) => b_c.set_sensitive(true),
                            }
                        });
                    });
                    controls.append(&remove_btn);
                }
            }
        }

        row.add_suffix(&controls);
        list_box.append(&row);
    }
}
