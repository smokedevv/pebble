use pebble_core::i18n::Locale;
use std::rc::Rc;

pub type SharedLocale = Rc<Locale>;

pub fn load_shared(code: &str) -> SharedLocale {
    Rc::new(Locale::load(code))
}
