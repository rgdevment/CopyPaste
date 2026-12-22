use super::*;
use crate::{A_DAY, Filter, PRIVATE_FOR};
use cp_core::emptying::{EMPTY, HOUR, MONTH, WEEK, span_of};
use cp_core::item::{Format, Item, Payload};
use cp_core::keeping::{AN_HOUR_MS, Lasts, Rule};

const NOW: i64 = 100 * A_DAY;
const SEVEN_DAYS: i64 = 7 * A_DAY;

fn on_disk() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("opened");
    (dir, store)
}

fn settle_blobs(dir: &std::path::Path) {
    for path in crate::blobs::files_under(&dir.join("blobs")) {
        std::fs::File::options()
            .write(true)
            .open(&path)
            .expect("opened")
            .set_modified(std::time::UNIX_EPOCH)
            .expect("aged");
    }
}

fn of_formats(kind: Kind, payloads: Vec<Payload>) -> Item {
    Item {
        kind: Some(kind),
        formats: payloads
            .into_iter()
            .enumerate()
            .map(|(at, payload)| Format {
                id: format!("public.format-{at}"),
                payload,
            })
            .collect(),
    }
}

fn blob(byte: u8, size: usize) -> Item {
    of_formats(Kind::Image, vec![Payload::Blob(vec![byte; size])])
}

fn inline(byte: u8, size: usize) -> Item {
    of_formats(Kind::Text, vec![Payload::Inline(vec![byte; size])])
}

fn put(store: &Store, name: &str, item: &Item, at: i64) -> i64 {
    store.insert_item(name, item, name, at).expect("stored")
}

fn private(store: &Store, name: &str, at: i64, window: Option<&str>) -> i64 {
    store
        .insert_private(name, &inline(1, 10), name, at, window)
        .expect("stored")
}

fn alive(store: &Store) -> Vec<i64> {
    let mut ids: Vec<i64> = store
        .list(&Filter::default(), 1_000, None)
        .expect("listed")
        .rows
        .iter()
        .map(|one| one.id)
        .collect();
    ids.sort_unstable();
    ids
}

fn by_age(keep_for: i64) -> Policy {
    Policy {
        keep_for: Some(keep_for),
        ..Policy::default()
    }
}

fn by_room(bytes: i64) -> Policy {
    Policy {
        bytes_at_most: Some(bytes),
        ..Policy::default()
    }
}

fn agrees(store: &Store, would: Usage, run: impl FnOnce() -> usize, case: &str) -> Usage {
    let before = store.usage().expect("usage");
    let removed = run();
    let after = store.usage().expect("usage");
    assert_eq!(
        (would.items, would.bytes),
        (before.items - after.items, before.bytes - after.bytes),
        "announced against erased: {case}"
    );
    assert_eq!(
        usize::try_from(would.items).expect("a count"),
        removed,
        "announced against reported: {case}"
    );
    would
}

fn swept(store: &Store, policy: &Policy, now: i64, case: &str) -> Usage {
    let would = store.would_sweep(policy, Vec::new(), now).expect("weighed");
    agrees(
        store,
        would,
        || {
            let done = store.sweep(policy, now).expect("swept");
            done.expired + done.over_bytes
        },
        case,
    )
}

fn going(store: &Store, lasts: Option<i64>, left: &[i64], now: i64) -> Vec<i64> {
    let mut going = store.past_private(now, lasts).expect("looked");
    going.extend(left);
    going
}

fn saved(store: &Store, policy: &Policy, lasts: Option<i64>, left: &[i64], now: i64) -> usize {
    let forgotten = store.forget_private(left, now).expect("forgotten");
    let expired = store.expire_private(now, lasts).expect("expired");
    let done = store.sweep(policy, now).expect("swept");
    forgotten + expired + done.expired + done.over_bytes
}

fn swept_with_private(
    store: &Store,
    policy: &Policy,
    lasts: Option<i64>,
    left: &[i64],
    now: i64,
    case: &str,
) -> Usage {
    let would = store
        .would_sweep(policy, going(store, lasts, left, now), now)
        .expect("weighed");
    agrees(
        store,
        would,
        || saved(store, policy, lasts, left, now),
        case,
    )
}

fn cleared(store: &Store, span: Span, now: i64) -> Usage {
    let would = store.would_clear(span).expect("weighed");
    agrees(
        store,
        would,
        || match span {
            Span::All => store.clear_all_unpinned(now).expect("cleared"),
            Span::Since(cutoff) => store.clear_since(cutoff, now).expect("cleared"),
            Span::Kind(kind) => store.clear_kind(kind, now).expect("cleared"),
        },
        &format!("{span:?}"),
    )
}

fn taking(items: i64, bytes: i64) -> Usage {
    Usage { items, bytes }
}

#[test]
fn a_history_span_alone_is_announced_as_it_is_swept() {
    let (_dir, store) = on_disk();
    put(&store, "old", &blob(1, 3_000), NOW - A_DAY - 1);
    let edge = put(&store, "edge", &inline(2, 500), NOW - A_DAY);
    let used = put(&store, "used", &inline(3, 700), 1);
    store.record_paste(used, NOW).expect("pasted");
    assert_eq!(swept(&store, &by_age(A_DAY), NOW, "span"), taking(1, 3_000));
    assert_eq!(alive(&store), vec![edge, used]);
}

#[test]
fn a_quota_alone_is_announced_as_it_is_swept() {
    let (_dir, store) = on_disk();
    store
        .insert_text("empty-handed", "no bytes", 1)
        .expect("text");
    put(&store, "a", &blob(1, 1_000), 2);
    put(&store, "b", &inline(2, 1_000), 3);
    let kept = put(&store, "c", &blob(3, 1_000), 4);
    assert_eq!(
        swept(&store, &by_room(1_000), NOW, "quota"),
        taking(3, 2_000)
    );
    assert_eq!(alive(&store), vec![kept]);
}

#[test]
fn an_item_both_old_and_heavy_is_counted_once() {
    let (_dir, store) = on_disk();
    put(&store, "old-heavy", &blob(1, 5_000), 1);
    put(&store, "young", &blob(2, 1_000), NOW - 2);
    put(&store, "younger", &blob(3, 1_000), NOW - 1);
    let policy = Policy {
        bytes_at_most: Some(1_000),
        ..by_age(A_DAY)
    };
    assert_eq!(swept(&store, &policy, NOW, "both"), taking(2, 6_000));
}

#[test]
fn a_blob_shared_by_two_loose_items_is_freed_once_when_both_go() {
    let (_dir, store) = on_disk();
    put(&store, "a", &blob(7, 4_000), 1);
    put(&store, "b", &blob(7, 4_000), 2);
    assert_eq!(
        swept(&store, &by_room(100), NOW, "shared"),
        taking(2, 4_000)
    );
}

#[test]
fn a_blob_shared_with_a_pinned_item_frees_nothing() {
    let (_dir, store) = on_disk();
    let pinned = put(&store, "pinned", &blob(7, 4_000), 1);
    store.set_pinned(pinned, true, 1).expect("pinned");
    put(&store, "loose", &blob(7, 4_000), 2);
    assert_eq!(cleared(&store, Span::All, NOW), taking(1, 0));
    put(&store, "again", &blob(7, 4_000), 3);
    assert_eq!(swept(&store, &by_room(100), NOW, "owner"), taking(1, 0));
}

#[test]
fn two_formats_of_one_item_with_the_same_blob_weigh_it_once() {
    let (_dir, store) = on_disk();
    let twice = vec![
        Payload::Blob(vec![9; 3_000]),
        Payload::Blob(vec![9; 3_000]),
        Payload::Inline(vec![1; 100]),
    ];
    put(&store, "twice", &of_formats(Kind::Image, twice), 1);
    assert_eq!(cleared(&store, Span::All, NOW), taking(1, 3_100));
}

#[test]
fn pinned_items_alone_over_the_quota_are_announced_as_nothing() {
    let (_dir, store) = on_disk();
    let id = put(&store, "pinned", &blob(1, 9_000), 1);
    store.set_pinned(id, true, 1).expect("pinned");
    assert_eq!(swept(&store, &by_room(10), NOW, "pinned"), taking(0, 0));
}

#[test]
fn a_quota_already_met_takes_nothing() {
    let (_dir, store) = on_disk();
    put(&store, "a", &blob(1, 2_000), 1);
    put(&store, "b", &inline(2, 1_000), 2);
    assert_eq!(swept(&store, &by_room(3_000), NOW, "exact"), taking(0, 0));
}

#[test]
fn rules_days_and_quota_together_are_announced_as_they_are_swept() {
    let (_dir, store) = on_disk();
    put(&store, "image-old", &blob(1, 2_000), NOW - 2 * AN_HOUR_MS);
    put(&store, "text-old", &inline(2, 300), NOW - 3 * A_DAY);
    let code = of_formats(Kind::Code, vec![Payload::Inline(vec![3; 400])]);
    put(&store, "kept-forever", &code, 1);
    put(&store, "text-new", &inline(4, 600), NOW - 20);
    let newest = put(&store, "text-newest", &inline(5, 700), NOW - 10);
    let policy = Policy {
        bytes_at_most: Some(800),
        rules: vec![
            Rule {
                app: None,
                kind: Some(Kind::Image),
                lasts: Lasts::Hours(1),
            },
            Rule {
                app: None,
                kind: Some(Kind::Code),
                lasts: Lasts::Forever,
            },
        ],
        ..by_age(A_DAY)
    };
    assert_eq!(swept(&store, &policy, NOW, "rules"), taking(4, 3_300));
    assert_eq!(alive(&store), vec![newest]);
}

#[test]
fn every_period_and_everything_are_announced_as_they_are_cleared() {
    for (key, gone) in [(HOUR, 2), (WEEK, 4), (MONTH, 6), (EMPTY, 7)] {
        let (_dir, store) = on_disk();
        let ages = [
            0,
            AN_HOUR_MS,
            AN_HOUR_MS + 1,
            SEVEN_DAYS,
            SEVEN_DAYS + 1,
            30 * A_DAY,
            30 * A_DAY + 1,
        ];
        for (at, age) in (0_u8..).zip(ages) {
            put(&store, &format!("item-{at}"), &blob(at, 1_000), NOW - age);
        }
        let pinned = put(&store, "pinned", &blob(99, 1_000), NOW);
        store.set_pinned(pinned, true, 1).expect("pinned");
        let span = span_of(key, NOW).expect("a span");
        assert_eq!(
            cleared(&store, span, NOW),
            taking(gone, gone * 1_000),
            "{key}"
        );
    }
}

#[test]
fn private_copies_are_announced_as_they_go_for_every_time_limit() {
    for (lasts, edge, gone) in [
        (Some(PRIVATE_FOR), PRIVATE_FOR, 3),
        (Some(SEVEN_DAYS), SEVEN_DAYS, 3),
        (None, PRIVATE_FOR, 1),
    ] {
        let (_dir, store) = on_disk();
        private(&store, "on-the-edge", NOW - edge, None);
        private(&store, "past", NOW - edge - 1, None);
        private(&store, "within", NOW - edge + 1, None);
        private(&store, "slack", NOW + 60_000, None);
        private(&store, "future", NOW + 60_001, None);
        put(&store, "plain", &inline(2, 100), 1);
        let case = format!("{lasts:?}");
        let got = swept_with_private(&store, &Policy::default(), lasts, &[], NOW, &case);
        assert_eq!(got.items, gone, "{lasts:?}");
    }
}

#[test]
fn a_closed_window_copy_that_is_also_expired_is_counted_once() {
    let (_dir, store) = on_disk();
    let open = private(&store, "open", NOW - 10, Some("open"));
    private(&store, "shut", NOW - 10, Some("shut"));
    private(&store, "shut-and-old", 1, Some("shut"));
    private(&store, "open-and-old", 1, Some("open"));
    let left = store.private_left(|window| window == "open").expect("left");
    let none = Policy::default();
    let got = swept_with_private(&store, &none, Some(PRIVATE_FOR), &left, NOW, "closed");
    assert_eq!(got, taking(3, 30));
    assert_eq!(alive(&store), vec![open]);
}

#[test]
fn a_private_copy_expired_and_past_the_history_span_is_counted_once() {
    let (_dir, store) = on_disk();
    private(&store, "both", 1, None);
    put(&store, "old", &inline(2, 100), 1);
    let policy = by_age(A_DAY);
    let got = swept_with_private(&store, &policy, Some(PRIVATE_FOR), &[], NOW, "age");
    assert_eq!(got, taking(2, 110));
}

#[test]
fn private_copies_that_go_make_room_under_the_quota() {
    let (_dir, store) = on_disk();
    let survivor = put(&store, "older-plain", &inline(2, 100), 1);
    private(&store, "secret", NOW - PRIVATE_FOR, None);
    let policy = by_room(100);
    let got = swept_with_private(&store, &policy, Some(PRIVATE_FOR), &[], NOW, "room");
    assert_eq!(got, taking(1, 10));
    assert_eq!(alive(&store), vec![survivor]);
}

#[test]
fn what_goes_beyond_the_kept_policy_is_told_apart_with_shared_blobs() {
    let (_dir, store) = on_disk();
    put(&store, "old", &blob(7, 4_000), NOW - 3 * A_DAY);
    put(&store, "middle", &blob(7, 4_000), NOW - 2 * A_DAY);
    put(&store, "young", &blob(8, 1_000), NOW - 10);
    let kept = by_age(A_DAY * 5 / 2);
    let proposed = by_age(A_DAY);
    let beyond = |proposed: &Policy, kept: &Policy| {
        store
            .would_sweep_beyond((proposed, Vec::new()), (kept, Vec::new()), NOW)
            .expect("weighed")
    };
    assert_eq!(beyond(&proposed, &kept), (taking(2, 4_000), 1));
    assert_eq!(beyond(&kept, &proposed), (taking(1, 0), 0));
    assert_eq!(beyond(&proposed, &proposed), (taking(2, 4_000), 0));
    assert_eq!(beyond(&by_room(1_000), &kept), (taking(2, 4_000), 1));
}

#[test]
fn private_copies_the_kept_settings_would_leave_count_as_beyond() {
    let (_dir, store) = on_disk();
    let first = private(&store, "first", NOW, None);
    let second = private(&store, "second", NOW, None);
    let none = Policy::default();
    assert_eq!(
        store
            .would_sweep_beyond((&none, vec![second, second]), (&none, vec![first]), NOW)
            .expect("weighed"),
        (taking(1, 10), 1)
    );
}

#[test]
fn clearing_one_kind_takes_its_blobs_thumbnail_and_search_and_nothing_else() {
    let (dir, store) = on_disk();
    let gone = put(&store, "sunset shot", &blob(1, 2_000), 1);
    let pinned = put(&store, "sunset pinned", &blob(2, 2_000), 2);
    store.set_pinned(pinned, true, 2).expect("pinned");
    let note = put(&store, "sunset note", &inline(3, 100), 3);
    let thumb = dir.path().join("1.png");
    std::fs::write(&thumb, b"drawn").expect("a thumb");
    store
        .set_thumb(gone, Some(&thumb.to_string_lossy()), 3)
        .expect("noted");
    settle_blobs(dir.path());
    let blobs = dir.path().join("blobs");
    assert_eq!(crate::blobs::files_under(&blobs).len(), 2);

    assert_eq!(
        cleared(&store, Span::Kind(Kind::Image), NOW),
        taking(1, 2_000)
    );

    assert_eq!(crate::blobs::files_under(&blobs).len(), 1);
    assert!(!thumb.exists());
    assert_eq!(alive(&store), vec![pinned, note]);
    let filter = Filter {
        query: Some("sunset".into()),
        ..Filter::default()
    };
    let found = store.list(&filter, 10, None).expect("searched");
    let mut ids: Vec<i64> = found.rows.iter().map(|one| one.id).collect();
    ids.sort_unstable();
    assert_eq!(ids, vec![pinned, note]);
}

fn held_of(store: &Store, kind: Kind) -> i64 {
    store
        .held()
        .expect("held")
        .iter()
        .filter(|one| one.kind.as_deref() == Some(kind.as_str()))
        .map(|one| one.items)
        .sum()
}

#[test]
fn what_a_kind_is_said_to_hold_less_what_is_pinned_is_what_clearing_it_takes() {
    let (_dir, store) = on_disk();
    for at in 1..=4 {
        put(&store, &format!("shot {at}"), &blob(at as u8, 2_000), at);
    }
    for at in 5..=7 {
        let broken = put(&store, &format!("lost {at}"), &blob(at as u8, 2_000), at);
        store.mark_broken(broken, at).expect("broken");
    }
    let mut pinned = 0;
    for (at, lost) in [(8, false), (9, true)] {
        let id = put(&store, &format!("pinned {at}"), &blob(at as u8, 2_000), at);
        store.set_pinned(id, true, at).expect("pinned");
        if lost {
            store.mark_broken(id, at).expect("broken");
        }
        pinned += 1;
    }
    put(&store, "a note", &inline(1, 10), 10);

    let held = held_of(&store, Kind::Image);
    let would = store
        .would_clear(Span::Kind(Kind::Image))
        .expect("weighed")
        .items;
    let gone = store.clear_kind(Kind::Image, NOW).expect("cleared");

    assert_eq!(held, 9);
    assert_eq!(would, held - pinned);
    assert_eq!(gone as i64, would);
    assert_eq!(held_of(&store, Kind::Image), pinned);
    assert_eq!(held_of(&store, Kind::Text), 1);
}

#[test]
fn a_kind_with_only_files_that_are_gone_still_says_what_it_holds() {
    let (_dir, store) = on_disk();
    for at in 1..=3 {
        let id = put(&store, &format!("lost {at}"), &blob(at as u8, 2_000), at);
        store.mark_broken(id, at).expect("broken");
    }

    assert_eq!(held_of(&store, Kind::Image), 3);
    assert_eq!(
        cleared(&store, Span::Kind(Kind::Image), NOW),
        taking(3, 6_000)
    );
    assert_eq!(held_of(&store, Kind::Image), 0);
}

#[test]
fn a_prediction_changes_nothing() {
    let (_dir, store) = on_disk();
    put(&store, "a", &blob(1, 2_000), 1);
    private(&store, "secret", 1, Some("shut"));
    let (before, ids) = (store.usage().expect("usage"), alive(&store));
    let private = store.past_private(NOW, Some(PRIVATE_FOR)).expect("looked");
    let policy = Policy {
        bytes_at_most: Some(1),
        ..by_age(A_DAY)
    };
    store
        .would_sweep(&policy, private.clone(), NOW)
        .expect("weighed");
    store
        .would_sweep_beyond((&policy, private), (&Policy::default(), Vec::new()), NOW)
        .expect("weighed");
    for span in [Span::All, Span::Since(0), Span::Kind(Kind::Image)] {
        store.would_clear(span).expect("weighed");
    }
    assert_eq!(store.usage().expect("usage"), before);
    assert_eq!(alive(&store), ids);
    assert!(store.raw().is_autocommit());
    store
        .insert_text("later", "later", 2)
        .expect("still writes");
}

struct Dice(u64);

impl Dice {
    fn below(&mut self, sides: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % sides
    }

    fn one_in(&mut self, sides: u64) -> bool {
        self.below(sides) == 0
    }

    fn hours(&mut self, most: u64) -> i64 {
        i64::try_from(self.below(most)).expect("small") * AN_HOUR_MS
    }

    fn byte(&mut self, sides: u64) -> u8 {
        u8::try_from(self.below(sides)).expect("small")
    }
}

const LATER: i64 = 200 * AN_HOUR_MS;

fn any_item(dice: &mut Dice) -> Item {
    let shared = dice.byte(4);
    let shared_blob = Payload::Blob(vec![shared; 1_000 + usize::from(shared) * 700]);
    let own = Payload::Inline(vec![dice.byte(200); usize::from(dice.byte(250)) * 4]);
    match dice.below(5) {
        0 => of_formats(Kind::Text, Vec::new()),
        1 => of_formats(Kind::Text, vec![own]),
        2 => of_formats(Kind::Image, vec![shared_blob]),
        3 => of_formats(Kind::Image, vec![own, shared_blob]),
        _ => of_formats(Kind::Image, vec![shared_blob.clone(), shared_blob]),
    }
}

fn filled(seed: u64) -> (tempfile::TempDir, Store, Dice) {
    let mut dice = Dice(seed);
    let (dir, store) = on_disk();
    for at in 0..=dice.below(14) {
        let (name, item, made) = (format!("item-{at}"), any_item(&mut dice), dice.hours(200));
        let window = if dice.one_in(2) { "open" } else { "shut" };
        let id = if dice.one_in(5) {
            store
                .insert_private(&name, &item, &name, made, Some(window))
                .expect("stored")
        } else {
            put(&store, &name, &item, made)
        };
        if dice.one_in(6) {
            let used = LATER - dice.hours(100);
            store.record_paste(id, used).expect("pasted");
        }
        if dice.one_in(5) {
            store.set_pinned(id, true, made).expect("pinned");
        }
    }
    (dir, store, dice)
}

struct Asked {
    policy: Policy,
    lasts: Option<i64>,
    left: Vec<i64>,
}

fn any_asked(store: &Store, dice: &mut Dice) -> Asked {
    let held = u64::try_from(store.usage().expect("usage").bytes).expect("positive");
    let mut policy = Policy::default();
    if dice.one_in(2) {
        policy.keep_for = Some(dice.hours(200));
    }
    if !dice.one_in(3) {
        policy.bytes_at_most = i64::try_from(dice.below(held + 1)).ok();
    }
    if dice.one_in(3) {
        policy.rules = vec![Rule {
            app: None,
            kind: Some(Kind::Image),
            lasts: Lasts::Hours(u32::from(dice.byte(150)) + 1),
        }];
    }
    let lasts = [Some(PRIVATE_FOR), Some(SEVEN_DAYS), None][usize::from(dice.byte(3))];
    let left = if dice.one_in(2) {
        store.private_left(|window| window == "open").expect("left")
    } else {
        Vec::new()
    };
    Asked {
        policy,
        lasts,
        left,
    }
}

#[test]
fn what_is_announced_matches_what_is_swept_over_many_small_histories() {
    for seed in 1..=60 {
        let (_dir, store, mut dice) = filled(seed);
        let asked = any_asked(&store, &mut dice);
        swept_with_private(
            &store,
            &asked.policy,
            asked.lasts,
            &asked.left,
            LATER,
            &format!("seed {seed}"),
        );
    }
}

#[test]
fn what_is_told_as_beyond_matches_two_real_sweeps_over_many_small_histories() {
    for seed in 1..=60 {
        let (_dir, store, mut dice) = filled(seed);
        let proposed = any_asked(&store, &mut dice);
        let kept = any_asked(&store, &mut dice);
        let (would, extra) = store
            .would_sweep_beyond(
                (
                    &proposed.policy,
                    going(&store, proposed.lasts, &proposed.left, LATER),
                ),
                (&kept.policy, going(&store, kept.lasts, &kept.left, LATER)),
                LATER,
            )
            .expect("weighed");
        let left_after = |asked: &Asked| {
            let (_dir, twin, _) = filled(seed);
            saved(&twin, &asked.policy, asked.lasts, &asked.left, LATER);
            (twin.usage().expect("usage"), alive(&twin))
        };
        let before = store.usage().expect("usage");
        let (after_proposed, spared_by_proposed) = left_after(&proposed);
        let (_, spared_by_kept) = left_after(&kept);
        assert_eq!(
            would,
            taking(
                before.items - after_proposed.items,
                before.bytes - after_proposed.bytes
            ),
            "seed {seed}"
        );
        let beyond = spared_by_kept
            .iter()
            .filter(|id| !spared_by_proposed.contains(id))
            .count();
        assert_eq!(usize::try_from(extra), Ok(beyond), "seed {seed}");
    }
}
