use adw::prelude::*;
use libadwaita as adw;

mod window;

const APP_ID: &str = "io.github.smokedevv.Pebble";

fn main() -> gtk4::glib::ExitCode {
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_activate(window::build_ui);
    app.run()
}
