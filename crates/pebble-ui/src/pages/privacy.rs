use crate::i18n::tr;
use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::privacy;
use pebble_core::settings::Language;

pub fn build_page(toast_overlay: &adw::ToastOverlay, lang: Language) -> gtk::Widget {
    let (scroll, content) = page_container();
    let summary = privacy::inspect_privacy();

    let security_group = adw::PreferencesGroup::builder()
        .title(tr(lang, "Захист і приватність", "Privacy & Security"))
        .description(tr(
            lang,
            "Базовий захист системи без складних мережевих налаштувань",
            "Essential system protection without complex firewall rules",
        ))
        .build();

    let fw_row = adw::SwitchRow::builder()
        .title(tr(lang, "Брандмауер (Firewall)", "Firewall (UFW)"))
        .subtitle(if summary.firewall_installed {
            tr(
                lang,
                "Блокує небажані вхідні підключення з мережі",
                "Blocks unwanted incoming network connections",
            )
        } else {
            tr(
                lang,
                "Пакет UFW не встановлено в системі",
                "UFW firewall package is not installed",
            )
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
                Err(_) => show_toast(&overlay, tr(lang, "Операцію перервано", "Cancelled")),
            }
        });
    });
    security_group.add(&fw_row);

    security_group.add(
        &adw::ActionRow::builder()
            .title(tr(
                lang,
                "Ізоляція та дозволи програм (Flatpak)",
                "App Sandboxing & Permissions (Flatpak)",
            ))
            .subtitle(if summary.flatpak_available {
                tr(
                    lang,
                    "Підтримується — програми Flatpak працюють у безпечній пісочниці",
                    "Supported — Flatpak apps run inside a secure sandbox",
                )
            } else {
                tr(lang, "Flatpak ще не встановлено", "Flatpak is not installed yet")
            })
            .build(),
    );

    security_group.add(
        &adw::ActionRow::builder()
            .title(tr(
                lang,
                "Зв'язок із телефоном (KDE Connect)",
                "Phone Link (KDE Connect)",
            ))
            .subtitle(if summary.kdeconnect_available {
                tr(
                    lang,
                    "Доступно — можна обмінюватись файлами та сповіщеннями з Android",
                    "Available — share files and notifications with Android",
                )
            } else {
                tr(
                    lang,
                    "Встановіть KDE Connect або LocalSend у розділі «Програми»",
                    "Install KDE Connect or LocalSend from the Apps section",
                )
            })
            .build(),
    );

    content.append(&security_group);

    let usb_group = adw::PreferencesGroup::builder()
        .title(tr(
            lang,
            "Підключені флешки та зовнішні диски",
            "Connected USB & External Drives",
        ))
        .description(tr(
            lang,
            "Знімні накопичувачі, які зараз бачить система",
            "Removable storage devices currently detected by the system",
        ))
        .build();

    let drives = privacy::list_usb_drives();
    if drives.is_empty() {
        usb_group.add(
            &adw::ActionRow::builder()
                .title(tr(lang, "Флешок не знайдено", "No USB drives detected"))
                .subtitle(tr(
                    lang,
                    "Підключіть USB-накопичувач, щоб побачити його тут",
                    "Plug in a USB drive to see it here",
                ))
                .build(),
        );
    } else {
        for drive in drives {
            let subtitle = format!(
                "/dev/{} · {}: {}",
                drive.device_name,
                tr(lang, "Обсяг", "Size"),
                drive.size_human
            );
            usb_group.add(
                &adw::ActionRow::builder()
                    .title(&drive.model)
                    .subtitle(&subtitle)
                    .build(),
            );
        }
    }

    content.append(&usb_group);
    scroll.upcast()
}
