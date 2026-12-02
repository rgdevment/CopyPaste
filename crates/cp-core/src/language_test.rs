use super::*;

#[test]
fn locales_share_one_choice_across_the_native_interfaces() {
    for locale in [
        "zh",
        "zh-CN",
        "zh-SG",
        "zh-Hans-CN",
        "ZH_cn",
        "zh-MY",
        "zh-Hans-TW",
        "zh-Hans-HK",
    ] {
        assert_eq!(Language::for_locale(locale), Language::Chinese);
    }
    for locale in [
        "zh-TW",
        "zh-HK",
        "zh-MO",
        "zh-Hant",
        "zh-Hant-CN",
        "ZH_hAnT_hK",
    ] {
        assert_eq!(Language::for_locale(locale), Language::TraditionalChinese);
    }
    for locale in ["es", "es-CL", "ES_mx"] {
        assert_eq!(Language::for_locale(locale), Language::Spanish);
    }
    for locale in ["en", "en-GB", "fr", "pt-BR", "", "zho", "esperanto"] {
        assert_eq!(Language::for_locale(locale), Language::English);
    }
}

#[test]
fn every_language_selects_its_own_words() {
    assert_eq!(
        Language::Spanish.pick("hola", "hello", "你好", "你好"),
        "hola"
    );
    assert_eq!(
        Language::English.pick("hola", "hello", "你好", "你好"),
        "hello"
    );
    assert_eq!(
        Language::Chinese.pick("hola", "hello", "你好", "您好"),
        "你好"
    );
    assert_eq!(
        Language::TraditionalChinese.pick("hola", "hello", "你好", "您好"),
        "您好"
    );
    assert_eq!(Language::from(true), Language::English);
    assert_eq!(Language::from(false), Language::Spanish);
    assert_eq!(Language::default(), Language::English);
}
