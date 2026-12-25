use crate::i18n::SharedLocale;
use crate::pages::{page_container, show_toast};
use crate::window::show_changelog_dialog;
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::{apps, caffeine, cleaner, doctor, snapshots, sys, updater};
use std::cell::RefCell;
use std::rc::Rc;

pub fn build_page(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
) -> gtk::Widget {
    let (scroll, content) = page_container();

    let overview = sys::collect_system_overview();
    let checks = doctor::run_quick_checkup();
    let issues = checks
        .iter()
        .filter(|c| c.status != doctor::HealthStatus::Healthy)
        .count();

    // 1. Compact Hero Card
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
            loc.t("home.healthy_title"),
            loc.t("home.healthy_desc"),
        )
    } else {
        (
            "dialog-warning-symbolic",
            "pebble-hero-badge-warning",
            loc.t("home.warning_title"),
            loc.t("home.warning_desc"),
        )
    };

    hero_header.append(
        &gtk::Image::builder()
            .icon_name(hero_icon_name)
            .pixel_size(24)
            .valign(gtk::Align::Center)
            .css_classes([badge_class])
            .build(),
    );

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
    hero_header.append(&text_col);
    hero_card.append(&hero_header);

    let actions_flow = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(10)
        .row_spacing(8)
        .min_children_per_line(1)
        .max_children_per_line(3)
        .build();

    let update_btn = gtk::Button::builder()
        .label(loc.t("home.update_system"))
        .css_classes(["suggested-action"])
        .build();
    {
        let overlay_upd = toast_overlay.clone();
        let loc_c = loc.clone();
        update_btn.connect_clicked(move |btn| {
            btn.set_sensitive(false);
            show_toast(
                &overlay_upd,
                loc_c.pick("Запуск оновлення системи…", "Running system updates…"),
            );
            let btn_clone = btn.clone();
            let overlay = overlay_upd.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(apps::run_all_updates).await;
                btn_clone.set_sensitive(true);
                match res {
                    Ok(Ok(msg)) => show_toast(&overlay, &msg),
                    Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                    Err(_) => {}
                }
            });
        });
    }

    let snap_btn = gtk::Button::builder()
        .label(loc.t("home.create_snapshot"))
        .build();
    {
        let overlay_snap = toast_overlay.clone();
        let loc_c = loc.clone();
        snap_btn.connect_clicked(move |btn| {
            btn.set_sensitive(false);
            show_toast(
                &overlay_snap,
                loc_c.pick("Створення точки відновлення…", "Creating restore point…"),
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
                    Err(_) => {}
                }
            });
        });
    }

    actions_flow.insert(&update_btn, -1);
    actions_flow.insert(&snap_btn, -1);
    hero_card.append(&actions_flow);
    content.append(&hero_card);

    // 2. Keep Screen Awake (Caffeine / Movie Mode) toggle
    let mode_group = adw::PreferencesGroup::new();
    let caffeine_row = adw::SwitchRow::builder()
        .title(loc.t("home.caffeine_title"))
        .subtitle(loc.t("home.caffeine_desc"))
        .active(caffeine::is_active())
        .build();

    {
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        caffeine_row.connect_active_notify(move |row| {
            let enable = row.is_active();
            match caffeine::set_active(enable) {
                Ok(true) => show_toast(
                    &ov_c,
                    loc_c.pick(
                        "Режим «Не засинати» увімкнено",
                        "Keep Screen Awake enabled",
                    ),
                ),
                Ok(false) => show_toast(
                    &ov_c,
                    loc_c.pick(
                        "Звичайний режим сну відновлено",
                        "Normal screen sleep restored",
                    ),
                ),
                Err(err) => show_toast(&ov_c, &format!("{err}")),
            }
        });
    }
    mode_group.add(&caffeine_row);
    content.append(&mode_group);

    // 3. Responsive 2-column System Metrics Grid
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
            loc.pick("Система", "System"),
            &overview.distro_name,
            &format!("{}: {}", loc.pick("Середовище", "Desktop"), overview.desktop_env),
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
                loc.pick("Оперативна пам'ять", "Memory (RAM)"),
                &format!(
                    "{} / {}",
                    cleaner::format_bytes(used),
                    cleaner::format_bytes(overview.total_ram_bytes)
                ),
                &format!("{} {:.0}%", loc.pick("Використано", "Used"), ratio * 100.0),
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
                loc.pick("Основний диск", "Primary Disk"),
                &format!(
                    "{} {}",
                    loc.pick("Вільно", "Free"),
                    cleaner::format_bytes(overview.disk_free_bytes)
                ),
                &format!(
                    "{} {} · {:.0}%",
                    loc.pick("Усього", "Total"),
                    cleaner::format_bytes(overview.disk_total_bytes),
                    ratio * 100.0
                ),
                Some(ratio),
            ),
            -1,
        );
    }

    content.append(&stats_flow);

    // 4. Pebble Self-Update & Named Release Changelog card
    let codename = loc.pick(updater::CURRENT_CODENAME_UK, updater::CURRENT_CODENAME_EN);
    let pebble_group = adw::PreferencesGroup::builder()
        .title(loc.pick("Оновлення Pebble", "Pebble Updates"))
        .build();

    let pebble_row = adw::ActionRow::builder()
        .title(format!(
            "Pebble v{} «{codename}»",
            updater::CURRENT_VERSION
        ))
        .subtitle(loc.pick(
            "Перевірка нових версій із GitHub Releases та журнал змін",
            "Check GitHub Releases for updates or browse the changelog",
        ))
        .build();

    let controls = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .valign(gtk::Align::Center)
        .build();

    let changelog_btn = gtk::Button::builder()
        .label(loc.t("home.changelog"))
        .build();
    {
        let win_c = window.clone();
        let loc_c = loc.clone();
        changelog_btn.connect_clicked(move |_| show_changelog_dialog(&win_c, &loc_c));
    }

    let pebble_btn = gtk::Button::builder()
        .label(loc.t("home.check_updates"))
        .build();

    let pending_deb_url: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let row_clone = pebble_row.clone();
    let overlay_pebble = toast_overlay.clone();
    let url_store = pending_deb_url.clone();
    let loc_upd = loc.clone();

    pebble_btn.connect_clicked(move |btn| {
        let maybe_url = url_store.borrow().clone();
        if let Some(deb_url) = maybe_url {
            btn.set_sensitive(false);
            btn.set_label(loc_upd.pick("Оновлення…", "Updating…"));
            let btn_c = btn.clone();
            let row_c = row_clone.clone();
            let overlay = overlay_pebble.clone();
            let store = url_store.clone();
            let l = loc_upd.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res =
                    gtk::gio::spawn_blocking(move || updater::install_pebble_update(&deb_url))
                        .await;
                btn_c.set_sensitive(true);
                match res {
                    Ok(Ok(msg)) => {
                        *store.borrow_mut() = None;
                        btn_c.set_label(l.t("apps.up_to_date"));
                        btn_c.remove_css_class("suggested-action");
                        row_c.set_subtitle(&msg);
                        show_toast(&overlay, &msg);
                    }
                    Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                    Err(_) => {}
                }
            });
            return;
        }

        btn.set_sensitive(false);
        btn.set_label(loc_upd.pick("Перевірка…", "Checking…"));
        let btn_c = btn.clone();
        let row_c = row_clone.clone();
        let overlay = overlay_pebble.clone();
        let store = url_store.clone();
        let l = loc_upd.clone();

        gtk::glib::MainContext::default().spawn_local(async move {
            let res = gtk::gio::spawn_blocking(updater::check_pebble_update).await;
            btn_c.set_sensitive(true);
            match res {
                Ok(Ok(updater::UpdateCheckResult::UpToDate { current })) => {
                    btn_c.set_label(l.t("home.check_updates"));
                    row_c.set_subtitle(&format!(
                        "{} (v{current})",
                        l.pick("У вас вже актуальна версія", "You are up to date")
                    ));
                    show_toast(&overlay, &format!("Pebble v{current} — {}", l.t("apps.up_to_date")));
                }
                Ok(Ok(updater::UpdateCheckResult::UpdateAvailable {
                    latest,
                    release_url,
                    deb_download_url,
                    ..
                })) => {
                    if let Some(deb_url) = deb_download_url {
                        *store.borrow_mut() = Some(deb_url);
                        btn_c.set_label(l.pick("Оновити Pebble", "Update Pebble"));
                        btn_c.add_css_class("suggested-action");
                        row_c.set_subtitle(&format!(
                            "{} v{latest}",
                            l.pick("Доступна нова версія:", "New version available:")
                        ));
                    } else {
                        btn_c.set_label(l.t("home.check_updates"));
                        row_c.set_subtitle(&format!("v{latest}: {release_url}"));
                    }
                }
                Ok(Err(err)) => {
                    btn_c.set_label(l.t("home.check_updates"));
                    show_toast(&overlay, &format!("{err}"));
                }
                Err(_) => btn_c.set_label(l.t("home.check_updates")),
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
