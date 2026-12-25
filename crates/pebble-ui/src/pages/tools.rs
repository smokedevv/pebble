use crate::i18n::SharedLocale;
use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::tools::{self, TARGET_FORMATS};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

pub fn build_page(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
) -> gtk::Widget {
    let (scroll, content) = page_container();

    // 1. Local Image & Extension Converter (with Drag & Drop)
    let conv_card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .css_classes(["pebble-drop-zone"])
        .build();

    conv_card.append(
        &gtk::Label::builder()
            .label(loc.t("tools.converter_title"))
            .xalign(0.0)
            .wrap(true)
            .css_classes(["title-3"])
            .build(),
    );
    conv_card.append(
        &gtk::Label::builder()
            .label(loc.t("tools.converter_desc"))
            .xalign(0.0)
            .wrap(true)
            .css_classes(["dim-label"])
            .build(),
    );

    let selected_fmt: Rc<RefCell<String>> = Rc::new(RefCell::new("jpg".into()));
    let fmt_buttons: Rc<RefCell<Vec<(String, gtk::Button)>>> = Rc::new(RefCell::new(Vec::new()));

    let fmt_row = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .valign(gtk::Align::Center)
        .build();

    fmt_row.append(
        &gtk::Label::builder()
            .label(loc.pick("Конвертувати у:", "Convert to:"))
            .css_classes(["caption-heading"])
            .build(),
    );

    for fmt in TARGET_FORMATS {
        let label = format!(".{fmt}");
        let btn = gtk::Button::builder()
            .label(&label)
            .css_classes(if *fmt == "jpg" {
                vec!["pebble-chip", "pebble-chip-active"]
            } else {
                vec!["pebble-chip", "flat"]
            })
            .build();

        let fmt_str = (*fmt).to_string();
        let sel_ref = selected_fmt.clone();
        let all_ref = fmt_buttons.clone();
        btn.connect_clicked(move |_| {
            *sel_ref.borrow_mut() = fmt_str.clone();
            for (name, b) in all_ref.borrow().iter() {
                if name == &fmt_str {
                    b.remove_css_class("flat");
                    b.add_css_class("pebble-chip-active");
                } else {
                    b.remove_css_class("pebble-chip-active");
                    b.add_css_class("flat");
                }
            }
        });
        fmt_buttons.borrow_mut().push(((*fmt).to_string(), btn.clone()));
        fmt_row.append(&btn);
    }

    let conv_btn = gtk::Button::builder()
        .label(loc.t("tools.convert_btn"))
        .halign(gtk::Align::Start)
        .css_classes(["suggested-action"])
        .build();

    let conv_status = gtk::Label::builder()
        .label(loc.pick(
            "Підказка: можна також просто перетягнути файл на цю картку",
            "Tip: you can also drag & drop a file directly onto this card",
        ))
        .xalign(0.0)
        .wrap(true)
        .css_classes(["caption", "dim-label"])
        .build();

    conv_card.append(&fmt_row);
    conv_card.append(&conv_btn);
    conv_card.append(&conv_status);

    // Drag & Drop support on converter card
    let drop_target =
        gtk::DropTarget::new(gtk::gio::File::static_type(), gtk::gdk::DragAction::COPY);
    {
        let card_enter = conv_card.clone();
        drop_target.connect_enter(move |_, _, _| {
            card_enter.add_css_class("pebble-drop-zone-hover");
            gtk::gdk::DragAction::COPY
        });
    }
    {
        let card_leave = conv_card.clone();
        drop_target.connect_leave(move |_| {
            card_leave.remove_css_class("pebble-drop-zone-hover");
        });
    }
    {
        let card_drop = conv_card.clone();
        let fmt_ref = selected_fmt.clone();
        let status_ref = conv_status.clone();
        let overlay_ref = toast_overlay.clone();
        let loc_c = loc.clone();
        drop_target.connect_drop(move |_, value, _, _| {
            card_drop.remove_css_class("pebble-drop-zone-hover");
            if let Ok(file) = value.get::<gtk::gio::File>() {
                if let Some(path) = file.path() {
                    let fmt = fmt_ref.borrow().clone();
                    run_conversion(path, fmt, &status_ref, &overlay_ref, &loc_c);
                    return true;
                }
            }
            false
        });
    }
    conv_card.add_controller(drop_target);

    // File picker for converter
    {
        let win_c = window.clone();
        let fmt_ref = selected_fmt.clone();
        let status_ref = conv_status.clone();
        let overlay_ref = toast_overlay.clone();
        let loc_c = loc.clone();
        conv_btn.connect_clicked(move |_| {
            let dialog = gtk::FileDialog::builder()
                .title(loc_c.pick("Оберіть файл для конвертації", "Select file to convert"))
                .build();
            let fmt = fmt_ref.borrow().clone();
            let st = status_ref.clone();
            let ov = overlay_ref.clone();
            let l = loc_c.clone();
            dialog.open(Some(&win_c), gtk::gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        run_conversion(path, fmt.clone(), &st, &ov, &l);
                    }
                }
            });
        });
    }

    content.append(&conv_card);

    // 2. Photo GPS/Metadata Stripper & Local PDF Merger
    let everyday_group = adw::PreferencesGroup::builder()
        .title(loc.pick("Щоденні дії з файлами", "Everyday File Utilities"))
        .description(loc.pick(
            "Усе виконується локально на вашому ПК — файли нікуди не завантажуються",
            "Everything runs 100% locally — your files never leave your computer",
        ))
        .build();

    // Strip photo metadata row
    let meta_row = adw::ActionRow::builder()
        .title(loc.t("tools.metadata_title"))
        .subtitle(loc.t("tools.metadata_desc"))
        .build();

    let meta_btn = gtk::Button::builder()
        .label(loc.t("tools.metadata_btn"))
        .valign(gtk::Align::Center)
        .build();

    {
        let win_c = window.clone();
        let overlay_c = toast_overlay.clone();
        let row_c = meta_row.clone();
        let loc_c = loc.clone();
        meta_btn.connect_clicked(move |_| {
            let dialog = gtk::FileDialog::builder()
                .title(loc_c.pick("Оберіть фото для очищення", "Select photo to clean"))
                .build();
            let ov = overlay_c.clone();
            let r = row_c.clone();
            let l = loc_c.clone();
            dialog.open(Some(&win_c), gtk::gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        show_toast(&ov, l.pick("Очищення метаданих…", "Stripping metadata…"));
                        let ov2 = ov.clone();
                        let r2 = r.clone();
                        let l2 = l.clone();
                        gtk::glib::MainContext::default().spawn_local(async move {
                            let out = gtk::gio::spawn_blocking(move || {
                                tools::strip_photo_metadata(&path)
                            })
                            .await;
                            match out {
                                Ok(Ok(saved)) => {
                                    let msg = format!(
                                        "{}: {}",
                                        l2.pick("Збережено чисту копію", "Saved clean copy"),
                                        saved.display()
                                    );
                                    r2.set_subtitle(&msg);
                                    show_toast(&ov2, &msg);
                                }
                                Ok(Err(err)) => show_toast(&ov2, &format!("{err}")),
                                Err(_) => show_toast(&ov2, l2.t("common.cancel")),
                            }
                        });
                    }
                }
            });
        });
    }
    meta_row.add_suffix(&meta_btn);
    everyday_group.add(&meta_row);

    // Merge PDFs row
    let pdf_row = adw::ActionRow::builder()
        .title(loc.t("tools.pdf_title"))
        .subtitle(loc.t("tools.pdf_desc"))
        .build();

    let pdf_btn = gtk::Button::builder()
        .label(loc.t("tools.pdf_btn"))
        .valign(gtk::Align::Center)
        .build();

    {
        let win_c = window.clone();
        let overlay_c = toast_overlay.clone();
        let row_c = pdf_row.clone();
        let loc_c = loc.clone();
        pdf_btn.connect_clicked(move |_| {
            let dialog = gtk::FileDialog::builder()
                .title(loc_c.pick(
                    "Оберіть 2 або більше PDF-файлів (утримуйте Ctrl)",
                    "Select 2 or more PDF files (hold Ctrl)",
                ))
                .build();
            let ov = overlay_c.clone();
            let r = row_c.clone();
            let l = loc_c.clone();
            dialog.open_multiple(Some(&win_c), gtk::gio::Cancellable::NONE, move |res| {
                if let Ok(list_model) = res {
                    let mut paths = Vec::new();
                    for idx in 0..list_model.n_items() {
                        if let Some(obj) = list_model.item(idx) {
                            if let Ok(file) = obj.downcast::<gtk::gio::File>() {
                                if let Some(p) = file.path() {
                                    paths.push(p);
                                }
                            }
                        }
                    }
                    if paths.len() < 2 {
                        show_toast(
                            &ov,
                            l.pick(
                                "Оберіть щонайменше 2 PDF-файли",
                                "Select at least 2 PDF files",
                            ),
                        );
                        return;
                    }
                    show_toast(&ov, l.pick("Об'єднання PDF…", "Merging PDFs…"));
                    let ov2 = ov.clone();
                    let r2 = r.clone();
                    let l2 = l.clone();
                    gtk::glib::MainContext::default().spawn_local(async move {
                        let out = gtk::gio::spawn_blocking(move || tools::merge_pdfs(&paths)).await;
                        match out {
                            Ok(Ok(saved)) => {
                                let msg = format!(
                                    "{}: {}",
                                    l2.pick("PDF об'єднано", "Merged PDF saved"),
                                    saved.display()
                                );
                                r2.set_subtitle(&msg);
                                show_toast(&ov2, &msg);
                            }
                            Ok(Err(err)) => show_toast(&ov2, &format!("{err}")),
                            Err(_) => show_toast(&ov2, l2.t("common.cancel")),
                        }
                    });
                }
            });
        });
    }
    pdf_row.add_suffix(&pdf_btn);
    everyday_group.add(&pdf_row);

    content.append(&everyday_group);
    scroll.upcast()
}

fn run_conversion(
    path: PathBuf,
    fmt: String,
    status_lbl: &gtk::Label,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
) {
    status_lbl.set_label(loc.pick("Конвертація…", "Converting…"));
    let st = status_lbl.clone();
    let ov = toast_overlay.clone();
    let l = loc.clone();
    gtk::glib::MainContext::default().spawn_local(async move {
        let res = gtk::gio::spawn_blocking(move || tools::convert_file(&path, &fmt)).await;
        match res {
            Ok(Ok(out_path)) => {
                let msg = format!(
                    "{}: {}",
                    l.pick("Готово! Збережено", "Done! Saved"),
                    out_path.display()
                );
                st.set_label(&msg);
                show_toast(&ov, &msg);
            }
            Ok(Err(err)) => {
                let msg = format!("{err}");
                st.set_label(&msg);
                show_toast(&ov, &msg);
            }
            Err(_) => st.set_label(l.t("common.cancel")),
        }
    });
}
