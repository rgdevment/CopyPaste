use super::{after, decode, encode, fts_expression, starts};
use cp_core::search::{Term, terms_of};

#[test]
fn the_terms_travel_to_the_database_and_back_unchanged() {
    let mut terms = terms_of("jira cormanillo abr");
    terms[1].alike = vec!["cormanilo".into(), "cormanito".into()];
    assert_eq!(decode(&encode(&terms)), terms);
    assert!(decode("").is_empty());
}

#[test]
fn every_word_weighs_its_exact_spelling_above_its_prefix() {
    assert_eq!(
        fts_expression(&terms_of("jira abr")).as_deref(),
        Some(r#"("jira" OR "jira"*) AND ("abr" OR "abr"*)"#)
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
    }];
    assert_eq!(
        fts_expression(&terms).as_deref(),
        Some(r#"("cormanillo" OR "cormanilo")"#)
    );
}

#[test]
fn a_quote_inside_a_word_is_escaped() {
    assert_eq!(
        fts_expression(&terms_of("it's\"x ")).as_deref(),
        Some(r#"("it's""x" OR "it's""x"*)"#)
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
