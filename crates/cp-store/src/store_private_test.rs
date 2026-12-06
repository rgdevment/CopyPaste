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
        .insert_private(name, &text(name), name, at)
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
            .expire_private(1_000_000 + PRIVATE_FOR - 1)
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
            .expire_private(1_000_000 + PRIVATE_FOR)
            .expect("swept"),
        2
    );
    assert!(store.item(plain).expect("read").is_none());
    assert!(store.item(pinned).expect("read").is_none());
    assert!(store.item(later).expect("read").is_some());
    assert_eq!(
        store
            .expire_private(1_000_000 + PRIVATE_FOR + 1)
            .expect("swept"),
        0
    );
}

#[test]
fn what_is_older_than_twelve_hours_goes() {
    let (_dir, store) = somewhere();
    let id = private_at(&store, "secret", 0);
    assert_eq!(store.expire_private(PRIVATE_FOR + HOUR).expect("swept"), 1);
    assert!(store.item(id).expect("read").is_none());
}

#[test]
fn a_mark_from_the_far_future_goes_but_one_within_the_slack_stays() {
    let (_dir, store) = somewhere();
    let now = 10 * HOUR;
    let near = private_at(&store, "near", now + 30_000);
    let far = private_at(&store, "far", now + 61_000);
    assert_eq!(store.expire_private(now).expect("swept"), 1);
    assert!(store.item(near).expect("read").is_some());
    assert!(store.item(far).expect("read").is_none());
}

#[test]
fn a_mark_that_cannot_be_read_as_a_time_goes() {
    let (_dir, store) = somewhere();
    let id = private_at(&store, "secret", 100 * HOUR);
    store.set_meta(id, PRIVATE, "not a time").expect("marked");
    assert_eq!(store.expire_private(100 * HOUR).expect("swept"), 1);
    assert!(store.item(id).expect("read").is_none());
}

#[test]
fn nothing_marked_means_nothing_swept() {
    let (_dir, store) = somewhere();
    let id = store
        .insert_item("plain", &text("plain"), "plain", 0)
        .expect("stored");
    assert_eq!(store.expire_private(100 * HOUR).expect("swept"), 0);
    assert!(store.item(id).expect("read").is_some());
}

#[test]
fn editing_the_text_keeps_the_mark_and_drops_the_rest_of_the_meta() {
    let (_dir, store) = somewhere();
    let id = private_at(&store, "secret", 5_000);
    store.set_meta(id, "other", "value").expect("set");
    store.update_text(id, "edited", 6_000).expect("edited");
    assert_eq!(store.meta(id, PRIVATE).expect("read"), Some("5000".into()));
    assert_eq!(store.meta(id, "other").expect("read"), None);
}

#[test]
fn a_private_item_cannot_be_pinned_but_a_normal_one_can() {
    let (_dir, store) = somewhere();
    let private = private_at(&store, "secret", 1_000);
    let normal = store
        .insert_item("plain", &text("plain"), "plain", 1_000)
        .expect("stored");
    store.set_pinned(private, true, 2_000).expect("no-op");
    store.set_pinned(normal, true, 2_000).expect("pinned");
    let rows = store
        .list(&crate::Filter::default(), 10, None)
        .expect("listed")
        .rows;
    let pinned = |id: i64| rows.iter().find(|one| one.id == id).expect("listed").pinned;
    assert!(!pinned(private));
    assert!(pinned(normal));
    store.set_pinned(private, false, 3_000).expect("unpinned");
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
    assert_eq!(store.expire_private(PRIVATE_FOR).expect("swept"), 1);
    let left: i64 = store
        .raw()
        .query_row("SELECT COUNT(*) FROM items WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .expect("counted");
    assert_eq!(left, 0);
}

#[test]
fn private_and_normal_copies_are_found_only_among_their_own() {
    let (_dir, store) = somewhere();
    let item = text("same");
    assert_eq!(store.find_kept(&item, true).expect("found"), None);
    assert_eq!(store.find_kept(&item, false).expect("found"), None);
    let private = private_at(&store, "same", 1_000);
    assert_eq!(store.find_kept(&item, true).expect("found"), Some(private));
    assert_eq!(store.find_kept(&item, false).expect("found"), None);
    let normal = store
        .insert_item("plain", &item, "same", 2_000)
        .expect("stored");
    assert_ne!(normal, private);
    assert_eq!(store.find_kept(&item, false).expect("found"), Some(normal));
    assert_eq!(store.find_kept(&item, true).expect("found"), Some(private));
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
