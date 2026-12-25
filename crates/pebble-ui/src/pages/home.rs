use crate::i18n::tr;
use crate::pages::{page_container, show_toast};
use crate::window::show_changelog_dialog;
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::settings::Language;
use pebble_core::{apps, cleaner, doctor, snapshots, sys, updater};
use std::cell::RefCell;
use std::rc::Rc;

pub fn build_page(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    lang: Language,
) -> gtk::Widget {
    let (scroll, content) = page_container();

    let overview = sys::collect_system_overview();
    let checks = doctor::run_quick_checkup();
    let issues = checks
        .iter()
        .filter(|c| c.status != doctor::HealthStatus::Healthy)
        .count();

    // 1. Compact, non-clipping Hero Card
    let hero_card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(16)
        .css_classes(["pebble-hero-card"])
        .build();

    let hero_header = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(14)
        .valign(gtk::Align::Center)
        .build();

    let (hero_icon_name, badge_class, hero_title, hero_desc) = if issues == 0 {
        (
            "emblem-ok-symbolic",
            "pebble-hero-badge",
            tr(lang, "Система працює стабільно", "System is running smoothly"),
            tr(
                lang,
                "Основні перевірки мережі, звуку, відеодрайвера, диска та пакетів пройдені без зауважень.",
                "Network, audio, GPU driver, disk space, and package checks passed with no issues.",
            ),
        )
    } else {
        (
            "dialog-warning-symbolic",
            "pebble-hero-badge-warning",
            tr(lang, "Є кілька порад для системи", "A few recommendations available"),
            tr(
                lang,
                "Відкрийте «Лікар і Прибирання», щоб переглянути деталі та виправити їх в один клік.",
                "Open Doctor & Cleaner to inspect details and fix them in one click.",
            ),
        )
    };

    let icon_badge = gtk::Image::builder()
        .icon_name(hero_icon_name)
        .pixel_size(24)
        .valign(gtk::Align::Center)
        .css_classes([badge_class])
        .build();

    let text_col = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(4)
        .hexpand(true)
        .build();

    text_col.append(
        &gtk::Label::builder()
            .label(hero_title)
            .xalign(0.0)
            .wrap(true)
            .css_classes(["title-2"])
            .build(),
    );
    text_col.append(
        &gtk::Label::builder()
            .label(hero_desc)
            .xalign(0.0)
            .wrap(true)
            .css_classes(["dim-label"])
            .build(),
    );
    hero_header.append(&icon_badge);
    hero_header.append(&text_col);
    hero_card.append(&hero_header);

    // Quick actions
    let actions_flow = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(10)
        .row_spacing(8)
        .min_children_per_line(1)
        .max_children_per_line(3)
        .build();

    let update_btn = gtk::Button::builder()
        .label(tr(lang, "Оновити систему", "Update System"))
        .css_classes(["suggested-action"])
        .build();

    let overlay_upd = toast_overlay.clone();
    update_btn.connect_clicked(move |btn| {
        btn.set_sensitive(false);
        show_toast(
            &overlay_upd,
            tr(
                lang,
                "Запуск оновлення системи та програм...",
                "Running system and app updates...",
            ),
        );
        let btn_clone = btn.clone();
        let overlay = overlay_upd.clone();
        gtk::glib::MainContext::default().spawn_local(async move {
            let res = gtk::gio::spawn_blocking(apps::run_all_updates).await;
            btn_clone.set_sensitive(true);
            match res {
                Ok(Ok(msg)) => show_toast(&overlay, &msg),
                Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                Err(_) => show_toast(&overlay, tr(lang, "Операцію перервано", "Cancelled")),
            }
        });
    });

    let snap_btn = gtk::Button::builder()
        .label(tr(lang, "Створити точку відновлення", "Create Restore Point"))
        .build();

    let overlay_snap = toast_overlay.clone();
    snap_btn.connect_clicked(move |btn| {
        btn.set_sensitive(false);
        show_toast(
            &overlay_snap,
            tr(lang, "Створення точки відновлення...", "Creating restore point..."),
        );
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
                Err(_) => show_toast(&overlay, tr(lang, "Операцію перервано", "Cancelled")),
            }
        });
    });

    actions_flow.insert(&update_btn, -1);
    actions_flow.insert(&snap_btn, -1);
    hero_card.append(&actions_flow);
    content.append(&hero_card);

    // 2. Responsive 2-column System Metrics Grid
    let stats_flow = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .homogeneous(true)
        .column_spacing(12)
        .row_spacing(12)
        .min_children_per_line(1)
        .max_children_per_line(2)
        .build();

    stats_flow.insert(
        &build_stat_card(
            tr(lang, "Система", "System"),
            &overview.distro_name,
            &format!(
                "{}: {}",
                tr(lang, "Середовище", "Desktop"),
                overview.desktop_env
            ),
            None,
        ),
        -1,
    );

    if overview.total_ram_bytes > 0 {
        let used = overview
            .total_ram_bytes
            .saturating_sub(overview.available_ram_bytes);
        let ratio = (used as f64 / overview.total_ram_bytes as f64).clamp(0.0, 1.0);
        stats_flow.insert(
            &build_stat_card(
                tr(lang, "Оперативна пам'ять", "Memory (RAM)"),
                &format!(
                    "{} / {}",
                    cleaner::format_bytes(used),
                    cleaner::format_bytes(overview.total_ram_bytes)
                ),
                &format!("{} {:.0}%", tr(lang, "Використано", "Used"), ratio * 100.0),
                Some(ratio),
            ),
            -1,
        );
    }

    if overview.disk_total_bytes > 0 {
        let used = overview
            .disk_total_bytes
            .saturating_sub(overview.disk_free_bytes);
        let ratio = (used as f64 / overview.disk_total_bytes as f64).clamp(0.0, 1.0);
        stats_flow.insert(
            &build_stat_card(
                tr(lang, "Основний диск", "Primary Disk"),
                &format!(
                    "{} {}",
                    tr(lang, "Вільно", "Free"),
                    cleaner::format_bytes(overview.disk_free_bytes)
                ),
                &format!(
                    "{} {} · {} {:.0}%",
                    tr(lang, "Усього", "Total"),
                    cleaner::format_bytes(overview.disk_total_bytes),
                    tr(lang, "зайнято", "used"),
                    ratio * 100.0
                ),
                Some(ratio),
            ),
            -1,
        );
    }

    content.append(&stats_flow);

    // 3. Pebble Self-Update & Changelog card
    let pebble_group = adw::PreferencesGroup::builder()
        .title(tr(lang, "Оновлення Pebble", "Pebble Updates"))
        .description(tr(
            lang,
            "Перевірка нових версій із GitHub Releases та журнал змін",
            "Check for new versions on GitHub Releases and view the changelog",
        ))
        .build();

    let pebble_row = adw::ActionRow::builder()
        .title(format!(
            "{}: v{}",
            tr(lang, "Встановлена версія", "Installed version"),
            updater::CURRENT_VERSION
        ))
        .subtitle(tr(
            lang,
            "Натисніть «Перевірити», щоб дізнатися про наявність нової версії",
            "Click Check to look for a newer Pebble release",
        ))
        .build();

    let controls = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .valign(gtk::Align::Center)
        .build();

    let changelog_btn = gtk::Button::builder()
        .label(tr(lang, "Журнал змін", "Changelog"))
        .build();
    {
        let win_c = window.clone();
        changelog_btn.connect_clicked(move |_| show_changelog_dialog(&win_c, lang));
    }

    let pebble_btn = gtk::Button::builder()
        .label(tr(lang, "Перевірити", "Check"))
        .build();

    let pending_deb_url: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let row_clone = pebble_row.clone();
    let overlay_pebble = toast_overlay.clone();
    let url_store = pending_deb_url.clone();

    pebble_btn.connect_clicked(move |btn| {
        let maybe_url = url_store.borrow().clone();
        if let Some(deb_url) = maybe_url {
            btn.set_sensitive(false);
            btn.set_label(tr(lang, "Оновлення…", "Updating…"));
            show_toast(
                &overlay_pebble,
                tr(
                    lang,
                    "Завантаження та встановлення нової версії Pebble...",
                    "Downloading and installing new Pebble release...",
                ),
            );
            let btn_c = btn.clone();
            let row_c = row_clone.clone();
            let overlay = overlay_pebble.clone();
            let store = url_store.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res =
                    gtk::gio::spawn_blocking(move || updater::install_pebble_update(&deb_url))
                        .await;
                btn_c.set_sensitive(true);
                match res {
                    Ok(Ok(msg)) => {
                        *store.borrow_mut() = None;
                        btn_c.set_label(tr(lang, "Актуально", "Up to date"));
                        btn_c.remove_css_class("suggested-action");
                        row_c.set_subtitle(&msg);
                        show_toast(&overlay, &msg);
                    }
                    Ok(Err(err)) => {
                        btn_c.set_label(tr(lang, "Оновити Pebble", "Update Pebble"));
                        show_toast(&overlay, &format!("{err}"));
                    }
                    Err(_) => {
                        btn_c.set_label(tr(lang, "Оновити Pebble", "Update Pebble"));
                        show_toast(&overlay, tr(lang, "Оновлення перервано", "Cancelled"));
                    }
                }
            });
            return;
        }

        btn.set_sensitive(false);
        btn.set_label(tr(lang, "Перевірка…", "Checking…"));
        let btn_c = btn.clone();
        let row_c = row_clone.clone();
        let overlay = overlay_pebble.clone();
        let store = url_store.clone();

        gtk::glib::MainContext::default().spawn_local(async move {
            let res = gtk::gio::spawn_blocking(updater::check_pebble_update).await;
            btn_c.set_sensitive(true);
            match res {
                Ok(Ok(updater::UpdateCheckResult::UpToDate { current })) => {
                    btn_c.set_label(tr(lang, "Перевірити", "Check"));
                    row_c.set_subtitle(&format!(
                        "{} (v{current})",
                        tr(lang, "У вас вже актуальна версія", "You are up to date")
                    ));
                    show_toast(
                        &overlay,
                        &format!(
                            "Pebble v{current} — {}",
                            tr(lang, "актуальна версія", "up to date")
                        ),
                    );
                }
                Ok(Ok(updater::UpdateCheckResult::UpdateAvailable {
                    latest,
                    release_url,
                    deb_download_url,
                    ..
                })) => {
                    if let Some(deb_url) = deb_download_url {
                        *store.borrow_mut() = Some(deb_url);
                        btn_c.set_label(tr(lang, "Оновити Pebble", "Update Pebble"));
                        btn_c.add_css_class("suggested-action");
                        row_c.set_subtitle(&format!(
                            "{} v{latest}",
                            tr(
                                lang,
                                "Доступна версія — натисніть для автооновлення:",
                                "New version available — click to update:"
                            )
                        ));
                    } else {
                        btn_c.set_label(tr(lang, "Перевірити", "Check"));
                        row_c.set_subtitle(&format!("v{latest}: {release_url}"));
                    }
                    show_toast(
                        &overlay,
                        &format!(
                            "{} v{latest}",
                            tr(lang, "Доступне оновлення Pebble", "Pebble update available")
                        ),
                    );
                }
                Ok(Err(err)) => {
                    btn_c.set_label(tr(lang, "Перевірити", "Check"));
                    row_c.set_subtitle(tr(
                        lang,
                        "Не вдалося перевірити оновлення",
                        "Could not check for updates",
                    ));
                    show_toast(&overlay, &format!("{err}"));
                }
                Err(_) => {
                    btn_c.set_label(tr(lang, "Перевірити", "Check"));
                }
            }
        });
    });

    controls.append(&changelog_btn);
    controls.append(&pebble_btn);
    pebble_row.add_suffix(&controls);
    pebble_group.add(&pebble_row);
    content.append(&pebble_group);

    scroll.upcast()
}

fn build_stat_card(title: &str, value: &str, caption: &str, fraction: Option<f64>) -> gtk::Box {
    let card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(6)
        .css_classes(["pebble-stat-card"])
        .build();

    card.append(
        &gtk::Label::builder()
            .label(title)
            .xalign(0.0)
            .css_classes(["caption", "dim-label"])
            .build(),
    );
    card.append(
        &gtk::Label::builder()
            .label(value)
            .xalign(0.0)
            .wrap(true)
            .css_classes(["title-4"])
            .build(),
    );

    if let Some(f) = fraction {
        card.append(
            &gtk::ProgressBar::builder()
                .fraction(f)
                .margin_top(4)
                .css_classes(["pebble-progress"])
                .build(),
        );
    }

    card.append(
        &gtk::Label::builder()
            .label(caption)
            .xalign(0.0)
            .wrap(true)
            .css_classes(["caption", "dim-label"])
            .build(),
    );
    card
}
