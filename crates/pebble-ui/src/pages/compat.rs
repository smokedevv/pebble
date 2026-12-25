use crate::i18n::tr;
use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::compat::{self, CompatResult, CompatVerdict, QUICK_SUGGESTIONS};
use pebble_core::settings::Language;
use pebble_core::webapps;

pub fn build_page(toast_overlay: &adw::ToastOverlay, lang: Language) -> gtk::Widget {
    let (scroll, content) = page_container();

    // 1. Search header card
    let search_card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .css_classes(["pebble-hero-card"])
        .build();

    search_card.append(
        &gtk::Label::builder()
            .label(tr(
                lang,
                "Чи піде програма або гра на Linux?",
                "Will this app or game run on Linux?",
            ))
            .xalign(0.0)
            .wrap(true)
            .css_classes(["title-3"])
            .build(),
    );

    search_card.append(
        &gtk::Label::builder()
            .label(tr(
                lang,
                "Перевіряє локальну базу, а якщо програми там немає — шукає онлайн у Flathub та ProtonDB. Усі результати зберігаються в історії.",
                "Checks the curated database first, then queries Flathub and ProtonDB online. Every checked app is saved in history.",
            ))
            .xalign(0.0)
            .wrap(true)
            .css_classes(["dim-label"])
            .build(),
    );

    let input_row = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .build();

    let entry = gtk::Entry::builder()
        .placeholder_text(tr(
            lang,
            "Наприклад: Word, Photoshop, Hades, Blender, AutoCAD, Valorant…",
            "e.g. Word, Photoshop, Hades, Blender, AutoCAD, Valorant…",
        ))
        .hexpand(true)
        .build();

    let check_btn = gtk::Button::builder()
        .label(tr(lang, "Перевірити", "Check"))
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

    search_card.append(&input_row);
    search_card.append(&chips_flow);
    content.append(&search_card);

    // 2. Active result container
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

    history_header.append(
        &gtk::Label::builder()
            .label(tr(lang, "Історія перевірок", "Check History"))
            .xalign(0.0)
            .hexpand(true)
            .css_classes(["heading"])
            .build(),
    );

    let clear_btn = gtk::Button::builder()
        .label(tr(lang, "Очистити", "Clear"))
        .css_classes(["flat"])
        .build();

    history_header.append(&clear_btn);
    content.append(&history_header);

    let history_list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    content.append(&history_list);

    let initial_history = compat::load_history();
    if let Some(first) = initial_history.first() {
        render_result(&result_box, first, toast_overlay, lang);
    }
    render_history(&history_list, &result_box, &initial_history, toast_overlay, lang);

    // Async local + live Flathub/ProtonDB check closure
    let run_check = {
        let entry_ref = entry.clone();
        let btn_ref = check_btn.clone();
        let result_ref = result_box.clone();
        let history_ref = history_list.clone();
        let overlay_ref = toast_overlay.clone();
        move |query: String| {
            let trimmed = query.trim().to_string();
            if trimmed.is_empty() {
                show_toast(
                    &overlay_ref,
                    tr(lang, "Введіть назву програми або гри", "Enter an app or game name"),
                );
                return;
            }
            entry_ref.set_text(&trimmed);
            btn_ref.set_sensitive(false);
            btn_ref.set_label(tr(lang, "Пошук…", "Checking…"));

            let btn_c = btn_ref.clone();
            let res_c = result_ref.clone();
            let hist_c = history_ref.clone();
            let ov_c = overlay_ref.clone();

            gtk::glib::MainContext::default().spawn_local(async move {
                let checked =
                    gtk::gio::spawn_blocking(move || compat::check_compatibility_online(&trimmed))
                        .await;
                btn_c.set_sensitive(true);
                btn_c.set_label(tr(lang, "Перевірити", "Check"));
                if let Ok(res) = checked {
                    let updated = compat::record_history(&res);
                    render_result(&res_c, &res, &ov_c, lang);
                    render_history(&hist_c, &res_c, &updated, &ov_c, lang);
                }
            });
        }
    };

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

    {
        let entry_c = entry.clone();
        let run_c = run_check.clone();
        check_btn.connect_clicked(move |_| run_c(entry_c.text().to_string()));
    }
    {
        let run_c = run_check.clone();
        entry.connect_activate(move |e| run_c(e.text().to_string()));
    }

    {
        let history_ref = history_list.clone();
        let result_ref = result_box.clone();
        let overlay_ref = toast_overlay.clone();
        clear_btn.connect_clicked(move |_| {
            compat::clear_history();
            result_ref.set_visible(false);
            render_history(&history_ref, &result_ref, &[], &overlay_ref, lang);
            show_toast(
                &overlay_ref,
                tr(lang, "Історію перевірок очищено", "Check history cleared"),
            );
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

fn verdict_label(verdict: CompatVerdict, lang: Language) -> &'static str {
    match lang {
        Language::Uk => verdict.label(),
        Language::En => verdict.label_en(),
    }
}

fn render_result(
    container: &gtk::Box,
    res: &CompatResult,
    toast_overlay: &adw::ToastOverlay,
    lang: Language,
) {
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
        .label(verdict_label(res.verdict, lang))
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

    // One-click "Add as App" Web App creator when available
    if let Some(url) = &res.web_app_url {
        let app_label = res
            .web_app_label
            .clone()
            .unwrap_or_else(|| res.matched_name.clone());
        let already = webapps::is_web_app_installed(&app_label);

        let web_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(10)
            .valign(gtk::Align::Center)
            .build();

        let web_btn = gtk::Button::builder()
            .label(if already {
                format!(
                    "{} ({app_label})",
                    tr(lang, "Уже додано в меню", "Already in menu")
                )
            } else {
                format!(
                    "{}: {app_label}",
                    tr(lang, "Додати як програму", "Add as App")
                )
            })
            .css_classes(if already {
                vec![]
            } else {
                vec!["suggested-action"]
            })
            .build();

        let url_c = url.clone();
        let label_c = app_label.clone();
        let overlay_c = toast_overlay.clone();
        web_btn.connect_clicked(move |btn| match webapps::create_web_app(&label_c, &url_c) {
            Ok(msg) => {
                btn.set_label(&format!(
                    "{} ({label_c})",
                    tr(lang, "Додано в меню", "Added to menu")
                ));
                btn.remove_css_class("suggested-action");
                show_toast(&overlay_c, &msg);
            }
            Err(err) => show_toast(&overlay_c, &format!("{err}")),
        });

        web_box.append(&web_btn);
        card.append(&web_box);
    }

    if let Some(hint) = &res.install_hint {
        card.append(
            &gtk::Label::builder()
                .label(format!("{}: {hint}", tr(lang, "Порада", "Tip")))
                .xalign(0.0)
                .wrap(true)
                .selectable(true)
                .css_classes(["caption", "dim-label"])
                .build(),
        );
    }

    if !res.alternatives.is_empty() {
        card.append(
            &gtk::Label::builder()
                .label(tr(
                    lang,
                    "Схожі аналоги та варіанти на Linux:",
                    "Alternatives & options on Linux:",
                ))
                .xalign(0.0)
                .margin_top(4)
                .css_classes(["caption-heading"])
                .build(),
        );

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
    lang: Language,
) {
    while let Some(child) = list_box.first_child() {
        list_box.remove(&child);
    }

    if items.is_empty() {
        list_box.append(
            &adw::ActionRow::builder()
                .title(tr(lang, "Історія поки порожня", "History is empty"))
                .subtitle(tr(
                    lang,
                    "Перевірте будь-яку програму вище — вона збережеться тут автоматично",
                    "Check any app or game above — it will be saved here automatically",
                ))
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

        row.add_suffix(
            &gtk::Label::builder()
                .label(verdict_label(item.verdict, lang))
                .valign(gtk::Align::Center)
                .css_classes([verdict_css_class(item.verdict)])
                .build(),
        );

        let remove_btn = gtk::Button::builder()
            .icon_name("window-close-symbolic")
            .tooltip_text(tr(lang, "Прибрати з історії", "Remove from history"))
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .build();

        let item_for_open = item.clone();
        let result_ref = result_box.clone();
        let overlay_open = toast_overlay.clone();
        row.connect_activated(move |_| {
            render_result(&result_ref, &item_for_open, &overlay_open, lang);
        });

        let name_to_remove = item.matched_name.clone();
        let list_ref = list_box.clone();
        let result_ref_del = result_box.clone();
        let overlay_ref = toast_overlay.clone();
        remove_btn.connect_clicked(move |_| {
            let remaining = compat::remove_history_item(&name_to_remove);
            render_history(&list_ref, &result_ref_del, &remaining, &overlay_ref, lang);
        });

        row.add_suffix(&remove_btn);
        list_box.append(&row);
    }
}
