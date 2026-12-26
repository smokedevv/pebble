pub mod apps;
pub mod compat;
pub mod doctor;
pub mod guide;
pub mod home;
pub mod privacy;
pub mod settings;
pub mod snapshots;
pub mod tools;

use gtk4 as gtk;
use libadwaita as adw;

/// Standard scrollable, centered, responsive page container following Libadwaita HIG.
pub fn page_container() -> (gtk::ScrolledWindow, gtk::Box) {
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(18)
        .margin_top(20)
        .margin_bottom(24)
        .margin_start(16)
        .margin_end(16)
        .build();

    let clamp = adw::Clamp::builder()
        .maximum_size(820)
        .tightening_threshold(560)
        .child(&content)
        .build();

    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&clamp)
        .build();

    (scroll, content)
}

pub fn show_toast(overlay: &adw::ToastOverlay, message: &str) {
    let toast = adw::Toast::new(message);
    toast.set_timeout(4);
    overlay.add_toast(toast);
}
