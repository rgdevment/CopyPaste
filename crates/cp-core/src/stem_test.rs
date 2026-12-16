use super::{Language, Stems, languages_of, stemmable, stems_in, stems_of, told};

#[test]
fn an_english_text_is_stemmed_only_in_english() {
    let stems = stems_of(&["The invoices were copied yesterday and the reports are ready."]);
    assert!(stems.english.split(' ').any(|stem| stem == "invoic"));
    assert!(stems.spanish.is_empty());
}

#[test]
fn a_spanish_text_is_stemmed_only_in_spanish_with_its_accents() {
    let stems = stems_of(&["Te enviaré el informe mañana con las facturas."]);
    assert!(stems.english.is_empty());
    assert!(stems.spanish.split(' ').any(|stem| stem == "envi"));
    assert_eq!(
        languages_of("Los niños juegan en el patio."),
        [Language::Spanish]
    );
    assert_eq!(stems_in(Language::Spanish, "enviaré"), ["envi", "enviar"]);
}

#[test]
fn a_confident_english_text_is_told_in_english_alone() {
    assert_eq!(
        languages_of("Please let me know if you can see this."),
        [Language::English]
    );
}

#[test]
fn an_unsure_text_with_stemmable_words_is_stemmed_in_both_languages() {
    assert_eq!(
        languages_of("copied"),
        [Language::English, Language::Spanish]
    );
    let stems = stems_of(&["copied"]);
    assert_eq!(stems.english, "copi");
    assert!(!stems.spanish.is_empty());
}

#[test]
fn code_urls_digits_and_cjk_have_no_language_and_no_stems() {
    for text in [
        "fn x(a: i32) -> i32 { 42 }",
        "123 456 7890",
        "这是加粗文本，这是斜体文本",
        "ab 12 x",
        "",
    ] {
        assert!(languages_of(text).is_empty(), "{text}");
        assert_eq!(stems_of(&[text]), Stems::default(), "{text}");
    }
}

#[test]
fn an_address_of_digits_has_no_language_while_a_url_with_a_scheme_is_unsure() {
    assert!(languages_of("127.0.0.1:8080/12/34").is_empty());
    assert_eq!(
        languages_of("https://127.0.0.1:8080/12/34"),
        [Language::English, Language::Spanish]
    );
}

#[test]
fn only_the_first_two_kilobytes_decide_the_language() {
    let mut text = "the and of to in ".repeat(200);
    text.push_str(&"el la los las de ".repeat(400));
    assert_eq!(languages_of(&text), [Language::English]);
    let cut = format!("{}ñ", "a".repeat(2047));
    assert_eq!(
        languages_of(&cut),
        Language::ALL.to_vec(),
        "a letter cut by the limit stays out, so its accent tells nothing"
    );
}

#[test]
fn a_decomposed_text_is_stemmed_like_its_composed_one() {
    let composed = stems_of(&["los niños juegan en el patio"]);
    let decomposed = stems_of(&["los nin\u{303}os juegan en el patio"]);
    assert_eq!(composed, decomposed);
    assert!(composed.spanish.split(' ').any(|stem| stem == "nin"));
    assert_eq!(
        languages_of("los nin\u{303}os juegan en el patio"),
        [Language::Spanish]
    );
}

#[test]
fn the_stems_are_sorted_deduped_and_folded() {
    let stems = stems_of(&["the running runs run runner", "The Runs"]);
    let words: Vec<&str> = stems.english.split(' ').collect();
    let mut sorted = words.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(words, sorted);
    assert!(words.contains(&"run"));
}

#[test]
fn a_word_keeps_both_stems_with_and_without_its_accent() {
    assert_eq!(stems_in(Language::Spanish, "enviaré"), ["envi", "enviar"]);
    assert_eq!(stems_in(Language::Spanish, "enviar"), ["envi"]);
    assert!(stems_in(Language::English, "ab").is_empty());
    assert!(stems_in(Language::English, "x1y2z").is_empty());
}

#[test]
fn only_three_or_more_latin_letters_are_stemmable() {
    assert!(stemmable("cat"));
    assert!(stemmable("niño"));
    assert!(stemmable("nin\u{303}o"));
    assert!(!stemmable("ab"));
    assert!(!stemmable("abc1"));
    assert!(!stemmable("加粗文本"));
    assert!(!stemmable("it's"));
}

#[test]
fn prose_after_a_head_without_words_is_stemmed_in_both_languages() {
    let head = "0x1f 0x2e 0x3d ".repeat(200);
    let text = format!("{head} The invoices were copied.");
    assert_eq!(languages_of(&text), Language::ALL.to_vec());
}

#[test]
fn one_accent_or_one_spanish_word_is_enough_to_tell_spanish() {
    assert_eq!(told("niño"), Some(Language::Spanish));
    assert_eq!(told("el"), Some(Language::Spanish));
    assert_eq!(told("¿ok?"), Some(Language::Spanish));
}

#[test]
fn one_english_word_is_enough_to_tell_english() {
    assert_eq!(told("the"), Some(Language::English));
}

#[test]
fn an_ending_counts_half_and_only_on_words_longer_than_four_letters() {
    assert_eq!(told("playing walking"), Some(Language::English));
    assert_eq!(told("rapidamente cantando"), Some(Language::Spanish));
    assert_eq!(told("rapidamente"), None, "half a word is not enough");
    assert_eq!(
        told("el sing"),
        Some(Language::Spanish),
        "a four letter word ending in -ing is no hint of English"
    );
    assert_eq!(told("el going"), None);
}

#[test]
fn a_language_is_told_only_when_it_doubles_the_other() {
    assert_eq!(told("the and of el"), Some(Language::English));
    assert_eq!(told("the playing el"), None);
    assert_eq!(told("el la los the"), Some(Language::Spanish));
    assert_eq!(told("el la the"), None);
    assert_eq!(told("el rapidamente the"), None);
    assert_eq!(told("the el"), None);
    assert_eq!(
        told("the and el"),
        None,
        "twice as much is not more than twice"
    );
}
