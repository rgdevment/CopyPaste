use super::*;
use cp_config::tag_rules::Mode;

fn rule(tag: &str, how: Mode, text: &str) -> TagRule {
    TagRule {
        tag: tag.to_owned(),
        how,
        text: text.to_owned(),
    }
}

fn holds(tag: &str, text: &str) -> TagRule {
    rule(tag, Mode::Contains, text)
}

fn put(store: &Store, uuid: &str, text: &str) -> i64 {
    store.insert_text(uuid, text, 100).expect("stored")
}

#[test]
fn a_new_copy_is_tagged_and_a_repeat_of_it_is_tagged_once() {
    let store = Store::in_memory().expect("store");
    let id = put(&store, "u1", "casa");
    let mut ruler = Ruler::default();
    ruler.tag(&store, id, vec![holds("casa", "casa")], 200);
    assert_eq!(store.tags_of(id).expect("read"), ["casa"]);
    store.reactivate(id, 300).expect("repeated");
    ruler.tag(&store, id, vec![holds("casa", "casa")], 300);
    assert_eq!(store.tags_of(id).expect("read"), ["casa"]);
}

#[test]
fn a_repeat_gets_the_rule_made_after_it_was_first_copied() {
    let store = Store::in_memory().expect("store");
    let id = put(&store, "u1", "casa");
    let mut ruler = Ruler::default();
    ruler.tag(&store, id, Vec::new(), 200);
    assert!(store.tags_of(id).expect("read").is_empty());
    ruler.tag(&store, id, vec![holds("casa", "casa")], 300);
    assert_eq!(store.tags_of(id).expect("read"), ["casa"]);
}

#[test]
fn changed_rules_are_read_again_and_removed_ones_take_nothing_off() {
    let store = Store::in_memory().expect("store");
    let first = put(&store, "u1", "casa");
    let second = put(&store, "u2", "casa azul");
    let third = put(&store, "u3", "casa roja");
    let mut ruler = Ruler::default();
    ruler.tag(&store, first, vec![holds("casa", "casa")], 200);
    ruler.tag(&store, second, vec![holds("azul", "azul")], 300);
    ruler.tag(&store, third, Vec::new(), 400);
    ruler.tag(&store, first, Vec::new(), 500);
    assert_eq!(store.tags_of(first).expect("read"), ["casa"]);
    assert_eq!(store.tags_of(second).expect("read"), ["azul"]);
    assert!(store.tags_of(third).expect("read").is_empty());
}

#[test]
fn a_rule_that_cannot_be_read_does_nothing_and_stops_no_other() {
    let store = Store::in_memory().expect("store");
    let id = put(&store, "u1", "FAC-( casa");
    let mut ruler = Ruler::default();
    let rules = vec![
        rule("broken", Mode::Regex, "FAC-("),
        rule("unknown", Mode::Unknown("regexp".to_owned()), "casa"),
        holds("casa", "casa"),
    ];
    ruler.tag(&store, id, rules, 200);
    assert_eq!(store.tags_of(id).expect("read"), ["casa"]);
}
