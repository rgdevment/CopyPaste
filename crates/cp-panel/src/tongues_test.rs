use crate::say::Language;

pub fn es() -> Language {
    Language::for_locale("es")
}

pub fn en() -> Language {
    Language::EN
}

pub fn zh() -> Language {
    Language::for_locale("zh-Hans")
}

pub fn zh_hant() -> Language {
    Language::for_locale("zh-Hant")
}

pub fn four(text: crate::say::Text) -> (&'static str, &'static str, &'static str, &'static str) {
    (
        es().say(text),
        en().say(text),
        zh().say(text),
        zh_hant().say(text),
    )
}
