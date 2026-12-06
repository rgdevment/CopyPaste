pub use cp_core::language::{Language, Text};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

const UNSET: u8 = u8::MAX;
const BEFORE_ANY_CHOICE: &str = "es";

static LANGUAGE: AtomicU8 = AtomicU8::new(UNSET);
static UNCHOSEN: OnceLock<Language> = OnceLock::new();

pub fn language_for(locale: Option<&str>) -> Language {
    let asked = locale.map(str::to_owned);
    #[cfg(not(test))]
    let asked = asked.or_else(sys_locale::get_locale);
    let asked = asked.unwrap_or_else(|| BEFORE_ANY_CHOICE.to_owned());
    Language::for_locale(&asked)
}

pub fn adopt(language: Language) {
    LANGUAGE.store(language.index(), Ordering::Relaxed);
}

pub fn current() -> Language {
    language_of(LANGUAGE.load(Ordering::Relaxed))
}

fn language_of(stored: u8) -> Language {
    Language::from_index(stored)
        .unwrap_or_else(|| *UNCHOSEN.get_or_init(|| Language::for_locale(BEFORE_ANY_CHOICE)))
}

pub fn say(text: Text) -> &'static str {
    current().say(text)
}

#[cfg(test)]
#[path = "say_test.rs"]
mod tests;
