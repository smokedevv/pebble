use pebble_core::settings::Language;

/// Lightweight zero-dependency Ukrainian / English string selector.
pub fn tr<'a>(lang: Language, uk: &'a str, en: &'a str) -> &'a str {
    match lang {
        Language::Uk => uk,
        Language::En => en,
    }
}
