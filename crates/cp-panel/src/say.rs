pub use cp_core::language::Language;
use std::sync::atomic::{AtomicU8, Ordering};

static LANGUAGE: AtomicU8 = AtomicU8::new(Language::Spanish as u8);

pub fn language_for(locale: Option<&str>) -> Language {
    let asked = locale
        .map(str::to_owned)
        .or_else(sys_locale::get_locale)
        .unwrap_or_default();
    Language::for_locale(&asked)
}

pub fn adopt(language: Language) {
    LANGUAGE.store(language as u8, Ordering::Relaxed);
}

pub fn current() -> Language {
    language_of(LANGUAGE.load(Ordering::Relaxed))
}

fn language_of(stored: u8) -> Language {
    match stored {
        0 => Language::Spanish,
        2 => Language::Chinese,
        _ => Language::English,
    }
}

pub fn pick(es: &'static str, en: &'static str, zh: &'static str) -> &'static str {
    current().pick(es, en, zh)
}

pub fn pick_in(
    language: impl Into<Language>,
    es: &'static str,
    en: &'static str,
    zh: &'static str,
) -> &'static str {
    language.into().pick(es, en, zh)
}

#[cfg(test)]
#[path = "say_test.rs"]
mod tests;
