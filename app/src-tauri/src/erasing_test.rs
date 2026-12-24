use super::*;
use cp_core::item::{Format, Item, Payload, SYNTHETIC_TEXT};
use cp_store::{A_DAY, Store};

const NOW: i64 = 100 * A_DAY;

fn scratch() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("opened");
    (dir, store)
}

fn unlimited() -> Config {
    Config {
        keeps_days: None,
        images_quota_mb: None,
        ..Config::default()
    }
}

fn rule(app: Option<&str>, kind: Option<&str>, keep: &str) -> KeepRule {
    KeepRule {
        app: app.map(str::to_owned),
        kind: kind.map(str::to_owned),
        keep: keep.to_owned(),
    }
}

fn sized(byte: u8, size: usize) -> Item {
    Item {
        kind: Some(cp_core::Kind::Text),
        formats: vec![Format {
            id: SYNTHETIC_TEXT.into(),
            payload: Payload::Inline(vec![byte; size]),
        }],
    }
}

fn put(store: &Store, name: &str, at: i64, size: usize) -> i64 {
    store
        .insert_item(name, &sized(1, size), name, at)
        .expect("stored")
}

fn private(store: &Store, name: &str, at: i64, window: Option<&str>) -> i64 {
    store
        .insert_private(name, &sized(2, 100), name, at, window)
        .expect("stored")
}

fn only_open(window: &str) -> bool {
    window == "open"
}

fn filled() -> (tempfile::TempDir, Store) {
    let (dir, store) = scratch();
    for at in 0..30 {
        put(
            &store,
            &format!("big-{at}"),
            NOW - (40 - at) * A_DAY,
            60_000,
        );
    }
    private(&store, "shut", NOW - 10, Some("shut"));
    private(&store, "open", NOW - 10, Some("open"));
    private(&store, "half-day", NOW - A_DAY / 2 - 1, None);
    private(&store, "eight-days", NOW - 8 * A_DAY, None);
    let pinned = put(&store, "pinned", 1, 1_000);
    store.set_pinned(pinned, true, 1).expect("pinned");
    (dir, store)
}

fn agrees(store: &Store, would: Erasing, run: impl FnOnce()) {
    let before = store.usage().expect("usage");
    run();
    let after = store.usage().expect("usage");
    assert_eq!(
        (would.items, would.bytes),
        (before.items - after.items, before.bytes - after.bytes)
    );
}

fn announced(store: &Store, kept: &Config, proposal: Proposal) -> Erasing {
    weighed(store, kept, proposal, NOW, only_open).expect("weighed")
}

fn forgotten(store: &Store, ids: &[i64]) {
    let seen: Vec<_> = ids
        .iter()
        .filter_map(|id| store.seen_of(*id).expect("read"))
        .collect();
    store.forget_seen(&seen, NOW).expect("forgotten");
}

fn emptied(store: &Store, span: Span) {
    let loose = store.loose_in(span).expect("loose");
    store.clear_seen(&loose, NOW).expect("cleared");
}

fn saved(store: &Store, kept: &Config) {
    let span = kept.private_span();
    if span == PrivateFor::UntilClosed {
        let left = store.private_left(only_open).expect("left");
        forgotten(store, &left);
    }
    forgotten(
        store,
        &store.past_private(NOW, span.lasts_ms()).expect("expired"),
    );
    let policy = crate::settings::policy_of(kept);
    store.sweep(&policy, NOW).expect("swept");
}

#[test]
fn a_proposed_history_span_announces_what_saving_it_erases() {
    let (_dir, store) = filled();
    let would = announced(&store, &unlimited(), Proposal::Keeps("480h".into()));
    assert!(would.items > 2);
    assert!(would.extra > 0);
    let kept = Config {
        keeps_days: Some(20),
        ..unlimited()
    };
    agrees(&store, would, || saved(&store, &kept));
}

#[test]
fn a_proposed_quota_announces_what_saving_it_erases() {
    let (_dir, store) = filled();
    let would = announced(&store, &unlimited(), Proposal::ImagesQuotaMb(1));
    assert!(would.items > 2);
    assert!(would.extra > 0);
    let kept = Config {
        images_quota_mb: Some(1),
        ..unlimited()
    };
    agrees(&store, would, || saved(&store, &kept));
}

#[test]
fn a_proposed_private_span_announces_what_saving_it_erases() {
    for (span, private_gone) in [
        (PrivateFor::UntilClosed, 3),
        (PrivateFor::TwelveHours, 2),
        (PrivateFor::SevenDays, 1),
        (PrivateFor::LikeHistory, 0),
    ] {
        let (_dir, store) = filled();
        let would = announced(&store, &unlimited(), Proposal::PrivateFor(span));
        assert_eq!(would.items, private_gone, "{span:?}");
        let kept = Config {
            private_for: Some(span),
            ..unlimited()
        };
        agrees(&store, would, || saved(&store, &kept));
    }
}

#[test]
fn a_proposed_private_span_also_announces_what_days_and_quota_take() {
    for span in [
        PrivateFor::UntilClosed,
        PrivateFor::TwelveHours,
        PrivateFor::SevenDays,
        PrivateFor::LikeHistory,
    ] {
        let (_dir, store) = filled();
        let limited = Config {
            keeps_days: Some(20),
            images_quota_mb: Some(1),
            ..Config::default()
        };
        let would = announced(&store, &limited, Proposal::PrivateFor(span));
        assert!(would.items > would.extra, "{span:?}");
        let kept = Config {
            private_for: Some(span),
            ..limited
        };
        agrees(&store, would, || saved(&store, &kept));
    }
}

#[test]
fn proposed_rules_announce_what_saving_them_erases() {
    let (_dir, store) = filled();
    let rules = vec![rule(None, Some("text"), "480h")];
    let limited = Config {
        images_quota_mb: Some(1),
        private_for: Some(PrivateFor::UntilClosed),
        ..unlimited()
    };
    let would = announced(&store, &limited, Proposal::Rules(rules.clone()));
    assert!(would.items > 2);
    let kept = Config { rules, ..limited };
    agrees(&store, would, || saved(&store, &kept));
}

#[test]
fn lengthening_a_rule_over_a_full_quota_adds_nothing_beyond_what_was_going() {
    let (_dir, store) = filled();
    let kept = Config {
        images_quota_mb: Some(1),
        rules: vec![rule(None, Some("text"), "24h")],
        ..unlimited()
    };
    let longer = vec![rule(None, Some("text"), "2400h")];
    let would = announced(&store, &kept, Proposal::Rules(longer));
    assert!(would.items > 0);
    assert_eq!(would.extra, 0);
}

fn shielded() -> (tempfile::TempDir, Store, Config) {
    let (dir, store) = scratch();
    let old = NOW - 30 * A_DAY;
    let id = store
        .insert_text("ip", "10.0.0.1", old)
        .expect("an address");
    store.set_source(id, "ShareX", old).expect("a source");
    store.insert_text("words", "hello", old).expect("words");
    let kept = Config {
        keeps_days: Some(7),
        ..unlimited()
    };
    (dir, store, kept)
}

#[test]
fn taking_the_shield_off_an_old_item_is_told_as_beyond() {
    for (shield, after) in [
        (rule(None, Some("ip"), "forever"), Vec::new()),
        (
            rule(Some("sharex"), None, "forever"),
            vec![rule(Some("vivaldi"), None, "forever")],
        ),
        (
            rule(None, Some("ip"), "forever"),
            vec![rule(None, Some("email"), "forever")],
        ),
    ] {
        let (_dir, store, kept) = shielded();
        let kept = Config {
            rules: vec![shield],
            ..kept
        };
        let would = announced(&store, &kept, Proposal::Rules(after.clone()));
        assert_eq!((would.items, would.extra), (2, 1), "{after:?}");
    }
}

#[test]
fn moving_a_rule_to_another_kind_is_beyond_even_with_the_same_amount() {
    let (_dir, store) = scratch();
    store.insert_text("ip", "10.0.0.1", 1).expect("an address");
    store
        .insert_text("mail", "someone@example.test", 1)
        .expect("a mail");
    let kept = Config {
        rules: vec![rule(None, Some("ip"), "1h")],
        ..unlimited()
    };
    let moved = vec![rule(None, Some("email"), "1h")];
    let would = announced(&store, &kept, Proposal::Rules(moved));
    assert_eq!((would.items, would.extra), (1, 1));
}

#[test]
fn a_proposal_equal_to_what_is_saved_adds_nothing() {
    let rules = vec![rule(None, Some("text"), "240h")];
    let kept = Config {
        keeps_days: Some(20),
        images_quota_mb: Some(1),
        private_for: Some(PrivateFor::UntilClosed),
        rules: rules.clone(),
        ..Config::default()
    };
    for proposal in [
        Proposal::Keeps("480h".into()),
        Proposal::ImagesQuotaMb(1),
        Proposal::PrivateFor(PrivateFor::UntilClosed),
        Proposal::Rules(rules),
    ] {
        let (_dir, store) = filled();
        let would = announced(&store, &kept, proposal.clone());
        assert!(would.items > 0, "{proposal:?}");
        assert_eq!(would.extra, 0, "{proposal:?}");
    }
}

#[test]
fn zero_days_and_zero_megabytes_mean_no_limit() {
    let (_dir, store) = scratch();
    for at in 0..30 {
        put(&store, &format!("big-{at}"), 1 + at, 60_000);
    }
    let nothing = Erasing {
        items: 0,
        bytes: 0,
        extra: 0,
    };
    let kept = Config {
        keeps_days: Some(7),
        ..unlimited()
    };
    assert_eq!(
        announced(&store, &kept, Proposal::Keeps("forever".into())),
        nothing
    );
    let kept = Config {
        images_quota_mb: Some(1),
        ..unlimited()
    };
    assert_eq!(
        announced(&store, &kept, Proposal::ImagesQuotaMb(0)),
        nothing
    );
}

#[test]
fn a_proposed_span_announces_what_emptying_it_erases() {
    for (span, age) in [
        ("hour", Some(A_DAY / 24)),
        ("week", Some(7 * A_DAY)),
        ("month", Some(30 * A_DAY)),
        ("all", None),
    ] {
        let (_dir, store) = filled();
        let would = announced(&store, &unlimited(), Proposal::Span(span.into()));
        assert!(would.items > 0, "{span}");
        assert_eq!(would.extra, would.items, "{span}");
        agrees(&store, would, || {
            emptied(&store, age.map_or(Span::All, |age| Span::Since(NOW - age)));
        });
    }
}

#[test]
fn a_proposed_kind_announces_what_emptying_it_erases() {
    let (_dir, store) = filled();
    store
        .insert_text("ip", "10.0.0.1", NOW)
        .expect("an address");
    store.insert_text("words", "hello", NOW).expect("words");
    let would = announced(&store, &unlimited(), Proposal::Kind("ip".into()));
    assert_eq!((would.items, would.extra), (1, 1));
    agrees(&store, would, || {
        emptied(&store, Span::Kind(cp_core::Kind::Ip));
    });
}

#[test]
fn an_unknown_span_or_kind_is_an_error() {
    let (_dir, store) = scratch();
    for proposal in [
        Proposal::Span("year".into()),
        Proposal::Span("empty".into()),
        Proposal::Span("kind text".into()),
        Proposal::Span(String::new()),
        Proposal::Kind("nonsense".into()),
        Proposal::Kind(String::new()),
    ] {
        let said = weighed(&store, &unlimited(), proposal.clone(), NOW, only_open);
        assert!(said.is_err(), "{proposal:?}");
    }
}

#[test]
fn every_proposal_is_read_from_the_shape_the_window_sends() {
    for (said, meant) in [
        (r#"{"keeps":"168h"}"#, Proposal::Keeps("168h".into())),
        (r#"{"images-quota-mb":500}"#, Proposal::ImagesQuotaMb(500)),
        (
            r#"{"private-for":"until-closed"}"#,
            Proposal::PrivateFor(PrivateFor::UntilClosed),
        ),
        (
            r#"{"rules":[{"kind":"ip","keep":"1h"}]}"#,
            Proposal::Rules(vec![rule(None, Some("ip"), "1h")]),
        ),
        (r#"{"span":"hour"}"#, Proposal::Span("hour".into())),
        (r#"{"kind":"ip"}"#, Proposal::Kind("ip".into())),
    ] {
        let read: Proposal = serde_json::from_str(said).expect(said);
        assert_eq!(read, meant);
    }
}

#[test]
fn a_proposed_time_of_hours_restart_or_forever_announces_what_saving_it_erases() {
    for (said, lasts) in [
        ("36h", Lasts::Hours(36)),
        ("restart", Lasts::Restart),
        ("forever", Lasts::Forever),
    ] {
        let (_dir, store) = filled();
        let would = announced(&store, &unlimited(), Proposal::Keeps(said.into()));
        let anyway = announced(&store, &unlimited(), Proposal::Keeps("forever".into()));
        assert_eq!(
            anyway.items, 2,
            "the two private ones already past their time"
        );
        assert_eq!(would.items, anyway.items + would.extra, "{said}");
        let kept = unlimited().lasting(lasts);
        agrees(&store, would, || saved(&store, &kept));
    }
}

#[test]
fn a_time_the_history_cannot_have_is_refused() {
    let (_dir, store) = filled();
    for said in ["skip", "history", "", "x", "0h"] {
        let proposal = Proposal::Keeps(said.into());
        let would = weighed(&store, &unlimited(), proposal, NOW, only_open);
        assert!(would.is_err(), "{said}");
    }
    assert_eq!(store.count().expect("counted"), 35);
}

#[test]
fn going_from_restart_to_a_month_announces_nothing_beyond_what_was_going() {
    let (_dir, store) = filled();
    let kept = unlimited().lasting(Lasts::Restart);
    let would = announced(&store, &kept, Proposal::Keeps("720h".into()));
    assert!(would.items > 0);
    if crate::settings::policy_of(&kept).booted_at.is_some() {
        assert_eq!(would.extra, 0);
    }
}
