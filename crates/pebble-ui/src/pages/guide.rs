use crate::pages::page_container;
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::guide;

pub fn build_page() -> gtk::Widget {
    let (scroll, content) = page_container();

    let search = gtk::SearchEntry::builder()
        .placeholder_text("Пошук підказки (наприклад: скріншот, диск C, флешка)...")
        .hexpand(true)
        .build();
    content.append(&search);

    let list_box = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();

    populate_topics(&list_box, "");

    let list_clone = list_box.clone();
    search.connect_search_changed(move |entry| {
        let query = entry.text();
        populate_topics(&list_clone, &query);
    });

    content.append(&list_box);
    scroll.upcast()
}

fn populate_topics(list_box: &gtk::ListBox, query: &str) {
    while let Some(child) = list_box.first_child() {
        list_box.remove(&child);
    }

    let topics = guide::search_topics(query);
    if topics.is_empty() {
        let empty = adw::ActionRow::builder()
            .title("Нічого не знайдено")
            .subtitle("Спробуйте інше слово, наприклад «програми» або «звук»")
            .build();
        list_box.append(&empty);
        return;
    }

    for topic in topics {
        let expander = adw::ExpanderRow::builder().title(topic.question).build();

        let answer_label = gtk::Label::builder()
            .label(topic.answer)
            .wrap(true)
            .xalign(0.0)
            .margin_top(10)
            .margin_bottom(12)
            .margin_start(14)
            .margin_end(14)
            .build();

        expander.add_row(&answer_label);
        list_box.append(&expander);
    }
}
