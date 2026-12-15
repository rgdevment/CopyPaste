use super::{
    Reach, after, decode, encode, expression, fts_expression, label_expression, rank_of, starts,
    terms_for,
};
use cp_core::search::{Term, terms_of};

#[test]
fn the_terms_travel_to_the_database_and_back_unchanged() {
    let mut terms = terms_of("jira cormanillo abr");
    terms[1].alike = vec!["cormanilo".into(), "cormanito".into()];
    let back = decode(&encode(&terms));
    assert_eq!(back.len(), terms.len());
    for (back, sent) in back.iter().zip(&terms) {
        assert_eq!(back.text, sent.text);
        assert_eq!(back.whole, sent.whole);
        assert_eq!(back.alike, sent.alike);
        assert!(
            back.stems.is_empty(),
            "the stems are worked out again, not carried"
        );
    }
    assert!(decode("").is_empty());
}

#[test]
fn every_word_weighs_its_exact_spelling_above_its_prefix() {
    assert_eq!(
        fts_expression(&terms_of("jira abr")).as_deref(),
        Some(concat!(
            r#"({search_text search_label search_app search_ocr} : ("jira" OR "jira"*) "#,
            r#"OR search_stems_en : ("jira") OR search_stems_es : ("jir")) AND "#,
            r#"({search_text search_label search_app search_ocr} : ("abr" OR "abr"*) "#,
            r#"OR search_stems_en : ("abr") OR search_stems_es : ("abr"))"#
        ))
    );
    assert_eq!(
        fts_expression(&terms_of("jira abr ")),
        fts_expression(&terms_of("jira abr")),
        "a space after the last word changes nothing"
    );
}

#[test]
fn a_guess_joins_the_word_it_stands_for() {
    let terms = [Term {
        text: "cormanillo".into(),
        whole: true,
        alike: vec!["cormanilo".into()],
        ..Term::default()
    }];
    assert_eq!(
        fts_expression(&terms).as_deref(),
        Some(r#"{search_text search_label search_app search_ocr} : ("cormanillo" OR "cormanilo")"#)
    );
}

#[test]
fn a_quote_inside_a_word_is_escaped() {
    assert_eq!(
        fts_expression(&terms_of("it's\"x ")).as_deref(),
        Some(r#"{search_text search_label search_app search_ocr} : ("it's""x" OR "it's""x"*)"#)
    );
}

#[test]
fn the_next_character_skips_the_gap_of_surrogates() {
    assert_eq!(after('a'), Some('b'));
    assert_eq!(after('ñ'), Some('ò'));
    assert_eq!(after('\u{D7FF}'), Some('\u{E000}'));
    assert_eq!(after(char::MAX), None);
}

#[test]
fn a_word_starts_with_the_distinct_letters_within_reach_of_a_typo() {
    let first = |text: &str| starts(&terms_of(text)[0]);
    assert_eq!(first("passwrd"), vec!['a', 'p']);
    assert_eq!(first("aabbcc"), vec!['a']);
    assert_eq!(first("password1"), vec!['a', 'p', 's']);
    assert!(
        first("pas").is_empty(),
        "three letters are too few to guess"
    );
    assert!(first("这是加粗文本").is_empty());
}

#[test]
fn a_label_search_has_neither_column_filters_nor_stems() {
    let expression = label_expression(&terms_of("copying")).expect("an expression");
    assert!(!expression.contains(':'));
    assert!(!expression.contains("search_stems"));
    assert!(expression.contains(r#""copying"*"#));
}

#[test]
fn a_whole_word_asks_for_no_stems() {
    let mut terms = terms_of("copying");
    terms[0].whole = true;
    let expression = fts_expression(&terms).expect("an expression");
    assert!(!expression.contains("search_stems"));
}

#[test]
fn the_exact_reach_asks_for_neither_prefix_nor_stems() {
    let expression = expression(&terms_of("copying"), Reach::Exact, true).expect("an expression");
    assert_eq!(
        expression,
        r#"{search_text search_label search_app search_ocr} : "copying""#
    );
}

#[test]
fn a_word_with_no_stems_ranks_in_two_tiers_and_one_with_stems_in_three() {
    let plain = rank_of(&terms_of("12345")).expect("a rank");
    assert_eq!(plain.bound.len(), 1);
    assert!(plain.sql.ends_with("ELSE 1 END"));
    let stemmed = rank_of(&terms_of("copying")).expect("a rank");
    assert_eq!(stemmed.bound.len(), 2);
    assert!(stemmed.sql.ends_with("ELSE 2 END"));
    assert!(rank_of(&[]).is_none());
}

fn guesses_for(texts: &[&str], query: &str) -> Option<Vec<Term>> {
    let store = crate::Store::in_memory().expect("schema");
    for (at, text) in texts.iter().enumerate() {
        store
            .insert_text(&format!("uuid-{at}"), text, at as i64 + 1)
            .expect("insert");
    }
    let filter = crate::Filter {
        query: Some(query.into()),
        ..Default::default()
    };
    terms_for(store.raw(), &crate::inside::Vocabulary::default(), &filter).expect("terms")
}

#[test]
fn a_word_one_letter_shorter_than_a_typed_one_is_still_a_guess() {
    let terms = guesses_for(&["mouse pad", "keyboard tray"], "mousse").expect("guessed");
    assert_eq!(terms[0].alike, ["mouse"]);
}

#[test]
fn of_two_guesses_the_one_more_items_hold_comes_first_and_not_the_first_in_the_alphabet() {
    let terms = guesses_for(
        &["bark alone", "berk one", "berk two", "berk three"],
        "bxrk",
    )
    .expect("guessed");
    assert_eq!(terms[0].alike, ["berk", "bark"]);
}

#[test]
fn a_word_that_is_already_spelled_right_is_never_its_own_guess() {
    let terms = guesses_for(&["mouse pad", "keyboard tray"], "mouse keybord").expect("guessed");
    assert!(
        terms[0].alike.is_empty(),
        "mouse is there as it is: {:?}",
        terms[0].alike
    );
    assert_eq!(terms[1].alike, ["keyboard"]);
}

#[test]
fn a_word_too_short_to_guess_comes_back_as_typed_even_when_nothing_matches() {
    let terms = guesses_for(&["mouse pad"], "zz").expect("nothing to guess is not nothing found");
    assert_eq!(terms.len(), 1);
    assert!(terms[0].alike.is_empty());
}
