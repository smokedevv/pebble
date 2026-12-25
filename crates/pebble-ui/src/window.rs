use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;

struct Section {
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
    icon_name: &'static str,
}

const SECTIONS: &[Section] = &[
    Section {
        id: "home",
        title: "Головна",
        subtitle: "Швидкий огляд стану системи та оновлень в один клік",
        icon_name: "go-home-symbolic",
    },
    Section {
        id: "apps",
        title: "Програми",
        subtitle: "Універсальний інсталятор (.deb, .AppImage, Flatpak) та базовий каталог",
        icon_name: "system-software-install-symbolic",
    },
    Section {
        id: "doctor",
        title: "Лікар і Прибирання",
        subtitle: "Діагностика проблем людською мовою, авторемонт та очищення диска",
        icon_name: "emblem-system-symbolic",
    },
    Section {
        id: "snapshots",
        title: "Відновлення і Бекап",
        subtitle: "Автоматичні точки відновлення системи та копії особистих файлів",
        icon_name: "document-revert-symbolic",
    },
    Section {
        id: "privacy",
        title: "Захист і Пристрої",
        subtitle: "Дозволи програм, файрвол, флешки та швидкий обмін із телефоном",
        icon_name: "security-high-symbolic",
    },
    Section {
        id: "guide",
        title: "Допомога",
        subtitle: "Інтерактивна шпаргалка «Як це зробити в Linux» без терміналу",
        icon_name: "help-browser-symbolic",
    },
];

pub fn build_ui(app: &adw::Application) {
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
            .label(section.title)
            .xalign(0.0)
            .build();

        row_box.append(&icon);
        row_box.append(&label);

        let row = gtk::ListBoxRow::builder().child(&row_box).build();
        sidebar_list.append(&row);

        let page = build_section_page(section);
        stack.add_named(&page, Some(section.id));
    }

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

    let sidebar_page = adw::NavigationPage::builder()
        .title("Pebble")
        .child(&sidebar_toolbar)
        .build();

    let split_view = adw::NavigationSplitView::builder()
        .sidebar(&sidebar_page)
        .content(&content_page)
        .min_sidebar_width(220.0)
        .max_sidebar_width(280.0)
        .build();

    let stack_clone = stack.clone();
    let content_page_clone = content_page.clone();
    sidebar_list.connect_row_selected(move |_, row| {
        if let Some(row) = row {
            let idx = row.index();
            if let Ok(idx) = usize::try_from(idx) {
                if let Some(section) = SECTIONS.get(idx) {
                    stack_clone.set_visible_child_name(section.id);
                    content_page_clone.set_title(section.title);
                }
            }
        }
    });

    if let Some(first_row) = sidebar_list.row_at_index(0) {
        sidebar_list.select_row(Some(&first_row));
    }

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Pebble")
        .default_width(960)
        .default_height(640)
        .content(&split_view)
        .build();

    window.present();
}

fn build_section_page(section: &Section) -> gtk::Widget {
    let status = adw::StatusPage::builder()
        .icon_name(section.icon_name)
        .title(section.title)
        .description(section.subtitle)
        .build();

    if section.id == "apps" {
        let count = pebble_core::apps::starter_catalog().len();
        status.set_description(Some(&format!(
            "{}\n\nУ базовому каталозі вже готово {} програм.",
            section.subtitle, count
        )));
    } else if section.id == "doctor" {
        let checks = pebble_core::doctor::run_quick_checkup().len();
        let clean_cats = pebble_core::cleaner::default_categories().len();
        status.set_description(Some(&format!(
            "{}\n\nДоступно {} перевірок системи та {} категорій очищення.",
            section.subtitle, checks, clean_cats
        )));
    } else if section.id == "guide" {
        let topics = pebble_core::guide::built_in_topics().len();
        status.set_description(Some(&format!(
            "{}\n\nУ базі знань вже є {} підказок для швидкого старту.",
            section.subtitle, topics
        )));
    }

    status.upcast()
}
