use crate::i18n::SharedLocale;
use crate::pages::{page_container, show_toast};
use crate::window::show_changelog_dialog;
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::{apps, caffeine, cleaner, doctor, snapshots, sys, updater};
use std::cell::RefCell;
use std::rc::Rc;

const MONOLITH_BASE_PNG: &[u8] = include_bytes!("../../assets/monolith/base.png");
const MONOLITH_EMIS_HEALTHY_PNG: &[u8] = include_bytes!("../../assets/monolith/emis_healthy.png");
const MONOLITH_EMIS_WARNING_PNG: &[u8] = include_bytes!("../../assets/monolith/emis_warning.png");
const MONOLITH_EMIS_ISSUE_PNG: &[u8] = include_bytes!("../../assets/monolith/emis_issue.png");

fn texture_from_static(bytes: &'static [u8]) -> Option<gtk::gdk::Texture> {
    let gbytes = gtk::glib::Bytes::from_static(bytes);
    gtk::gdk::Texture::from_bytes(&gbytes).ok()
}

fn aggregate_health(checks: &[doctor::HealthCheck]) -> doctor::HealthStatus {
    if checks
        .iter()
        .any(|c| c.status == doctor::HealthStatus::Issue)
    {
        doctor::HealthStatus::Issue
    } else if checks
        .iter()
        .any(|c| c.status == doctor::HealthStatus::Warning)
    {
        doctor::HealthStatus::Warning
    } else {
        doctor::HealthStatus::Healthy
    }
}

type ApplyHealthFn = Rc<dyn Fn(&[doctor::HealthCheck])>;

pub fn build_page(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
    navigate_to: Rc<dyn Fn(&str)>,
) -> gtk::Widget {
    let (scroll, content) = page_container();

    let overview = sys::collect_system_overview();
    let initial_checks = doctor::run_quick_checkup();
    let initial_status = aggregate_health(&initial_checks);

    // 1. Hero Sanctuary: Static Photorealistic Monolith + Status, Actions & Inline Keep Awake
    let hero_wrap = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(24)
        .valign(gtk::Align::Center)
        .build();

    // Monolith tile (clickable to re-run quick checkup & toggle inline diagnostics)
    let monolith_frame = gtk::Box::builder()
        .width_request(200)
        .height_request(280)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .overflow(gtk::Overflow::Hidden)
        .css_classes(["pebble-monolith-tile"])
        .tooltip_text(loc.pick(
            "Натисніть, щоб оновити перевірку системи",
            "Click to re-run system health check",
        ))
        .build();

    let monolith_overlay = gtk::Overlay::builder()
        .hexpand(true)
        .vexpand(true)
        .build();

    if let Some(base_tex) = texture_from_static(MONOLITH_BASE_PNG) {
        let base_pic = gtk::Picture::for_paintable(&base_tex);
        base_pic.set_content_fit(gtk::ContentFit::Contain);
        monolith_overlay.set_child(Some(&base_pic));
    }

    let tex_healthy = texture_from_static(MONOLITH_EMIS_HEALTHY_PNG);
    let tex_warning = texture_from_static(MONOLITH_EMIS_WARNING_PNG);
    let tex_issue = texture_from_static(MONOLITH_EMIS_ISSUE_PNG);

    let emis_pic = gtk::Picture::new();
    emis_pic.set_content_fit(gtk::ContentFit::Contain);
    emis_pic.set_can_target(false);
    monolith_overlay.add_overlay(&emis_pic);
    monolith_frame.append(&monolith_overlay);

    // Right column: interactive status pill, headline, summary, actions, inline Keep Awake
    let hero_right = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .hexpand(true)
        .valign(gtk::Align::Center)
        .build();

    let status_pill_btn = gtk::Button::builder()
        .halign(gtk::Align::Start)
        .css_classes(["flat"])
        .tooltip_text(loc.pick(
            "Показати деталі перевірки або оновити статус",
            "Show checkup details or refresh status",
        ))
        .build();
    let status_pill_lbl = gtk::Label::new(None);
    status_pill_btn.set_child(Some(&status_pill_lbl));

    let hero_title_lbl = gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .css_classes(["title-1"])
        .build();

    let hero_desc_lbl = gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .css_classes(["dim-label"])
        .build();

    let actions_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(10)
        .margin_top(4)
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

    actions_box.append(&update_btn);
    actions_box.append(&snap_btn);

    // Inline Keep Screen Awake (Movie / Presentation Mode)
    let caffeine_row = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(10)
        .valign(gtk::Align::Center)
        .css_classes(["pebble-inline-switch-row"])
        .build();

    let caffeine_switch = gtk::Switch::builder()
        .active(caffeine::is_active())
        .valign(gtk::Align::Center)
        .build();
    let caffeine_lbl = gtk::Label::builder()
        .label(loc.t("home.caffeine_title"))
        .xalign(0.0)
        .wrap(true)
        .css_classes(["caption", "dim-label"])
        .build();

    {
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        caffeine_switch.connect_state_set(move |_, enable| {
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
            gtk::glib::Propagation::Proceed
        });
    }

    caffeine_row.append(&caffeine_switch);
    caffeine_row.append(&caffeine_lbl);

    hero_right.append(&status_pill_btn);
    hero_right.append(&hero_title_lbl);
    hero_right.append(&hero_desc_lbl);
    hero_right.append(&actions_box);
    hero_right.append(&caffeine_row);

    hero_wrap.append(&monolith_frame);
    hero_wrap.append(&hero_right);
    content.append(&hero_wrap);

    // Collapsible inline diagnostics drawer (revealed on clicking Monolith or Status Pill)
    let diag_revealer = gtk::Revealer::builder()
        .transition_type(gtk::RevealerTransitionType::SlideDown)
        .reveal_child(initial_status != doctor::HealthStatus::Healthy)
        .build();

    let diag_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .css_classes(["pebble-stat-card"])
        .build();
    diag_revealer.set_child(Some(&diag_box));
    content.append(&diag_revealer);

    // Helper to paint current health state across Monolith, Hero text, and Diagnostics drawer
    let apply_health: ApplyHealthFn = {
        let emis_c = emis_pic.clone();
        let pill_lbl = status_pill_lbl.clone();
        let title_lbl = hero_title_lbl.clone();
        let desc_lbl = hero_desc_lbl.clone();
        let diag_c = diag_box.clone();
        let loc_c = loc.clone();
        let nav_c = navigate_to.clone();
        Rc::new(move |checks: &[doctor::HealthCheck]| {
            let status = aggregate_health(checks);
            let total = checks.len();
            let healthy_cnt = checks
                .iter()
                .filter(|c| c.status == doctor::HealthStatus::Healthy)
                .count();

            emis_c.remove_css_class("pebble-monolith-emis-healthy");
            emis_c.remove_css_class("pebble-monolith-emis-warning");
            emis_c.remove_css_class("pebble-monolith-emis-issue");

            pill_lbl.remove_css_class("pebble-pill-healthy");
            pill_lbl.remove_css_class("pebble-pill-warning");
            pill_lbl.remove_css_class("pebble-pill-issue");

            match status {
                doctor::HealthStatus::Healthy => {
                    if let Some(ref tex) = tex_healthy {
                        emis_c.set_paintable(Some(tex));
                    }
                    emis_c.add_css_class("pebble-monolith-emis-healthy");
                    pill_lbl.add_css_class("pebble-pill-healthy");
                    pill_lbl.set_label(&format!(
                        "{healthy_cnt} / {total} {}",
                        loc_c.pick("перевірок пройдено", "checks passed")
                    ));
                    title_lbl.set_label(loc_c.t("home.healthy_title"));
                    desc_lbl.set_label(loc_c.t("home.healthy_desc"));
                }
                doctor::HealthStatus::Warning => {
                    if let Some(ref tex) = tex_warning {
                        emis_c.set_paintable(Some(tex));
                    }
                    emis_c.add_css_class("pebble-monolith-emis-warning");
                    pill_lbl.add_css_class("pebble-pill-warning");
                    pill_lbl.set_label(&format!(
                        "{healthy_cnt} / {total} · {}",
                        loc_c.pick("Є поради", "Tips available")
                    ));
                    title_lbl.set_label(loc_c.t("home.warning_title"));
                    desc_lbl.set_label(loc_c.t("home.warning_desc"));
                }
                doctor::HealthStatus::Issue => {
                    if let Some(ref tex) = tex_issue {
                        emis_c.set_paintable(Some(tex));
                    }
                    emis_c.add_css_class("pebble-monolith-emis-issue");
                    pill_lbl.add_css_class("pebble-pill-issue");
                    pill_lbl.set_label(loc_c.pick("Знайдено проблему", "Issue detected"));
                    title_lbl.set_label(loc_c.pick(
                        "Потрібне швидке виправлення",
                        "Quick fix recommended",
                    ));
                    desc_lbl.set_label(loc_c.t("home.warning_desc"));
                }
            }

            // Populate compact checkup breakdown
            while let Some(child) = diag_c.first_child() {
                diag_c.remove(&child);
            }

            let top_bar = gtk::Box::builder()
                .orientation(gtk::Orientation::Horizontal)
                .spacing(8)
                .build();
            top_bar.append(
                &gtk::Label::builder()
                    .label(loc_c.pick("Швидка діагностика системи", "Quick System Diagnostics"))
                    .xalign(0.0)
                    .hexpand(true)
                    .css_classes(["caption-heading"])
                    .build(),
            );
            let go_doctor = gtk::Button::builder()
                .label(loc_c.pick("Відкрити Лікар →", "Open Doctor →"))
                .css_classes(["flat"])
                .build();
            {
                let nav_click = nav_c.clone();
                go_doctor.connect_clicked(move |_| nav_click("doctor"));
            }
            top_bar.append(&go_doctor);
            diag_c.append(&top_bar);

            for c in checks {
                let row = gtk::Box::builder()
                    .orientation(gtk::Orientation::Horizontal)
                    .spacing(10)
                    .build();
                let cls = match c.status {
                    doctor::HealthStatus::Healthy => "pebble-pill-healthy",
                    doctor::HealthStatus::Warning => "pebble-pill-warning",
                    doctor::HealthStatus::Issue => "pebble-pill-issue",
                };
                let badge = match c.status {
                    doctor::HealthStatus::Healthy => loc_c.t("common.good"),
                    doctor::HealthStatus::Warning => loc_c.t("common.warning"),
                    doctor::HealthStatus::Issue => loc_c.t("common.issue"),
                };
                row.append(
                    &gtk::Label::builder()
                        .label(&c.title)
                        .xalign(0.0)
                        .css_classes(["caption-heading"])
                        .build(),
                );
                row.append(
                    &gtk::Label::builder()
                        .label(&c.message)
                        .xalign(0.0)
                        .hexpand(true)
                        .wrap(true)
                        .css_classes(["caption", "dim-label"])
                        .build(),
                );
                row.append(
                    &gtk::Label::builder()
                        .label(badge)
                        .valign(gtk::Align::Center)
                        .css_classes([cls])
                        .build(),
                );
                diag_c.append(&row);
            }
        })
    };

    apply_health(&initial_checks);

    // Click handler for both Monolith tile and Status pill (live re-check + toggle drawer)
    let trigger_recheck = {
        let rev_c = diag_revealer.clone();
        let apply_c = apply_health.clone();
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        Rc::new(move |toggle_drawer: bool| {
            if toggle_drawer {
                rev_c.set_reveal_child(!rev_c.reveals_child());
            } else {
                rev_c.set_reveal_child(true);
            }
            let apply_bg = apply_c.clone();
            let ov_bg = ov_c.clone();
            let l_bg = loc_c.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let fresh = gtk::gio::spawn_blocking(doctor::run_quick_checkup).await;
                if let Ok(checks) = fresh {
                    apply_bg(&checks);
                    show_toast(
                        &ov_bg,
                        l_bg.pick("Стан системи оновлено", "System health refreshed"),
                    );
                }
            });
        })
    };

    {
        let recheck_btn = trigger_recheck.clone();
        status_pill_btn.connect_clicked(move |_| recheck_btn(true));
    }

    let monolith_click = gtk::GestureClick::new();
    {
        let recheck_tile = trigger_recheck;
        monolith_click.connect_released(move |_, _, _, _| recheck_tile(false));
    }
    monolith_frame.add_controller(monolith_click);

    // 2. Balanced 3-Column Vitals Strip (System | RAM | Primary Disk — no orphan card!)
    let stats_flow = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .homogeneous(true)
        .column_spacing(12)
        .row_spacing(12)
        .min_children_per_line(1)
        .max_children_per_line(3)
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
                loc.pick("Пам'ять", "Memory"),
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

    // 3. Quiet Pebble Self-Update & Release Bar
    let codename = loc.pick(updater::CURRENT_CODENAME_UK, updater::CURRENT_CODENAME_EN);
    let pebble_group = adw::PreferencesGroup::new();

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
                    show_toast(
                        &overlay,
                        &format!("Pebble v{current} — {}", l.t("apps.up_to_date")),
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
