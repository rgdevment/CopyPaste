use super::*;
use cp_core::item::{Format, Item, Payload};
use cp_core::kind::Kind;

fn inline(id: &str, bytes: &[u8]) -> Format {
    Format {
        id: id.into(),
        payload: Payload::Inline(bytes.to_vec()),
    }
}

fn chrome(what: &str) -> Item {
    Item {
        kind: Some(Kind::Text),
        formats: vec![
            inline("CF_UNICODETEXT", what.as_bytes()),
            inline("Chromium internal source URL", b"https://example.com/"),
        ],
    }
}

fn plain(what: &str) -> Item {
    Item {
        kind: Some(Kind::Text),
        formats: vec![inline("CF_UNICODETEXT", what.as_bytes())],
    }
}

fn somewhere() -> (tempfile::TempDir, std::path::PathBuf, Store) {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("history.db");
    let store = Store::open(&path).expect("opened");
    (dir, path, store)
}

fn queued(store: &Store) -> Vec<i64> {
    let mut stmt = store
        .raw()
        .prepare("SELECT item_id FROM pending_work WHERE job = ?1 ORDER BY item_id")
        .expect("prepared");
    stmt.query_map([REHASH], |row| row.get(0))
        .expect("queried")
        .collect::<rusqlite::Result<_>>()
        .expect("read")
}

fn forget_the_pass(store: &Store) {
    store
        .raw()
        .execute("DELETE FROM store_passes", [])
        .expect("cleared");
}

#[test]
fn a_new_database_queues_nothing_and_a_second_open_queues_nothing_either() {
    let (_dir, path, store) = somewhere();
    assert!(queued(&store).is_empty());
    drop(store);
    let again = Store::open(&path).expect("opened");
    assert!(queued(&again).is_empty());
}

#[test]
fn opening_the_same_database_twice_in_a_row_works_and_queues_once() {
    let (_dir, path, store) = somewhere();
    let id = store
        .insert_item("a", &chrome("one"), "one", 1_000)
        .expect("stored");
    store
        .raw()
        .execute("DELETE FROM pending_work", [])
        .expect("cleared");
    forget_the_pass(&store);

    let first = Store::open(&path).expect("opened");
    let second = Store::open(&path).expect("opened while the first is alive");
    assert_eq!(queued(&second), vec![id]);
    assert_eq!(queued(&first), vec![id]);
    drop(store);

    first
        .raw()
        .execute("DELETE FROM pending_work", [])
        .expect("worked off");
    let third = Store::open(&path).expect("opened");
    assert!(queued(&third).is_empty());
}

#[test]
fn a_pass_attempted_inside_another_transaction_errors_but_opening_still_works() {
    let (_dir, path, store) = somewhere();
    forget_the_pass(&store);
    store.raw().execute_batch("BEGIN;").expect("begun");
    assert!(queue_once(store.raw()).is_err());
    store.raw().execute_batch("ROLLBACK;").expect("ended");

    let fresh = Store::open(&path).expect("opened");
    assert!(queued(&fresh).is_empty());
}

#[test]
fn the_pass_queues_only_items_holding_provenance_formats() {
    let (_dir, path, store) = somewhere();
    let marked = store
        .insert_item("a", &chrome("one"), "one", 1_000)
        .expect("stored");
    store
        .insert_item("b", &plain("two"), "two", 1_000)
        .expect("stored");
    let erased = store
        .insert_item("c", &chrome("three"), "three", 1_000)
        .expect("stored");
    store.mark_deleted(erased, 2_000).expect("erased");
    store
        .raw()
        .execute("DELETE FROM pending_work", [])
        .expect("cleared");
    forget_the_pass(&store);
    drop(store);

    let reopened = Store::open(&path).expect("opened");
    assert_eq!(queued(&reopened), vec![marked]);
}

#[test]
fn the_pass_runs_once_per_database() {
    let (_dir, path, store) = somewhere();
    let id = store
        .insert_item("a", &chrome("one"), "one", 1_000)
        .expect("stored");
    store
        .raw()
        .execute("DELETE FROM pending_work", [])
        .expect("cleared");
    forget_the_pass(&store);
    drop(store);

    let first = Store::open(&path).expect("opened");
    assert_eq!(queued(&first), vec![id]);
    first
        .raw()
        .execute("DELETE FROM pending_work", [])
        .expect("worked off");
    drop(first);

    let second = Store::open(&path).expect("opened");
    assert!(queued(&second).is_empty());
}

#[test]
fn rehashing_fixes_a_stale_hash_and_then_has_nothing_left_to_change() {
    let (_dir, _path, store) = somewhere();
    let item = chrome("one");
    let id = store.insert_item("a", &item, "one", 1_000).expect("stored");
    store
        .raw()
        .execute("UPDATE items SET content_hash = 7 WHERE id = ?1", [id])
        .expect("stale");
    assert!(store.rehash(id).expect("rehashed"));
    let hash: i64 = store
        .raw()
        .query_row(
            "SELECT content_hash FROM items WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .expect("read");
    assert_eq!(hash, item.fingerprint() as i64);
    assert!(!store.rehash(id).expect("rehashed"));
}

#[test]
fn a_rehashed_item_is_found_by_the_same_copy_without_its_provenance() {
    let (_dir, _path, store) = somewhere();
    let id = store
        .insert_item("a", &chrome("one"), "one", 1_000)
        .expect("stored");
    store
        .raw()
        .execute("UPDATE items SET content_hash = 7 WHERE id = ?1", [id])
        .expect("stale");
    assert_eq!(store.find_by_hash(&plain("one")).expect("searched"), None);
    store.rehash(id).expect("rehashed");
    assert_eq!(
        store.find_by_hash(&plain("one")).expect("searched"),
        Some(id)
    );
}

#[test]
fn rehashing_what_is_gone_says_so_and_changes_nothing() {
    let (_dir, _path, store) = somewhere();
    assert!(!store.rehash(404).expect("rehashed"));
}

#[test]
fn an_item_holding_only_html_is_queued_and_plain_text_is_not() {
    let (_dir, path, store) = somewhere();
    let html = Item {
        kind: Some(Kind::Text),
        formats: vec![inline("HTML Format", b"Version:0.9\r\n<b>hi</b>")],
    };
    let queued_html = store.insert_item("a", &html, "hi", 1_000).expect("stored");
    store
        .insert_item("b", &plain("two"), "two", 1_000)
        .expect("stored");
    store
        .raw()
        .execute("DELETE FROM pending_work", [])
        .expect("cleared");
    forget_the_pass(&store);
    drop(store);

    let reopened = Store::open(&path).expect("opened");
    assert_eq!(queued(&reopened), vec![queued_html]);
}
