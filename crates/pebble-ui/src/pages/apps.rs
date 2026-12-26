use crate::i18n::SharedLocale;
use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::apps::{self, AppStatus, InstallSource, SystemAppInventory};
use pebble_core::autostart;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

const APP_CATEGORIES: &[&str] = &[
    "Усі",
    "Інтернет",
    "Спілкування",
    "Робота",
    "Медіа",
    "Графіка",
    "Ігри",
];

pub fn build_page(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
) -> gtk::Widget {
    let (scroll, content) = page_container();

    // 1. Universal Drag & Drop + File Picker Installer Zone
    let drop_zone = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(14)
        .valign(gtk::Align::Center)
        .css_classes(["pebble-drop-zone"])
        .build();

    drop_zone.append(
        &gtk::Image::builder()
            .icon_name("document-open-symbolic")
            .pixel_size(26)
            .valign(gtk::Align::Center)
            .css_classes(["dim-label"])
            .build(),
    );

    let drop_text = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(3)
        .hexpand(true)
        .build();

    drop_text.append(
        &gtk::Label::builder()
            .label(loc.t("apps.drop_title"))
            .xalign(0.0)
            .wrap(true)
            .css_classes(["heading"])
            .build(),
    );
    drop_text.append(
        &gtk::Label::builder()
            .label(loc.t("apps.drop_desc"))
            .xalign(0.0)
            .wrap(true)
            .css_classes(["caption", "dim-label"])
            .build(),
    );

    let pick_btn = gtk::Button::builder()
        .label(loc.t("apps.browse"))
        .valign(gtk::Align::Center)
        .css_classes(["suggested-action"])
        .build();

    drop_zone.append(&drop_text);
    drop_zone.append(&pick_btn);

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
        let loc_c = loc.clone();
        drop_target.connect_drop(move |_, value, _, _| {
            zone_drop.remove_css_class("pebble-drop-zone-hover");
            if let Ok(file) = value.get::<gtk::gio::File>() {
                if let Some(path) = file.path() {
                    install_dropped_or_picked_file(path, &overlay_drop, &loc_c);
                    return true;
                }
            }
            false
        });
    }
    drop_zone.add_controller(drop_target);

    {
        let win_clone = window.clone();
        let overlay_pick = toast_overlay.clone();
        let loc_c = loc.clone();
        pick_btn.connect_clicked(move |_| {
            let dialog = gtk::FileDialog::builder()
                .title(loc_c.pick("Оберіть файл інсталятора", "Select installer package"))
                .build();
            let overlay = overlay_pick.clone();
            let l = loc_c.clone();
            dialog.open(Some(&win_clone), gtk::gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        install_dropped_or_picked_file(path, &overlay, &l);
                    }
                }
            });
        });
    }
    content.append(&drop_zone);

    // 2. Curated App Packs ("Готові набори програм") with checkboxes
    let packs_group = adw::PreferencesGroup::builder()
        .title(loc.t("apps.packs_title"))
        .description(loc.t("apps.packs_desc"))
        .build();

    let catalog = apps::starter_catalog();
    for pack in apps::curated_app_packs() {
        let expander = adw::ExpanderRow::builder()
            .title(loc.pick(pack.title_uk, pack.title_en))
            .subtitle(loc.pick(pack.description_uk, pack.description_en))
            .build();

        let checks: Rc<RefCell<Vec<(String, gtk::CheckButton)>>> =
            Rc::new(RefCell::new(Vec::new()));

        for app_id in pack.app_ids {
            if let Some(app) = catalog.iter().find(|a| a.id == *app_id) {
                let row = adw::ActionRow::builder()
                    .title(app.name)
                    .subtitle(app.summary)
                    .build();
                let cb = gtk::CheckButton::builder()
                    .active(true)
                    .valign(gtk::Align::Center)
                    .build();
                row.add_prefix(&cb);
                expander.add_row(&row);
                checks.borrow_mut().push(((*app_id).to_string(), cb));
            }
        }

        let fonts_cb = if pack.includes_office_fonts {
            let f_row = adw::ActionRow::builder()
                .title(loc.pick(
                    "Сумісні шрифти Office (Carlito / Liberation)",
                    "Office-compatible fonts (Carlito / Liberation)",
                ))
                .build();
            let cb = gtk::CheckButton::builder()
                .active(true)
                .valign(gtk::Align::Center)
                .build();
            f_row.add_prefix(&cb);
            expander.add_row(&f_row);
            Some(cb)
        } else {
            None
        };

        let install_pack_btn = gtk::Button::builder()
            .label(loc.t("apps.install_selected"))
            .valign(gtk::Align::Center)
            .css_classes(["suggested-action"])
            .build();

        let checks_ref = checks.clone();
        let fonts_ref = fonts_cb.clone();
        let overlay_p = toast_overlay.clone();
        let loc_p = loc.clone();
        install_pack_btn.connect_clicked(move |btn| {
            let selected: Vec<String> = checks_ref
                .borrow()
                .iter()
                .filter(|(_, cb)| cb.is_active())
                .map(|(id, _)| id.clone())
                .collect();
            let want_fonts = fonts_ref.as_ref().map(|cb| cb.is_active()).unwrap_or(false);

            btn.set_sensitive(false);
            btn.set_label(loc_p.pick("Встановлення…", "Installing…"));
            show_toast(
                &overlay_p,
                loc_p.pick("Встановлення обраного набору…", "Installing selected pack…"),
            );

            let btn_c = btn.clone();
            let ov_c = overlay_p.clone();
            let l_c = loc_p.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(move || {
                    apps::install_app_pack(&selected, want_fonts)
                })
                .await;
                btn_c.set_sensitive(true);
                btn_c.set_label(l_c.t("apps.install_selected"));
                match res {
                    Ok(Ok(msg)) => show_toast(&ov_c, &msg),
                    Ok(Err(err)) => show_toast(&ov_c, &format!("{err}")),
                    Err(_) => {}
                }
            });
        });

        let footer_row = adw::ActionRow::builder()
            .title(loc.pick("Встановити відмічені пункти", "Install checked items"))
            .build();
        footer_row.add_suffix(&install_pack_btn);
        expander.add_row(&footer_row);

        packs_group.add(&expander);
    }
    content.append(&packs_group);

    // 2b. Autostart Manager ("Що стартує разом із ПК")
    let auto_group = adw::PreferencesGroup::builder()
        .title(loc.pick("Автозапуск програм", "Startup Applications"))
        .description(loc.pick(
            "Керуйте програмами, які запускаються автоматично після входу в систему",
            "Toggle apps that launch automatically when you log in",
        ))
        .build();

    let add_auto_btn = gtk::Button::builder()
        .label(loc.pick("Додати програму…", "Add App…"))
        .css_classes(["flat"])
        .build();
    auto_group.set_header_suffix(Some(&add_auto_btn));

    let auto_list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    render_autostart_list(&auto_list, toast_overlay, loc);
    auto_group.add(&auto_list);

    {
        let win_c = window.clone();
        let list_c = auto_list.clone();
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        add_auto_btn.connect_clicked(move |_| {
            show_add_autostart_dialog(&win_c, &list_c, &ov_c, &loc_c);
        });
    }
    content.append(&auto_group);

    // 3. Catalog header + search + category chips
    let catalog_header = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .build();

    catalog_header.append(
        &gtk::Label::builder()
            .label(loc.t("apps.catalog_title"))
            .xalign(0.0)
            .hexpand(true)
            .css_classes(["heading"])
            .build(),
    );

    let refresh_btn = gtk::Button::builder()
        .icon_name("view-refresh-symbolic")
        .tooltip_text(loc.pick("Оновити список програм", "Refresh app list"))
        .css_classes(["flat"])
        .build();

    catalog_header.append(&refresh_btn);
    content.append(&catalog_header);

    let search = gtk::SearchEntry::builder()
        .placeholder_text(loc.pick("Пошук програми...", "Search apps..."))
        .hexpand(true)
        .build();
    content.append(&search);

    let chips_flow = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(6)
        .row_spacing(6)
        .min_children_per_line(2)
        .max_children_per_line(7)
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
        let loc_c = loc.clone();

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
                &loc_c,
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
            .title(loc.pick("Перевірка встановлених програм…", "Scanning installed apps…"))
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
        loc,
    );

    {
        let list_ref = list_box.clone();
        let inv_ref = inventory.clone();
        let cat_ref = active_category.clone();
        let q_ref = active_query.clone();
        let overlay_ref = toast_overlay.clone();
        let loc_c = loc.clone();
        refresh_btn.connect_clicked(move |btn| {
            trigger_scan(
                &list_ref,
                &inv_ref,
                &cat_ref,
                &q_ref,
                &overlay_ref,
                btn,
                true,
                &loc_c,
            );
        });
    }

    {
        let list_ref = list_box.clone();
        let inv_ref = inventory.clone();
        let cat_ref = active_category.clone();
        let q_ref = active_query.clone();
        let overlay_ref = toast_overlay.clone();
        let loc_c = loc.clone();
        search.connect_search_changed(move |entry| {
            *q_ref.borrow_mut() = entry.text().to_string();
            render_catalog(
                &list_ref,
                &inv_ref.borrow(),
                &cat_ref.borrow(),
                &q_ref.borrow(),
                &overlay_ref,
                &loc_c,
            );
        });
    }

    scroll.upcast()
}

fn install_dropped_or_picked_file(
    path: PathBuf,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
) {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file")
        .to_string();
    show_toast(
        toast_overlay,
        &format!("{} {name}...", loc.pick("Встановлення", "Installing")),
    );
    let overlay_done = toast_overlay.clone();
    gtk::glib::MainContext::default().spawn_local(async move {
        let out = gtk::gio::spawn_blocking(move || apps::install_local_package(&path)).await;
        match out {
            Ok(Ok(msg)) => show_toast(&overlay_done, &msg),
            Ok(Err(err)) => show_toast(&overlay_done, &format!("{err}")),
            Err(_) => {}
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
    loc: &SharedLocale,
) {
    refresh_btn.set_sensitive(false);
    let list_ref = list_box.clone();
    let inv_ref = inventory.clone();
    let cat_ref = active_category.clone();
    let q_ref = active_query.clone();
    let overlay_ref = toast_overlay.clone();
    let btn_ref = refresh_btn.clone();
    let loc_c = loc.clone();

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
                &loc_c,
            );
            if notify_done {
                show_toast(
                    &overlay_ref,
                    loc_c.pick("Список програм оновлено", "App list refreshed"),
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
    loc: &SharedLocale,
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
                .title(loc.pick("Програм не знайдено", "No apps found"))
                .build(),
        );
        return;
    }

    let icon_theme = gtk::gdk::Display::default().map(|d| gtk::IconTheme::for_display(&d));
    let allow_remote_icons = pebble_core::settings::load_settings().fetch_app_icons;

    for app in apps_list {
        let status = inv.status_of(&app);
        let subtitle = match status {
            AppStatus::NotInstalled => format!("{} · {}", app.category, app.summary),
            AppStatus::UpToDate(src) => format!(
                "{} · {} ({})",
                app.summary,
                loc.pick("Встановлено", "Installed"),
                src.label()
            ),
            AppStatus::UpdateAvailable(src) => format!(
                "{} · {} ({})",
                app.summary,
                loc.pick("Доступне оновлення", "Update available"),
                src.label()
            ),
        };

        let row = adw::ActionRow::builder()
            .title(app.name)
            .subtitle(&subtitle)
            .build();

        let img = build_app_icon(&app, icon_theme.as_ref(), allow_remote_icons);
        row.add_prefix(&img);

        let controls = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(8)
            .valign(gtk::Align::Center)
            .build();

        match status {
            AppStatus::NotInstalled => {
                let btn = gtk::Button::builder().label(loc.t("apps.install")).build();
                let app_clone = app.clone();
                let overlay_c = toast_overlay.clone();
                let row_c = row.clone();
                let loc_c = loc.clone();
                btn.connect_clicked(move |b| {
                    b.set_sensitive(false);
                    b.set_label(loc_c.pick("Встановлення…", "Installing…"));
                    let app_bg = app_clone.clone();
                    let b_c = b.clone();
                    let r_c = row_c.clone();
                    let ov = overlay_c.clone();
                    let l = loc_c.clone();
                    gtk::glib::MainContext::default().spawn_local(async move {
                        let res =
                            gtk::gio::spawn_blocking(move || apps::install_catalog_app(&app_bg))
                                .await;
                        match res {
                            Ok(Ok(msg)) => {
                                b_c.set_label(l.t("apps.up_to_date"));
                                r_c.set_subtitle(&msg);
                                show_toast(&ov, &msg);
                            }
                            Ok(Err(err)) => {
                                b_c.set_sensitive(true);
                                b_c.set_label(l.t("apps.install"));
                                show_toast(&ov, &format!("{err}"));
                            }
                            Err(_) => {
                                b_c.set_sensitive(true);
                                b_c.set_label(l.t("apps.install"));
                            }
                        }
                    });
                });
                controls.append(&btn);
            }
            AppStatus::UpdateAvailable(src) => {
                let btn = gtk::Button::builder()
                    .label(loc.t("apps.update"))
                    .css_classes(["suggested-action"])
                    .build();
                let app_clone = app.clone();
                let overlay_c = toast_overlay.clone();
                let row_c = row.clone();
                let loc_c = loc.clone();
                btn.connect_clicked(move |b| {
                    b.set_sensitive(false);
                    b.set_label(loc_c.pick("Оновлення…", "Updating…"));
                    let app_bg = app_clone.clone();
                    let b_c = b.clone();
                    let r_c = row_c.clone();
                    let ov = overlay_c.clone();
                    let l = loc_c.clone();
                    gtk::glib::MainContext::default().spawn_local(async move {
                        let res = gtk::gio::spawn_blocking(move || {
                            apps::update_catalog_app(&app_bg, src)
                        })
                        .await;
                        match res {
                            Ok(Ok(msg)) => {
                                b_c.set_label(l.t("apps.up_to_date"));
                                b_c.remove_css_class("suggested-action");
                                r_c.set_subtitle(&msg);
                                show_toast(&ov, &msg);
                            }
                            Ok(Err(err)) => {
                                b_c.set_sensitive(true);
                                b_c.set_label(l.t("apps.update"));
                                show_toast(&ov, &format!("{err}"));
                            }
                            Err(_) => {
                                b_c.set_sensitive(true);
                                b_c.set_label(l.t("apps.update"));
                            }
                        }
                    });
                });
                controls.append(&btn);
            }
            AppStatus::UpToDate(src) => {
                let pill = gtk::Label::builder()
                    .label(loc.t("apps.up_to_date"))
                    .css_classes(["pebble-pill-healthy"])
                    .build();
                controls.append(&pill);

                if src != InstallSource::System {
                    let remove_btn = gtk::Button::builder()
                        .icon_name("user-trash-symbolic")
                        .tooltip_text(format!("{} {}", loc.pick("Видалити", "Remove"), app.name))
                        .css_classes(["flat"])
                        .build();
                    let app_clone = app.clone();
                    let overlay_c = toast_overlay.clone();
                    let pill_c = pill.clone();
                    let row_c = row.clone();
                    let loc_c = loc.clone();
                    remove_btn.connect_clicked(move |b| {
                        b.set_sensitive(false);
                        let app_bg = app_clone.clone();
                        let b_c = b.clone();
                        let p_c = pill_c.clone();
                        let r_c = row_c.clone();
                        let ov = overlay_c.clone();
                        let l = loc_c.clone();
                        gtk::glib::MainContext::default().spawn_local(async move {
                            let res = gtk::gio::spawn_blocking(move || {
                                apps::uninstall_catalog_app(&app_bg, src)
                            })
                            .await;
                            match res {
                                Ok(Ok(msg)) => {
                                    p_c.set_label(l.pick("Видалено", "Removed"));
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

/// Build a crisp 32x32 app icon: cached PNG -> local desktop icon theme -> async Flathub fetch.
fn build_app_icon(
    app: &apps::CatalogApp,
    icon_theme: Option<&gtk::IconTheme>,
    allow_remote_fetch: bool,
) -> gtk::Image {
    let img = gtk::Image::builder()
        .pixel_size(32)
        .valign(gtk::Align::Center)
        .build();

    if let Some(cached) = apps::cached_app_icon_path(app.flatpak_id) {
        img.set_from_file(Some(&cached));
        return img;
    }

    if let Some(theme) = icon_theme {
        for candidate in app.theme_icons {
            if theme.has_icon(candidate) {
                img.set_icon_name(Some(candidate));
                return img;
            }
        }
    }

    img.set_icon_name(Some(app.icon_name));
    img.add_css_class("dim-label");

    if allow_remote_fetch {
        let id = app.flatpak_id.to_string();
        let img_c = img.clone();
        gtk::glib::MainContext::default().spawn_local(async move {
            let fetched =
                gtk::gio::spawn_blocking(move || apps::fetch_app_icon_cached(&id)).await;
            if let Ok(Some(path)) = fetched {
                img_c.remove_css_class("dim-label");
                img_c.set_from_file(Some(&path));
            }
        });
    }

    img
}

fn render_autostart_list(
    list_box: &gtk::ListBox,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
) {
    while let Some(c) = list_box.first_child() {
        list_box.remove(&c);
    }

    let entries = autostart::list_autostart_entries();
    if entries.is_empty() {
        list_box.append(
            &adw::ActionRow::builder()
                .title(loc.pick(
                    "В автозапуску поки порожньо",
                    "No startup applications configured",
                ))
                .subtitle(loc.pick(
                    "Натисніть «Додати програму…», щоб програма запускалася автоматично",
                    "Click «Add App…» to launch an app automatically at login",
                ))
                .build(),
        );
        return;
    }

    for entry in entries {
        let subtitle = if entry.comment.is_empty() {
            entry.file_name.clone()
        } else {
            entry.comment.clone()
        };
        let row = adw::ActionRow::builder()
            .title(&entry.name)
            .subtitle(&subtitle)
            .build();

        let sw = gtk::Switch::builder()
            .active(entry.enabled)
            .valign(gtk::Align::Center)
            .build();
        {
            let p = entry.path.clone();
            let ov = toast_overlay.clone();
            sw.connect_state_set(move |_, active| {
                match autostart::set_autostart_enabled(&p, active) {
                    Ok(msg) => show_toast(&ov, &msg),
                    Err(err) => show_toast(&ov, &format!("{err}")),
                }
                gtk::glib::Propagation::Proceed
            });
        }

        let rm_btn = gtk::Button::builder()
            .icon_name("user-trash-symbolic")
            .tooltip_text(loc.pick("Прибрати з автозапуску", "Remove from startup"))
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .build();
        {
            let p = entry.path.clone();
            let row_c = row.clone();
            let ov = toast_overlay.clone();
            rm_btn.connect_clicked(move |_| match autostart::remove_autostart_entry(&p) {
                Ok(msg) => {
                    row_c.set_visible(false);
                    show_toast(&ov, &msg);
                }
                Err(err) => show_toast(&ov, &format!("{err}")),
            });
        }

        row.add_suffix(&sw);
        row.add_suffix(&rm_btn);
        list_box.append(&row);
    }
}

fn show_add_autostart_dialog(
    window: &adw::ApplicationWindow,
    auto_list: &gtk::ListBox,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
) {
    let dialog = adw::Dialog::builder()
        .title(loc.pick("Додати в автозапуск", "Add to Startup"))
        .content_width(480)
        .content_height(480)
        .build();

    let header = adw::HeaderBar::new();
    let body = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .margin_top(12)
        .margin_bottom(16)
        .margin_start(16)
        .margin_end(16)
        .build();

    let search = gtk::SearchEntry::builder()
        .placeholder_text(loc.pick("Пошук встановленої програми…", "Search installed apps…"))
        .hexpand(true)
        .build();
    body.append(&search);

    let apps_list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();

    let all_apps = Rc::new(autostart::list_installed_desktop_apps());

    let fill = {
        let list_c = apps_list.clone();
        let all_c = all_apps.clone();
        let auto_list_c = auto_list.clone();
        let dlg_c = dialog.clone();
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        move |query: &str| {
            while let Some(c) = list_c.first_child() {
                list_c.remove(&c);
            }
            let q = query.trim().to_lowercase();
            let mut shown = 0usize;
            for app in all_c.iter() {
                if !q.is_empty()
                    && !app.name.to_lowercase().contains(&q)
                    && !app.comment.to_lowercase().contains(&q)
                {
                    continue;
                }
                let row = adw::ActionRow::builder()
                    .title(&app.name)
                    .subtitle(&app.comment)
                    .activatable(true)
                    .build();
                let add_btn = gtk::Button::builder()
                    .label(loc_c.pick("Додати", "Add"))
                    .valign(gtk::Align::Center)
                    .build();

                let p = app.path.clone();
                let auto_ref = auto_list_c.clone();
                let d_ref = dlg_c.clone();
                let ov_ref = ov_c.clone();
                let l_ref = loc_c.clone();
                add_btn.connect_clicked(move |_| match autostart::add_app_to_autostart(&p) {
                    Ok(added) => {
                        render_autostart_list(&auto_ref, &ov_ref, &l_ref);
                        show_toast(
                            &ov_ref,
                            &format!(
                                "«{}» {}",
                                added.name,
                                l_ref.pick("додано в автозапуск", "added to startup")
                            ),
                        );
                        d_ref.close();
                    }
                    Err(err) => show_toast(&ov_ref, &format!("{err}")),
                });

                row.add_suffix(&add_btn);
                list_c.append(&row);
                shown += 1;
                if shown >= 40 {
                    break;
                }
            }
        }
    };

    fill("");
    search.connect_search_changed(move |entry| fill(&entry.text()));

    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&apps_list)
        .build();
    body.append(&scroll);

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&body));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(window));
}
