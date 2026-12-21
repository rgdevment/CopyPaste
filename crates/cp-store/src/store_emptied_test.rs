use super::*;
use crate::Policy;
use cp_core::item::{Format, Item, Payload, SYNTHETIC_TEXT};
use cp_core::kind::Kind;
use std::path::Path;

const TRACE: &str = "trace-of-it.example";

fn link() -> Item {
    Item {
        kind: Some(Kind::Link),
        formats: vec![Format {
            id: SYNTHETIC_TEXT.into(),
            payload: Payload::Inline(format!("https://{TRACE}/page").into_bytes()),
        }],
    }
}

fn kept_link() -> (tempfile::TempDir, Store, i64) {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("opened");
    let id = store
        .insert_item("a-link", &link(), &format!("https://{TRACE}/page"), 1_000)
        .expect("stored");
    store.set_group(id, TRACE).expect("grouped");
    store.set_files(id, 3).expect("counted");
    store.set_color(id, 4, 1_100).expect("coloured");
    store.set_pinned(id, true, 1_200).expect("pinned");
    store.record_paste(id, 1_300).expect("pasted");
    (dir, store, id)
}

fn on_disk_still_says(dir: &Path, what: &str) -> bool {
    ["history.db", "history.db-wal"].iter().any(|name| {
        std::fs::read(dir.join(name)).is_ok_and(|bytes| {
            bytes
                .windows(what.len())
                .any(|some| some == what.as_bytes())
        })
    })
}

fn told_of(store: &Store, id: i64) -> (String, Option<String>, Option<i64>, i64, i64, i64) {
    store
        .raw()
        .query_row(
            "SELECT group_key, kind, file_count, card_color, paste_count, pinned
             FROM items WHERE id = ?1",
            [id],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .expect("the row is there")
}

fn nothing() -> (String, Option<String>, Option<i64>, i64, i64, i64) {
    (String::new(), None, None, 0, 0, 0)
}

#[test]
fn an_emptied_row_keeps_nothing_of_what_it_held_and_neither_does_the_file() {
    let (dir, store, id) = kept_link();
    store.checkpoint().expect("written");
    assert!(on_disk_still_says(dir.path(), TRACE));
    store.mark_deleted(id, 2_000).expect("deleted");
    assert_eq!(told_of(&store, id), nothing());
    assert!(!on_disk_still_says(dir.path(), TRACE));
}

#[test]
fn work_that_lands_late_writes_nothing_on_an_emptied_row() {
    let (dir, store, id) = kept_link();
    store.mark_deleted(id, 2_000).expect("deleted");
    store.set_group(id, TRACE).expect("asked");
    store.set_files(id, 7).expect("asked");
    store.set_meta(id, "title", TRACE).expect("asked");
    store.set_source(id, TRACE, 2_100).expect("asked");
    store.set_label(id, Some(TRACE), 2_100).expect("asked");
    store.set_thumb(id, Some(TRACE), 2_100).expect("asked");
    store.set_color(id, 2, 2_100).expect("asked");
    store.set_pinned(id, true, 2_100).expect("asked");
    store.record_paste(id, 2_100).expect("asked");
    store.enqueue(id, "ocr").expect("asked");
    assert_eq!(told_of(&store, id), nothing());
    assert!(store.all_meta(id).expect("read").is_empty());
    assert!(store.thumb_path(id).expect("read").is_none());
    let queued: i64 = store
        .raw()
        .query_row("SELECT COUNT(*) FROM pending_work", [], |row| row.get(0))
        .expect("counted");
    assert_eq!(queued, 0);
    store.checkpoint().expect("written");
    assert!(!on_disk_still_says(dir.path(), TRACE));
}

#[test]
fn a_sweep_empties_the_rows_an_earlier_version_left_half_full() {
    let (dir, store, id) = kept_link();
    let live = store
        .insert_text("live", "https://still-here.example", 1_500)
        .expect("stored");
    store
        .set_group(live, "still-here.example")
        .expect("grouped");
    store.set_meta(id, "title", TRACE).expect("noted");
    store
        .raw()
        .execute(
            "UPDATE items SET deleted_at = 2000, preview_text = '', search_text = '',
                    search_stems_en = '', search_stems_es = '' WHERE id = ?1",
            [id],
        )
        .expect("as it was left");
    store
        .raw()
        .execute("DELETE FROM item_formats WHERE item_id = ?1", [id])
        .expect("as it was left");
    store.sweep(&Policy::default(), 3_000).expect("swept");
    assert_eq!(told_of(&store, id), nothing());
    assert!(store.all_meta(id).expect("read").is_empty());
    assert!(!on_disk_still_says(dir.path(), TRACE));
    assert_eq!(told_of(&store, live).0, "still-here.example");
    let (uuid, gone): (String, i64) = store
        .raw()
        .query_row(
            "SELECT uuid, deleted_at FROM items WHERE id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("the row stays, so what was deleted does not come back");
    assert_eq!((uuid.as_str(), gone), ("a-link", 2_000));
}

#[test]
fn what_sorts_or_undoes_stays_in_memory() {
    let (_dir, store, _) = kept_link();
    let where_to: i64 = store
        .raw()
        .query_row("PRAGMA temp_store", [], |row| row.get(0))
        .expect("read");
    assert_eq!(where_to, 2);
}
