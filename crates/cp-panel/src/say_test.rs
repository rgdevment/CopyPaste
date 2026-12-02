use super::*;

#[test]
fn a_manual_choice_does_not_depend_on_the_system_language() {
    assert_eq!(language_for(Some("en-GB")), Language::English);
    assert_eq!(language_for(Some("es-CL")), Language::Spanish);
    assert_eq!(language_for(Some("ZH_hans_CN")), Language::Chinese);
    assert_eq!(language_for(Some("fr")), Language::English);
}

#[test]
fn what_was_chosen_is_what_is_said() {
    assert_eq!(pick_in(false, "hola", "hello", "你好", "你好"), "hola");
    assert_eq!(pick_in(true, "hola", "hello", "你好", "你好"), "hello");
    assert_eq!(
        pick_in(Language::Chinese, "hola", "hello", "你好", "你好"),
        "你好"
    );
}

#[test]
fn the_panel_uses_the_adopted_language() {
    assert_eq!(
        pick("hola", "hello", "你好", "你好"),
        pick_in(current(), "hola", "hello", "你好", "你好")
    );
    let now = current();
    adopt(now);
    assert_eq!(current(), now);
}

#[test]
fn every_language_comes_back_from_what_is_stored() {
    for language in [
        Language::Spanish,
        Language::English,
        Language::Chinese,
        Language::TraditionalChinese,
    ] {
        assert_eq!(language_of(language as u8), language);
    }
    assert_eq!(language_of(u8::MAX), Language::English);
}
