use crate::i18n::SharedLocale;
use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::{cleaner, doctor};

pub fn build_page(toast_overlay: &adw::ToastOverlay, loc: &SharedLocale) -> gtk::Widget {
    let (scroll, content) = page_container();

    // 1. Health checkup section (Network, Audio, GPU, Disk, Packages + Office Fonts)
    let health_group = adw::PreferencesGroup::builder()
        .title(loc.t("doctor.title"))
        .description(loc.pick(
            "Зрозуміла діагностика мережі, звуку, відеодрайвера та пакетів без терміналу",
            "Plain-language network, audio, GPU driver, and package diagnostics",
        ))
        .build();

    for check in doctor::run_quick_checkup() {
        let row = adw::ActionRow::builder()
            .title(&check.title)
            .subtitle(&check.message)
            .build();

        let (pill_text, pill_class) = match check.status {
            doctor::HealthStatus::Healthy => (loc.t("common.good"), "pebble-pill-healthy"),
            doctor::HealthStatus::Warning => (loc.t("common.warning"), "pebble-pill-warning"),
            doctor::HealthStatus::Issue => (loc.t("common.issue"), "pebble-pill-issue"),
        };

        row.add_suffix(
            &gtk::Label::builder()
                .label(pill_text)
                .valign(gtk::Align::Center)
                .css_classes([pill_class])
                .build(),
        );

        if check.can_autofix {
            let fix_btn = gtk::Button::builder()
                .label(loc.t("common.fix"))
                .valign(gtk::Align::Center)
                .css_classes(["suggested-action"])
                .build();
            let check_id = check.id.clone();
            let overlay_fix = toast_overlay.clone();
            fix_btn.connect_clicked(move |btn| {
                btn.set_sensitive(false);
                let id = check_id.clone();
                let btn_clone = btn.clone();
                let overlay = overlay_fix.clone();
                gtk::glib::MainContext::default().spawn_local(async move {
                    let res = gtk::gio::spawn_blocking(move || doctor::fix_issue(&id)).await;
                    btn_clone.set_sensitive(true);
                    match res {
                        Ok(Ok(msg)) => show_toast(&overlay, &msg),
                        Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                        Err(_) => {}
                    }
                });
            });
            row.add_suffix(&fix_btn);
        }

        health_group.add(&row);
    }

    // One-click Office fonts row
    let fonts_installed = doctor::check_office_fonts_installed();
    let fonts_row = adw::ActionRow::builder()
        .title(loc.pick(
            "Шрифти для документів Office (Word / Excel)",
            "Office-Compatible Fonts (Word / Excel)",
        ))
        .subtitle(if fonts_installed {
            loc.pick(
                "Сумісні шрифти Carlito та Liberation встановлені",
                "Carlito & Liberation metric-compatible fonts are installed",
            )
        } else {
            loc.pick(
                "Встановіть сумісні шрифти, щоб .docx відкривалися 1-в-1 без зміщення тексту",
                "Install metric-compatible fonts so .docx files match Windows layout",
            )
        })
        .build();

    if fonts_installed {
        fonts_row.add_suffix(
            &gtk::Label::builder()
                .label(loc.pick("Встановлено", "Installed"))
                .valign(gtk::Align::Center)
                .css_classes(["pebble-pill-healthy"])
                .build(),
        );
    } else {
        let font_btn = gtk::Button::builder()
            .label(loc.pick("Встановити шрифти", "Install Fonts"))
            .valign(gtk::Align::Center)
            .css_classes(["suggested-action"])
            .build();
        let overlay_f = toast_overlay.clone();
        let row_f = fonts_row.clone();
        let loc_f = loc.clone();
        font_btn.connect_clicked(move |btn| {
            btn.set_sensitive(false);
            let b_c = btn.clone();
            let r_c = row_f.clone();
            let ov = overlay_f.clone();
            let l = loc_f.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(doctor::install_office_fonts).await;
                match res {
                    Ok(Ok(msg)) => {
                        b_c.set_label(l.pick("Встановлено", "Installed"));
                        b_c.remove_css_class("suggested-action");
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
        fonts_row.add_suffix(&font_btn);
    }
    health_group.add(&fonts_row);

    // One-click Support Report row
    let support_row = adw::ActionRow::builder()
        .title(loc.t("doctor.support_title"))
        .subtitle(loc.t("doctor.support_desc"))
        .build();
    let support_btn = gtk::Button::builder()
        .label(loc.t("doctor.support_btn"))
        .valign(gtk::Align::Center)
        .build();
    {
        let ov_s = toast_overlay.clone();
        let loc_s = loc.clone();
        support_btn.connect_clicked(move |_| {
            let report = doctor::generate_support_report();
            if let Some(display) = gtk::gdk::Display::default() {
                display.clipboard().set_text(&report);
                show_toast(
                    &ov_s,
                    loc_s.pick(
                        "Звіт про систему скопійовано в буфер обміну!",
                        "System passport copied to clipboard!",
                    ),
                );
            }
        });
    }
    support_row.add_suffix(&support_btn);
    health_group.add(&support_row);

    // Quick Speaker & Microphone Test before calls
    let audio_test_row = adw::ActionRow::builder()
        .title(loc.pick(
            "Перевірка динаміків і мікрофона перед дзвінком",
            "Speaker & Microphone Check Before Calls",
        ))
        .subtitle(loc.pick(
            "Швидкий стерео-тест або запис голосу на 3 секунди з миттєвим відтворенням",
            "Quick stereo speaker test or 3-second mic recording played right back",
        ))
        .build();
    let audio_btns = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(6)
        .valign(gtk::Align::Center)
        .build();

    let spk_btn = gtk::Button::with_label(loc.pick("Динаміки", "Speakers"));
    {
        let ov_a = toast_overlay.clone();
        let loc_a = loc.clone();
        spk_btn.connect_clicked(move |b| {
            b.set_sensitive(false);
            show_toast(&ov_a, loc_a.pick("Відтворення тесту динаміків…", "Playing speaker test…"));
            let b_c = b.clone();
            let ov = ov_a.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(doctor::test_speakers).await;
                b_c.set_sensitive(true);
                match res {
                    Ok(Ok(msg)) => show_toast(&ov, &msg),
                    Ok(Err(err)) => show_toast(&ov, &format!("{err}")),
                    Err(_) => {}
                }
            });
        });
    }

    let mic_btn = gtk::Button::with_label(loc.pick("Мікрофон (3с)", "Mic (3s)"));
    {
        let ov_m = toast_overlay.clone();
        let loc_m = loc.clone();
        mic_btn.connect_clicked(move |b| {
            b.set_sensitive(false);
            show_toast(
                &ov_m,
                loc_m.pick(
                    "Говоріть у мікрофон 3 секунди — зараз почуєте запис…",
                    "Speak for 3 seconds — playback will start automatically…",
                ),
            );
            let b_c = b.clone();
            let ov = ov_m.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(doctor::test_microphone_loopback).await;
                b_c.set_sensitive(true);
                match res {
                    Ok(Ok(msg)) => show_toast(&ov, &msg),
                    Ok(Err(err)) => show_toast(&ov, &format!("{err}")),
                    Err(_) => {}
                }
            });
        });
    }

    audio_btns.append(&spk_btn);
    audio_btns.append(&mic_btn);
    audio_test_row.add_suffix(&audio_btns);
    health_group.add(&audio_test_row);

    content.append(&health_group);

    // 2. Offline Linux Error Translator card
    let err_card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(10)
        .css_classes(["pebble-stat-card"])
        .build();

    err_card.append(
        &gtk::Label::builder()
            .label(loc.t("doctor.error_title"))
            .xalign(0.0)
            .css_classes(["heading"])
            .build(),
    );
    err_card.append(
        &gtk::Label::builder()
            .label(loc.t("doctor.error_desc"))
            .xalign(0.0)
            .wrap(true)
            .css_classes(["caption", "dim-label"])
            .build(),
    );

    let err_input_row = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .build();
    let err_entry = gtk::Entry::builder()
        .placeholder_text("Could not get lock /var/lib/dpkg/lock · Permission denied · Broken packages…")
        .hexpand(true)
        .build();
    let err_btn = gtk::Button::builder()
        .label(loc.t("doctor.error_btn"))
        .css_classes(["suggested-action"])
        .build();
    err_input_row.append(&err_entry);
    err_input_row.append(&err_btn);
    err_card.append(&err_input_row);

    let err_result_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .visible(false)
        .build();
    err_card.append(&err_result_box);

    let explain = {
        let res_box = err_result_box.clone();
        let ov = toast_overlay.clone();
        move |text: String| {
            if text.trim().is_empty() {
                return;
            }
            while let Some(c) = res_box.first_child() {
                res_box.remove(&c);
            }
            let info = doctor::translate_linux_error(&text);
            res_box.append(
                &gtk::Label::builder()
                    .label(&info.title)
                    .xalign(0.0)
                    .wrap(true)
                    .css_classes(["title-4"])
                    .build(),
            );
            res_box.append(
                &gtk::Label::builder()
                    .label(&info.explanation)
                    .xalign(0.0)
                    .wrap(true)
                    .selectable(true)
                    .build(),
            );
            if let (Some(fix_id), Some(fix_label)) = (info.fix_id, info.fix_label) {
                let fix_b = gtk::Button::builder()
                    .label(fix_label)
                    .halign(gtk::Align::Start)
                    .css_classes(["suggested-action"])
                    .build();
                let ov_f = ov.clone();
                fix_b.connect_clicked(move |b| {
                    b.set_sensitive(false);
                    let b_c = b.clone();
                    let o = ov_f.clone();
                    gtk::glib::MainContext::default().spawn_local(async move {
                        let res = gtk::gio::spawn_blocking(move || doctor::fix_issue(fix_id)).await;
                        b_c.set_sensitive(true);
                        match res {
                            Ok(Ok(msg)) => show_toast(&o, &msg),
                            Ok(Err(err)) => show_toast(&o, &format!("{err}")),
                            Err(_) => {}
                        }
                    });
                });
                res_box.append(&fix_b);
            }
            res_box.set_visible(true);
        }
    };

    {
        let e_c = err_entry.clone();
        let ex = explain.clone();
        err_btn.connect_clicked(move |_| ex(e_c.text().to_string()));
    }
    {
        let ex = explain;
        err_entry.connect_activate(move |e| ex(e.text().to_string()));
    }

    content.append(&err_card);

    // 3. Battery & Power profile section
    let power_group = adw::PreferencesGroup::builder()
        .title(loc.pick("Батарея та живлення", "Battery & Power"))
        .build();

    if let Some(bat) = doctor::read_battery_info() {
        let health_str = bat
            .health_percent
            .map(|h| format!(" · {}: {h}%", loc.pick("Здоров'я", "Health")))
            .unwrap_or_default();
        power_group.add(
            &adw::ActionRow::builder()
                .title(loc.pick("Батарея ноутбука", "Laptop Battery"))
                .subtitle(format!("{}% ({}){}", bat.capacity_percent, bat.status, health_str))
                .build(),
        );
    }

    let active_profile = doctor::get_power_profile();
    let profile_row = adw::ActionRow::builder()
        .title(loc.pick("Режим продуктивності", "Performance Mode"))
        .subtitle(loc.pick(
            "Баланс між тишею, автономністю та швидкістю",
            "Balance battery life, noise, and speed",
        ))
        .build();

    let profiles_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .valign(gtk::Align::Center)
        .css_classes(["linked"])
        .build();

    for (label, profile) in [
        (loc.pick("Економія", "Saver"), doctor::PowerProfile::PowerSaver),
        (loc.pick("Звичайний", "Balanced"), doctor::PowerProfile::Balanced),
        (loc.pick("Максимум", "Max"), doctor::PowerProfile::Performance),
    ] {
        let btn = gtk::Button::with_label(label);
        if active_profile == Some(profile) {
            btn.add_css_class("suggested-action");
        }
        let overlay_p = toast_overlay.clone();
        btn.connect_clicked(move |_| {
            let overlay = overlay_p.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res =
                    gtk::gio::spawn_blocking(move || doctor::set_power_profile(profile)).await;
                match res {
                    Ok(Ok(msg)) => show_toast(&overlay, &msg),
                    Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                    Err(_) => {}
                }
            });
        });
        profiles_box.append(&btn);
    }
    profile_row.add_suffix(&profiles_box);
    power_group.add(&profile_row);
    content.append(&power_group);

    // 4. Safe Disk Cleaner section
    let clean_group = adw::PreferencesGroup::builder()
        .title(loc.pick("Безпечне прибирання диска", "Safe Disk Cleaner"))
        .description(loc.pick(
            "Видаляє лише тимчасові файли та кеш — ваші документи залишаються недоторканими",
            "Removes only cache and trash — your personal files stay untouched",
        ))
        .build();

    for cat in cleaner::scan_categories() {
        let subtitle = format!(
            "{} · {}: {}",
            cat.description,
            loc.pick("Можна звільнити", "Can free"),
            cleaner::format_bytes(cat.estimated_bytes)
        );
        let row = adw::ActionRow::builder()
            .title(cat.title)
            .subtitle(&subtitle)
            .build();

        let btn = gtk::Button::builder()
            .label(loc.t("common.clean"))
            .valign(gtk::Align::Center)
            .build();

        let cat_id = cat.id;
        let cat_title = cat.title;
        let row_clone = row.clone();
        let overlay_c = toast_overlay.clone();

        btn.connect_clicked(move |button| {
            button.set_sensitive(false);
            let btn_clone = button.clone();
            let row_ref = row_clone.clone();
            let overlay = overlay_c.clone();

            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(move || cleaner::clean_category(cat_id)).await;
                btn_clone.set_sensitive(true);
                match res {
                    Ok(Ok(freed)) => {
                        let freed_str = cleaner::format_bytes(freed);
                        row_ref.set_subtitle(&format!("Звільнено: {freed_str}"));
                        show_toast(&overlay, &format!("{cat_title}: {freed_str}"));
                    }
                    Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                    Err(_) => {}
                }
            });
        });

        row.add_suffix(&btn);
        clean_group.add(&row);
    }

    // Leftover dependencies from removed APT packages & unused Flatpak runtimes
    let orphan_row = adw::ActionRow::builder()
        .title(loc.pick(
            "Залишки від видалених програм (APT + Flatpak)",
            "Leftovers from Removed Apps (APT + Flatpak)",
        ))
        .subtitle(loc.pick(
            "Пошук непотрібних бібліотек і рантаймів…",
            "Scanning unused libraries and runtimes…",
        ))
        .build();
    let orphan_btn = gtk::Button::builder()
        .label(loc.t("common.clean"))
        .valign(gtk::Align::Center)
        .sensitive(false)
        .build();
    orphan_row.add_suffix(&orphan_btn);
    clean_group.add(&orphan_row);

    {
        let row_c = orphan_row.clone();
        let btn_c = orphan_btn.clone();
        let loc_c = loc.clone();
        gtk::glib::MainContext::default().spawn_local(async move {
            let summary = gtk::gio::spawn_blocking(cleaner::scan_orphan_packages).await;
            if let Ok(s) = summary {
                let total = s.apt_count + s.flatpak_unused_count;
                if total == 0 {
                    row_c.set_subtitle(loc_c.pick(
                        "Залишкових пакетів не знайдено — система чиста",
                        "No unused dependencies found — system is clean",
                    ));
                } else {
                    let size_hint = if s.apt_bytes > 0 {
                        format!(" (~{})", cleaner::format_bytes(s.apt_bytes))
                    } else {
                        String::new()
                    };
                    row_c.set_subtitle(&format!(
                        "{}: {} APT, {} Flatpak{}",
                        loc_c.pick("Можна безпечно прибрати", "Safe to remove"),
                        s.apt_count,
                        s.flatpak_unused_count,
                        size_hint
                    ));
                    btn_c.set_sensitive(true);
                }
            }
        });
    }

    {
        let row_c = orphan_row.clone();
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        orphan_btn.connect_clicked(move |b| {
            b.set_sensitive(false);
            show_toast(
                &ov_c,
                loc_c.pick("Очищення залишкових пакетів…", "Cleaning unused packages…"),
            );
            let b_c = b.clone();
            let r_c = row_c.clone();
            let ov = ov_c.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(cleaner::clean_orphan_packages).await;
                match res {
                    Ok(Ok(msg)) => {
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
    }

    content.append(&clean_group);

    // 5. "What's using space?" — Top 10 Largest Files (async scan)
    let large_group = adw::PreferencesGroup::builder()
        .title(loc.t("doctor.large_files_title"))
        .description(loc.t("doctor.large_files_desc"))
        .build();

    let large_list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    large_list.append(
        &adw::ActionRow::builder()
            .title(loc.pick("Пошук найбільших файлів…", "Scanning for large files…"))
            .build(),
    );
    large_group.add(&large_list);
    content.append(&large_group);

    {
        let list_c = large_list.clone();
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        gtk::glib::MainContext::default().spawn_local(async move {
            let found = gtk::gio::spawn_blocking(|| cleaner::find_largest_files(10)).await;
            while let Some(c) = list_c.first_child() {
                list_c.remove(&c);
            }
            match found {
                Ok(files) if !files.is_empty() => {
                    for file in files {
                        let parent_hint = file
                            .path
                            .parent()
                            .and_then(|p| p.file_name())
                            .and_then(|n| n.to_str())
                            .unwrap_or("~");
                        let row = adw::ActionRow::builder()
                            .title(&file.name)
                            .subtitle(format!("{} · {parent_hint}", file.size_human))
                            .build();

                        let open_btn = gtk::Button::builder()
                            .icon_name("folder-open-symbolic")
                            .tooltip_text(loc_c.pick("Показати в папці", "Reveal in folder"))
                            .valign(gtk::Align::Center)
                            .css_classes(["flat"])
                            .build();
                        let p_open = file.path.clone();
                        open_btn.connect_clicked(move |_| {
                            let _ = cleaner::reveal_in_file_manager(&p_open);
                        });

                        let trash_btn = gtk::Button::builder()
                            .icon_name("user-trash-symbolic")
                            .tooltip_text(loc_c.pick("У смітник", "Move to Trash"))
                            .valign(gtk::Align::Center)
                            .css_classes(["flat"])
                            .build();
                        let p_trash = file.path.clone();
                        let row_c = row.clone();
                        let ov_t = ov_c.clone();
                        trash_btn.connect_clicked(move |b| {
                            b.set_sensitive(false);
                            match cleaner::move_file_to_trash(&p_trash) {
                                Ok(msg) => {
                                    row_c.set_visible(false);
                                    show_toast(&ov_t, &msg);
                                }
                                Err(err) => {
                                    b.set_sensitive(true);
                                    show_toast(&ov_t, &format!("{err}"));
                                }
                            }
                        });

                        row.add_suffix(&open_btn);
                        row.add_suffix(&trash_btn);
                        list_c.append(&row);
                    }
                }
                _ => {
                    list_c.append(
                        &adw::ActionRow::builder()
                            .title(loc_c.pick(
                                "Великих файлів (> 5 МБ) не знайдено",
                                "No large files (> 5 MB) found",
                            ))
                            .build(),
                    );
                }
            }
        });
    }

    scroll.upcast()
}
