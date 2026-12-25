use crate::i18n::tr;
use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::settings::{self, Language};
use pebble_core::snapshots::{self, RestorePoint};

pub fn build_page(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    lang: Language,
) -> gtk::Widget {
    let (scroll, content) = page_container();

    let backend = snapshots::detect_backend();
    let backend_desc = match backend {
        snapshots::SnapshotBackend::Timeshift => tr(
            lang,
            "Активний механізм знімків: Timeshift",
            "Active snapshot backend: Timeshift",
        ),
        snapshots::SnapshotBackend::Snapper => tr(
            lang,
            "Активний механізм знімків: Snapper",
            "Active snapshot backend: Snapper",
        ),
        snapshots::SnapshotBackend::Unavailable => tr(
            lang,
            "Для системних точок відновлення встановіть Timeshift або Snapper",
            "Install Timeshift or Snapper to enable system restore points",
        ),
    };

    // 1. Create restore point & Auto-snapshot toggle
    let restore_group = adw::PreferencesGroup::builder()
        .title(tr(lang, "Точки відновлення системи", "System Restore Points"))
        .description(backend_desc)
        .build();

    let cfg = settings::load_settings();
    let auto_row = adw::SwitchRow::builder()
        .title(tr(
            lang,
            "Автоматично створювати точку перед оновленням системи",
            "Auto-create restore point before system updates",
        ))
        .subtitle(tr(
            lang,
            "Коли ви натискаєте «Оновити систему» на Головній, Pebble спочатку робить знімок",
            "When clicking Update System on Home, Pebble creates a safety snapshot first",
        ))
        .active(cfg.auto_snapshot_before_update)
        .sensitive(backend != snapshots::SnapshotBackend::Unavailable)
        .build();

    {
        let overlay_auto = toast_overlay.clone();
        auto_row.connect_active_notify(move |row| {
            let mut s = settings::load_settings();
            s.auto_snapshot_before_update = row.is_active();
            settings::save_settings(&s);
            show_toast(
                &overlay_auto,
                if s.auto_snapshot_before_update {
                    tr(
                        lang,
                        "Автознімок перед оновленням увімкнено",
                        "Pre-update auto-snapshot enabled",
                    )
                } else {
                    tr(
                        lang,
                        "Автознімок перед оновленням вимкнено",
                        "Pre-update auto-snapshot disabled",
                    )
                },
            );
        });
    }
    restore_group.add(&auto_row);

    let label_row = adw::EntryRow::builder()
        .title(tr(
            lang,
            "Назва точки (наприклад, «Перед оновленням»)",
            "Point label (e.g. Before update)",
        ))
        .build();
    restore_group.add(&label_row);

    let create_row = adw::ActionRow::builder()
        .title(tr(
            lang,
            "Зберегти поточний стан системи",
            "Save current system state",
        ))
        .subtitle(tr(
            lang,
            "Дозволить повернути систему назад, якщо щось піде не так",
            "Lets you roll back the system if anything goes wrong",
        ))
        .build();

    let create_btn = gtk::Button::builder()
        .label(tr(lang, "Створити точку зараз", "Create Now"))
        .valign(gtk::Align::Center)
        .css_classes(["suggested-action"])
        .build();

    create_row.add_suffix(&create_btn);
    restore_group.add(&create_row);
    content.append(&restore_group);

    // 2. Real list of existing restore points with Refresh & Rollback
    let list_header = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .build();

    list_header.append(
        &gtk::Label::builder()
            .label(tr(lang, "Збережені точки відновлення", "Saved Restore Points"))
            .xalign(0.0)
            .hexpand(true)
            .css_classes(["heading"])
            .build(),
    );

    let refresh_btn = gtk::Button::builder()
        .icon_name("view-refresh-symbolic")
        .tooltip_text(tr(
            lang,
            "Завантажити список знімків (може запросити пароль)",
            "Refresh snapshot list (may ask for password)",
        ))
        .css_classes(["flat"])
        .build();

    list_header.append(&refresh_btn);
    content.append(&list_header);

    let snapshots_list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    content.append(&snapshots_list);

    let initial_points = snapshots::list_restore_points();
    render_snapshots(&snapshots_list, &initial_points, window, toast_overlay, lang);

    // Wire Create button so it refreshes list after creation
    {
        let label_entry = label_row.clone();
        let overlay_snap = toast_overlay.clone();
        let list_ref = snapshots_list.clone();
        let win_ref = window.clone();
        create_btn.connect_clicked(move |btn| {
            let label = label_entry.text().to_string();
            btn.set_sensitive(false);
            show_toast(
                &overlay_snap,
                tr(lang, "Створення точки відновлення...", "Creating restore point..."),
            );
            let btn_clone = btn.clone();
            let overlay = overlay_snap.clone();
            let list_c = list_ref.clone();
            let win_c = win_ref.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res =
                    gtk::gio::spawn_blocking(move || snapshots::create_restore_point(&label)).await;
                btn_clone.set_sensitive(true);
                match res {
                    Ok(Ok(msg)) => {
                        show_toast(&overlay, &msg);
                        let pts = snapshots::list_restore_points();
                        render_snapshots(&list_c, &pts, &win_c, &overlay, lang);
                    }
                    Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                    Err(_) => show_toast(&overlay, tr(lang, "Операцію перервано", "Cancelled")),
                }
            });
        });
    }

    // Wire Refresh button (elevated read if Timeshift hides list from non-root)
    {
        let list_ref = snapshots_list.clone();
        let win_ref = window.clone();
        let overlay_ref = toast_overlay.clone();
        refresh_btn.connect_clicked(move |btn| {
            btn.set_sensitive(false);
            let b_c = btn.clone();
            let list_c = list_ref.clone();
            let win_c = win_ref.clone();
            let ov_c = overlay_ref.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res =
                    gtk::gio::spawn_blocking(snapshots::list_restore_points_privileged).await;
                b_c.set_sensitive(true);
                match res {
                    Ok(Ok(pts)) => {
                        render_snapshots(&list_c, &pts, &win_c, &ov_c, lang);
                        show_toast(
                            &ov_c,
                            &format!(
                                "{}: {}",
                                tr(lang, "Знайдено точок відновлення", "Restore points found"),
                                pts.len()
                            ),
                        );
                    }
                    Ok(Err(err)) => show_toast(&ov_c, &format!("{err}")),
                    Err(_) => show_toast(&ov_c, tr(lang, "Операцію перервано", "Cancelled")),
                }
            });
        });
    }

    // 3. Personal File Backup section
    let backup_group = adw::PreferencesGroup::builder()
        .title(tr(
            lang,
            "Резервна копія особистих файлів",
            "Personal Files Backup",
        ))
        .description(tr(
            lang,
            "Швидке копіювання Документів, Зображень та Робочого столу на флешку або зовнішній диск",
            "Quickly copy Documents, Pictures, and Desktop to a USB drive or external disk",
        ))
        .build();

    let backup_row = adw::ActionRow::builder()
        .title(tr(lang, "Зробити копію моїх файлів", "Back up my files"))
        .subtitle(tr(
            lang,
            "Оберіть папку на зовнішньому диску або флешці",
            "Choose a folder on an external drive or USB stick",
        ))
        .build();

    let backup_btn = gtk::Button::builder()
        .label(tr(lang, "Обрати папку…", "Select Folder…"))
        .valign(gtk::Align::Center)
        .build();

    let win_clone = window.clone();
    let overlay_bkp = toast_overlay.clone();
    backup_btn.connect_clicked(move |_| {
        let dialog = gtk::FileDialog::builder()
            .title(tr(
                lang,
                "Оберіть папку для збереження копії",
                "Choose backup destination folder",
            ))
            .build();
        let overlay = overlay_bkp.clone();
        dialog.select_folder(Some(&win_clone), gtk::gio::Cancellable::NONE, move |res| {
            if let Ok(folder) = res {
                if let Some(path) = folder.path() {
                    show_toast(
                        &overlay,
                        tr(lang, "Копіювання особистих файлів...", "Backing up personal files..."),
                    );
                    let overlay_done = overlay.clone();
                    gtk::glib::MainContext::default().spawn_local(async move {
                        let out =
                            gtk::gio::spawn_blocking(move || snapshots::backup_personal_files(&path))
                                .await;
                        match out {
                            Ok(Ok(msg)) => show_toast(&overlay_done, &msg),
                            Ok(Err(err)) => show_toast(&overlay_done, &format!("{err}")),
                            Err(_) => {
                                show_toast(&overlay_done, tr(lang, "Копіювання перервано", "Cancelled"))
                            }
                        }
                    });
                }
            }
        });
    });

    backup_row.add_suffix(&backup_btn);
    backup_group.add(&backup_row);
    content.append(&backup_group);

    scroll.upcast()
}

fn render_snapshots(
    list_box: &gtk::ListBox,
    points: &[RestorePoint],
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    lang: Language,
) {
    while let Some(child) = list_box.first_child() {
        list_box.remove(&child);
    }

    if points.is_empty() {
        list_box.append(
            &adw::ActionRow::builder()
                .title(tr(
                    lang,
                    "Список точок порожній або потребує оновлення",
                    "No restore points loaded yet",
                ))
                .subtitle(tr(
                    lang,
                    "Створіть першу точку вище або натисніть значок оновлення справа, щоб прочитати знімки",
                    "Create your first restore point above or click refresh to load existing snapshots",
                ))
                .build(),
        );
        return;
    }

    for pt in points {
        let subtitle = format!(
            "{} · {}",
            pt.created_at,
            if pt.automatic {
                tr(lang, "Автоматична", "Automatic")
            } else {
                tr(lang, "Ручна", "Manual")
            }
        );
        let row = adw::ActionRow::builder()
            .title(&pt.label)
            .subtitle(&subtitle)
            .build();

        let rollback_btn = gtk::Button::builder()
            .label(tr(lang, "Відновити", "Restore"))
            .valign(gtk::Align::Center)
            .build();

        let snap_id = pt.id.clone();
        let snap_label = pt.label.clone();
        let win_ref = window.clone();
        let overlay_ref = toast_overlay.clone();

        rollback_btn.connect_clicked(move |_| {
            let alert = adw::AlertDialog::new(
                Some(tr(
                    lang,
                    "Відновити систему до цієї точки?",
                    "Restore system to this snapshot?",
                )),
                Some(&format!(
                    "{}: «{snap_label}» ({snap_id}). {}",
                    tr(lang, "Обраний знімок", "Selected snapshot"),
                    tr(
                        lang,
                        "Системні файли повернуться до цього стану. Після завершення знадобиться перезавантаження.",
                        "System files will be rolled back to this point. A reboot will be required afterwards."
                    )
                )),
            );
            alert.add_response("cancel", tr(lang, "Скасувати", "Cancel"));
            alert.add_response("restore", tr(lang, "Відновити", "Restore"));
            alert.set_response_appearance("restore", adw::ResponseAppearance::Destructive);
            alert.set_default_response(Some("cancel"));

            let id_bg = snap_id.clone();
            let ov_bg = overlay_ref.clone();
            alert.connect_response(None, move |_, response| {
                if response == "restore" {
                    show_toast(
                        &ov_bg,
                        tr(lang, "Відновлення системи...", "Restoring snapshot..."),
                    );
                    let id_inner = id_bg.clone();
                    let ov_inner = ov_bg.clone();
                    gtk::glib::MainContext::default().spawn_local(async move {
                        let res =
                            gtk::gio::spawn_blocking(move || snapshots::restore_snapshot(&id_inner))
                                .await;
                        match res {
                            Ok(Ok(msg)) => show_toast(&ov_inner, &msg),
                            Ok(Err(err)) => show_toast(&ov_inner, &format!("{err}")),
                            Err(_) => {
                                show_toast(&ov_inner, tr(lang, "Відновлення перервано", "Cancelled"))
                            }
                        }
                    });
                }
            });

            alert.present(Some(&win_ref));
        });

        row.add_suffix(&rollback_btn);
        list_box.append(&row);
    }
}
