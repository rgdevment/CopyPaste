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
        .execute(
            "DELETE FROM store_passes WHERE name = ?1",
            [PROVENANCE_PASS],
        )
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

fn forget_the_plain_text_pass(store: &Store) {
    store
        .raw()
        .execute(
            "DELETE FROM store_passes WHERE name = ?1",
            [PLAIN_TEXT_PASS],
        )
        .expect("cleared");
}

fn worked_off(store: &Store) {
    store
        .raw()
        .execute("DELETE FROM pending_work", [])
        .expect("cleared");
}

fn picture() -> Item {
    Item {
        kind: Some(Kind::Image),
        formats: vec![inline("public.png", &[1, 2, 3])],
    }
}

#[test]
fn the_plain_text_pass_queues_every_live_item_holding_a_plain_text_format() {
    let (_dir, path, store) = somewhere();
    let with_marks = store
        .insert_item("a", &chrome("one"), "one", 1_000)
        .expect("stored");
    let bare = store
        .insert_item("b", &plain("two"), "two", 1_000)
        .expect("stored");
    let narrow = store
        .insert_item(
            "c",
            &Item {
                kind: Some(Kind::Text),
                formats: vec![inline("CF_TEXT", b"three")],
            },
            "three",
            1_000,
        )
        .expect("stored");
    let synthetic = store
        .insert_item("d", &Item::plain("four"), "four", 1_000)
        .expect("stored");
    store
        .insert_item("e", &picture(), "", 1_000)
        .expect("stored");
    let erased = store
        .insert_item("f", &plain("five"), "five", 1_000)
        .expect("stored");
    store.mark_deleted(erased, 2_000).expect("erased");
    worked_off(&store);
    forget_the_plain_text_pass(&store);
    drop(store);

    let reopened = Store::open(&path).expect("opened");
    assert_eq!(queued(&reopened), vec![with_marks, bare, narrow, synthetic]);
}

#[test]
fn the_plain_text_pass_runs_once_per_database() {
    let (_dir, path, store) = somewhere();
    let id = store
        .insert_item("a", &plain("one"), "one", 1_000)
        .expect("stored");
    worked_off(&store);
    forget_the_plain_text_pass(&store);
    drop(store);

    let first = Store::open(&path).expect("opened");
    assert_eq!(queued(&first), vec![id]);
    worked_off(&first);
    drop(first);

    let second = Store::open(&path).expect("opened");
    assert!(queued(&second).is_empty());
}

#[test]
fn the_two_passes_are_remembered_apart() {
    let (_dir, path, store) = somewhere();
    let id = store
        .insert_item("a", &chrome("one"), "one", 1_000)
        .expect("stored");
    worked_off(&store);
    forget_the_pass(&store);
    drop(store);

    let reopened = Store::open(&path).expect("opened");
    assert_eq!(queued(&reopened), vec![id]);
    let passes: i64 = reopened
        .raw()
        .query_row("SELECT COUNT(*) FROM store_passes", [], |row| row.get(0))
        .expect("read");
    assert_eq!(passes, 2);
    worked_off(&reopened);
    drop(reopened);

    let again = Store::open(&path).expect("opened");
    assert!(
        queued(&again).is_empty(),
        "the plain text pass was not forgotten"
    );
}

#[test]
fn a_database_that_only_knew_the_first_pass_runs_the_plain_text_one() {
    let (_dir, path, store) = somewhere();
    let id = store
        .insert_item("a", &plain("one"), "one", 1_000)
        .expect("stored");
    worked_off(&store);
    forget_the_plain_text_pass(&store);
    let known: i64 = store
        .raw()
        .query_row(
            "SELECT COUNT(*) FROM store_passes WHERE name = ?1",
            [PROVENANCE_PASS],
            |row| row.get(0),
        )
        .expect("read");
    assert_eq!(known, 1);
    drop(store);

    let upgraded = Store::open(&path).expect("opened");
    assert_eq!(queued(&upgraded), vec![id]);
}

#[test]
fn rehashing_after_the_plain_text_pass_makes_a_marked_copy_match_a_bare_one() {
    let (_dir, _path, store) = somewhere();
    let id = store
        .insert_item("a", &chrome("one"), "one", 1_000)
        .expect("stored");
    store
        .raw()
        .execute("UPDATE items SET content_hash = 7 WHERE id = ?1", [id])
        .expect("stale");
    assert!(store.rehash(id).expect("rehashed"));
    assert_eq!(
        store.find_by_hash(&plain("one")).expect("searched"),
        Some(id)
    );
}

#[test]
fn the_passes_count_everything_they_queued_between_the_two_of_them() {
    let (_dir, _path, store) = somewhere();
    store
        .insert_item("a", &chrome("one"), "one", 1_000)
        .expect("stored");
    store
        .insert_item("b", &plain("two"), "two", 1_000)
        .expect("stored");
    store
        .insert_item("c", &plain("three"), "three", 1_000)
        .expect("stored");
    store
        .raw()
        .execute_batch("DELETE FROM pending_work; DELETE FROM store_passes;")
        .expect("cleared");

    assert_eq!(
        queue_once(store.raw()).expect("queued"),
        3,
        "the one with provenance, and the two that only have plain text"
    );
    assert_eq!(queued(&store).len(), 3);
    assert_eq!(
        queue_once(store.raw()).expect("queued"),
        0,
        "and nothing the second time"
    );
}

fn held(path: &std::path::Path) -> rusqlite::Connection {
    let other = rusqlite::Connection::open(path).expect("another hand on the history");
    other
        .execute_batch("BEGIN IMMEDIATE;")
        .expect("the write lock is taken");
    other
}

#[test]
fn a_pass_still_owed_is_left_for_the_next_open_while_another_program_holds_the_history() {
    let (_dir, path, store) = somewhere();
    let id = store
        .insert_item("a", &chrome("one"), "one", 1_000)
        .expect("stored");
    worked_off(&store);
    forget_the_pass(&store);
    drop(store);
    let other = held(&path);

    let began = std::time::Instant::now();
    let opened = Store::open(&path).expect("opened while held");
    let waited = began.elapsed();

    assert!(
        waited < std::time::Duration::from_secs(5),
        "waited {waited:?}"
    );
    assert!(queued(&opened).is_empty());
    drop(other);
    drop(opened);
    let again = Store::open(&path).expect("opened once free");
    assert_eq!(queued(&again), vec![id]);
}

#[test]
fn a_pass_that_found_the_history_busy_leaves_the_usual_wait_behind() {
    let (_dir, path, store) = somewhere();
    forget_the_pass(&store);
    let other = held(&path);

    assert!(queue_once(store.raw()).is_err());

    let wait: i64 = store
        .raw()
        .query_row("PRAGMA busy_timeout", [], |row| row.get(0))
        .expect("read");
    assert_eq!(wait, 5_000);
    drop(other);
}
