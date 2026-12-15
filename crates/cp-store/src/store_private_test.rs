use super::*;
use cp_core::item::{Format, Payload, SYNTHETIC_TEXT};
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

fn private_at(store: &Store, name: &str, at: i64) -> i64 {
    store
        .insert_private(name, &text(name), name, at, None)
        .expect("stored")
}

#[test]
fn a_private_insert_is_marked_with_its_creation_time_and_a_normal_one_is_not() {
    let (_dir, store) = somewhere();
    let private = private_at(&store, "secret", 5_000);
    let normal = store
        .insert_item("plain", &text("plain"), "plain", 5_000)
        .expect("stored");
    assert!(store.is_private(private).expect("read"));
    assert_eq!(
        store.meta(private, PRIVATE).expect("read"),
        Some("5000".into())
    );
    assert!(!store.is_private(normal).expect("read"));
}

#[test]
fn a_private_item_is_stored_like_any_other() {
    let (_dir, store) = somewhere();
    let id = private_at(&store, "secret", 5_000);
    let item = store.item(id).expect("read").expect("still there");
    assert_eq!(item, text("secret"));
}

#[test]
fn what_is_younger_than_twelve_hours_stays() {
    let (_dir, store) = somewhere();
    let id = private_at(&store, "secret", 1_000_000);
    assert_eq!(
        store
            .expire_private(1_000_000 + PRIVATE_FOR - 1, Some(PRIVATE_FOR))
            .expect("swept"),
        0
    );
    assert!(store.item(id).expect("read").is_some());
}

#[test]
fn what_is_twelve_hours_old_goes() {
    let (_dir, store) = somewhere();
    let plain = private_at(&store, "secret", 1_000_000);
    let pinned = private_at(&store, "pinned secret", 1_000_000);
    let later = private_at(&store, "later", 1_000_000 + HOUR);
    assert_eq!(
        store
            .expire_private(1_000_000 + PRIVATE_FOR, Some(PRIVATE_FOR))
            .expect("swept"),
        2
    );
    assert!(store.item(plain).expect("read").is_none());
    assert!(store.item(pinned).expect("read").is_none());
    assert!(store.item(later).expect("read").is_some());
    assert_eq!(
        store
            .expire_private(1_000_000 + PRIVATE_FOR + 1, Some(PRIVATE_FOR))
            .expect("swept"),
        0
    );
}

#[test]
fn what_is_older_than_twelve_hours_goes() {
    let (_dir, store) = somewhere();
    let id = private_at(&store, "secret", 0);
    assert_eq!(
        store
            .expire_private(PRIVATE_FOR + HOUR, Some(PRIVATE_FOR))
            .expect("swept"),
        1
    );
    assert!(store.item(id).expect("read").is_none());
}

#[test]
fn a_mark_from_the_far_future_goes_but_one_within_the_slack_stays() {
    let (_dir, store) = somewhere();
    let now = 10 * HOUR;
    let near = private_at(&store, "near", now + 30_000);
    let far = private_at(&store, "far", now + 61_000);
    assert_eq!(
        store.expire_private(now, Some(PRIVATE_FOR)).expect("swept"),
        1
    );
    assert!(store.item(near).expect("read").is_some());
    assert!(store.item(far).expect("read").is_none());
}

#[test]
fn a_mark_that_cannot_be_read_as_a_time_goes() {
    let (_dir, store) = somewhere();
    let id = private_at(&store, "secret", 100 * HOUR);
    store.set_meta(id, PRIVATE, "not a time").expect("marked");
    assert_eq!(
        store
            .expire_private(100 * HOUR, Some(PRIVATE_FOR))
            .expect("swept"),
        1
    );
    assert!(store.item(id).expect("read").is_none());
}

#[test]
fn nothing_marked_means_nothing_swept() {
    let (_dir, store) = somewhere();
    let id = store
        .insert_item("plain", &text("plain"), "plain", 0)
        .expect("stored");
    assert_eq!(
        store
            .expire_private(100 * HOUR, Some(PRIVATE_FOR))
            .expect("swept"),
        0
    );
    assert!(store.item(id).expect("read").is_some());
}

#[test]
fn editing_the_text_keeps_both_marks_and_drops_the_rest_of_the_meta() {
    let (_dir, store) = somewhere();
    let id = store
        .insert_private("secret", &text("secret"), "secret", 5_000, Some("1:2:3"))
        .expect("stored");
    store.set_meta(id, "other", "value").expect("set");
    store.update_text(id, "edited", 6_000).expect("edited");
    assert_eq!(store.meta(id, PRIVATE).expect("read"), Some("5000".into()));
    assert_eq!(
        store.meta(id, PRIVATE_WINDOW).expect("read"),
        Some("1:2:3".into())
    );
    assert_eq!(store.meta(id, "other").expect("read"), None);
}

#[test]
fn pinning_a_private_item_makes_it_a_regular_one_that_stays() {
    let (_dir, store) = somewhere();
    let private = store
        .insert_private("secret", &text("secret"), "secret", 1_000, Some("1:2:3"))
        .expect("stored");
    store.set_pinned(private, true, 2_000).expect("pinned");
    assert!(!store.is_private(private).expect("read"));
    assert_eq!(store.meta(private, PRIVATE_WINDOW).expect("read"), None);
    let rows = store
        .list(&crate::Filter::default(), 10, None)
        .expect("listed")
        .rows;
    assert!(
        rows.iter()
            .find(|one| one.id == private)
            .expect("listed")
            .pinned
    );
    assert_eq!(
        store
            .expire_private(100 * HOUR, Some(PRIVATE_FOR))
            .expect("swept"),
        0
    );
    assert!(store.item(private).expect("read").is_some());
}

#[test]
fn unpinning_leaves_the_private_mark_alone() {
    let (_dir, store) = somewhere();
    let id = private_at(&store, "secret", 1_000);
    store.set_pinned(id, false, 3_000).expect("unpinned");
    assert!(store.is_private(id).expect("read"));
}

#[test]
fn a_private_insert_remembers_its_window_only_when_it_has_one() {
    let (_dir, store) = somewhere();
    let tied = store
        .insert_private("a", &text("a"), "a", 1_000, Some("10:20:30"))
        .expect("stored");
    let loose = private_at(&store, "b", 1_000);
    assert_eq!(
        store.meta(tied, PRIVATE_WINDOW).expect("read"),
        Some("10:20:30".into())
    );
    assert_eq!(store.meta(loose, PRIVATE_WINDOW).expect("read"), None);
}

#[test]
fn private_windows_lists_only_live_private_items_that_have_one() {
    let (_dir, store) = somewhere();
    let tied = store
        .insert_private("a", &text("a"), "a", 1_000, Some("10:20:30"))
        .expect("stored");
    let gone = store
        .insert_private("b", &text("b"), "b", 1_000, Some("11:21:31"))
        .expect("stored");
    private_at(&store, "loose", 1_000);
    let regular = store
        .insert_item("plain", &text("plain"), "plain", 1_000)
        .expect("stored");
    store
        .set_meta(regular, PRIVATE_WINDOW, "9:9:9")
        .expect("stray");
    store.forget_private(&[gone], 2_000).expect("forgotten");
    assert_eq!(
        store.private_windows().expect("listed"),
        vec![(tied, "10:20:30".to_string())]
    );
}

#[test]
fn without_an_age_limit_only_marks_from_the_far_future_are_swept() {
    let (_dir, store) = somewhere();
    let now = 10 * HOUR;
    let old = private_at(&store, "old", 0);
    let near = private_at(&store, "near", now + 30_000);
    let far = private_at(&store, "far", now + 61_000);
    assert_eq!(store.expire_private(now, None).expect("swept"), 1);
    assert!(store.item(old).expect("read").is_some());
    assert!(store.item(near).expect("read").is_some());
    assert!(store.item(far).expect("read").is_none());
}

#[test]
fn a_longer_age_limit_keeps_what_the_twelve_hour_one_would_take() {
    let (_dir, store) = somewhere();
    let id = private_at(&store, "secret", 0);
    let week = 7 * 24 * HOUR;
    assert_eq!(
        store
            .expire_private(2 * PRIVATE_FOR, Some(week))
            .expect("swept"),
        0
    );
    assert_eq!(store.expire_private(week, Some(week)).expect("swept"), 1);
    assert!(store.item(id).expect("read").is_none());
}

#[test]
fn making_an_item_regular_removes_both_marks_and_says_whether_it_changed() {
    let (_dir, store) = somewhere();
    let id = store
        .insert_private("secret", &text("secret"), "secret", 1_000, Some("1:2:3"))
        .expect("stored");
    store.set_meta(id, "other", "value").expect("set");
    assert!(store.make_regular(id).expect("made"));
    assert!(!store.is_private(id).expect("read"));
    assert_eq!(store.meta(id, PRIVATE_WINDOW).expect("read"), None);
    assert_eq!(store.meta(id, "other").expect("read"), Some("value".into()));
    assert!(!store.make_regular(id).expect("made"));
    assert_eq!(
        store
            .expire_private(100 * HOUR, Some(PRIVATE_FOR))
            .expect("swept"),
        0
    );
}

#[test]
fn forgetting_private_items_takes_them_whole_and_an_empty_list_does_nothing() {
    let (_dir, store) = somewhere();
    let id = private_at(&store, "secret", 1_000);
    assert_eq!(store.forget_private(&[], 2_000).expect("forgotten"), 0);
    assert_eq!(store.forget_private(&[id], 2_000).expect("forgotten"), 1);
    assert!(store.item(id).expect("read").is_none());
}

#[test]
fn erasing_a_private_item_leaves_no_row_behind_but_a_normal_one_leaves_a_tombstone() {
    let (_dir, store) = somewhere();
    let private = private_at(&store, "secret", 1_000);
    let normal = store
        .insert_item("plain", &text("plain"), "plain", 1_000)
        .expect("stored");
    store.set_meta(private, "other", "value").expect("meta");
    store.mark_deleted(private, 2_000).expect("erased");
    store.mark_deleted(normal, 2_000).expect("erased");
    let count = |sql: String| -> i64 {
        store
            .raw()
            .query_row(&sql, [], |row| row.get(0))
            .expect("counted")
    };
    assert_eq!(
        count(format!("SELECT COUNT(*) FROM items WHERE id = {private}")),
        0
    );
    assert_eq!(
        count(format!(
            "SELECT COUNT(*) FROM item_formats WHERE item_id = {private}"
        )),
        0
    );
    assert_eq!(
        count(format!(
            "SELECT COUNT(*) FROM item_meta WHERE item_id = {private}"
        )),
        0
    );
    assert_eq!(
        count(format!(
            "SELECT COUNT(*) FROM pending_work WHERE item_id = {private}"
        )),
        0
    );
    assert_eq!(
        count(format!("SELECT COUNT(*) FROM items WHERE id = {normal}")),
        1
    );
}

#[test]
fn the_expiry_sweep_leaves_no_row_behind() {
    let (_dir, store) = somewhere();
    let id = private_at(&store, "secret", 0);
    assert_eq!(
        store
            .expire_private(PRIVATE_FOR, Some(PRIVATE_FOR))
            .expect("swept"),
        1
    );
    let left: i64 = store
        .raw()
        .query_row("SELECT COUNT(*) FROM items WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .expect("counted");
    assert_eq!(left, 0);
}

#[test]
fn a_copy_is_found_among_private_and_normal_items_and_the_normal_one_wins() {
    let (_dir, store) = somewhere();
    let item = text("same");
    assert_eq!(store.find_kept(&item).expect("found"), None);
    let private = private_at(&store, "same", 1_000);
    assert_eq!(
        store.find_kept(&item).expect("found"),
        Some(crate::Found {
            id: private,
            private: true
        })
    );
    let normal = store
        .insert_item("plain", &item, "same", 2_000)
        .expect("stored");
    assert_ne!(normal, private);
    assert_eq!(
        store.find_kept(&item).expect("found"),
        Some(crate::Found {
            id: normal,
            private: false
        })
    );
}

#[test]
fn clearing_a_period_takes_a_private_item_away_without_a_trace() {
    let (_dir, store) = somewhere();
    let secret = private_at(&store, "secret", 5 * HOUR);
    store
        .insert_item("open", &text("open"), "open", HOUR)
        .expect("stored");
    assert_eq!(store.clear_since(4 * HOUR, 6 * HOUR).expect("cleared"), 1);
    let count = |sql: &str| -> i64 {
        store
            .raw()
            .query_row(sql, [secret], |row| row.get(0))
            .expect("counted")
    };
    assert_eq!(count("SELECT COUNT(*) FROM items WHERE id = ?1"), 0);
    assert_eq!(
        count("SELECT COUNT(*) FROM item_formats WHERE item_id = ?1"),
        0
    );
    assert_eq!(
        count("SELECT COUNT(*) FROM item_meta WHERE item_id = ?1"),
        0
    );
    assert_eq!(store.count().expect("counted"), 1);
}

#[test]
fn forgetting_a_closed_window_waits_for_another_writer_and_spares_what_it_pinned_or_kept_meanwhile()
{
    let (dir, mut store) = somewhere();
    let first = private_at(&store, "first", 1_000);
    let second = private_at(&store, "second", 2_000);
    let third = private_at(&store, "third", 3_000);
    static WAITING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    fn waits(tries: i32) -> bool {
        WAITING.store(true, std::sync::atomic::Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(5));
        tries < 1_000
    }
    WAITING.store(false, std::sync::atomic::Ordering::SeqCst);
    store.db.busy_handler(Some(waits)).expect("a busy handler");
    let (held, holding) = std::sync::mpsc::channel();
    let path = dir.path().join("history.db");
    let other = std::thread::spawn(move || {
        let other = rusqlite::Connection::open(path).expect("a second writer");
        other
            .execute_batch("BEGIN IMMEDIATE;")
            .expect("the write lock is taken");
        held.send(()).expect("told");
        let since = std::time::Instant::now();
        while !WAITING.load(std::sync::atomic::Ordering::SeqCst)
            && since.elapsed() < std::time::Duration::from_secs(5)
        {
            std::thread::yield_now();
        }
        other
            .execute("UPDATE items SET pinned = 1 WHERE id = ?1", [first])
            .expect("pinned while the forget waits");
        other
            .execute(
                "DELETE FROM item_meta WHERE item_id = ?1 AND key = 'private'",
                [second],
            )
            .expect("made regular while the forget waits");
        other.execute_batch("COMMIT;").expect("let go");
    });
    holding.recv().expect("the other writer holds the lock");

    let removed = store.forget_private(&[first, second, third], 10);

    other.join().expect("the other writer finished");
    assert!(
        WAITING.load(std::sync::atomic::Ordering::SeqCst),
        "the forget met the other writer's lock"
    );
    assert_eq!(removed.expect("forgotten once the lock is free"), 1);
    assert!(
        store.item(third).expect("read").is_none(),
        "the untouched one is gone"
    );
    assert!(
        store.item(first).expect("read").is_some(),
        "the pinned one stays"
    );
    assert!(
        store.item(second).expect("read").is_some(),
        "the one made regular stays"
    );
}

#[test]
fn a_private_clip_is_forgotten_after_twelve_hours() {
    assert_eq!(PRIVATE_FOR, 12 * 60 * 60 * 1_000);
}
