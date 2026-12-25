use crate::i18n::tr;
use crate::pages::{self, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::settings::{self, Language};
use pebble_core::{apps, updater};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

struct Section {
    id: &'static str,
    title_uk: &'static str,
    title_en: &'static str,
    icon_name: &'static str,
}

impl Section {
    fn title(&self, lang: Language) -> &'static str {
        tr(lang, self.title_uk, self.title_en)
    }
}

const SECTIONS: &[Section] = &[
    Section {
        id: "home",
        title_uk: "Головна",
        title_en: "Home",
        icon_name: "go-home-symbolic",
    },
    Section {
        id: "apps",
        title_uk: "Програми",
        title_en: "Apps",
        icon_name: "system-software-install-symbolic",
    },
    Section {
        id: "compat",
        title_uk: "Сумісність",
        title_en: "Compatibility",
        icon_name: "system-search-symbolic",
    },
    Section {
        id: "doctor",
        title_uk: "Лікар і Прибирання",
        title_en: "Doctor & Cleaner",
        icon_name: "emblem-system-symbolic",
    },
    Section {
        id: "snapshots",
        title_uk: "Відновлення і Бекап",
        title_en: "Restore & Backup",
        icon_name: "document-revert-symbolic",
    },
    Section {
        id: "privacy",
        title_uk: "Захист і Пристрої",
        title_en: "Privacy & Devices",
        icon_name: "security-high-symbolic",
    },
    Section {
        id: "guide",
        title_uk: "Допомога",
        title_en: "Guide",
        icon_name: "help-browser-symbolic",
    },
];

pub fn build_ui(app: &adw::Application, initial_package: Option<PathBuf>) {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Pebble")
        .default_width(1000)
        .default_height(690)
        .width_request(360)
        .height_request(480)
        .build();

    let cfg = settings::load_settings();
    populate_window(&window, cfg.language, initial_package);
    window.present();
}

pub fn populate_window(
    window: &adw::ApplicationWindow,
    lang: Language,
    initial_package: Option<PathBuf>,
) {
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
            .margin_top(8)
            .margin_bottom(8)
            .margin_start(8)
            .margin_end(8)
            .build();

        let icon = gtk::Image::from_icon_name(section.icon_name);
        let label = gtk::Label::builder()
            .label(section.title(lang))
            .xalign(0.0)
            .build();

        row_box.append(&icon);
        row_box.append(&label);

        let row = gtk::ListBoxRow::builder().child(&row_box).build();
        sidebar_list.append(&row);
    }

    stack.add_named(
        &pages::home::build_page(window, &toast_overlay, lang),
        Some("home"),
    );
    stack.add_named(
        &pages::apps::build_page(window, &toast_overlay, lang),
        Some("apps"),
    );
    stack.add_named(
        &pages::compat::build_page(&toast_overlay, lang),
        Some("compat"),
    );
    stack.add_named(
        &pages::doctor::build_page(&toast_overlay, lang),
        Some("doctor"),
    );
    stack.add_named(
        &pages::snapshots::build_page(window, &toast_overlay, lang),
        Some("snapshots"),
    );
    stack.add_named(
        &pages::privacy::build_page(&toast_overlay, lang),
        Some("privacy"),
    );
    stack.add_named(&pages::guide::build_page(lang), Some("guide"));

    let content_header = adw::HeaderBar::new();
    let content_toolbar = adw::ToolbarView::new();
    content_toolbar.add_top_bar(&content_header);
    content_toolbar.set_content(Some(&stack));

    let content_page = adw::NavigationPage::builder()
        .title(SECTIONS[0].title(lang))
        .child(&content_toolbar)
        .build();

    // Sidebar header with compact UA / EN language toggle
    let sidebar_header = adw::HeaderBar::new();
    let lang_btn = gtk::Button::builder()
        .label(lang.code())
        .tooltip_text(tr(
            lang,
            "Перемкнути мову інтерфейсу (Українська / English)",
            "Switch UI language (English / Українська)",
        ))
        .css_classes(["flat", "caption-heading"])
        .build();

    {
        let win_clone = window.clone();
        lang_btn.connect_clicked(move |_| {
            let mut cfg = settings::load_settings();
            cfg.language = cfg.language.toggled();
            settings::save_settings(&cfg);
            populate_window(&win_clone, cfg.language, None);
        });
    }
    sidebar_header.pack_end(&lang_btn);

    let sidebar_toolbar = adw::ToolbarView::new();
    sidebar_toolbar.add_top_bar(&sidebar_header);
    sidebar_toolbar.set_content(Some(&sidebar_list));
    sidebar_toolbar.add_bottom_bar(&build_sidebar_updater(window, &toast_overlay, lang));

    let sidebar_page = adw::NavigationPage::builder()
        .title("Pebble")
        .child(&sidebar_toolbar)
        .build();

    let split_view = adw::NavigationSplitView::builder()
        .sidebar(&sidebar_page)
        .content(&content_page)
        .min_sidebar_width(225.0)
        .max_sidebar_width(275.0)
        .build();

    // Responsive breakpoint: collapse sidebar smoothly on narrow windows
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
    sidebar_list.connect_row_selected(move |_, row| {
        if let Some(row) = row {
            let idx = row.index();
            if let Ok(idx) = usize::try_from(idx) {
                if let Some(section) = SECTIONS.get(idx) {
                    stack_clone.set_visible_child_name(section.id);
                    content_page_clone.set_title(section.title(lang));
                    split_clone.set_show_content(true);
                }
            }
        }
    });

    // If opened with a package file (.deb / .AppImage / .flatpakref), switch to Apps and install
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
            &format!(
                "{} {file_name}...",
                tr(lang, "Встановлення", "Installing")
            ),
        );
        let overlay = toast_overlay.clone();
        gtk::glib::MainContext::default().spawn_local(async move {
            let out =
                gtk::gio::spawn_blocking(move || apps::install_local_package(&pkg_path)).await;
            match out {
                Ok(Ok(msg)) => show_toast(&overlay, &msg),
                Ok(Err(err)) => show_toast(&overlay, &format!("{err}")),
                Err(_) => show_toast(&overlay, tr(lang, "Встановлення перервано", "Cancelled")),
            }
        });
    } else if let Some(first_row) = sidebar_list.row_at_index(0) {
        sidebar_list.select_row(Some(&first_row));
    }

    toast_overlay.set_child(Some(&split_view));
    window.set_content(Some(&toast_overlay));
}

/// Present a native Libadwaita Changelog dialog with structured release history.
pub fn show_changelog_dialog(window: &adw::ApplicationWindow, lang: Language) {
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
            .label(format!("v{}", entry.version))
            .css_classes([if entry.version == updater::CURRENT_VERSION {
                "pebble-pill-healthy"
            } else {
                "pebble-pill-neutral"
            }])
            .build();

        let title_lbl = gtk::Label::builder()
            .label(entry.title(lang))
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
            .highlights(lang)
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
        .title(tr(lang, "Журнал оновлень Pebble", "Pebble Changelog"))
        .content_width(560)
        .content_height(500)
        .child(&toolbar)
        .build();

    dialog.present(Some(window));
}

/// Compact sidebar footer displaying Pebble version, Changelog button & live updater.
fn build_sidebar_updater(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    lang: Language,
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

    let version_lbl = gtk::Label::builder()
        .label(format!("Pebble v{}", updater::CURRENT_VERSION))
        .xalign(0.0)
        .css_classes(["caption-heading"])
        .build();

    let status_lbl = gtk::Label::builder()
        .label(tr(lang, "Перевірка оновлень…", "Checking updates…"))
        .xalign(0.0)
        .css_classes(["caption", "dim-label"])
        .build();

    text_box.append(&version_lbl);
    text_box.append(&status_lbl);

    let changelog_btn = gtk::Button::builder()
        .icon_name("view-list-symbolic")
        .tooltip_text(tr(lang, "Журнал оновлень (Changelog)", "Changelog"))
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .build();

    {
        let win_clone = window.clone();
        changelog_btn.connect_clicked(move |_| show_changelog_dialog(&win_clone, lang));
    }

    let action_btn = gtk::Button::builder()
        .icon_name("software-update-available-symbolic")
        .tooltip_text(tr(
            lang,
            "Перевірити оновлення Pebble",
            "Check Pebble updates",
        ))
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .build();

    let pending_deb_url: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    // Quiet automatic check on launch
    {
        let status_c = status_lbl.clone();
        let btn_c = action_btn.clone();
        let store = pending_deb_url.clone();
        gtk::glib::MainContext::default().spawn_local(async move {
            let res = gtk::gio::spawn_blocking(updater::check_pebble_update).await;
            match res {
                Ok(Ok(updater::UpdateCheckResult::UpToDate { .. })) => {
                    status_c.set_label(tr(lang, "Актуальна версія", "Up to date"));
                }
                Ok(Ok(updater::UpdateCheckResult::UpdateAvailable {
                    latest,
                    deb_download_url,
                    ..
                })) => {
                    status_c.set_label(&format!(
                        "{} v{latest}",
                        tr(lang, "Доступна", "Available")
                    ));
                    if let Some(url) = deb_download_url {
                        *store.borrow_mut() = Some(url);
                        btn_c.remove_css_class("flat");
                        btn_c.add_css_class("suggested-action");
                        btn_c.set_tooltip_text(Some(&format!(
                            "{} v{latest}",
                            tr(lang, "Оновити Pebble до", "Update Pebble to")
                        )));
                    }
                }
                _ => {
                    status_c.set_label(tr(lang, "Перевірити оновлення", "Check updates"));
                }
            }
        });
    }

    // Manual check or one-click install on click
    {
        let status_c = status_lbl.clone();
        let store = pending_deb_url.clone();
        let overlay = toast_overlay.clone();
        action_btn.connect_clicked(move |btn| {
            let maybe_url = store.borrow().clone();
            if let Some(deb_url) = maybe_url {
                btn.set_sensitive(false);
                status_c.set_label(tr(lang, "Оновлення…", "Updating…"));
                show_toast(
                    &overlay,
                    tr(
                        lang,
                        "Завантаження та встановлення нової версії Pebble...",
                        "Downloading and installing new Pebble version...",
                    ),
                );
                let btn_ref = btn.clone();
                let st_ref = status_c.clone();
                let store_ref = store.clone();
                let ov_ref = overlay.clone();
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
                            st_ref.set_label(tr(lang, "Перезапустіть Pebble", "Restart Pebble"));
                            show_toast(&ov_ref, &msg);
                        }
                        Ok(Err(err)) => {
                            st_ref.set_label(tr(lang, "Помилка оновлення", "Update error"));
                            show_toast(&ov_ref, &format!("{err}"));
                        }
                        Err(_) => st_ref.set_label(tr(lang, "Перервано", "Cancelled")),
                    }
                });
                return;
            }

            btn.set_sensitive(false);
            status_c.set_label(tr(lang, "Перевірка…", "Checking…"));
            let btn_ref = btn.clone();
            let st_ref = status_c.clone();
            let store_ref = store.clone();
            let ov_ref = overlay.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(updater::check_pebble_update).await;
                btn_ref.set_sensitive(true);
                match res {
                    Ok(Ok(updater::UpdateCheckResult::UpToDate { current })) => {
                        st_ref.set_label(tr(lang, "Актуальна версія", "Up to date"));
                        show_toast(
                            &ov_ref,
                            &format!(
                                "Pebble v{current} — {}",
                                tr(lang, "актуальна версія", "up to date")
                            ),
                        );
                    }
                    Ok(Ok(updater::UpdateCheckResult::UpdateAvailable {
                        latest,
                        deb_download_url,
                        ..
                    })) => {
                        st_ref.set_label(&format!(
                            "{} v{latest}",
                            tr(lang, "Доступна", "Available")
                        ));
                        if let Some(url) = deb_download_url {
                            *store_ref.borrow_mut() = Some(url);
                            btn_ref.remove_css_class("flat");
                            btn_ref.add_css_class("suggested-action");
                        }
                        show_toast(
                            &ov_ref,
                            &format!(
                                "{} v{latest}",
                                tr(lang, "Доступне оновлення Pebble", "Pebble update available")
                            ),
                        );
                    }
                    Ok(Err(err)) => {
                        st_ref.set_label(tr(lang, "Помилка перевірки", "Check failed"));
                        show_toast(&ov_ref, &format!("{err}"));
                    }
                    Err(_) => st_ref.set_label(tr(lang, "Перервано", "Cancelled")),
                }
            });
        });
    }

    footer.append(&text_box);
    footer.append(&changelog_btn);
    footer.append(&action_btn);
    footer
}
