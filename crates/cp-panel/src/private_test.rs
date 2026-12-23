use super::*;
use cp_core::item::{Format, Item, Payload, SYNTHETIC_TEXT};
use cp_core::kind::Kind;

const HOUR: i64 = 60 * 60 * 1_000;

fn text(what: &str) -> Item {
    Item {
        kind: Some(Kind::Text),
        formats: vec![Format {
            id: SYNTHETIC_TEXT.into(),
            payload: Payload::Inline(what.as_bytes().to_vec()),
        }],
    }
}

fn somewhere() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("opened");
    (dir, store)
}

fn private(store: &Store, name: &str, at: i64, window: Option<&str>) -> i64 {
    store
        .insert_private(name, &text(name), name, at, window)
        .expect("stored")
}

fn there(store: &Store, id: i64) -> bool {
    store.item(id).expect("read").is_some()
}

fn only_open(open: &'static str) -> impl Fn(&str) -> bool {
    move |window| window == open
}

#[test]
fn the_span_is_twelve_hours_until_one_is_held() {
    assert_eq!(held(), PrivateFor::TwelveHours);
    hold(PrivateFor::SevenDays);
    assert_eq!(held(), PrivateFor::SevenDays);
    hold(PrivateFor::TwelveHours);
}

#[test]
fn a_config_without_a_choice_means_twelve_hours() {
    assert_eq!(chosen(None), PrivateFor::TwelveHours);
    assert_eq!(
        chosen(Some(&cp_config::Config::default())),
        PrivateFor::TwelveHours
    );
    let asked = cp_config::Config {
        private_for: Some(PrivateFor::LikeHistory),
        ..cp_config::Config::default()
    };
    assert_eq!(chosen(Some(&asked)), PrivateFor::LikeHistory);
}

#[test]
fn closed_names_the_items_whose_window_is_no_longer_open() {
    let (_dir, store) = somewhere();
    let open = private(&store, "open", 1_000, Some("1:1:1"));
    let shut = private(&store, "shut", 1_000, Some("2:2:2"));
    private(&store, "untied", 1_000, None);
    let found = closed(&store, only_open("1:1:1"));
    assert_eq!(found, vec![shut]);
    assert!(there(&store, open));
}

#[test]
fn until_closed_lets_go_of_what_came_from_a_closed_window_and_keeps_the_rest() {
    let (_dir, store) = somewhere();
    let now = 5 * HOUR;
    let open = private(&store, "open", now - HOUR, Some("1:1:1"));
    let shut = private(&store, "shut", now - HOUR, Some("2:2:2"));
    let untied = private(&store, "untied", now - HOUR, None);
    let gone = forget(&store, now, PrivateFor::UntilClosed, only_open("1:1:1"));
    assert_eq!(gone, 1);
    assert!(there(&store, open));
    assert!(!there(&store, shut));
    assert!(there(&store, untied));
}

#[test]
fn until_closed_still_takes_what_is_older_than_twelve_hours_even_from_an_open_window() {
    let (_dir, store) = somewhere();
    let now = 20 * HOUR;
    let old = private(&store, "old", 0, Some("1:1:1"));
    let old_untied = private(&store, "older", 0, None);
    let young = private(&store, "young", now - HOUR, Some("1:1:1"));
    let gone = forget(&store, now, PrivateFor::UntilClosed, only_open("1:1:1"));
    assert_eq!(gone, 2);
    assert!(!there(&store, old));
    assert!(!there(&store, old_untied));
    assert!(there(&store, young));
}

#[test]
fn twelve_hours_and_seven_days_ignore_which_windows_are_open() {
    for span in [PrivateFor::TwelveHours, PrivateFor::SevenDays] {
        let (_dir, store) = somewhere();
        let now = 5 * HOUR;
        let shut = private(&store, "shut", now - HOUR, Some("2:2:2"));
        let gone = forget(&store, now, span, |_| false);
        assert_eq!(gone, 0, "{span:?}");
        assert!(there(&store, shut), "{span:?}");
    }
}

#[test]
fn twelve_hours_takes_a_day_old_item_and_seven_days_keeps_it() {
    let (_dir, store) = somewhere();
    let now = 30 * HOUR;
    let old = private(&store, "day-old", 4 * HOUR, None);
    assert_eq!(forget(&store, now, PrivateFor::SevenDays, |_| true), 0);
    assert!(there(&store, old));
    assert_eq!(forget(&store, now, PrivateFor::TwelveHours, |_| true), 1);
    assert!(!there(&store, old));
}

#[test]
fn like_history_deletes_nothing_by_age_or_by_window() {
    let (_dir, store) = somewhere();
    let now = 1_000 * HOUR;
    let old = private(&store, "old", 0, Some("2:2:2"));
    let tied = private(&store, "tied", now - HOUR, Some("3:3:3"));
    assert_eq!(forget(&store, now, PrivateFor::LikeHistory, |_| false), 0);
    assert!(there(&store, old));
    assert!(there(&store, tied));
}

#[test]
fn like_history_still_drops_a_mark_from_the_far_future() {
    let (_dir, store) = somewhere();
    let now = 10 * HOUR;
    let odd = private(&store, "odd", now + HOUR, None);
    assert_eq!(forget(&store, now, PrivateFor::LikeHistory, |_| true), 1);
    assert!(!there(&store, odd));
}

#[test]
fn what_was_pinned_out_of_privacy_survives_every_span() {
    let (_dir, store) = somewhere();
    let now = 1_000 * HOUR;
    let id = private(&store, "keep me", 0, Some("2:2:2"));
    store.set_pinned(id, true, now).expect("pinned");
    for span in [
        PrivateFor::UntilClosed,
        PrivateFor::TwelveHours,
        PrivateFor::SevenDays,
        PrivateFor::LikeHistory,
    ] {
        assert_eq!(forget(&store, now, span, |_| false), 0, "{span:?}");
    }
    assert!(there(&store, id));
}

#[test]
fn what_is_looked_up_beforehand_is_what_forgetting_takes_for_every_span() {
    let now = 1_000 * HOUR;
    for (span, gone) in [
        (PrivateFor::UntilClosed, 5),
        (PrivateFor::TwelveHours, 4),
        (PrivateFor::SevenDays, 3),
        (PrivateFor::LikeHistory, 1),
    ] {
        let (_dir, store) = somewhere();
        let all = [
            private(&store, "open", now - HOUR, Some("1:1:1")),
            private(&store, "shut", now - HOUR, Some("2:2:2")),
            private(&store, "shut-and-old", 0, Some("2:2:2")),
            private(&store, "untied-and-old", 0, None),
            private(&store, "a-day", now - 24 * HOUR, Some("1:1:1")),
            private(&store, "future", now + HOUR, None),
        ];
        let pinned = private(&store, "pinned", 0, Some("2:2:2"));
        store.set_pinned(pinned, true, now).expect("pinned");
        let mut looked = store.past_private(now, span.lasts_ms()).expect("looked");
        if span == PrivateFor::UntilClosed {
            looked.extend(store.private_left(only_open("1:1:1")).expect("left"));
        }
        looked.sort_unstable();
        looked.dedup();
        assert_eq!(looked.len(), gone, "{span:?}");
        let took = forget(&store, now, span, only_open("1:1:1"));
        assert_eq!(took, looked.len(), "{span:?}");
        for id in all {
            assert_eq!(there(&store, id), !looked.contains(&id), "{span:?} {id}");
        }
        assert!(there(&store, pinned), "{span:?}");
    }
}

#[test]
fn what_is_past_is_named_as_it_was_seen_and_nothing_is_deleted() {
    let (_dir, store) = somewhere();
    let now = 20 * HOUR;
    let old = private(&store, "old", 0, None);
    private(&store, "young", now - HOUR, None);

    let found = past(&store, now, PrivateFor::TwelveHours, |_| true);

    assert_eq!(found, [store.seen_of(old).expect("read").expect("there")]);
    assert!(there(&store, old));
}
