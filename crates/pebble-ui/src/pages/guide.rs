use crate::i18n::tr;
use crate::pages::page_container;
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::guide::{self, GUIDE_CATEGORIES};
use pebble_core::settings::Language;
use pebble_core::sys;
use std::cell::RefCell;
use std::rc::Rc;

pub fn build_page(lang: Language) -> gtk::Widget {
    let (scroll, content) = page_container();

    let profile = sys::detect_distro_profile();
    let context_row = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .valign(gtk::Align::Center)
        .build();

    let distro_pill = gtk::Label::builder()
        .label(format!(
            "{}: {} · {}",
            tr(lang, "Адаптовано під", "Tailored for"),
            profile.pretty_name,
            profile.desktop.display_name()
        ))
        .xalign(0.0)
        .css_classes(["pebble-pill-neutral"])
        .build();
    context_row.append(&distro_pill);
    content.append(&context_row);

    let search = gtk::SearchEntry::builder()
        .placeholder_text(tr(
            lang,
            "Пошук підказки (наприклад: Word, Office, скріншот, диск C, флешка)...",
            "Search tips (e.g. Word, Office, screenshot, USB, sound)...",
        ))
        .hexpand(true)
        .build();
    content.append(&search);

    let chips_flow = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(6)
        .row_spacing(6)
        .min_children_per_line(2)
        .max_children_per_line(8)
        .build();

    let count_label = gtk::Label::builder()
        .xalign(0.0)
        .css_classes(["caption", "dim-label"])
        .build();

    let list_box = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();

    let active_category: Rc<RefCell<String>> = Rc::new(RefCell::new("Усі".into()));
    let active_query: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let chip_buttons: Rc<RefCell<Vec<(String, gtk::Button)>>> = Rc::new(RefCell::new(Vec::new()));

    for cat in GUIDE_CATEGORIES {
        let chip = gtk::Button::builder()
            .label(*cat)
            .css_classes(if *cat == "Усі" {
                vec!["pebble-chip", "pebble-chip-active"]
            } else {
                vec!["pebble-chip", "flat"]
            })
            .build();

        let cat_name = (*cat).to_string();
        let cat_ref = active_category.clone();
        let q_ref = active_query.clone();
        let list_ref = list_box.clone();
        let count_ref = count_label.clone();
        let chips_ref = chip_buttons.clone();

        chip.connect_clicked(move |_| {
            *cat_ref.borrow_mut() = cat_name.clone();
            for (name, btn) in chips_ref.borrow().iter() {
                if name == &cat_name {
                    btn.remove_css_class("flat");
                    btn.add_css_class("pebble-chip-active");
                } else {
                    btn.remove_css_class("pebble-chip-active");
                    btn.add_css_class("flat");
                }
            }
            populate_topics(
                &list_ref,
                &count_ref,
                &cat_ref.borrow(),
                &q_ref.borrow(),
                lang,
            );
        });

        chip_buttons
            .borrow_mut()
            .push(((*cat).to_string(), chip.clone()));
        chips_flow.insert(&chip, -1);
    }

    content.append(&chips_flow);
    content.append(&count_label);

    populate_topics(&list_box, &count_label, "Усі", "", lang);

    let list_clone = list_box.clone();
    let count_clone = count_label.clone();
    let cat_clone = active_category.clone();
    let q_clone = active_query.clone();
    search.connect_search_changed(move |entry| {
        *q_clone.borrow_mut() = entry.text().to_string();
        populate_topics(
            &list_clone,
            &count_clone,
            &cat_clone.borrow(),
            &q_clone.borrow(),
            lang,
        );
    });

    content.append(&list_box);
    scroll.upcast()
}

fn populate_topics(
    list_box: &gtk::ListBox,
    count_label: &gtk::Label,
    category: &str,
    query: &str,
    lang: Language,
) {
    while let Some(child) = list_box.first_child() {
        list_box.remove(&child);
    }

    let topics = guide::search_topics_in_category(category, query);
    count_label.set_label(&format!(
        "{}: {}",
        tr(lang, "Показано підказок", "Showing tips"),
        topics.len()
    ));

    if topics.is_empty() {
        list_box.append(
            &adw::ActionRow::builder()
                .title(tr(lang, "Нічого не знайдено", "Nothing found"))
                .subtitle(tr(
                    lang,
                    "Спробуйте інше слово, наприклад «Office», «програми» або «звук»",
                    "Try another keyword such as Office, apps, or sound",
                ))
                .build(),
        );
        return;
    }

    for topic in topics {
        let expander = adw::ExpanderRow::builder()
            .title(topic.question)
            .subtitle(topic.category)
            .build();

        let answer_label = gtk::Label::builder()
            .label(topic.answer)
            .wrap(true)
            .xalign(0.0)
            .selectable(true)
            .margin_top(10)
            .margin_bottom(12)
            .margin_start(14)
            .margin_end(14)
            .build();

        expander.add_row(&answer_label);
        list_box.append(&expander);
    }
}
