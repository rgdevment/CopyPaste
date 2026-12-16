use super::*;
use crate::words::{dates, panel};

fn code_for(locale: &str) -> &'static str {
    Language::for_locale(locale).code()
}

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
        assert_eq!(code_for(locale), "zh-Hans", "{locale}");
    }
    for locale in [
        "zh-TW",
        "zh-HK",
        "zh-MO",
        "zh-Hant",
        "zh-Hant-CN",
        "ZH_hAnT_hK",
    ] {
        assert_eq!(code_for(locale), "zh-Hant", "{locale}");
    }
    for locale in ["es", "es-CL", "ES_mx"] {
        assert_eq!(code_for(locale), "es", "{locale}");
    }
    for locale in [
        "en",
        "en-GB",
        "fr",
        "pt-BR",
        "",
        "zho",
        "esperanto",
        "garbage",
        "!!",
        "zh-",
    ] {
        assert_eq!(code_for(locale), "en", "{locale}");
    }
}

#[test]
fn every_language_folder_is_a_language_with_its_own_name() {
    let codes: Vec<&str> = Language::ALL.iter().map(|one| one.code()).collect();
    assert_eq!(codes, ["en", "es", "zh-Hans", "zh-Hant"]);
    for one in Language::ALL {
        assert!(!one.name().is_empty(), "{one:?}");
        assert_eq!(Language::from_index(one.index()), Some(*one));
        assert_eq!(Language::for_locale(one.code()), *one);
    }
    assert_eq!(Language::from_index(u8::MAX), None);
    assert_eq!(
        Language::from_index(u8::try_from(Language::ALL.len()).expect("a few")),
        None,
        "the index right past the last language names none"
    );
    assert_eq!(Language::default(), Language::EN);
    assert_eq!(Language::EN.code(), "en");
    assert_eq!(Language::EN.name(), "English");
    assert_eq!(format!("{:?}", Language::EN), "en");
}

#[test]
fn every_language_selects_its_own_words() {
    let said: Vec<&str> = Language::ALL
        .iter()
        .map(|one| one.say(panel::PASTE_IT))
        .collect();
    assert_eq!(said, ["Paste", "Pegar", "粘贴", "貼上"]);
}

#[test]
fn a_template_is_filled_by_name_and_leaves_what_it_does_not_know() {
    let es = Language::for_locale("es");
    assert_eq!(
        es.fill(
            dates::OTHER_YEAR,
            &[("day", &3), ("month", &"sep"), ("year", &2025)]
        ),
        "3 sep 2025"
    );
    assert_eq!(filled("{{a}} y {{b}}", &[("a", &1)]), "1 y {{b}}");
    assert_eq!(filled("abre {{ sin cerrar", &[]), "abre {{ sin cerrar");
    assert_eq!(
        filled("{{q}}", &[("q", &"{{q}}")]),
        "{{q}}",
        "what is put in is not read again"
    );
}

#[test]
fn a_count_picks_the_form_by_the_rules_of_each_language() {
    let es = Language::for_locale("es");
    let zh = Language::for_locale("zh-Hans");
    assert_eq!(es.count(panel::ITEMS, 0, &[]), "sin elementos");
    assert_eq!(es.count(panel::ITEMS, 1, &[]), "1 elemento");
    assert_eq!(es.count(panel::ITEMS, 2, &[]), "2 elementos");
    assert_eq!(
        es.count(panel::ITEMS, 1_000_000, &[]),
        "1000000 elementos",
        "Spanish calls a million «many», which falls back to the other form"
    );
    assert_eq!(Language::EN.count(panel::ITEMS, 1, &[]), "1 item");
    assert_eq!(Language::EN.count(panel::ITEMS, 2, &[]), "2 items");
    assert_eq!(zh.count(panel::ITEMS, 1, &[]), "1 条记录");
    assert_eq!(zh.count(panel::ITEMS, 0, &[]), "没有记录");
}

#[test]
fn a_count_with_other_values_still_writes_its_number() {
    assert_eq!(
        Language::EN.count(panel::ITEMS, 3, &[("other", &"x")]),
        "3 items"
    );
}

#[test]
fn a_count_shown_differently_is_still_chosen_by_the_number() {
    let es = Language::for_locale("es");
    assert_eq!(
        es.count(panel::ITEMS, 1, &[("count", &"1+")]),
        "1+ elemento"
    );
}

#[test]
fn a_regional_language_falls_back_to_its_base_and_then_to_english() {
    assert_eq!(
        table::CHAINS[usize::from(Language::EN.index())],
        &[table::REFERENCE]
    );
    for one in Language::ALL {
        let chain = table::CHAINS[usize::from(one.index())];
        assert_eq!(chain.first(), Some(&one.index()));
        assert_eq!(chain.last(), Some(&table::REFERENCE));
    }
}

#[test]
fn a_search_word_from_any_language_names_its_kind() {
    assert_eq!(kind_named("imagen"), Some("image"));
    assert_eq!(kind_named("图像"), Some("image"));
    assert_eq!(kind_named("codigo"), Some("code"));
    assert_eq!(kind_named("nada"), None);
}

#[test]
fn a_kind_is_found_by_its_exact_name_its_plural_or_a_unique_start() {
    assert_eq!(kind_matching("enlace"), KindMatch::Named("link"));
    assert_eq!(kind_matching("link"), KindMatch::Named("link"));
    assert_eq!(kind_matching("links"), KindMatch::Named("link"));
    assert_eq!(kind_matching("enlaces"), KindMatch::Named("link"));
    assert_eq!(kind_matching("imagenes"), KindMatch::Named("image"));
    assert_eq!(kind_matching("images"), KindMatch::Named("image"));
    assert_eq!(kind_matching("图像"), KindMatch::Named("image"));
    assert_eq!(kind_matching("enl"), KindMatch::Named("link"));
    assert_eq!(kind_matching("imag"), KindMatch::Named("image"));
    assert_eq!(kind_named("enl"), Some("link"));
}

#[test]
fn a_start_shared_by_several_kinds_or_by_none_names_nothing() {
    assert_eq!(kind_matching("c"), KindMatch::Several);
    assert_eq!(kind_matching("t"), KindMatch::Several);
    assert_eq!(kind_named("c"), None);
    assert_eq!(kind_matching("loquesea"), KindMatch::Nothing);
    assert_eq!(kind_matching("nada"), KindMatch::Nothing);
    assert_eq!(kind_matching(""), KindMatch::Nothing);
    assert_eq!(kind_matching("s"), KindMatch::Nothing);
}

#[test]
fn zero_is_chosen_for_nothing_and_the_forms_follow_each_language() {
    let hant = Language::for_locale("zh-Hant");
    assert_eq!(Language::EN.count(panel::ITEMS, 0, &[]), "nothing kept");
    assert_eq!(hant.count(panel::ITEMS, 0, &[]), "沒有紀錄");
    for n in [1, 2, 5, 21] {
        assert_eq!(hant.count(panel::ITEMS, n, &[]), format!("{n} 條紀錄"));
        let zh = Language::for_locale("zh-Hans");
        assert_eq!(zh.count(panel::ITEMS, n, &[]), format!("{n} 条记录"));
    }
    let es = Language::for_locale("es");
    assert_eq!(es.count(panel::ITEMS, 21, &[]), "21 elementos");
}

#[test]
fn the_plural_category_comes_from_the_language_of_each_template() {
    let at = |code: &str| Language::for_locale(code).index();
    assert_eq!(category_of(at("en"), 1), 1);
    assert_eq!(category_of(at("es"), 1), 1);
    assert_eq!(category_of(at("zh-Hans"), 1), OTHER);
    assert_eq!(category_of(at("zh-Hant"), 1), OTHER);
    assert_eq!(category_of(at("en"), 2), OTHER);
    assert_eq!(
        category_of(at("es"), 1_000_000),
        4,
        "es calls a million many"
    );
}

#[test]
fn a_shown_count_replaces_the_number_in_the_text_not_in_the_choice() {
    let en = Language::EN;
    assert_eq!(en.count(panel::ITEMS, 8, &[("count", &"8+")]), "8+ items");
    assert_eq!(en.count(panel::ITEMS, 1, &[("count", &"1+")]), "1+ item");
    assert_eq!(
        en.count(panel::ITEMS, 0, &[("count", &"0+")]),
        "nothing kept"
    );
}

#[test]
fn a_regional_chain_never_leans_on_a_sibling_script() {
    let hant = Language::for_locale("zh-Hant");
    let hans = Language::for_locale("zh-Hans");
    let chain = table::CHAINS[usize::from(hant.index())];
    assert!(!chain.contains(&hans.index()), "{chain:?}");
    assert_eq!(chain, &[hant.index(), table::REFERENCE]);
}

#[test]
fn every_language_has_a_moving_data_notice_and_spanish_is_translated() {
    let english = Language::EN.say(crate::words::tray::MOVING_DATA);
    assert!(!english.is_empty());
    for language in Language::ALL.iter().copied() {
        assert!(!language.say(crate::words::tray::MOVING_DATA).is_empty());
    }
    assert_ne!(
        Language::for_locale("es").say(crate::words::tray::MOVING_DATA),
        english
    );
}
