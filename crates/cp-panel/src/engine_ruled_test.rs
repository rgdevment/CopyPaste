use super::*;
use cp_config::tag_rules::{Mode, TagRule};
use cp_core::item::{Format, Payload, SYNTHETIC_TEXT};

fn text(what: &str) -> Item {
    Item {
        kind: Some(Kind::Text),
        formats: vec![Format {
            id: SYNTHETIC_TEXT.into(),
            payload: Payload::Inline(what.as_bytes().to_vec()),
        }],
    }
}

fn casa() -> Vec<TagRule> {
    vec![TagRule {
        tag: "casa".to_owned(),
        how: Mode::Contains,
        text: "casa".to_owned(),
    }]
}

#[test]
fn a_copy_taken_off_its_tag_keeps_it_off_until_it_is_deleted_and_copied_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("opened");
    let mut ruler = crate::ruled::Ruler::default();
    let mut copy = |at: i64| {
        let kept = keep(&store, &text("mi casa"), at, None, None).expect("stored");
        ruler.tag(&store, kept.id, casa(), at);
        kept
    };
    let first = copy(1_000);
    assert_eq!(store.tags_of(first.id).expect("read"), ["casa"]);
    store.drop_tag(first.id, "casa", 2_000).expect("dropped");
    let repeated = copy(3_000);
    assert!(!repeated.new);
    assert!(store.tags_of(repeated.id).expect("read").is_empty());
    store.mark_deleted(first.id, 4_000).expect("deleted");
    let again = copy(5_000);
    assert!(again.new);
    assert_eq!(store.tags_of(again.id).expect("read"), ["casa"]);
}
