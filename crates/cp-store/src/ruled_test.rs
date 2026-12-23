use super::*;
use crate::Filter;
use crate::regroup::Narrowed;
use crate::store::Policy;
use cp_core::item::{Format, Item, Payload, SYNTHETIC_TEXT};
use cp_core::kind::Kind;
use cp_core::matching::How;

fn rule(tag: &str, how: How, text: &str) -> TagRule {
    TagRule {
        tag: tag.to_owned(),
        matcher: Matcher::read(how, text).expect("read"),
    }
}

fn holds(tag: &str, text: &str) -> TagRule {
    rule(tag, How::Contains, text)
}

fn item(text: &str) -> Item {
    Item {
        kind: Some(Kind::Text),
        formats: vec![Format {
            id: SYNTHETIC_TEXT.into(),
            payload: Payload::Inline(text.as_bytes().to_vec()),
        }],
    }
}

fn put(store: &Store, uuid: &str, text: &str, at: i64) -> i64 {
    store
        .insert_item(uuid, &item(text), text, at)
        .expect("stored")
}

fn one(text: &str) -> (Store, i64) {
    let store = Store::in_memory().expect("store");
    let id = put(&store, "uuid-1", text, 100);
    (store, id)
}

fn tags(store: &Store, id: i64) -> Vec<String> {
    store.tags_of(id).expect("read")
}

fn vetoes(store: &Store) -> i64 {
    store
        .raw()
        .query_row(
            "SELECT COUNT(*) FROM item_meta WHERE key LIKE 'untag:%'",
            [],
            |row| row.get(0),
        )
        .expect("counted")
}

fn refused(store: &Store, id: i64, rule: &TagRule) {
    assert_eq!(
        store
            .tag_by_rules(id, std::slice::from_ref(rule), 900)
            .expect("ruled"),
        0
    );
    assert_eq!(store.tag_kept(rule, 900).expect("kept"), 0);
    assert!(tags(store, id).is_empty());
}

fn modified_at(store: &Store, id: i64) -> i64 {
    store
        .list(&Filter::default(), 100, None)
        .expect("listed")
        .rows
        .into_iter()
        .find(|row| row.id == id)
        .expect("there")
        .modified_at
}

#[test]
fn a_new_item_gets_the_tag_of_every_rule_it_fits() {
    let (store, id) = one("factura de casa");
    let rules = [
        holds("facturas", "FACTURA"),
        holds("casa", "casa"),
        holds("work", "oficina"),
    ];
    assert_eq!(store.tag_by_rules(id, &rules, 500).expect("ruled"), 2);
    assert_eq!(tags(&store, id), ["casa", "facturas"]);
    assert_eq!(store.tag_by_rules(id, &rules, 600).expect("again"), 0);
}

#[test]
fn no_rules_or_nothing_there_tags_nothing() {
    let (store, id) = one("casa");
    assert_eq!(store.tag_by_rules(id, &[], 500).expect("none"), 0);
    let rules = [holds("casa", "casa")];
    assert_eq!(store.tag_by_rules(9_999, &rules, 500).expect("nobody"), 0);
    store.mark_deleted(id, 300).expect("deleted");
    assert_eq!(store.tag_by_rules(id, &rules, 500).expect("gone"), 0);
}

#[test]
fn a_rule_writes_the_tag_the_way_it_was_already_written() {
    let (store, first) = one("first");
    let second = put(&store, "uuid-2", "casa", 200);
    let third = put(&store, "uuid-3", "casa azul", 300);
    store.add_tag(first, "Casa", 400).expect("tagged");
    let rules = [holds("CASA", "casa")];
    store.tag_by_rules(second, &rules, 500).expect("ruled");
    store.tag_kept(&rules[0], 600).expect("kept");
    assert_eq!(tags(&store, second), ["Casa"]);
    assert_eq!(tags(&store, third), ["Casa"]);
}

#[test]
fn a_tag_taken_off_is_not_put_back_by_a_rule() {
    let (store, id) = one("casa");
    let rule = holds("Árbol", "casa");
    store.add_tag(id, "arbol", 400).expect("tagged");
    assert!(store.drop_tag(id, "#ARBOL", 500).expect("dropped"));
    refused(&store, id, &rule);
}

#[test]
fn the_veto_is_seen_by_nobody_who_asks_for_tags() {
    let (store, id) = one("casa");
    store.add_tag(id, "casa", 400).expect("tagged");
    store.drop_tag(id, "casa", 500).expect("dropped");
    assert_eq!(vetoes(&store), 1);
    assert!(tags(&store, id).is_empty());
    assert!(store.known_tags().expect("known").is_empty());
    assert!(
        store
            .tag_counts(&Filter::default())
            .expect("counts")
            .is_empty()
    );
}

#[test]
fn putting_the_tag_back_by_hand_lifts_the_veto() {
    let (store, id) = one("casa");
    store.add_tag(id, "casa", 400).expect("tagged");
    store.drop_tag(id, "casa", 500).expect("dropped");
    assert!(store.add_tag(id, "CASA", 600).expect("tagged"));
    assert_eq!(vetoes(&store), 0);
    assert_eq!(tags(&store, id).len(), 1);
}

#[test]
fn forgetting_a_tag_lifts_its_vetoes_and_no_others() {
    let (store, first) = one("casa");
    let second = put(&store, "uuid-2", "casa azul", 200);
    for id in [first, second] {
        for tag in ["Árbol", "work"] {
            store.add_tag(id, tag, 400).expect("tagged");
            store.drop_tag(id, tag, 500).expect("dropped");
        }
    }
    assert_eq!(store.forget_untagged("#ARBOL").expect("forgotten"), 2);
    assert_eq!(vetoes(&store), 2);
    let rules = [holds("arbol", "casa"), holds("work", "casa")];
    assert_eq!(store.tag_by_rules(first, &rules, 600).expect("ruled"), 1);
    assert_eq!(tags(&store, first), ["arbol"]);
}

#[test]
fn the_veto_is_still_there_after_the_history_is_opened_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("history.db");
    let store = Store::open(&path).expect("opened");
    let id = put(&store, "uuid-1", "casa", 100);
    store.add_tag(id, "casa", 400).expect("tagged");
    store.drop_tag(id, "casa", 500).expect("dropped");
    drop(store);
    refused(
        &Store::open(&path).expect("again"),
        id,
        &holds("casa", "casa"),
    );
}

#[test]
fn the_veto_crosses_a_backup_into_another_history() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, id) = one("casa");
    store.add_tag(id, "casa", 400).expect("tagged");
    store.drop_tag(id, "casa", 500).expect("dropped");
    let backup = dir.path().join("mine.cpbackup");
    crate::backup::write(&store, &backup, 1_000).expect("written");
    let landed = Store::open(&dir.path().join("history.db")).expect("opened");
    crate::backup::bring(&backup, &landed, 2_000, &|_| {}).expect("brought");
    let there = landed
        .find_kept(&item("casa"))
        .expect("looked")
        .expect("came");
    refused(&landed, there.id, &holds("casa", "casa"));
}

#[test]
fn a_veto_in_a_backup_takes_no_tag_from_what_is_already_here() {
    let dir = tempfile::tempdir().expect("a folder");
    let (old, id) = one("casa");
    old.add_tag(id, "Árbol", 400).expect("tagged");
    old.drop_tag(id, "Árbol", 500).expect("dropped");
    let backup = dir.path().join("mine.cpbackup");
    crate::backup::write(&old, &backup, 1_000).expect("written");
    let (here, mine) = one("casa");
    here.add_tag(mine, "arbol", 600).expect("tagged");
    crate::backup::bring(&backup, &here, 2_000, &|_| {}).expect("brought");
    assert_eq!(tags(&here, mine), ["arbol"]);
    assert_eq!(vetoes(&here), 0);
}

#[test]
fn a_tag_in_a_backup_does_not_return_to_what_it_was_taken_from() {
    let dir = tempfile::tempdir().expect("a folder");
    let (old, id) = one("casa");
    old.add_tag(id, "ARBOL", 400).expect("tagged");
    let backup = dir.path().join("mine.cpbackup");
    crate::backup::write(&old, &backup, 1_000).expect("written");
    let (here, mine) = one("casa");
    here.add_tag(mine, "Árbol", 500).expect("tagged");
    here.drop_tag(mine, "#arbol", 600).expect("dropped");
    crate::backup::bring(&backup, &here, 2_000, &|_| {}).expect("brought");
    assert!(tags(&here, mine).is_empty());
    assert_eq!(vetoes(&here), 1);
}

#[test]
fn editing_the_text_keeps_the_veto() {
    let (store, id) = one("casa");
    store.add_tag(id, "casa", 400).expect("tagged");
    store.drop_tag(id, "casa", 500).expect("dropped");
    store.update_text(id, "casa nueva", 600).expect("edited");
    refused(&store, id, &holds("casa", "casa"));
}

#[test]
fn narrowing_a_group_of_files_keeps_the_veto() {
    let (store, id) = one("casa\ncosa");
    store.add_tag(id, "casa", 400).expect("tagged");
    store.drop_tag(id, "casa", 500).expect("dropped");
    store
        .narrow_files(
            id,
            &Narrowed {
                item: &item("casa"),
                preview: "casa",
                files: 1,
                first_gone: true,
                jobs: &[],
            },
            600,
        )
        .expect("narrowed");
    refused(&store, id, &holds("casa", "casa"));
}

#[test]
fn what_was_deleted_and_copied_again_is_new_and_gets_the_tag() {
    let (store, id) = one("casa");
    store.add_tag(id, "casa", 400).expect("tagged");
    store.drop_tag(id, "casa", 500).expect("dropped");
    store.mark_deleted(id, 600).expect("deleted");
    assert!(store.find_kept(&item("casa")).expect("looked").is_none());
    let again = put(&store, "uuid-2", "casa", 700);
    let rules = [holds("casa", "casa")];
    assert_eq!(store.tag_by_rules(again, &rules, 800).expect("ruled"), 1);
}

#[test]
fn tagging_what_is_kept_changes_neither_when_it_was_modified_nor_the_deleted() {
    let (store, live) = one("casa");
    let gone = put(&store, "uuid-2", "casa vieja", 200);
    put(&store, "uuid-3", "oficina", 300);
    store.mark_deleted(gone, 400).expect("deleted");
    let before = modified_at(&store, live);
    let rule = holds("casa", "casa");
    assert_eq!(store.tag_kept(&rule, 9_000).expect("kept"), 1);
    assert_eq!(modified_at(&store, live), before);
    assert_eq!(store.changed_since(8_000).expect("changed"), ["uuid-1"]);
    assert!(tags(&store, gone).is_empty());
    assert_eq!(store.tag_kept(&rule, 9_500).expect("again"), 0);
    assert!(store.changed_since(9_200).expect("changed").is_empty());
}

#[test]
fn tagging_what_is_kept_reaches_past_one_batch() {
    let store = Store::in_memory().expect("store");
    let total = AT_A_TIME * 2 + 7;
    for at in 0..total {
        put(&store, &format!("u{at}"), &format!("casa {at}"), at as i64);
    }
    let rule = holds("casa", "casa");
    assert_eq!(store.tag_kept(&rule, 9_000).expect("kept"), total);
    assert_eq!(store.known_tags().expect("known")[0].count, total as i64);
    assert_eq!(store.tag_kept(&rule, 9_500).expect("again"), 0);
}

#[test]
fn what_would_match_is_what_gets_tagged() {
    for wanted in [
        holds("t", "factura"),
        rule("t", How::Regex, "Factura"),
        rule("t", How::Regex, "a*"),
    ] {
        let store = Store::in_memory().expect("store");
        for (at, text) in ["Factura 1", "factúra 2", "FACTURA 3", "otra", ""]
            .into_iter()
            .enumerate()
        {
            put(&store, &format!("u{at}"), text, at as i64);
        }
        let gone = put(&store, "gone", "Factura vieja", 50);
        store.mark_deleted(gone, 60).expect("deleted");
        let found = store
            .would_match(&wanted.matcher, || true)
            .expect("counted")
            .expect("still asked");
        assert_eq!(found.of, 4);
        assert!(found.items > 0);
        assert_eq!(
            store.tag_kept(&wanted, 900).expect("kept") as i64,
            found.items
        );
    }
}

#[test]
fn an_empty_history_matches_nothing_of_nothing() {
    let store = Store::in_memory().expect("store");
    let found = store
        .would_match(&holds("t", "a").matcher, || true)
        .expect("counted")
        .expect("still asked");
    assert_eq!(found, Matched::default());
}

#[test]
fn a_tag_changes_nothing_of_what_a_sweep_takes() {
    let swept = |tagged: bool| {
        let store = Store::in_memory().expect("store");
        let now = 100 * 86_400_000;
        put(&store, "old", "casa vieja", 1);
        put(&store, "new", "casa nueva", now);
        if tagged {
            assert_eq!(
                store.tag_kept(&holds("casa", "casa"), now).expect("kept"),
                2
            );
        }
        let swept = store
            .sweep(&Policy::keeping(Some(30), None), now)
            .expect("swept");
        (swept, store.count().expect("counted"))
    };
    let with = swept(true);
    assert_eq!(with, swept(false));
    assert_eq!(with.1, 1);
}

#[test]
fn a_private_copy_is_tagged_stays_private_and_still_runs_out() {
    let store = Store::in_memory().expect("store");
    let ruled = store
        .insert_private("p1", &item("casa uno"), "casa uno", 100, None)
        .expect("stored");
    let by_hand = store
        .insert_private("p2", &item("otra"), "otra", 100, None)
        .expect("stored");
    let kept = store
        .insert_private("p3", &item("casa tres"), "casa tres", 100, None)
        .expect("stored");
    let rule = holds("casa", "casa");
    assert_eq!(
        store
            .tag_by_rules(ruled, std::slice::from_ref(&rule), 200)
            .expect("ruled"),
        1
    );
    assert_eq!(store.tag_kept(&rule, 300).expect("kept"), 1);
    assert!(store.add_tag(by_hand, "casa", 400).expect("tagged"));
    for id in [ruled, by_hand, kept] {
        assert!(store.is_private(id).expect("read"), "{id}");
    }
    let later = 100 + crate::store::PRIVATE_FOR;
    let past: Vec<_> = store
        .past_private(later, Some(crate::store::PRIVATE_FOR))
        .expect("looked")
        .into_iter()
        .filter_map(|id| store.seen_of(id).expect("read"))
        .collect();
    assert_eq!(store.forget_seen(&past, later).expect("expired"), 3);
}

#[test]
fn a_count_nobody_asks_for_any_more_stops_at_once() {
    let store = Store::in_memory().expect("store");
    for at in 0..5 {
        store
            .insert_text(&format!("u{at}"), "casa", at)
            .expect("stored");
    }
    let looked = std::cell::Cell::new(0);
    let found = store
        .would_match(&holds("t", "casa").matcher, || {
            looked.set(looked.get() + 1);
            looked.get() < 3
        })
        .expect("counted");
    assert_eq!(found, None);
    assert_eq!(looked.get(), 3);
}
