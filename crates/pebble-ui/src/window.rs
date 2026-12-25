use crate::pages::{self, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::updater;
use std::cell::RefCell;
use std::rc::Rc;

struct Section {
    id: &'static str,
    title: &'static str,
    icon_name: &'static str,
}

const SECTIONS: &[Section] = &[
    Section {
        id: "home",
        title: "Головна",
        icon_name: "go-home-symbolic",
    },
    Section {
        id: "apps",
        title: "Програми",
        icon_name: "system-software-install-symbolic",
    },
    Section {
        id: "compat",
        title: "Сумісність",
        icon_name: "system-search-symbolic",
    },
    Section {
        id: "doctor",
        title: "Лікар і Прибирання",
        icon_name: "emblem-system-symbolic",
    },
    Section {
        id: "snapshots",
        title: "Відновлення і Бекап",
        icon_name: "document-revert-symbolic",
    },
    Section {
        id: "privacy",
        title: "Захист і Пристрої",
        icon_name: "security-high-symbolic",
    },
    Section {
        id: "guide",
        title: "Допомога",
        icon_name: "help-browser-symbolic",
    },
];

pub fn build_ui(app: &adw::Application) {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Pebble")
        .default_width(980)
        .default_height(680)
        .width_request(360)
        .height_request(480)
        .build();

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
        let label = gtk::Label::builder().label(section.title).xalign(0.0).build();

        row_box.append(&icon);
        row_box.append(&label);

        let row = gtk::ListBoxRow::builder().child(&row_box).build();
        sidebar_list.append(&row);
    }

    stack.add_named(&pages::home::build_page(&toast_overlay), Some("home"));
    stack.add_named(
        &pages::apps::build_page(&window, &toast_overlay),
        Some("apps"),
    );
    stack.add_named(&pages::compat::build_page(&toast_overlay), Some("compat"));
    stack.add_named(&pages::doctor::build_page(&toast_overlay), Some("doctor"));
    stack.add_named(
        &pages::snapshots::build_page(&window, &toast_overlay),
        Some("snapshots"),
    );
    stack.add_named(&pages::privacy::build_page(&toast_overlay), Some("privacy"));
    stack.add_named(&pages::guide::build_page(), Some("guide"));

    let content_header = adw::HeaderBar::new();
    let content_toolbar = adw::ToolbarView::new();
    content_toolbar.add_top_bar(&content_header);
    content_toolbar.set_content(Some(&stack));

    let content_page = adw::NavigationPage::builder()
        .title(SECTIONS[0].title)
        .child(&content_toolbar)
        .build();

    let sidebar_header = adw::HeaderBar::new();
    let sidebar_toolbar = adw::ToolbarView::new();
    sidebar_toolbar.add_top_bar(&sidebar_header);
    sidebar_toolbar.set_content(Some(&sidebar_list));
    sidebar_toolbar.add_bottom_bar(&build_sidebar_updater(&toast_overlay));

    let sidebar_page = adw::NavigationPage::builder()
        .title("Pebble")
        .child(&sidebar_toolbar)
        .build();

    let split_view = adw::NavigationSplitView::builder()
        .sidebar(&sidebar_page)
        .content(&content_page)
        .min_sidebar_width(220.0)
        .max_sidebar_width(268.0)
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
                    content_page_clone.set_title(section.title);
                    split_clone.set_show_content(true);
                }
            }
        }
    });

    if let Some(first_row) = sidebar_list.row_at_index(0) {
        sidebar_list.select_row(Some(&first_row));
    }

    toast_overlay.set_child(Some(&split_view));
    window.set_content(Some(&toast_overlay));
    window.present();
}

/// Compact sidebar footer displaying Pebble version & live update check/install button.
fn build_sidebar_updater(toast_overlay: &adw::ToastOverlay) -> gtk::Box {
    let footer = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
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
        .label("Перевірка оновлень…")
        .xalign(0.0)
        .css_classes(["caption", "dim-label"])
        .build();

    text_box.append(&version_lbl);
    text_box.append(&status_lbl);

    let action_btn = gtk::Button::builder()
        .icon_name("software-update-available-symbolic")
        .tooltip_text("Перевірити оновлення Pebble")
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .build();

    let pending_deb_url: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    // Quiet automatic check on app launch
    {
        let status_c = status_lbl.clone();
        let btn_c = action_btn.clone();
        let store = pending_deb_url.clone();
        gtk::glib::MainContext::default().spawn_local(async move {
            let res = gtk::gio::spawn_blocking(updater::check_pebble_update).await;
            match res {
                Ok(Ok(updater::UpdateCheckResult::UpToDate { .. })) => {
                    status_c.set_label("Актуальна версія");
                }
                Ok(Ok(updater::UpdateCheckResult::UpdateAvailable {
                    latest,
                    deb_download_url,
                    ..
                })) => {
                    status_c.set_label(&format!("Доступна v{latest}"));
                    if let Some(url) = deb_download_url {
                        *store.borrow_mut() = Some(url);
                        btn_c.remove_css_class("flat");
                        btn_c.add_css_class("suggested-action");
                        btn_c.set_tooltip_text(Some(&format!("Оновити Pebble до v{latest}")));
                    }
                }
                _ => {
                    status_c.set_label("Перевірити оновлення");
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
                status_c.set_label("Оновлення…");
                show_toast(&overlay, "Завантаження та встановлення нової версії Pebble...");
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
                            st_ref.set_label("Перезапустіть Pebble");
                            show_toast(&ov_ref, &msg);
                        }
                        Ok(Err(err)) => {
                            st_ref.set_label("Помилка оновлення");
                            show_toast(&ov_ref, &format!("{err}"));
                        }
                        Err(_) => st_ref.set_label("Перервано"),
                    }
                });
                return;
            }

            btn.set_sensitive(false);
            status_c.set_label("Перевірка…");
            let btn_ref = btn.clone();
            let st_ref = status_c.clone();
            let store_ref = store.clone();
            let ov_ref = overlay.clone();
            gtk::glib::MainContext::default().spawn_local(async move {
                let res = gtk::gio::spawn_blocking(updater::check_pebble_update).await;
                btn_ref.set_sensitive(true);
                match res {
                    Ok(Ok(updater::UpdateCheckResult::UpToDate { current })) => {
                        st_ref.set_label("Актуальна версія");
                        show_toast(&ov_ref, &format!("Pebble v{current} — актуальна версія"));
                    }
                    Ok(Ok(updater::UpdateCheckResult::UpdateAvailable {
                        latest,
                        deb_download_url,
                        ..
                    })) => {
                        st_ref.set_label(&format!("Доступна v{latest}"));
                        if let Some(url) = deb_download_url {
                            *store_ref.borrow_mut() = Some(url);
                            btn_ref.remove_css_class("flat");
                            btn_ref.add_css_class("suggested-action");
                            btn_ref
                                .set_tooltip_text(Some(&format!("Оновити Pebble до v{latest}")));
                        }
                        show_toast(&ov_ref, &format!("Знайдено Pebble v{latest}! Натисніть ще раз для оновлення."));
                    }
                    Ok(Err(err)) => {
                        st_ref.set_label("Помилка перевірки");
                        show_toast(&ov_ref, &format!("{err}"));
                    }
                    Err(_) => st_ref.set_label("Перервано"),
                }
            });
        });
    }

    footer.append(&text_box);
    footer.append(&action_btn);
    footer
}
