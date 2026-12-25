use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::privacy;

pub fn build_page(toast_overlay: &adw::ToastOverlay) -> gtk::Widget {
    let (scroll, content) = page_container();
    let summary = privacy::inspect_privacy();

    let security_group = adw::PreferencesGroup::builder()
        .title("Захист і приватність")
        .description("Базовий захист системи без складних мережевих налаштувань")
        .build();

    let fw_row = adw::SwitchRow::builder()
        .title("Брандмауер (Firewall)")
        .subtitle(if summary.firewall_installed {
            "Блокує небажані вхідні підключення з мережі"
        } else {
            "Пакет UFW не встановлено в системі"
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
                Err(_) => show_toast(&overlay, "Операцію перервано"),
            }
        });
    });
    security_group.add(&fw_row);

    security_group.add(
        &adw::ActionRow::builder()
            .title("Ізоляція та дозволи програм (Flatpak)")
            .subtitle(if summary.flatpak_available {
                "Підтримується — програми Flatpak працюють у безпечній пісочниці"
            } else {
                "Flatpak ще не встановлено"
            })
            .build(),
    );

    security_group.add(
        &adw::ActionRow::builder()
            .title("Зв'язок із телефоном (KDE Connect)")
            .subtitle(if summary.kdeconnect_available {
                "Доступно — можна обмінюватись файлами та сповіщеннями з Android"
            } else {
                "Встановіть KDE Connect або LocalSend у розділі «Програми»"
            })
            .build(),
    );

    content.append(&security_group);

    let usb_group = adw::PreferencesGroup::builder()
        .title("Підключені флешки та зовнішні диски")
        .description("Знімні накопичувачі, які зараз бачить система")
        .build();

    let drives = privacy::list_usb_drives();
    if drives.is_empty() {
        usb_group.add(
            &adw::ActionRow::builder()
                .title("Флешок не знайдено")
                .subtitle("Підключіть USB-накопичувач, щоб побачити його тут")
                .build(),
        );
    } else {
        for drive in drives {
            let subtitle = format!("/dev/{} · Обсяг: {}", drive.device_name, drive.size_human);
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
