use adw::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;

mod i18n;
mod pages;
mod theme;
mod window;

const APP_ID: &str = "io.github.smokedevv.Pebble";

fn main() -> gtk::glib::ExitCode {
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gtk::gio::ApplicationFlags::HANDLES_OPEN)
        .build();

    app.connect_startup(|_| {
        load_css();
        let cfg = pebble_core::settings::load_settings();
        theme::apply_theme(cfg.theme_mode, cfg.accent_color);
    });
    app.connect_shutdown(|_| {
        let _ = pebble_core::caffeine::set_active(false);
    });
    app.connect_activate(|app| window::build_ui(app, None));
    app.connect_open(|app, files, _hint| {
        let initial_file = files.first().and_then(|f| f.path());
        window::build_ui(app, initial_file);
    });
    app.run()
}

fn load_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(include_str!("style.css"));

    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}
