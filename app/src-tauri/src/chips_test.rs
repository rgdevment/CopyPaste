use super::*;

fn counted(key: &str, count: i64) -> Counted {
    Counted {
        key: key.to_owned(),
        count,
    }
}

#[test]
fn without_a_history_every_kind_is_there_with_nothing_and_no_tags() {
    let seen = seen(None, &[]).expect("seen");
    assert_eq!(seen.kinds.len(), Kind::ALL.len());
    assert!(seen.kinds.iter().all(|one| one.count == 0));
    assert_eq!(seen.kinds[0], counted("text", 0));
    assert!(seen.tags.is_empty());
}

#[test]
fn kinds_and_tags_come_with_what_they_hold() {
    let store = cp_store::Store::in_memory().expect("store");
    let first = store.insert_text("a", "hola", 1).expect("one");
    let second = store.insert_text("b", "otra cosa", 2).expect("two");
    store
        .insert_text("c", "https://www.copanda.app/", 3)
        .expect("three");
    store.add_tag(first, "Work", 4).expect("tagged");
    store.add_tag(second, "work", 4).expect("tagged");
    store.add_tag(second, "casa", 4).expect("tagged");

    let seen = seen(Some(&store), &[]).expect("seen");
    let count = |key: &str| {
        seen.kinds
            .iter()
            .find(|one| one.key == key)
            .map(|one| one.count)
    };
    assert_eq!(count("text"), Some(2));
    assert_eq!(count("link"), Some(1));
    assert_eq!(count("image"), Some(0));
    assert_eq!(seen.tags, vec![counted("#Work", 2), counted("#casa", 1)]);
}

#[test]
fn a_deleted_item_no_longer_counts_its_tags() {
    let store = cp_store::Store::in_memory().expect("store");
    let id = store.insert_text("a", "hola", 1).expect("one");
    store.add_tag(id, "Work", 2).expect("tagged");
    store.mark_deleted(id, 3).expect("gone");
    assert!(seen(Some(&store), &[]).expect("seen").tags.is_empty());
}

#[test]
fn the_tags_whose_rule_cannot_be_read_are_said() {
    let rule = |tag: &str, text: &str| cp_config::tag_rules::TagRule {
        tag: tag.to_owned(),
        how: cp_config::tag_rules::Mode::Regex,
        text: text.to_owned(),
    };
    let rules = [rule("casa", "casa"), rule("facturas", "FAC-(")];
    assert_eq!(seen(None, &rules).expect("seen").unread, ["#facturas"]);
}

#[test]
fn a_new_tag_is_cleaned_the_way_the_panel_cleans_it() {
    assert_eq!(
        named("  #Mi proyecto, nuevo "),
        Ok("Mi-proyecto-nuevo".to_owned())
    );
    assert_eq!(named("trabajo"), Ok("trabajo".to_owned()));
}

#[test]
fn a_name_without_letters_or_digits_is_refused_as_empty() {
    assert_eq!(named("  # - , "), Err("empty"));
    assert_eq!(named(""), Err("empty"));
}

#[test]
fn a_name_that_says_a_kind_or_starts_a_color_is_taken() {
    assert_eq!(named("link"), Err("taken"));
    assert_eq!(named("#Image"), Err("taken"));
    assert_eq!(named("enlace"), Err("taken"));
    assert_eq!(named("red"), Err("taken"));
    assert_eq!(named("gre"), Err("taken"));
}

#[test]
fn a_new_name_keeps_the_spelling_a_tag_already_has() {
    let known = [cp_store::TagCount {
        tag: "Trabajo".to_owned(),
        count: 3,
    }];
    assert_eq!(spelled("#TRABAJO", &known), Ok("Trabajo".to_owned()));
    assert_eq!(spelled("casa", &known), Ok("casa".to_owned()));
    assert_eq!(spelled("link", &known), Err("taken"));
}
