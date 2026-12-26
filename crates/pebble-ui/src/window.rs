use crate::i18n::{self, SharedLocale};
use crate::pages::{self, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::{apps, feedback, i18n as core_i18n, settings, updater};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

struct Section {
    id: &'static str,
    key: &'static str,
    icon_name: &'static str,
}

const SECTIONS: &[Section] = &[
    Section {
        id: "home",
        key: "nav.home",
        icon_name: "go-home-symbolic",
    },
    Section {
        id: "apps",
        key: "nav.apps",
        icon_name: "system-software-install-symbolic",
    },
    Section {
        id: "compat",
        key: "nav.compat",
        icon_name: "system-search-symbolic",
    },
    Section {
        id: "tools",
        key: "nav.tools",
        icon_name: "document-edit-symbolic",
    },
    Section {
        id: "doctor",
        key: "nav.doctor",
        icon_name: "emblem-system-symbolic",
    },
    Section {
        id: "snapshots",
        key: "nav.snapshots",
        icon_name: "document-revert-symbolic",
    },
    Section {
        id: "privacy",
        key: "nav.privacy",
        icon_name: "security-high-symbolic",
    },
    Section {
        id: "guide",
        key: "nav.guide",
        icon_name: "help-browser-symbolic",
    },
    Section {
        id: "settings",
        key: "nav.settings",
        icon_name: "preferences-system-symbolic",
    },
];

pub fn build_ui(app: &adw::Application, initial_package: Option<PathBuf>) {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Pebble")
        .default_width(1020)
        .default_height(700)
        .width_request(360)
        .height_request(480)
        .build();

    let cfg = settings::load_settings();
    populate_window(&window, &cfg.language, initial_package);
    window.present();
}

pub fn populate_window(
    window: &adw::ApplicationWindow,
    lang_code: &str,
    initial_package: Option<PathBuf>,
) {
    let loc = i18n::load_shared(lang_code);
    let toast_overlay = adw::ToastOverlay::new();

    let stack = gtk::Stack::builder()
        .transition_type(gtk::StackTransitionType::Crossfade)
        .hexpand(true)
        .vexpand(true)
        .build();

    let sidebar_list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::Single)
        .css_classes(["navigation-sidebar"])
        .build();

    for section in SECTIONS {
        let row_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(12)
            .margin_top(7)
            .margin_bottom(7)
            .margin_start(8)
            .margin_end(8)
            .build();

        let icon = gtk::Image::from_icon_name(section.icon_name);
        let label = gtk::Label::builder()
            .label(loc.t(section.key))
            .xalign(0.0)
            .build();

        row_box.append(&icon);
        row_box.append(&label);

        sidebar_list.append(&gtk::ListBoxRow::builder().child(&row_box).build());
    }

    let nav_sidebar = sidebar_list.clone();
    let navigate_to: Rc<dyn Fn(&str)> = Rc::new(move |section_id: &str| {
        if let Some(pos) = SECTIONS.iter().position(|s| s.id == section_id) {
            if let Ok(idx) = i32::try_from(pos) {
                if let Some(row) = nav_sidebar.row_at_index(idx) {
                    nav_sidebar.select_row(Some(&row));
                }
            }
        }
    });

    stack.add_named(
        &pages::home::build_page(window, &toast_overlay, &loc, navigate_to),
        Some("home"),
    );
    stack.add_named(
        &pages::apps::build_page(window, &toast_overlay, &loc),
        Some("apps"),
    );
    stack.add_named(
        &pages::compat::build_page(&toast_overlay, &loc),
        Some("compat"),
    );
    stack.add_named(
        &pages::tools::build_page(window, &toast_overlay, &loc),
        Some("tools"),
    );
    stack.add_named(
        &pages::doctor::build_page(&toast_overlay, &loc),
        Some("doctor"),
    );
    stack.add_named(
        &pages::snapshots::build_page(window, &toast_overlay, &loc),
        Some("snapshots"),
    );
    stack.add_named(
        &pages::privacy::build_page(window, &toast_overlay, &loc),
        Some("privacy"),
    );
    stack.add_named(
        &pages::guide::build_page(window, &toast_overlay, &loc),
        Some("guide"),
    );
    stack.add_named(
        &pages::settings::build_page(window, &toast_overlay, &loc),
        Some("settings"),
    );

    let content_header = adw::HeaderBar::new();
    let content_toolbar = adw::ToolbarView::new();
    content_toolbar.add_top_bar(&content_header);
    content_toolbar.set_content(Some(&stack));

    let content_page = adw::NavigationPage::builder()
        .title(loc.t(SECTIONS[0].key))
        .child(&content_toolbar)
        .build();

    // Sidebar header with Language Manager button (supports built-in + custom JSON packs)
    let sidebar_header = adw::HeaderBar::new();
    let lang_btn = gtk::Button::builder()
        .label(loc.badge_code())
        .tooltip_text(loc.t("lang.dialog_title"))
        .css_classes(["flat", "caption-heading"])
        .build();

    {
        let win_clone = window.clone();
        let overlay_c = toast_overlay.clone();
        let loc_c = loc.clone();
        lang_btn.connect_clicked(move |_| {
            show_language_dialog(&win_clone, &overlay_c, &loc_c);
        });
    }
    sidebar_header.pack_end(&lang_btn);

    let sidebar_toolbar = adw::ToolbarView::new();
    sidebar_toolbar.add_top_bar(&sidebar_header);
    sidebar_toolbar.set_content(Some(&sidebar_list));
    sidebar_toolbar.add_bottom_bar(&build_sidebar_updater(window, &toast_overlay, &loc));

    let sidebar_page = adw::NavigationPage::builder()
        .title("Pebble")
        .child(&sidebar_toolbar)
        .build();

    let split_view = adw::NavigationSplitView::builder()
        .sidebar(&sidebar_page)
        .content(&content_page)
        .min_sidebar_width(230.0)
        .max_sidebar_width(280.0)
        .build();

    let breakpoint = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
        adw::BreakpointConditionLengthType::MaxWidth,
        720.0,
        adw::LengthUnit::Sp,
    ));
    breakpoint.add_setter(&split_view, "collapsed", Some(&true.to_value()));
    window.add_breakpoint(breakpoint);

    let stack_clone = stack.clone();
    let content_page_clone = content_page.clone();
    let split_clone = split_view.clone();
    let loc_nav = loc.clone();
    sidebar_list.connect_row_selected(move |_, row| {
        if let Some(row) = row {
            let idx = row.index();
            if let Ok(idx) = usize::try_from(idx) {
                if let Some(section) = SECTIONS.get(idx) {
                    stack_clone.set_visible_child_name(section.id);
                    content_page_clone.set_title(loc_nav.t(section.key));
                    split_clone.set_show_content(true);
                }
            }
        }
    });

    if let Some(pkg_path) = initial_package {
        if let Some(apps_row) = sidebar_list.row_at_index(1) {
            sidebar_list.select_row(Some(&apps_row));
        }
        let file_name = pkg_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("package")
            .to_string();
        show_toast(
            &toast_overlay,
            &format!("{} {file_name}...", loc.pick("Встановлення", "Installing")),
        );
        let overlay = toast_overlay.clone();
        gtk::glib::MainContext::default().spawn_local(async move {
            let out =
                gtk::gio::spawn_blocking(move || apps::install_local_package(&pkg_path)).await;
            match out {
                Ok(Ok(msg)) => show_toast(&overlay, &msg),
                Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                Err(_) => show_toast(&overlay, "Cancelled"),
            }
        });
    } else if let Some(first_row) = sidebar_list.row_at_index(0) {
        sidebar_list.select_row(Some(&first_row));
    }

    toast_overlay.set_child(Some(&split_view));
    window.set_content(Some(&toast_overlay));
}

/// Language & Community Translations dialog (choose, import .json, or open Web Studio).
pub fn show_language_dialog(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
) {
    let header = adw::HeaderBar::new();
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(16)
        .margin_top(16)
        .margin_bottom(20)
        .margin_start(18)
        .margin_end(18)
        .build();

    let dialog = adw::Dialog::builder()
        .title(loc.t("lang.dialog_title"))
        .content_width(480)
        .content_height(440)
        .build();

    let langs_group = adw::PreferencesGroup::builder()
        .title(loc.pick("Доступні мови", "Available Languages"))
        .description(loc.pick(
            "Вбудовані та додані користувачами мовні пакети (.json)",
            "Built-in and community-contributed language packs (.json)",
        ))
        .build();

    for lang_info in core_i18n::list_available_languages() {
        let subtitle = format!(
            "{} · {}",
            lang_info.code.to_uppercase(),
            if lang_info.built_in {
                loc.pick("Вбудована", "Built-in").to_string()
            } else {
                format!("{} {}", loc.pick("Автор:", "By:"), lang_info.author)
            }
        );
        let row = adw::ActionRow::builder()
            .title(&lang_info.name)
            .subtitle(&subtitle)
            .activatable(true)
            .build();

        if lang_info.code == loc.code {
            row.add_suffix(
                &gtk::Label::builder()
                    .label(loc.pick("Активна", "Active"))
                    .valign(gtk::Align::Center)
                    .css_classes(["pebble-pill-healthy"])
                    .build(),
            );
        }

        let code = lang_info.code.clone();
        let win_c = window.clone();
        let dlg_c = dialog.clone();
        row.connect_activated(move |_| {
            let mut cfg = settings::load_settings();
            cfg.language = code.clone();
            settings::save_settings(&cfg);
            dlg_c.close();
            populate_window(&win_c, &code, None);
        });

        langs_group.add(&row);
    }
    content.append(&langs_group);

    let community_group = adw::PreferencesGroup::builder()
        .title(loc.pick("Додати власну мову", "Contribute or Add a Language"))
        .description(loc.pick(
            "Створіть переклад у веб-студії або імпортуйте готовий .json файл",
            "Translate online in Pebble Translate Studio or import a .json locale file",
        ))
        .build();

    let import_row = adw::ActionRow::builder()
        .title(loc.t("lang.import_btn"))
        .subtitle("~/.local/share/Pebble/locales/")
        .build();
    let import_btn = gtk::Button::builder()
        .label(loc.pick("Імпортувати…", "Import…"))
        .valign(gtk::Align::Center)
        .css_classes(["suggested-action"])
        .build();

    {
        let win_c = window.clone();
        let dlg_c = dialog.clone();
        let ov_c = toast_overlay.clone();
        import_btn.connect_clicked(move |_| {
            let fd = gtk::FileDialog::builder()
                .title("Select Pebble translation .json")
                .build();
            let w = win_c.clone();
            let d = dlg_c.clone();
            let ov = ov_c.clone();
            fd.open(Some(&win_c), gtk::gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        match core_i18n::import_locale_file(&path) {
                            Ok(info) => {
                                let mut cfg = settings::load_settings();
                                cfg.language = info.code.clone();
                                settings::save_settings(&cfg);
                                d.close();
                                populate_window(&w, &info.code, None);
                            }
                            Err(err) => show_toast(&ov, &format!("{err}")),
                        }
                    }
                }
            });
        });
    }
    import_row.add_suffix(&import_btn);
    community_group.add(&import_row);

    let sync_row = adw::ActionRow::builder()
        .title(loc.pick("Оновити мови спільноти (Crowdin / GitHub)", "Sync Community Languages (Crowdin / GitHub)"))
        .subtitle(loc.pick(
            "Завантажує нові переклади напряму з репозиторію без оновлення Pebble",
            "Downloads newly merged translations without reinstalling Pebble",
        ))
        .build();
    let sync_btn = gtk::Button::builder()
        .label(loc.pick("Оновити", "Sync"))
        .valign(gtk::Align::Center)
        .build();
    {
        let win_c = window.clone();
        let dlg_c = dialog.clone();
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        sync_btn.connect_clicked(move |btn| {
            btn.set_sensitive(false);
            let b_c = btn.clone();
            let w = win_c.clone();
            let d = dlg_c.clone();
            let ov = ov_c.clone();
            let l = loc_c.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(core_i18n::sync_community_locales).await;
                b_c.set_sensitive(true);
                match res {
                    Ok(Ok(count)) => {
                        show_toast(
                            &ov,
                            &format!(
                                "{}: {count}",
                                l.pick("Завантажено нових мов спільноти", "Community languages synced")
                            ),
                        );
                        if count > 0 {
                            d.close();
                            show_language_dialog(&w, &ov, &l);
                        }
                    }
                    Ok(Err(err)) => show_toast(&ov, &format!("{err}")),
                    Err(_) => {}
                }
            });
        });
    }
    sync_row.add_suffix(&sync_btn);
    community_group.add(&sync_row);

    let web_row = adw::ActionRow::builder()
        .title(loc.t("lang.portal_btn"))
        .subtitle(core_i18n::TRANSLATION_PORTAL_URL)
        .build();
    let web_btn = gtk::Button::builder()
        .label(loc.pick("Відкрити", "Open"))
        .valign(gtk::Align::Center)
        .build();
    web_btn.connect_clicked(|_| {
        let _ = std::process::Command::new("xdg-open")
            .arg(core_i18n::TRANSLATION_PORTAL_URL)
            .spawn();
    });
    web_row.add_suffix(&web_btn);
    community_group.add(&web_row);

    content.append(&community_group);

    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&content)
        .build();

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&scroll));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(window));
}

/// Present a native Libadwaita Changelog dialog with named stone/mineral release codenames.
pub fn show_changelog_dialog(window: &adw::ApplicationWindow, loc: &SharedLocale) {
    let header = adw::HeaderBar::new();
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(16)
        .margin_top(16)
        .margin_bottom(20)
        .margin_start(18)
        .margin_end(18)
        .build();

    for entry in updater::changelog_entries() {
        let card = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .css_classes(["pebble-stat-card"])
            .build();

        let top_row = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(8)
            .valign(gtk::Align::Center)
            .build();

        let ver_pill = gtk::Label::builder()
            .label(format!("v{} «{}»", entry.version, entry.codename(loc)))
            .css_classes([if entry.version == updater::CURRENT_VERSION {
                "pebble-pill-healthy"
            } else {
                "pebble-pill-neutral"
            }])
            .build();

        let title_lbl = gtk::Label::builder()
            .label(entry.title(loc))
            .xalign(0.0)
            .hexpand(true)
            .wrap(true)
            .css_classes(["heading"])
            .build();

        let date_lbl = gtk::Label::builder()
            .label(entry.date)
            .css_classes(["caption", "dim-label"])
            .build();

        top_row.append(&ver_pill);
        top_row.append(&title_lbl);
        top_row.append(&date_lbl);
        card.append(&top_row);

        let bullets = entry
            .highlights(loc)
            .iter()
            .map(|h| format!("• {h}"))
            .collect::<Vec<_>>()
            .join("\n");

        card.append(
            &gtk::Label::builder()
                .label(&bullets)
                .xalign(0.0)
                .wrap(true)
                .selectable(true)
                .build(),
        );

        content.append(&card);
    }

    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&content)
        .build();

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&scroll));

    let dialog = adw::Dialog::builder()
        .title(loc.pick("Журнал оновлень Pebble", "Pebble Changelog"))
        .content_width(580)
        .content_height(520)
        .child(&toolbar)
        .build();

    dialog.present(Some(window));
}

fn build_sidebar_updater(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
) -> gtk::Box {
    let footer = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(6)
        .css_classes(["pebble-sidebar-footer"])
        .build();

    let text_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(2)
        .hexpand(true)
        .valign(gtk::Align::Center)
        .build();

    let codename = loc.pick(updater::CURRENT_CODENAME_UK, updater::CURRENT_CODENAME_EN);
    text_box.append(
        &gtk::Label::builder()
            .label(format!("Pebble v{} · {codename}", updater::CURRENT_VERSION))
            .xalign(0.0)
            .css_classes(["caption-heading"])
            .build(),
    );

    let status_lbl = gtk::Label::builder()
        .label(loc.pick("Перевірка оновлень…", "Checking updates…"))
        .xalign(0.0)
        .css_classes(["caption", "dim-label"])
        .build();
    text_box.append(&status_lbl);

    let feedback_btn = gtk::Button::builder()
        .icon_name("mail-send-symbolic")
        .tooltip_text(loc.pick("Відгук та пропозиції", "Feedback & Suggestions"))
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .build();
    {
        let win_c = window.clone();
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        feedback_btn.connect_clicked(move |_| show_feedback_dialog(&win_c, &ov_c, &loc_c));
    }

    let changelog_btn = gtk::Button::builder()
        .icon_name("view-list-symbolic")
        .tooltip_text(loc.t("home.changelog"))
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .build();
    {
        let win_c = window.clone();
        let loc_c = loc.clone();
        changelog_btn.connect_clicked(move |_| show_changelog_dialog(&win_c, &loc_c));
    }

    let action_btn = gtk::Button::builder()
        .icon_name("software-update-available-symbolic")
        .tooltip_text(loc.t("home.check_updates"))
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .build();

    let pending_deb_url: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    // Quiet automatic update check on launch (if enabled in Settings)
    if settings::load_settings().check_updates_on_startup {
        let status_c = status_lbl.clone();
        let btn_c = action_btn.clone();
        let store = pending_deb_url.clone();
        let loc_c = loc.clone();
        gtk::glib::MainContext::default().spawn_local(async move {
            let res = gtk::gio::spawn_blocking(updater::check_pebble_update).await;
            match res {
                Ok(Ok(updater::UpdateCheckResult::UpToDate { .. })) => {
                    status_c.set_label(loc_c.pick("Актуальна версія", "Up to date"));
                }
                Ok(Ok(updater::UpdateCheckResult::UpdateAvailable {
                    latest,
                    deb_download_url,
                    ..
                })) => {
                    status_c.set_label(&format!(
                        "{} v{latest}",
                        loc_c.pick("Доступна", "Available")
                    ));
                    if let Some(url) = deb_download_url {
                        *store.borrow_mut() = Some(url);
                        btn_c.remove_css_class("flat");
                        btn_c.add_css_class("suggested-action");
                    }
                }
                _ => status_c.set_label(loc_c.t("home.check_updates")),
            }
        });
    } else {
        status_lbl.set_label(loc.t("home.check_updates"));
    }

    {
        let status_c = status_lbl.clone();
        let store = pending_deb_url.clone();
        let overlay = toast_overlay.clone();
        let loc_c = loc.clone();
        action_btn.connect_clicked(move |btn| {
            let maybe_url = store.borrow().clone();
            if let Some(deb_url) = maybe_url {
                btn.set_sensitive(false);
                status_c.set_label(loc_c.pick("Оновлення…", "Updating…"));
                show_toast(&overlay, loc_c.pick("Оновлення Pebble...", "Updating Pebble..."));
                let btn_ref = btn.clone();
                let st_ref = status_c.clone();
                let store_ref = store.clone();
                let ov_ref = overlay.clone();
                let l = loc_c.clone();
                gtk::glib::MainContext::default().spawn_local(async move {
                    let res =
                        gtk::gio::spawn_blocking(move || updater::install_pebble_update(&deb_url))
                            .await;
                    btn_ref.set_sensitive(true);
                    match res {
                        Ok(Ok(msg)) => {
                            *store_ref.borrow_mut() = None;
                            btn_ref.remove_css_class("suggested-action");
                            btn_ref.add_css_class("flat");
                            st_ref.set_label(l.pick("Перезапустіть Pebble", "Restart Pebble"));
                            show_toast(&ov_ref, &msg);
                        }
                        Ok(Err(err)) => {
                            st_ref.set_label(l.pick("Помилка", "Error"));
                            show_toast(&ov_ref, &format!("{err}"));
                        }
                        Err(_) => {}
                    }
                });
                return;
            }

            btn.set_sensitive(false);
            status_c.set_label(loc_c.pick("Перевірка…", "Checking…"));
            let btn_ref = btn.clone();
            let st_ref = status_c.clone();
            let store_ref = store.clone();
            let ov_ref = overlay.clone();
            let l = loc_c.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(updater::check_pebble_update).await;
                btn_ref.set_sensitive(true);
                match res {
                    Ok(Ok(updater::UpdateCheckResult::UpToDate { current })) => {
                        st_ref.set_label(l.pick("Актуальна версія", "Up to date"));
                        show_toast(&ov_ref, &format!("Pebble v{current} — {}", l.pick("актуально", "up to date")));
                    }
                    Ok(Ok(updater::UpdateCheckResult::UpdateAvailable {
                        latest,
                        deb_download_url,
                        ..
                    })) => {
                        st_ref.set_label(&format!("{} v{latest}", l.pick("Доступна", "Available")));
                        if let Some(url) = deb_download_url {
                            *store_ref.borrow_mut() = Some(url);
                            btn_ref.remove_css_class("flat");
                            btn_ref.add_css_class("suggested-action");
                        }
                        show_toast(&ov_ref, &format!("Pebble v{latest} available!"));
                    }
                    Ok(Err(err)) => {
                        st_ref.set_label(l.pick("Помилка", "Failed"));
                        show_toast(&ov_ref, &format!("{err}"));
                    }
                    Err(_) => {}
                }
            });
        });
    }

    footer.append(&text_box);
    footer.append(&feedback_btn);
    footer.append(&changelog_btn);
    footer.append(&action_btn);
    footer
}

/// Present a clean native Feedback & Feature Suggestion dialog opening pre-filled GitHub Issues.
pub fn show_feedback_dialog(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
) {
    let dialog = adw::Dialog::builder()
        .title(loc.pick("Відгук та пропозиції", "Feedback & Suggestions"))
        .content_width(500)
        .content_height(500)
        .build();

    let header = adw::HeaderBar::new();
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(14)
        .margin_top(16)
        .margin_bottom(20)
        .margin_start(18)
        .margin_end(18)
        .build();

    content.append(
        &gtk::Label::builder()
            .label(loc.pick(
                "Запропонуйте нову функцію, поділіться враженням або повідомте про помилку — це допомагає робити Pebble кращим.",
                "Suggest a new feature, share feedback, or report a bug — every message helps improve Pebble.",
            ))
            .xalign(0.0)
            .wrap(true)
            .css_classes(["dim-label"])
            .build(),
    );

    // Feedback kind selector
    let selected_kind: Rc<RefCell<feedback::FeedbackKind>> =
        Rc::new(RefCell::new(feedback::FeedbackKind::Suggestion));
    let kinds_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .css_classes(["linked"])
        .halign(gtk::Align::Start)
        .build();

    let mut kind_btns: Vec<(feedback::FeedbackKind, gtk::Button)> = Vec::new();
    for kind in feedback::FeedbackKind::ALL {
        let btn = gtk::Button::with_label(loc.pick(kind.label_uk(), kind.label_en()));
        if *kind == feedback::FeedbackKind::Suggestion {
            btn.add_css_class("suggested-action");
        }
        kinds_box.append(&btn);
        kind_btns.push((*kind, btn));
    }
    let all_kind_btns = kind_btns.clone();
    for (kind, btn) in kind_btns {
        let siblings = all_kind_btns.clone();
        let sel = selected_kind.clone();
        btn.connect_clicked(move |_| {
            *sel.borrow_mut() = kind;
            for (k, b) in &siblings {
                if *k == kind {
                    b.add_css_class("suggested-action");
                } else {
                    b.remove_css_class("suggested-action");
                }
            }
        });
    }
    content.append(&kinds_box);

    // Title input
    let title_entry = gtk::Entry::builder()
        .placeholder_text(loc.pick(
            "Короткий заголовок (наприклад: Додати таймер вимкнення ПК)",
            "Short title (e.g. Add shutdown timer)",
        ))
        .hexpand(true)
        .build();
    content.append(&title_entry);

    // Multi-line details input
    let text_view = gtk::TextView::builder()
        .wrap_mode(gtk::WrapMode::WordChar)
        .top_margin(10)
        .bottom_margin(10)
        .left_margin(10)
        .right_margin(10)
        .build();
    let text_scroll = gtk::ScrolledWindow::builder()
        .min_content_height(130)
        .vexpand(true)
        .css_classes(["frame"])
        .child(&text_view)
        .build();
    content.append(&text_scroll);

    // Optional anonymized system info checkbox
    let include_sys = gtk::CheckButton::builder()
        .label(loc.pick(
            "Додати коротку інфу про систему (дистрибутив, версія Pebble — без особистих даних)",
            "Attach anonymized system info (distro, Pebble version — no personal data)",
        ))
        .active(true)
        .build();
    content.append(&include_sys);

    // Action buttons
    let actions = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .halign(gtk::Align::End)
        .build();

    let copy_btn = gtk::Button::builder()
        .label(loc.pick("Скопіювати текст", "Copy Text"))
        .build();
    {
        let title_c = title_entry.clone();
        let tv_c = text_view.clone();
        let sys_c = include_sys.clone();
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        copy_btn.connect_clicked(move |_| {
            let buf = tv_c.buffer();
            let details = buf
                .text(&buf.start_iter(), &buf.end_iter(), false)
                .to_string();
            let full = format!(
                "{}\n\n{}",
                title_c.text(),
                feedback::format_feedback_body(&details, sys_c.is_active())
            );
            if let Some(display) = gtk::gdk::Display::default() {
                display.clipboard().set_text(full.trim());
                show_toast(
                    &ov_c,
                    loc_c.pick("Текст відгуку скопійовано", "Feedback text copied"),
                );
            }
        });
    }

    let send_btn = gtk::Button::builder()
        .label(loc.pick("Надіслати на GitHub", "Submit on GitHub"))
        .css_classes(["suggested-action"])
        .build();
    {
        let kind_c = selected_kind.clone();
        let title_c = title_entry.clone();
        let tv_c = text_view.clone();
        let sys_c = include_sys.clone();
        let dlg_c = dialog.clone();
        let ov_c = toast_overlay.clone();
        let loc_c = loc.clone();
        send_btn.connect_clicked(move |_| {
            let buf = tv_c.buffer();
            let details = buf
                .text(&buf.start_iter(), &buf.end_iter(), false)
                .to_string();
            let url = feedback::build_github_issue_url(
                *kind_c.borrow(),
                &title_c.text(),
                &details,
                sys_c.is_active(),
            );
            match feedback::open_feedback_url(&url) {
                Ok(()) => {
                    show_toast(
                        &ov_c,
                        loc_c.pick(
                            "Відкрито форму відгуку на GitHub — дякуємо!",
                            "Opened GitHub feedback form — thank you!",
                        ),
                    );
                    dlg_c.close();
                }
                Err(err) => show_toast(&ov_c, &format!("{err}")),
            }
        });
    }

    actions.append(&copy_btn);
    actions.append(&send_btn);
    content.append(&actions);

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&content));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(window));
}
