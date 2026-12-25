use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::{apps, cleaner, doctor, snapshots, sys, updater};
use std::cell::RefCell;
use std::rc::Rc;

pub fn build_page(toast_overlay: &adw::ToastOverlay) -> gtk::Widget {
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
            "Система працює стабільно",
            "Основні перевірки мережі, звуку, диска та пакетів пройдені без зауважень.",
        )
    } else {
        (
            "dialog-warning-symbolic",
            "pebble-hero-badge-warning",
            "Є кілька порад для системи",
            "Відкрийте «Лікар і Прибирання», щоб переглянути деталі та виправити їх в один клік.",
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

    let title_lbl = gtk::Label::builder()
        .label(hero_title)
        .xalign(0.0)
        .wrap(true)
        .css_classes(["title-2"])
        .build();

    let desc_lbl = gtk::Label::builder()
        .label(hero_desc)
        .xalign(0.0)
        .wrap(true)
        .css_classes(["dim-label"])
        .build();

    text_col.append(&title_lbl);
    text_col.append(&desc_lbl);
    hero_header.append(&icon_badge);
    hero_header.append(&text_col);
    hero_card.append(&hero_header);

    // Responsive quick-actions FlowBox
    let actions_flow = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(10)
        .row_spacing(8)
        .min_children_per_line(1)
        .max_children_per_line(3)
        .build();

    let update_btn = gtk::Button::builder()
        .label("Оновити систему")
        .css_classes(["suggested-action"])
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
            "Система",
            &overview.distro_name,
            &format!("Середовище: {}", overview.desktop_env),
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
                "Оперативна пам'ять",
                &format!(
                    "{} / {}",
                    cleaner::format_bytes(used),
                    cleaner::format_bytes(overview.total_ram_bytes)
                ),
                &format!("Використано {:.0}%", ratio * 100.0),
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
                "Основний диск",
                &format!("Вільно {}", cleaner::format_bytes(overview.disk_free_bytes)),
                &format!(
                    "Усього {} · зайнято {:.0}%",
                    cleaner::format_bytes(overview.disk_total_bytes),
                    ratio * 100.0
                ),
                Some(ratio),
            ),
            -1,
        );
    }

    content.append(&stats_flow);

    // 3. Pebble Self-Update card
    let pebble_group = adw::PreferencesGroup::builder()
        .title("Оновлення Pebble")
        .description("Перевірка нових версій застосунку напряму з GitHub Releases")
        .build();

    let pebble_row = adw::ActionRow::builder()
        .title(format!("Встановлена версія: v{}", updater::CURRENT_VERSION))
        .subtitle("Натисніть «Перевірити», щоб дізнатися про наявність нової версії")
        .build();

    let pebble_btn = gtk::Button::builder()
        .label("Перевірити")
        .valign(gtk::Align::Center)
        .build();

    let pending_deb_url: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    let row_clone = pebble_row.clone();
    let overlay_pebble = toast_overlay.clone();
    let url_store = pending_deb_url.clone();

    pebble_btn.connect_clicked(move |btn| {
        let maybe_url = url_store.borrow().clone();
        if let Some(deb_url) = maybe_url {
            btn.set_sensitive(false);
            btn.set_label("Оновлення…");
            show_toast(&overlay_pebble, "Завантаження та встановлення нової версії Pebble...");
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
                        btn_c.set_label("Актуально");
                        btn_c.remove_css_class("suggested-action");
                        row_c.set_subtitle(&msg);
                        show_toast(&overlay, &msg);
                    }
                    Ok(Err(err)) => {
                        btn_c.set_label("Оновити Pebble");
                        show_toast(&overlay, &format!("Помилка оновлення: {err}"));
                    }
                    Err(_) => {
                        btn_c.set_label("Оновити Pebble");
                        show_toast(&overlay, "Оновлення перервано");
                    }
                }
            });
            return;
        }

        btn.set_sensitive(false);
        btn.set_label("Перевірка…");
        let btn_c = btn.clone();
        let row_c = row_clone.clone();
        let overlay = overlay_pebble.clone();
        let store = url_store.clone();

        gtk::glib::MainContext::default().spawn_local(async move {
            let res = gtk::gio::spawn_blocking(updater::check_pebble_update).await;
            btn_c.set_sensitive(true);
            match res {
                Ok(Ok(updater::UpdateCheckResult::UpToDate { current })) => {
                    btn_c.set_label("Перевірити");
                    row_c.set_subtitle(&format!("У вас вже актуальна версія (v{current})"));
                    show_toast(&overlay, &format!("Pebble v{current} — актуальна версія"));
                }
                Ok(Ok(updater::UpdateCheckResult::UpdateAvailable {
                    latest,
                    release_url,
                    deb_download_url,
                    ..
                })) => {
                    if let Some(deb_url) = deb_download_url {
                        *store.borrow_mut() = Some(deb_url);
                        btn_c.set_label("Оновити Pebble");
                        btn_c.add_css_class("suggested-action");
                        row_c.set_subtitle(&format!(
                            "Доступна версія v{latest} — натисніть, щоб оновити автоматично"
                        ));
                    } else {
                        btn_c.set_label("Перевірити");
                        row_c.set_subtitle(&format!(
                            "Доступна версія v{latest}: {release_url}"
                        ));
                    }
                    show_toast(&overlay, &format!("Доступне оновлення Pebble v{latest}"));
                }
                Ok(Err(err)) => {
                    btn_c.set_label("Перевірити");
                    row_c.set_subtitle("Не вдалося перевірити оновлення (перевірте інтернет)");
                    show_toast(&overlay, &format!("{err}"));
                }
                Err(_) => {
                    btn_c.set_label("Перевірити");
                    show_toast(&overlay, "Перевірку перервано");
                }
            }
        });
    });

    pebble_row.add_suffix(&pebble_btn);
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

    let title_lbl = gtk::Label::builder()
        .label(title)
        .xalign(0.0)
        .css_classes(["caption", "dim-label"])
        .build();

    let value_lbl = gtk::Label::builder()
        .label(value)
        .xalign(0.0)
        .wrap(true)
        .css_classes(["title-4"])
        .build();

    let cap_lbl = gtk::Label::builder()
        .label(caption)
        .xalign(0.0)
        .wrap(true)
        .css_classes(["caption", "dim-label"])
        .build();

    card.append(&title_lbl);
    card.append(&value_lbl);

    if let Some(f) = fraction {
        let bar = gtk::ProgressBar::builder()
            .fraction(f)
            .margin_top(4)
            .css_classes(["pebble-progress"])
            .build();
        card.append(&bar);
    }

    card.append(&cap_lbl);
    card
}
