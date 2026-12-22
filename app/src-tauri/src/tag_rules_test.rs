use super::*;

fn rule(tag: &str, how: Mode, text: &str) -> TagRule {
    TagRule {
        tag: tag.to_owned(),
        how,
        text: text.to_owned(),
    }
}

fn holding(texts: &[&str]) -> Store {
    let store = Store::in_memory().expect("store");
    for (at, text) in texts.iter().enumerate() {
        store
            .insert_text(&format!("u{at}"), text, at as i64)
            .expect("stored");
    }
    store
}

#[test]
fn without_a_history_nothing_of_nothing_matches() {
    let matcher = Mode::Contains.read("casa").expect("read");
    assert_eq!(
        matched(None, &matcher, || true),
        Ok(Some(Matches { items: 0, of: 0 }))
    );
}

#[test]
fn what_matches_is_counted_among_what_has_text() {
    let store = holding(&["casa uno", "otra", "CASA dos"]);
    let matcher = Mode::Contains.read("casa").expect("read");
    assert_eq!(
        matched(Some(&store), &matcher, || true),
        Ok(Some(Matches { items: 2, of: 3 }))
    );
}

#[test]
fn a_saved_rule_tags_what_is_kept() {
    let store = holding(&["casa uno", "otra"]);
    let kept = [rule("casa", Mode::Contains, "casa")];
    let asked = rule("#casa", Mode::Contains, "  casa ");
    assert_eq!(tagged(&store, &kept, &asked, 900), Ok(1));
    assert_eq!(tagged(&store, &kept, &asked, 900), Ok(0));
}

#[test]
fn a_rule_that_was_not_saved_tags_nothing() {
    let store = holding(&["casa uno"]);
    let kept = [rule("casa", Mode::Contains, "casa")];
    for asked in [
        rule("casa", Mode::Contains, "uno"),
        rule("casa", Mode::Regex, "casa"),
        rule("otra", Mode::Contains, "casa"),
        rule("casa", Mode::Contains, "  "),
    ] {
        assert_eq!(
            tagged(&store, &kept, &asked, 900),
            Err("that rule was not saved".to_owned()),
            "{asked:?}"
        );
    }
    assert!(store.known_tags().expect("known").is_empty());
}

#[test]
fn a_saved_rule_that_cannot_be_read_says_why() {
    let store = holding(&["casa uno"]);
    let kept = [rule("casa", Mode::Regex, "FAC-(")];
    assert_eq!(
        tagged(&store, &kept, &kept[0], 900),
        Err("broken".to_owned())
    );
}

#[test]
fn only_the_rules_that_cannot_be_read_are_named() {
    let rules = [
        rule("casa", Mode::Contains, "casa"),
        rule("roto", Mode::Regex, "FAC-("),
        rule("raro", Mode::Unknown("regexp".to_owned()), "x"),
    ];
    assert_eq!(unread(&rules), ["#roto", "#raro"]);
}
