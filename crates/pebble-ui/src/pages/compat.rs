use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::compat::{self, CompatResult, CompatVerdict, QUICK_SUGGESTIONS};

pub fn build_page(toast_overlay: &adw::ToastOverlay) -> gtk::Widget {
    let (scroll, content) = page_container();

    // 1. Search header card
    let search_card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .css_classes(["pebble-hero-card"])
        .build();

    let title = gtk::Label::builder()
        .label("Чи піде програма або гра на Linux?")
        .xalign(0.0)
        .wrap(true)
        .css_classes(["title-3"])
        .build();

    let subtitle = gtk::Label::builder()
        .label("Введіть назву (латиницею або українською) — Pebble перевірить сумісність, підкаже найближчі аналоги та збереже результат в історію.")
        .xalign(0.0)
        .wrap(true)
        .css_classes(["dim-label"])
        .build();

    let input_row = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .build();

    let entry = gtk::Entry::builder()
        .placeholder_text("Наприклад: Word, Photoshop, AutoCAD, Valorant, CS2, 1С…")
        .hexpand(true)
        .build();

    let check_btn = gtk::Button::builder()
        .label("Перевірити")
        .css_classes(["suggested-action"])
        .build();

    input_row.append(&entry);
    input_row.append(&check_btn);

    let chips_flow = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(6)
        .row_spacing(6)
        .min_children_per_line(2)
        .max_children_per_line(7)
        .build();

    search_card.append(&title);
    search_card.append(&subtitle);
    search_card.append(&input_row);
    search_card.append(&chips_flow);
    content.append(&search_card);

    // 2. Active result container (hidden until first check or history selection)
    let result_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .visible(false)
        .build();
    content.append(&result_box);

    // 3. Persistent check history section
    let history_header = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .margin_top(4)
        .build();

    let history_title = gtk::Label::builder()
        .label("Історія перевірок")
        .xalign(0.0)
        .hexpand(true)
        .css_classes(["heading"])
        .build();

    let clear_btn = gtk::Button::builder()
        .label("Очистити")
        .css_classes(["flat"])
        .build();

    history_header.append(&history_title);
    history_header.append(&clear_btn);
    content.append(&history_header);

    let history_list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    content.append(&history_list);

    // Populate initial persisted history
    let initial_history = compat::load_history();
    if let Some(first) = initial_history.first() {
        render_result(&result_box, first);
    }
    render_history(&history_list, &result_box, &initial_history, toast_overlay);

    // Helper closure to execute a check
    let run_check = {
        let entry_ref = entry.clone();
        let result_ref = result_box.clone();
        let history_ref = history_list.clone();
        let overlay_ref = toast_overlay.clone();
        move |query: String| {
            let trimmed = query.trim();
            if trimmed.is_empty() {
                show_toast(&overlay_ref, "Введіть назву програми або гри");
                return;
            }
            entry_ref.set_text(trimmed);
            let res = compat::check_compatibility(trimmed);
            let updated = compat::record_history(&res);
            render_result(&result_ref, &res);
            render_history(&history_ref, &result_ref, &updated, &overlay_ref);
        }
    };

    // Quick suggestion chips
    for suggestion in QUICK_SUGGESTIONS {
        let chip = gtk::Button::builder()
            .label(*suggestion)
            .css_classes(["pebble-chip", "flat"])
            .build();
        let q = (*suggestion).to_string();
        let run_c = run_check.clone();
        chip.connect_clicked(move |_| run_c(q.clone()));
        chips_flow.insert(&chip, -1);
    }

    // Button click & Enter key
    {
        let entry_c = entry.clone();
        let run_c = run_check.clone();
        check_btn.connect_clicked(move |_| run_c(entry_c.text().to_string()));
    }
    {
        let run_c = run_check.clone();
        entry.connect_activate(move |e| run_c(e.text().to_string()));
    }

    // Clear history button
    {
        let history_ref = history_list.clone();
        let result_ref = result_box.clone();
        let overlay_ref = toast_overlay.clone();
        clear_btn.connect_clicked(move |_| {
            compat::clear_history();
            result_ref.set_visible(false);
            render_history(&history_ref, &result_ref, &[], &overlay_ref);
            show_toast(&overlay_ref, "Історію перевірок очищено");
        });
    }

    scroll.upcast()
}

fn verdict_css_class(verdict: CompatVerdict) -> &'static str {
    match verdict {
        CompatVerdict::Native => "pebble-pill-healthy",
        CompatVerdict::WebApp => "pebble-pill-info",
        CompatVerdict::ProtonOrWine => "pebble-pill-warning",
        CompatVerdict::Unsupported => "pebble-pill-issue",
        CompatVerdict::Unknown => "pebble-pill-neutral",
    }
}

fn render_result(container: &gtk::Box, res: &CompatResult) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }

    let card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .css_classes(["pebble-stat-card"])
        .build();

    let header = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(10)
        .valign(gtk::Align::Center)
        .build();

    let title_col = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(2)
        .hexpand(true)
        .build();

    title_col.append(
        &gtk::Label::builder()
            .label(&res.matched_name)
            .xalign(0.0)
            .wrap(true)
            .css_classes(["title-3"])
            .build(),
    );
    title_col.append(
        &gtk::Label::builder()
            .label(&res.category)
            .xalign(0.0)
            .css_classes(["caption", "dim-label"])
            .build(),
    );

    let pill = gtk::Label::builder()
        .label(res.verdict.label())
        .valign(gtk::Align::Center)
        .css_classes([verdict_css_class(res.verdict)])
        .build();

    header.append(&title_col);
    header.append(&pill);
    card.append(&header);

    card.append(
        &gtk::Label::builder()
            .label(&res.summary)
            .xalign(0.0)
            .wrap(true)
            .selectable(true)
            .build(),
    );

    if let Some(hint) = &res.install_hint {
        card.append(
            &gtk::Label::builder()
                .label(format!("Порада: {hint}"))
                .xalign(0.0)
                .wrap(true)
                .css_classes(["caption", "dim-label"])
                .build(),
        );
    }

    if !res.alternatives.is_empty() {
        let alt_title = gtk::Label::builder()
            .label("Схожі аналоги та варіанти на Linux:")
            .xalign(0.0)
            .margin_top(4)
            .css_classes(["caption-heading"])
            .build();
        card.append(&alt_title);

        let alt_text = res
            .alternatives
            .iter()
            .map(|a| format!("• {a}"))
            .collect::<Vec<_>>()
            .join("\n");
        card.append(
            &gtk::Label::builder()
                .label(&alt_text)
                .xalign(0.0)
                .wrap(true)
                .selectable(true)
                .build(),
        );
    }

    container.append(&card);
    container.set_visible(true);
}

fn render_history(
    list_box: &gtk::ListBox,
    result_box: &gtk::Box,
    items: &[CompatResult],
    toast_overlay: &adw::ToastOverlay,
) {
    while let Some(child) = list_box.first_child() {
        list_box.remove(&child);
    }

    if items.is_empty() {
        list_box.append(
            &adw::ActionRow::builder()
                .title("Історія поки порожня")
                .subtitle("Перевірте будь-яку програму вище — вона збережеться тут автоматично")
                .build(),
        );
        return;
    }

    for item in items {
        let row = adw::ActionRow::builder()
            .title(&item.matched_name)
            .subtitle(&item.category)
            .activatable(true)
            .build();

        let pill = gtk::Label::builder()
            .label(item.verdict.label())
            .valign(gtk::Align::Center)
            .css_classes([verdict_css_class(item.verdict)])
            .build();
        row.add_suffix(&pill);

        let remove_btn = gtk::Button::builder()
            .icon_name("window-close-symbolic")
            .tooltip_text("Прибрати з історії")
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .build();

        let item_for_open = item.clone();
        let result_ref = result_box.clone();
        row.connect_activated(move |_| {
            render_result(&result_ref, &item_for_open);
        });

        let name_to_remove = item.matched_name.clone();
        let list_ref = list_box.clone();
        let result_ref_del = result_box.clone();
        let overlay_ref = toast_overlay.clone();
        remove_btn.connect_clicked(move |_| {
            let remaining = compat::remove_history_item(&name_to_remove);
            render_history(&list_ref, &result_ref_del, &remaining, &overlay_ref);
        });

        row.add_suffix(&remove_btn);
        list_box.append(&row);
    }
}
