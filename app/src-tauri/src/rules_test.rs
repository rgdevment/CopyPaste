use super::*;

fn rule(app: Option<&str>, kind: Option<&str>, keep: &str) -> KeepRule {
    KeepRule {
        app: app.map(str::to_owned),
        kind: kind.map(str::to_owned),
        keep: keep.to_owned(),
    }
}

const HOUR: i64 = cp_core::keeping::AN_HOUR_MS;

#[test]
fn a_proposed_rule_is_weighed_against_the_history_without_touching_it() {
    let store = cp_store::Store::in_memory().expect("schema");
    let old = store.insert_text("uuid-old", "old", 1).expect("old");
    store.insert_text("uuid-new", "new", 5 * HOUR).expect("new");
    store.set_source(old, "ShareX", 1).expect("source");
    let kept = cp_config::Config::default();
    let taken = taking(
        &store,
        &kept,
        vec![rule(Some("sharex"), None, "1h")],
        6 * HOUR,
    )
    .expect("weighed");
    assert_eq!(taken.items, 1);
    assert_eq!(store.count().expect("counted"), 2);
}

#[test]
fn a_kind_left_unsaved_still_proposes_what_its_span_would_take() {
    let store = cp_store::Store::in_memory().expect("schema");
    store.insert_text("uuid-old", "old", 1).expect("old");
    let kept = cp_config::Config {
        skipped_kinds: vec!["text".into()],
        ..cp_config::Config::default()
    };
    let taken = taking(
        &store,
        &kept,
        vec![rule(None, Some("text"), "1h")],
        6 * HOUR,
    )
    .expect("weighed");
    assert_eq!(taken.items, 1);
}

#[test]
fn a_kind_left_unsaved_kept_forever_takes_nothing_from_a_history_of_thirty_days() {
    let store = cp_store::Store::in_memory().expect("schema");
    store.insert_text("uuid-old", "old", 1).expect("old");
    let kept = cp_config::Config {
        skipped_kinds: vec!["text".into()],
        keeps_days: Some(30),
        ..cp_config::Config::default()
    };
    let taken = taking(
        &store,
        &kept,
        vec![rule(None, Some("text"), "forever")],
        10 * 24 * HOUR,
    )
    .expect("weighed");
    assert_eq!(taken, Taking { items: 0, bytes: 0 });
}

#[test]
fn without_rules_what_is_weighed_is_the_history_span_alone() {
    let store = cp_store::Store::in_memory().expect("schema");
    store.insert_text("uuid-old", "old", 1).expect("old");
    let forever = cp_config::Config {
        keeps_days: None,
        ..cp_config::Config::default()
    };
    assert_eq!(
        taking(&store, &forever, Vec::new(), 400 * 24 * HOUR)
            .expect("weighed")
            .items,
        0
    );
    let a_week = cp_config::Config {
        keeps_days: Some(7),
        ..cp_config::Config::default()
    };
    assert_eq!(
        taking(&store, &a_week, Vec::new(), 400 * 24 * HOUR)
            .expect("weighed")
            .items,
        1
    );
}

#[test]
fn a_history_over_its_quota_announces_nothing_for_a_rule_that_lets_nothing_go() {
    let store = cp_store::Store::in_memory().expect("schema");
    for at in 1..=20 {
        let item = cp_core::item::Item {
            kind: Some(cp_core::Kind::Text),
            formats: vec![cp_core::item::Format {
                id: cp_core::item::SYNTHETIC_TEXT.into(),
                payload: cp_core::item::Payload::Inline(vec![1; 60_000]),
            }],
        };
        store
            .insert_item(&format!("uuid-{at}"), &item, "big", at)
            .expect("stored");
    }
    let kept = cp_config::Config {
        keeps_days: None,
        images_quota_mb: Some(1),
        ..cp_config::Config::default()
    };
    assert!(store.usage().expect("usage").bytes > 1024 * 1024);
    let taken = taking(
        &store,
        &kept,
        vec![rule(None, Some("image"), "forever")],
        6 * HOUR,
    )
    .expect("weighed");
    assert_eq!(taken, Taking { items: 0, bytes: 0 });
}
