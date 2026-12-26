use gtk4 as gtk;
use libadwaita as adw;
use pebble_core::settings::{AccentColor, ThemeMode};
use std::cell::RefCell;

thread_local! {
    static ACCENT_PROVIDER: RefCell<Option<gtk::CssProvider>> = const { RefCell::new(None) };
}

/// Apply both light/dark color scheme and dynamic Pebble accent palette live.
pub fn apply_theme(mode: ThemeMode, accent: AccentColor) {
    let style_manager = adw::StyleManager::default();
    let scheme = match mode {
        ThemeMode::System => adw::ColorScheme::Default,
        ThemeMode::Light => adw::ColorScheme::ForceLight,
        ThemeMode::Dark => adw::ColorScheme::ForceDark,
    };
    style_manager.set_color_scheme(scheme);

    let (base, hover, active, light_text) = accent.hex();
    let css = format!(
        "@define-color accent_bg_color {base};\n\
         @define-color accent_fg_color #FFFFFF;\n\
         @define-color accent_color {light_text};\n\
         @define-color pebble_sage {base};\n\
         @define-color pebble_sage_hover {hover};\n\
         @define-color pebble_sage_active {active};\n\
         @define-color pebble_sage_soft alpha({base}, 0.16);\n"
    );

    if let Some(display) = gtk::gdk::Display::default() {
        ACCENT_PROVIDER.with(|slot| {
            let mut slot = slot.borrow_mut();
            if let Some(old) = slot.take() {
                gtk::style_context_remove_provider_for_display(&display, &old);
            }
            let provider = gtk::CssProvider::new();
            provider.load_from_data(&css);
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_USER,
            );
            *slot = Some(provider);
        });
    }
}
