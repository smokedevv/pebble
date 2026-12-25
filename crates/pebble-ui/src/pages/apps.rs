use crate::i18n::tr;
use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::apps::{self, AppStatus, InstallSource, SystemAppInventory};
use pebble_core::settings::Language;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

const APP_CATEGORIES: &[&str] = &[
    "Усі",
    "Інтернет",
    "Спілкування",
    "Робота",
    "Медіа",
    "Ігри",
];

pub fn build_page(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    lang: Language,
) -> gtk::Widget {
    let (scroll, content) = page_container();

    // 1. Universal Drag & Drop + File Picker Installer Zone
    let drop_zone = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(14)
        .valign(gtk::Align::Center)
        .css_classes(["pebble-drop-zone"])
        .build();

    let drop_icon = gtk::Image::builder()
        .icon_name("document-open-symbolic")
        .pixel_size(26)
        .valign(gtk::Align::Center)
        .css_classes(["dim-label"])
        .build();

    let drop_text = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(3)
        .hexpand(true)
        .build();

    drop_text.append(
        &gtk::Label::builder()
            .label(tr(
                lang,
                "Перетягніть файл сюди або оберіть вручну",
                "Drag & drop a package file here or browse",
            ))
            .xalign(0.0)
            .wrap(true)
            .css_classes(["heading"])
            .build(),
    );
    drop_text.append(
        &gtk::Label::builder()
            .label(tr(
                lang,
                "Підтримує .deb, .rpm, .AppImage, .flatpakref та архіви — встановлює без терміналу",
                "Supports .deb, .rpm, .AppImage, .flatpakref, and archives — no terminal needed",
            ))
            .xalign(0.0)
            .wrap(true)
            .css_classes(["caption", "dim-label"])
            .build(),
    );

    let pick_btn = gtk::Button::builder()
        .label(tr(lang, "Обрати файл…", "Browse…"))
        .valign(gtk::Align::Center)
        .css_classes(["suggested-action"])
        .build();

    drop_zone.append(&drop_icon);
    drop_zone.append(&drop_text);
    drop_zone.append(&pick_btn);

    // Attach GTK4 DropTarget for drag-and-drop package installation
    let drop_target =
        gtk::DropTarget::new(gtk::gio::File::static_type(), gtk::gdk::DragAction::COPY);
    {
        let zone_enter = drop_zone.clone();
        drop_target.connect_enter(move |_, _, _| {
            zone_enter.add_css_class("pebble-drop-zone-hover");
            gtk::gdk::DragAction::COPY
        });
    }
    {
        let zone_leave = drop_zone.clone();
        drop_target.connect_leave(move |_| {
            zone_leave.remove_css_class("pebble-drop-zone-hover");
        });
    }
    {
        let zone_drop = drop_zone.clone();
        let overlay_drop = toast_overlay.clone();
        drop_target.connect_drop(move |_, value, _, _| {
            zone_drop.remove_css_class("pebble-drop-zone-hover");
            if let Ok(file) = value.get::<gtk::gio::File>() {
                if let Some(path) = file.path() {
                    install_dropped_or_picked_file(path, &overlay_drop, lang);
                    return true;
                }
            }
            false
        });
    }
    drop_zone.add_controller(drop_target);

    let win_clone = window.clone();
    let overlay_pick = toast_overlay.clone();
    pick_btn.connect_clicked(move |_| {
        let dialog = gtk::FileDialog::builder()
            .title(tr(
                lang,
                "Оберіть файл інсталятора",
                "Select installer package",
            ))
            .build();
        let overlay = overlay_pick.clone();
        dialog.open(Some(&win_clone), gtk::gio::Cancellable::NONE, move |res| {
            if let Ok(file) = res {
                if let Some(path) = file.path() {
                    install_dropped_or_picked_file(path, &overlay, lang);
                }
            }
        });
    });

    content.append(&drop_zone);

    // 2. Catalog header + search + category chips
    let catalog_header = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .build();

    catalog_header.append(
        &gtk::Label::builder()
            .label(tr(lang, "Базовий каталог програм", "Essential Apps Catalog"))
            .xalign(0.0)
            .hexpand(true)
            .css_classes(["heading"])
            .build(),
    );

    let refresh_btn = gtk::Button::builder()
        .icon_name("view-refresh-symbolic")
        .tooltip_text(tr(
            lang,
            "Перевірити встановлені програми та оновлення",
            "Refresh installed apps and updates",
        ))
        .css_classes(["flat"])
        .build();

    catalog_header.append(&refresh_btn);
    content.append(&catalog_header);

    let search = gtk::SearchEntry::builder()
        .placeholder_text(tr(lang, "Пошук програми...", "Search apps..."))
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
                lang,
            );
        });

        chip_buttons
            .borrow_mut()
            .push(((*cat).to_string(), chip.clone()));
        chips_flow.insert(&chip, -1);
    }
    content.append(&chips_flow);

    list_box.append(
        &adw::ActionRow::builder()
            .title(tr(
                lang,
                "Перевірка встановлених програм…",
                "Scanning installed apps…",
            ))
            .subtitle("Flatpak · Snap · APT")
            .build(),
    );
    content.append(&list_box);

    trigger_scan(
        &list_box,
        &inventory,
        &active_category,
        &active_query,
        toast_overlay,
        &refresh_btn,
        false,
        lang,
    );

    {
        let list_ref = list_box.clone();
        let inv_ref = inventory.clone();
        let cat_ref = active_category.clone();
        let q_ref = active_query.clone();
        let overlay_ref = toast_overlay.clone();
        refresh_btn.connect_clicked(move |btn| {
            trigger_scan(
                &list_ref,
                &inv_ref,
                &cat_ref,
                &q_ref,
                &overlay_ref,
                btn,
                true,
                lang,
            );
        });
    }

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
                lang,
            );
        });
    }

    scroll.upcast()
}

fn install_dropped_or_picked_file(
    path: PathBuf,
    toast_overlay: &adw::ToastOverlay,
    lang: Language,
) {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file")
        .to_string();
    show_toast(
        toast_overlay,
        &format!("{} {name}...", tr(lang, "Встановлення", "Installing")),
    );
    let overlay_done = toast_overlay.clone();
    gtk::glib::MainContext::default().spawn_local(async move {
        let out = gtk::gio::spawn_blocking(move || apps::install_local_package(&path)).await;
        match out {
            Ok(Ok(msg)) => show_toast(&overlay_done, &msg),
            Ok(Err(err)) => show_toast(&overlay_done, &format!("{err}")),
            Err(_) => show_toast(&overlay_done, tr(lang, "Встановлення перервано", "Cancelled")),
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn trigger_scan(
    list_box: &gtk::ListBox,
    inventory: &Rc<RefCell<SystemAppInventory>>,
    active_category: &Rc<RefCell<String>>,
    active_query: &Rc<RefCell<String>>,
    toast_overlay: &adw::ToastOverlay,
    refresh_btn: &gtk::Button,
    notify_done: bool,
    lang: Language,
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
                lang,
            );
            if notify_done {
                show_toast(
                    &overlay_ref,
                    tr(lang, "Список програм оновлено", "App list refreshed"),
                );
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
    lang: Language,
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
                .title(tr(lang, "Програм не знайдено", "No apps found"))
                .subtitle(tr(
                    lang,
                    "Спробуйте змінити фільтр або пошуковий запит",
                    "Try another category or search query",
                ))
                .build(),
        );
        return;
    }

    for app in apps_list {
        let status = inv.status_of(&app);
        let subtitle = match status {
            AppStatus::NotInstalled => format!("{} · {}", app.category, app.summary),
            AppStatus::UpToDate(src) => format!(
                "{} · {} ({})",
                app.summary,
                tr(lang, "Встановлено", "Installed"),
                src.label()
            ),
            AppStatus::UpdateAvailable(src) => format!(
                "{} · {} ({})",
                app.summary,
                tr(lang, "Доступне оновлення", "Update available"),
                src.label()
            ),
        };

        let row = adw::ActionRow::builder()
            .title(app.name)
            .subtitle(&subtitle)
            .build();

        row.add_prefix(
            &gtk::Image::builder()
                .icon_name(app.icon_name)
                .pixel_size(20)
                .valign(gtk::Align::Center)
                .css_classes(["dim-label"])
                .build(),
        );

        let controls = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(8)
            .valign(gtk::Align::Center)
            .build();

        match status {
            AppStatus::NotInstalled => {
                let btn = gtk::Button::builder()
                    .label(tr(lang, "Встановити", "Install"))
                    .build();
                let app_clone = app.clone();
                let overlay_c = toast_overlay.clone();
                let row_c = row.clone();
                btn.connect_clicked(move |b| {
                    b.set_sensitive(false);
                    b.set_label(tr(lang, "Встановлення…", "Installing…"));
                    show_toast(
                        &overlay_c,
                        &format!(
                            "{} {}...",
                            tr(lang, "Встановлення", "Installing"),
                            app_clone.name
                        ),
                    );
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
                                b_c.set_label(tr(lang, "Актуально", "Up to date"));
                                b_c.set_sensitive(false);
                                r_c.set_subtitle(&msg);
                                show_toast(&ov, &msg);
                            }
                            Ok(Err(err)) => {
                                b_c.set_sensitive(true);
                                b_c.set_label(tr(lang, "Встановити", "Install"));
                                show_toast(&ov, &format!("{err}"));
                            }
                            Err(_) => {
                                b_c.set_sensitive(true);
                                b_c.set_label(tr(lang, "Встановити", "Install"));
                            }
                        }
                    });
                });
                controls.append(&btn);
            }
            AppStatus::UpdateAvailable(src) => {
                let btn = gtk::Button::builder()
                    .label(tr(lang, "Оновити", "Update"))
                    .css_classes(["suggested-action"])
                    .build();
                let app_clone = app.clone();
                let overlay_c = toast_overlay.clone();
                let row_c = row.clone();
                btn.connect_clicked(move |b| {
                    b.set_sensitive(false);
                    b.set_label(tr(lang, "Оновлення…", "Updating…"));
                    show_toast(
                        &overlay_c,
                        &format!("{} {}...", tr(lang, "Оновлення", "Updating"), app_clone.name),
                    );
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
                                b_c.set_label(tr(lang, "Актуально", "Up to date"));
                                b_c.remove_css_class("suggested-action");
                                b_c.set_sensitive(false);
                                r_c.set_subtitle(&msg);
                                show_toast(&ov, &msg);
                            }
                            Ok(Err(err)) => {
                                b_c.set_sensitive(true);
                                b_c.set_label(tr(lang, "Оновити", "Update"));
                                show_toast(&ov, &format!("{err}"));
                            }
                            Err(_) => {
                                b_c.set_sensitive(true);
                                b_c.set_label(tr(lang, "Оновити", "Update"));
                            }
                        }
                    });
                });
                controls.append(&btn);
            }
            AppStatus::UpToDate(src) => {
                let pill = gtk::Label::builder()
                    .label(tr(lang, "Актуально", "Up to date"))
                    .css_classes(["pebble-pill-healthy"])
                    .build();
                controls.append(&pill);

                if src != InstallSource::System {
                    let remove_btn = gtk::Button::builder()
                        .icon_name("user-trash-symbolic")
                        .tooltip_text(format!(
                            "{} {}",
                            tr(lang, "Видалити", "Remove"),
                            app.name
                        ))
                        .css_classes(["flat"])
                        .build();
                    let app_clone = app.clone();
                    let overlay_c = toast_overlay.clone();
                    let pill_c = pill.clone();
                    let row_c = row.clone();
                    remove_btn.connect_clicked(move |b| {
                        b.set_sensitive(false);
                        show_toast(
                            &overlay_c,
                            &format!(
                                "{} {}...",
                                tr(lang, "Видалення", "Removing"),
                                app_clone.name
                            ),
                        );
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
                                    p_c.set_label(tr(lang, "Видалено", "Removed"));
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
