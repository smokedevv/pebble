use crate::i18n::SharedLocale;
use crate::pages::{page_container, show_toast};
use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::tools::{self, ConvertCategory};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

pub fn build_page(
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    loc: &SharedLocale,
) -> gtk::Widget {
    let (scroll, content) = page_container();

    // 1. Multi-category Local File Converter (Photos | Video | Audio | Documents)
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

    // Category tabs (Photos | Video | Audio | Documents)
    let cat_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .css_classes(["linked"])
        .halign(gtk::Align::Start)
        .build();

    let active_cat: Rc<RefCell<ConvertCategory>> = Rc::new(RefCell::new(ConvertCategory::Photo));
    let selected_fmt: Rc<RefCell<String>> = Rc::new(RefCell::new("jpg".into()));

    let hint_lbl = gtk::Label::builder()
        .label(loc.pick(
            ConvertCategory::Photo.hint_uk(),
            ConvertCategory::Photo.hint_en(),
        ))
        .xalign(0.0)
        .wrap(true)
        .css_classes(["dim-label"])
        .build();

    let fmt_flow = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(6)
        .row_spacing(6)
        .min_children_per_line(3)
        .max_children_per_line(6)
        .build();

    let mut cat_btns: Vec<(ConvertCategory, gtk::Button)> = Vec::new();
    for cat in ConvertCategory::ALL {
        let btn = gtk::Button::with_label(loc.pick(cat.title_uk(), cat.title_en()));
        if *cat == ConvertCategory::Photo {
            btn.add_css_class("suggested-action");
        }
        cat_box.append(&btn);
        cat_btns.push((*cat, btn));
    }

    render_format_chips(&fmt_flow, ConvertCategory::Photo, &selected_fmt);

    let all_cat_btns = cat_btns.clone();
    for (cat, btn) in cat_btns {
        let siblings = all_cat_btns.clone();
        let cat_ref = active_cat.clone();
        let fmt_ref = selected_fmt.clone();
        let flow_ref = fmt_flow.clone();
        let hint_ref = hint_lbl.clone();
        let loc_c = loc.clone();
        btn.connect_clicked(move |_| {
            *cat_ref.borrow_mut() = cat;
            *fmt_ref.borrow_mut() = cat.formats()[0].to_string();
            hint_ref.set_label(loc_c.pick(cat.hint_uk(), cat.hint_en()));
            for (c, b) in &siblings {
                if *c == cat {
                    b.add_css_class("suggested-action");
                } else {
                    b.remove_css_class("suggested-action");
                }
            }
            render_format_chips(&flow_ref, cat, &fmt_ref);
        });
    }

    let conv_btn = gtk::Button::builder()
        .label(loc.t("tools.convert_btn"))
        .halign(gtk::Align::Start)
        .css_classes(["suggested-action"])
        .build();

    let conv_status = gtk::Label::builder()
        .label(loc.pick(
            "Підказка: оберіть категорію і формат вище, а потім перетягніть файл сюди або натисніть кнопку",
            "Tip: pick a category and target format above, then drag & drop a file here or click Browse",
        ))
        .xalign(0.0)
        .wrap(true)
        .css_classes(["caption", "dim-label"])
        .build();

    conv_card.append(&cat_box);
    conv_card.append(&hint_lbl);
    conv_card.append(&fmt_flow);
    conv_card.append(&conv_btn);
    conv_card.append(&conv_status);

    // Drag & Drop support across all 4 converter categories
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
        let cat_ref = active_cat.clone();
        let fmt_ref = selected_fmt.clone();
        let status_ref = conv_status.clone();
        let overlay_ref = toast_overlay.clone();
        let loc_c = loc.clone();
        drop_target.connect_drop(move |_, value, _, _| {
            card_drop.remove_css_class("pebble-drop-zone-hover");
            if let Ok(file) = value.get::<gtk::gio::File>() {
                if let Some(path) = file.path() {
                    let cat = *cat_ref.borrow();
                    let fmt = fmt_ref.borrow().clone();
                    run_conversion(path, cat, fmt, &status_ref, &overlay_ref, &loc_c);
                    return true;
                }
            }
            false
        });
    }
    conv_card.add_controller(drop_target);

    // Browse file picker
    {
        let win_c = window.clone();
        let cat_ref = active_cat.clone();
        let fmt_ref = selected_fmt.clone();
        let status_ref = conv_status.clone();
        let overlay_ref = toast_overlay.clone();
        let loc_c = loc.clone();
        conv_btn.connect_clicked(move |_| {
            let dialog = gtk::FileDialog::builder()
                .title(loc_c.pick("Оберіть файл для конвертації", "Select file to convert"))
                .build();
            let cat = *cat_ref.borrow();
            let fmt = fmt_ref.borrow().clone();
            let st = status_ref.clone();
            let ov = overlay_ref.clone();
            let l = loc_c.clone();
            dialog.open(Some(&win_c), gtk::gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        run_conversion(path, cat, fmt.clone(), &st, &ov, &l);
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

    // 3. Local File Compressor for Messengers & Email (Video / PDF / Photo)
    let compress_group = adw::PreferencesGroup::builder()
        .title(loc.pick(
            "Стиснення файлів для месенджерів і пошти",
            "Compress Files for Messengers & Email",
        ))
        .description(loc.pick(
            "Зменшуйте вагу відео, PDF-сканів і фото локально — без онлайн-сервісів",
            "Shrink videos, PDF scans, and photos locally without online uploads",
        ))
        .build();

    // 3a. Video -> Discord 10 MB / Telegram 25 MB
    let vid_row = adw::ActionRow::builder()
        .title(loc.pick("Стиснути відео під ліміт", "Compress Video to Size Limit"))
        .subtitle(loc.pick(
            "Автоматично підбирає бітрейт під Discord (10 МБ) або Telegram (25 МБ)",
            "Automatically fits bitrate under Discord (10 MB) or Telegram (25 MB)",
        ))
        .build();
    let vid_btns = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(6)
        .valign(gtk::Align::Center)
        .build();

    for (label, target) in [
        ("Discord 10 МБ", tools::VideoCompressTarget::Discord10Mb),
        ("Telegram 25 МБ", tools::VideoCompressTarget::Telegram25Mb),
    ] {
        let btn = gtk::Button::with_label(label);
        let win_c = window.clone();
        let ov_c = toast_overlay.clone();
        let row_c = vid_row.clone();
        let loc_c = loc.clone();
        btn.connect_clicked(move |_| {
            let dialog = gtk::FileDialog::builder()
                .title(loc_c.pick("Оберіть відео для стиснення", "Select video to compress"))
                .build();
            let ov = ov_c.clone();
            let r = row_c.clone();
            let l = loc_c.clone();
            dialog.open(Some(&win_c), gtk::gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        show_toast(&ov, l.pick("Стиснення відео (ffmpeg)…", "Compressing video…"));
                        let ov2 = ov.clone();
                        let r2 = r.clone();
                        let l2 = l.clone();
                        gtk::glib::MainContext::default().spawn_local(async move {
                            let out = gtk::gio::spawn_blocking(move || {
                                tools::compress_video_for_messenger(&path, target)
                            })
                            .await;
                            match out {
                                Ok(Ok(saved)) => {
                                    let msg = format!(
                                        "{}: {}",
                                        l2.pick("Відео стиснуто", "Compressed video saved"),
                                        saved.display()
                                    );
                                    r2.set_subtitle(&msg);
                                    show_toast(&ov2, &msg);
                                }
                                Ok(Err(err)) => show_toast(&ov2, &format!("{err}")),
                                Err(_) => {}
                            }
                        });
                    }
                }
            });
        });
        vid_btns.append(&btn);
    }
    vid_row.add_suffix(&vid_btns);
    compress_group.add(&vid_row);

    // 3b. Compress PDF
    let pdf_comp_row = adw::ActionRow::builder()
        .title(loc.pick("Стиснути PDF-документ", "Compress PDF Document"))
        .subtitle(loc.pick(
            "Зменшує важкі скани для відправки поштою чи на сайти держпослуг",
            "Reduces large PDF scans for email and web forms",
        ))
        .build();
    let pdf_comp_btn = gtk::Button::builder()
        .label(loc.pick("Стиснути PDF…", "Compress PDF…"))
        .valign(gtk::Align::Center)
        .build();
    {
        let win_c = window.clone();
        let ov_c = toast_overlay.clone();
        let row_c = pdf_comp_row.clone();
        let loc_c = loc.clone();
        pdf_comp_btn.connect_clicked(move |_| {
            let dialog = gtk::FileDialog::builder()
                .title(loc_c.pick("Оберіть PDF для стиснення", "Select PDF to compress"))
                .build();
            let ov = ov_c.clone();
            let r = row_c.clone();
            let l = loc_c.clone();
            dialog.open(Some(&win_c), gtk::gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        show_toast(&ov, l.pick("Стиснення PDF…", "Compressing PDF…"));
                        let ov2 = ov.clone();
                        let r2 = r.clone();
                        let l2 = l.clone();
                        gtk::glib::MainContext::default().spawn_local(async move {
                            let out = gtk::gio::spawn_blocking(move || {
                                tools::compress_pdf(&path, tools::PdfQuality::Ebook)
                            })
                            .await;
                            match out {
                                Ok(Ok(saved)) => {
                                    let msg = format!(
                                        "{}: {}",
                                        l2.pick("PDF стиснуто", "Compressed PDF saved"),
                                        saved.display()
                                    );
                                    r2.set_subtitle(&msg);
                                    show_toast(&ov2, &msg);
                                }
                                Ok(Err(err)) => show_toast(&ov2, &format!("{err}")),
                                Err(_) => {}
                            }
                        });
                    }
                }
            });
        });
    }
    pdf_comp_row.add_suffix(&pdf_comp_btn);
    compress_group.add(&pdf_comp_row);

    // 3c. Compress Photo
    let img_comp_row = adw::ActionRow::builder()
        .title(loc.pick("Зменшити вагу фото", "Compress & Resize Photo"))
        .subtitle(loc.pick(
            "Оптимізує зображення до Full HD (1920px, якість 80%) у легкий .jpg",
            "Optimizes image to Full HD (1920px, 80% quality) as lightweight .jpg",
        ))
        .build();
    let img_comp_btn = gtk::Button::builder()
        .label(loc.pick("Стиснути фото…", "Compress Photo…"))
        .valign(gtk::Align::Center)
        .build();
    {
        let win_c = window.clone();
        let ov_c = toast_overlay.clone();
        let row_c = img_comp_row.clone();
        let loc_c = loc.clone();
        img_comp_btn.connect_clicked(move |_| {
            let dialog = gtk::FileDialog::builder()
                .title(loc_c.pick("Оберіть фото для стиснення", "Select photo to compress"))
                .build();
            let ov = ov_c.clone();
            let r = row_c.clone();
            let l = loc_c.clone();
            dialog.open(Some(&win_c), gtk::gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        show_toast(&ov, l.pick("Стиснення фото…", "Compressing photo…"));
                        let ov2 = ov.clone();
                        let r2 = r.clone();
                        let l2 = l.clone();
                        gtk::glib::MainContext::default().spawn_local(async move {
                            let out = gtk::gio::spawn_blocking(move || {
                                tools::compress_image(&path, 80, 1920)
                            })
                            .await;
                            match out {
                                Ok(Ok(saved)) => {
                                    let msg = format!(
                                        "{}: {}",
                                        l2.pick("Фото стиснуто", "Compressed photo saved"),
                                        saved.display()
                                    );
                                    r2.set_subtitle(&msg);
                                    show_toast(&ov2, &msg);
                                }
                                Ok(Err(err)) => show_toast(&ov2, &format!("{err}")),
                                Err(_) => {}
                            }
                        });
                    }
                }
            });
        });
    }
    img_comp_row.add_suffix(&img_comp_btn);
    compress_group.add(&img_comp_row);

    content.append(&compress_group);
    scroll.upcast()
}

fn render_format_chips(
    flow: &gtk::FlowBox,
    category: ConvertCategory,
    selected_fmt: &Rc<RefCell<String>>,
) {
    while let Some(child) = flow.first_child() {
        flow.remove(&child);
    }

    let formats = category.formats();
    let current = selected_fmt.borrow().clone();
    let buttons: Rc<RefCell<Vec<(String, gtk::Button)>>> = Rc::new(RefCell::new(Vec::new()));

    for fmt in formats {
        let label = format!(".{fmt}");
        let is_active = *fmt == current;
        let btn = gtk::Button::builder()
            .label(&label)
            .css_classes(if is_active {
                vec!["pebble-chip", "pebble-chip-active"]
            } else {
                vec!["pebble-chip", "flat"]
            })
            .build();

        let fmt_str = (*fmt).to_string();
        let sel_ref = selected_fmt.clone();
        let all_ref = buttons.clone();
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
        buttons.borrow_mut().push(((*fmt).to_string(), btn.clone()));
        flow.insert(&btn, -1);
    }
}

fn run_conversion(
    path: PathBuf,
    category: ConvertCategory,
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
        let res =
            gtk::gio::spawn_blocking(move || tools::convert_file_in_category(&path, category, &fmt))
                .await;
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
