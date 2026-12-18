use super::*;
use crate::tongues::{en, es};

fn owned(tags: &[&str]) -> Vec<String> {
    tags.iter().map(|one| (*one).to_owned()).collect()
}

#[test]
fn the_first_row_starts_a_new_tag_and_those_worn_come_next() {
    let rows = rows(&owned(&["cmds"]), &owned(&["work", "cmds"]), en());
    let keys: Vec<String> = rows.iter().map(|row| row.key.to_string()).collect();
    assert_eq!(keys, vec!["new", "on:cmds", "off:work"]);
    assert_eq!(rows[1].label.as_str(), "#cmds");
    assert_eq!(rows[1].preview.as_str(), WORN);
    assert!(rows[2].preview.is_empty());
    assert_eq!(rows[0].label.as_str(), en().say(panel::TAG_NEW));
}

#[test]
fn a_tag_worn_in_another_spelling_is_not_offered_again() {
    let rows = rows(&owned(&["Cmds"]), &owned(&["cmds"]), es());
    assert_eq!(rows.len(), 2);
}

#[test]
fn the_sheet_offers_at_most_nine_rows_of_tags_not_worn() {
    let known: Vec<String> = (0..20).map(|at| format!("tag{at}")).collect();
    assert_eq!(rows(&[], &known, en()).len(), ROOM);
}

#[test]
fn a_key_says_what_was_picked() {
    assert_eq!(picked("new"), Some(Picked::New));
    assert_eq!(picked("on:cmds"), Some(Picked::Drop("cmds".into())));
    assert_eq!(picked("off:a:b"), Some(Picked::Add("a:b".into())));
    assert_eq!(picked("on:"), None);
    assert_eq!(picked("paste"), None);
}

#[test]
fn a_refused_tag_is_named_in_every_tongue() {
    for language in [en(), es()] {
        assert!(taken(language, "red").contains("red"));
        assert!(!failed(language).is_empty());
        assert!(!title(language).is_empty());
    }
}
