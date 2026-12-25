use crate::i18n::SharedLocale;
use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::privacy::{self, FlatpakPerm, ScanVerdict};

pub fn build_page(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
) -> gtk::Widget {
    let (scroll, content) = page_container();
    let summary = privacy::inspect_privacy();

    // 1. Pre-open File Safety Scanner (SHA-256 + ClamAV + VirusTotal hash lookup)
    let scan_card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(10)
        .css_classes(["pebble-stat-card"])
        .build();

    let scan_header = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .valign(gtk::Align::Center)
        .build();

    let scan_text = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(2)
        .hexpand(true)
        .build();
    scan_text.append(
        &gtk::Label::builder()
            .label(loc.t("privacy.scan_title"))
            .xalign(0.0)
            .css_classes(["heading"])
            .build(),
    );
    scan_text.append(
        &gtk::Label::builder()
            .label(loc.t("privacy.scan_desc"))
            .xalign(0.0)
            .wrap(true)
            .css_classes(["caption", "dim-label"])
            .build(),
    );

    let scan_btn = gtk::Button::builder()
        .label(loc.t("privacy.scan_btn"))
        .valign(gtk::Align::Center)
        .css_classes(["suggested-action"])
        .build();
    scan_header.append(&scan_text);
    scan_header.append(&scan_btn);
    scan_card.append(&scan_header);

    let scan_result = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .visible(false)
        .build();
    scan_card.append(&scan_result);

    {
        let win_c = window.clone();
        let res_box = scan_result.clone();
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        scan_btn.connect_clicked(move |_| {
            let dialog = gtk::FileDialog::builder()
                .title(loc_c.pick("Оберіть файл для перевірки", "Select file to check"))
                .build();
            let rb = res_box.clone();
            let ov = ov_c.clone();
            let l = loc_c.clone();
            dialog.open(Some(&win_c), gtk::gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        show_toast(&ov, l.pick("Перевірка файлу…", "Scanning file…"));
                        let rb2 = rb.clone();
                        let ov2 = ov.clone();
                        let l2 = l.clone();
                        gtk::glib::MainContext::default().spawn_local(async move {
                            let out =
                                gtk::gio::spawn_blocking(move || privacy::scan_file_safety(&path))
                                    .await;
                            match out {
                                Ok(Ok(report)) => {
                                    while let Some(c) = rb2.first_child() {
                                        rb2.remove(&c);
                                    }
                                    let pill_cls = match report.verdict {
                                        ScanVerdict::Clean => "pebble-pill-healthy",
                                        ScanVerdict::ThreatDetected => "pebble-pill-issue",
                                        ScanVerdict::HashOnly => "pebble-pill-info",
                                    };
                                    rb2.append(
                                        &gtk::Label::builder()
                                            .label(format!(
                                                "{} ({})",
                                                report.file_name, report.size_human
                                            ))
                                            .xalign(0.0)
                                            .css_classes(["caption-heading"])
                                            .build(),
                                    );
                                    rb2.append(
                                        &gtk::Label::builder()
                                            .label(&report.summary)
                                            .xalign(0.0)
                                            .wrap(true)
                                            .css_classes([pill_cls])
                                            .build(),
                                    );
                                    rb2.append(
                                        &gtk::Label::builder()
                                            .label(format!("SHA-256: {}", report.sha256))
                                            .xalign(0.0)
                                            .wrap(true)
                                            .selectable(true)
                                            .css_classes(["caption", "dim-label"])
                                            .build(),
                                    );
                                    let vt_btn = gtk::Button::builder()
                                        .label(l2.pick(
                                            "Перевірити хеш на VirusTotal",
                                            "Check Hash on VirusTotal",
                                        ))
                                        .halign(gtk::Align::Start)
                                        .build();
                                    let vt_url = report.virustotal_url.clone();
                                    vt_btn.connect_clicked(move |_| {
                                        let _ = std::process::Command::new("xdg-open")
                                            .arg(&vt_url)
                                            .spawn();
                                    });
                                    rb2.append(&vt_btn);
                                    rb2.set_visible(true);
                                }
                                Ok(Err(err)) => show_toast(&ov2, &format!("{err}")),
                                Err(_) => {}
                            }
                        });
                    }
                }
            });
        });
    }
    content.append(&scan_card);

    // 2. Firewall & basic security
    let security_group = adw::PreferencesGroup::builder()
        .title(loc.pick("Захист і приватність", "Privacy & Security"))
        .build();

    let fw_row = adw::SwitchRow::builder()
        .title(loc.pick("Брандмауер (Firewall)", "Firewall (UFW)"))
        .subtitle(if summary.firewall_installed {
            loc.pick(
                "Блокує небажані вхідні підключення з мережі",
                "Blocks unwanted incoming network connections",
            )
        } else {
            loc.pick("Пакет UFW не встановлено", "UFW package is not installed")
        })
        .active(summary.firewall_enabled)
        .sensitive(summary.firewall_installed)
        .build();

    let overlay_fw = toast_overlay.clone();
    fw_row.connect_active_notify(move |row| {
        let target = row.is_active();
        let overlay = overlay_fw.clone();
        gtk::glib::MainContext::default().spawn_local(async move {
            let res =
                gtk::gio::spawn_blocking(move || privacy::set_firewall_enabled(target)).await;
            match res {
                Ok(Ok(msg)) => show_toast(&overlay, &msg),
                Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                Err(_) => {}
            }
        });
    });
    security_group.add(&fw_row);
    content.append(&security_group);

    // 3. Smartphone-style Flatpak App Permissions
    let perms_group = adw::PreferencesGroup::builder()
        .title(loc.t("privacy.perms_title"))
        .description(loc.t("privacy.perms_desc"))
        .build();

    let flatpak_apps = privacy::list_flatpak_app_permissions();
    if flatpak_apps.is_empty() {
        perms_group.add(
            &adw::ActionRow::builder()
                .title(loc.pick(
                    "Немає встановлених Flatpak-програм",
                    "No Flatpak apps installed",
                ))
                .subtitle(loc.pick(
                    "Тут з'являться тумблери дозволів для програм, встановлених через Flatpak",
                    "Permission switches for Flatpak apps will appear here automatically",
                ))
                .build(),
        );
    } else {
        for app in flatpak_apps {
            let exp = adw::ExpanderRow::builder()
                .title(&app.name)
                .subtitle(&app.app_id)
                .build();

            for (title, perm, initial) in [
                (loc.pick("Доступ до домашньої папки", "Home folder access"), FlatpakPerm::HomeFiles, app.home_files),
                (loc.pick("Доступ до інтернету", "Network access"), FlatpakPerm::Network, app.network),
                (loc.pick("Камера та пристрої", "Camera & devices"), FlatpakPerm::Devices, app.devices),
                (loc.pick("Звук і мікрофон", "Audio & microphone"), FlatpakPerm::Audio, app.audio),
            ] {
                let sw = adw::SwitchRow::builder()
                    .title(title)
                    .active(initial)
                    .build();
                let app_id = app.app_id.clone();
                let ov_p = toast_overlay.clone();
                sw.connect_active_notify(move |r| {
                    let allow = r.is_active();
                    let id = app_id.clone();
                    let ov = ov_p.clone();
                    gtk::glib::MainContext::default().spawn_local(async move {
                        let res = gtk::gio::spawn_blocking(move || {
                            privacy::set_flatpak_permission(&id, perm, allow)
                        })
                        .await;
                        match res {
                            Ok(Ok(msg)) => show_toast(&ov, &msg),
                            Ok(Err(err)) => show_toast(&ov, &format!("{err}")),
                            Err(_) => {}
                        }
                    });
                });
                exp.add_row(&sw);
            }
            perms_group.add(&exp);
        }
    }
    content.append(&perms_group);

    // 4. Connected USB Drives
    let usb_group = adw::PreferencesGroup::builder()
        .title(loc.pick(
            "Підключені флешки та зовнішні диски",
            "Connected USB & External Drives",
        ))
        .build();

    let drives = privacy::list_usb_drives();
    if drives.is_empty() {
        usb_group.add(
            &adw::ActionRow::builder()
                .title(loc.pick("Флешок не знайдено", "No USB drives detected"))
                .subtitle(loc.pick(
                    "Підключіть USB-накопичувач, щоб побачити його тут",
                    "Plug in a USB drive to see it here",
                ))
                .build(),
        );
    } else {
        for drive in drives {
            usb_group.add(
                &adw::ActionRow::builder()
                    .title(&drive.model)
                    .subtitle(format!("/dev/{} · {}", drive.device_name, drive.size_human))
                    .build(),
            );
        }
    }
    content.append(&usb_group);

    scroll.upcast()
}
