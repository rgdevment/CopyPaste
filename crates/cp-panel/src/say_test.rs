use super::*;
use cp_core::words::panel;

#[test]
fn a_manual_choice_does_not_depend_on_the_system_language() {
    assert_eq!(language_for(Some("en-GB")).code(), "en");
    assert_eq!(language_for(Some("es-CL")).code(), "es");
    assert_eq!(language_for(Some("ZH_hans_CN")).code(), "zh-Hans");
    assert_eq!(language_for(Some("fr")).code(), "en");
}

#[test]
fn what_was_chosen_is_what_is_said() {
    assert_eq!(Language::for_locale("es").say(panel::PASTE_IT), "Pegar");
    assert_eq!(Language::EN.say(panel::PASTE_IT), "Paste");
    assert_eq!(Language::for_locale("zh-Hans").say(panel::PASTE_IT), "粘贴");
}

#[test]
fn the_panel_uses_the_adopted_language() {
    assert_eq!(say(panel::PASTE_IT), current().say(panel::PASTE_IT));
    let now = current();
    adopt(now);
    assert_eq!(current(), now);
}

#[test]
fn every_language_comes_back_from_what_is_stored() {
    for language in Language::ALL {
        assert_eq!(language_of(language.index()), *language);
    }
    assert_eq!(
        language_of(UNSET).code(),
        "es",
        "before the settings are read the panel speaks as it always did"
    );
}

#[test]
fn the_empty_footer_differs_from_the_paste_footer_and_never_mentions_pasting() {
    for language in Language::ALL {
        let empty = language.say(panel::EMPTY_FOOTER);
        let paste = language.say(panel::SHEET_FOOTER);
        assert!(!empty.is_empty(), "{}", language.code());
        assert_ne!(empty, paste, "{}", language.code());
        for word in ["paste", "pegar", "粘贴", "貼上"] {
            assert!(!empty.to_lowercase().contains(word), "{empty}");
        }
        assert!(empty.contains('⏎'), "{empty}");
    }
}

#[test]
fn the_sure_footer_has_enter_differs_from_the_empty_footer_and_never_mentions_pasting() {
    for language in Language::ALL {
        let sure = language.say(panel::EMPTY_SURE_FOOTER);
        let empty = language.say(panel::EMPTY_FOOTER);
        assert!(!sure.is_empty(), "{}", language.code());
        assert!(sure.contains('⏎'), "{sure}");
        assert_ne!(sure, empty, "{}", language.code());
        for word in ["paste", "pegar", "粘贴", "貼上"] {
            assert!(!sure.to_lowercase().contains(word), "{sure}");
        }
    }
}

#[test]
fn an_adopted_language_is_the_one_in_use() {
    let before = current();
    for language in [Language::EN, language_for(Some("es"))] {
        adopt(language);
        assert_eq!(current().code(), language.code());
    }
    adopt(before);
}
