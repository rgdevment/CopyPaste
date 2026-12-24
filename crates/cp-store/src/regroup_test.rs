use super::*;
use cp_core::item::{Format, Payload};
use cp_core::kind::Kind;

fn files(paths: &str) -> Item {
    Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: "public.file-url".into(),
            payload: Payload::Inline(paths.as_bytes().to_vec()),
        }],
    }
}

#[test]
fn a_narrowed_group_keeps_its_id_and_holds_only_what_is_left() {
    let store = Store::in_memory().expect("schema");
    let id = store
        .insert_item("uuid-1", &files("a\nb\nc"), "a\nb\nc", 1)
        .expect("stored");
    store.set_files(id, 3).expect("counted");
    let left = files("a\nc");

    store
        .narrow_files(
            id,
            &Narrowed {
                item: &left,
                preview: "a\nc",
                files: 2,
                first_gone: false,
                jobs: &[],
            },
            5,
        )
        .expect("narrowed");

    assert_eq!(store.item(id).expect("read"), Some(left.clone()));
    let (count, hash): (i64, i64) = store
        .raw()
        .query_row(
            "SELECT file_count, content_hash FROM items WHERE id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("read");
    assert_eq!(count, 2);
    assert_eq!(hash, left.fingerprint() as i64);
}

#[test]
fn narrowing_what_is_gone_says_so() {
    let store = Store::in_memory().expect("schema");
    let left = files("a");
    let said = store.narrow_files(
        99,
        &Narrowed {
            item: &left,
            preview: "a",
            files: 1,
            first_gone: true,
            jobs: &[],
        },
        5,
    );
    assert!(matches!(said, Err(Error::NoSuchItem { id: 99 })));
}

fn stored(store: &Store) -> i64 {
    let id = store
        .insert_item("uuid-1", &files("a\nb\nc"), "a\nb\nc", 1)
        .expect("stored");
    store.set_files(id, 3).expect("counted");
    store.set_thumb(id, Some("thumbs/a.png"), 2).expect("thumb");
    store.set_ocr_text(id, "words", 2).expect("ocr");
    store.set_meta(id, "width", "800").expect("meta");
    store.set_meta(id, PRIVATE, "1000").expect("private");
    store
        .set_meta(id, PRIVATE_WINDOW, "firefox")
        .expect("window");
    store.enqueue(id, "ocr").expect("queued");
    id
}

fn pending(store: &Store, id: i64) -> i64 {
    store
        .raw()
        .query_row(
            "SELECT COUNT(*) FROM pending_work WHERE item_id = ?1",
            [id],
            |row| row.get(0),
        )
        .expect("count")
}

fn narrow(store: &Store, id: i64, left: &Item, preview: &str, first_gone: bool) {
    store
        .narrow_files(
            id,
            &Narrowed {
                item: left,
                preview,
                files: 2,
                first_gone,
                jobs: &[],
            },
            9,
        )
        .expect("narrowed");
}

#[test]
fn losing_the_first_file_clears_what_was_made_from_it_and_keeps_the_private_marks() {
    let store = Store::in_memory().expect("schema");
    let id = stored(&store);
    narrow(&store, id, &files("b\nc"), "b\nc", true);

    assert_eq!(store.thumb_path(id).expect("read"), None);
    assert_eq!(store.ocr_text(id).expect("read"), None);
    assert_eq!(store.meta(id, "width").expect("read"), None);
    assert_eq!(
        store.meta(id, PRIVATE).expect("read"),
        Some("1000".to_owned())
    );
    assert_eq!(
        store.meta(id, PRIVATE_WINDOW).expect("read"),
        Some("firefox".to_owned())
    );
    assert_eq!(pending(&store, id), 0);
}

#[test]
fn losing_the_first_file_lifts_a_give_up_mark_so_the_new_first_file_is_worked_on() {
    let store = Store::in_memory().expect("schema");
    let id = stored(&store);
    for _ in 0..Store::MAX_ATTEMPTS {
        store.work_failed(id, "ocr", "broken", 0).expect("failed");
    }
    store.enqueue(id, "ocr").expect("asked again");
    assert!(
        store
            .take_pending("ocr", i64::MAX, 10)
            .expect("queue")
            .is_empty(),
        "given up on the first file"
    );

    narrow(&store, id, &files("b\nc"), "b\nc", true);
    store.enqueue(id, "ocr").expect("queued");

    assert_eq!(
        store.take_pending("ocr", i64::MAX, 10).expect("queue"),
        vec![id]
    );
}

fn kind_and_group(store: &Store, id: i64) -> (Option<String>, String) {
    store
        .raw()
        .query_row(
            "SELECT kind, group_key FROM items WHERE id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("read")
}

#[test]
fn losing_the_first_file_writes_the_kind_given_and_asks_for_its_group_again() {
    let store = Store::in_memory().expect("schema");
    let id = stored(&store);
    store.set_group(id, "png").expect("grouped");
    let left = Item {
        kind: Some(Kind::File),
        ..files("b.pdf\nc")
    };

    narrow(&store, id, &left, "b.pdf\nc", true);

    assert_eq!(
        kind_and_group(&store, id),
        (Some("file".to_owned()), String::new())
    );
    let waiting = store.ungrouped(9).expect("asked");
    assert!(waiting.iter().any(|(one, _, _)| *one == id));
}

#[test]
fn losing_another_file_leaves_the_kind_and_the_group_as_they_were() {
    let store = Store::in_memory().expect("schema");
    let id = stored(&store);
    store.set_group(id, "png").expect("grouped");
    let left = Item {
        kind: Some(Kind::File),
        ..files("a\nc")
    };

    narrow(&store, id, &left, "a\nc", false);

    assert_eq!(
        kind_and_group(&store, id),
        (Some("image".to_owned()), "png".to_owned())
    );
}

#[test]
fn keeping_the_first_file_keeps_its_thumb_and_meta() {
    let store = Store::in_memory().expect("schema");
    let id = stored(&store);
    narrow(&store, id, &files("a\nc"), "a\nc", false);

    assert_eq!(
        store.thumb_path(id).expect("read"),
        Some("thumbs/a.png".to_owned())
    );
    assert_eq!(store.ocr_text(id).expect("read"), Some("words".to_owned()));
    assert_eq!(
        store.meta(id, "width").expect("read"),
        Some("800".to_owned())
    );
    assert_eq!(pending(&store, id), 1);
}

#[test]
fn narrowing_rewrites_the_preview_and_the_search_text() {
    let store = Store::in_memory().expect("schema");
    let id = stored(&store);
    narrow(&store, id, &files("b\nc"), "Bee\nCee", false);

    let (preview, search): (String, String) = store
        .raw()
        .query_row(
            "SELECT preview_text, search_text FROM items WHERE id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("read");
    assert_eq!(preview, "Bee\nCee");
    assert_eq!(search, cp_core::search::fold("Bee\nCee"));
}

#[test]
fn narrowing_a_deleted_item_says_it_is_gone() {
    let store = Store::in_memory().expect("schema");
    let id = stored(&store);
    store.mark_deleted(id, 3).expect("deleted");
    let left = files("b\nc");
    let said = store.narrow_files(
        id,
        &Narrowed {
            item: &left,
            preview: "b\nc",
            files: 2,
            first_gone: false,
            jobs: &[],
        },
        9,
    );
    assert!(matches!(said, Err(Error::NoSuchItem { .. })));
}

#[test]
fn a_narrowed_file_group_is_searchable_by_a_character_in_the_names_left() {
    let store = Store::in_memory().expect("schema");
    let id = store
        .insert_item(
            "uuid-1",
            &files("报告.txt\n数据.txt"),
            "报告.txt\n数据.txt",
            1,
        )
        .expect("stored");
    store.set_files(id, 2).expect("counted");
    let hits = |query: &str| {
        store
            .count_matching(&crate::Filter {
                query: Some(query.into()),
                ..Default::default()
            })
            .expect("counted")
    };
    assert_eq!(hits("据"), 1);

    narrow(&store, id, &files("报告.txt"), "报告.txt", false);

    assert_eq!(hits("告"), 1);
    assert_eq!(
        hits("据"),
        0,
        "what left the group is not searchable any more"
    );
}

fn english_stems(store: &Store, id: i64) -> String {
    store
        .raw()
        .query_row(
            "SELECT search_stems_en FROM items WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .expect("read")
}

#[test]
fn what_was_read_inside_the_group_stays_searchable_until_its_first_file_goes() {
    let store = Store::in_memory().expect("schema");
    let id = store
        .insert_item("uuid-1", &files("a\nb\nc"), "a\nb\nc", 1)
        .expect("stored");
    store.set_ocr_text(id, "invoices", 2).expect("ocr");
    assert!(english_stems(&store, id).contains("invoic"));

    narrow(&store, id, &files("b\nc"), "b\nc", false);
    assert!(
        english_stems(&store, id).contains("invoic"),
        "the first file is still there and so is what was read in it"
    );

    narrow(&store, id, &files("c"), "c", true);
    assert!(
        !english_stems(&store, id).contains("invoic"),
        "the first file went, and what was read in it with it"
    );
}

#[test]
fn losing_the_first_file_keeps_the_tags_and_what_is_not_a_tag_still_goes() {
    let store = Store::in_memory().expect("schema");
    let id = stored(&store);
    store.add_tag(id, "Work", 3).expect("tagged");
    store.add_tag(id, "cmds", 3).expect("tagged");
    narrow(&store, id, &files("b\nc"), "b\nc", true);

    assert_eq!(store.tags_of(id).expect("read"), vec!["cmds", "Work"]);
    assert_eq!(store.meta(id, "width").expect("read"), None);
    assert_eq!(
        store.meta(id, PRIVATE).expect("read"),
        Some("1000".to_owned())
    );
}

#[test]
fn keeping_the_first_file_keeps_the_tags_too() {
    let store = Store::in_memory().expect("schema");
    let id = stored(&store);
    store.add_tag(id, "work", 3).expect("tagged");
    narrow(&store, id, &files("a\nc"), "a\nc", false);
    assert_eq!(store.tags_of(id).expect("read"), vec!["work"]);
}

fn narrow_with(store: &Store, id: i64, left: &Item, jobs: &[&str]) -> Result<()> {
    store.narrow_files(
        id,
        &Narrowed {
            item: left,
            preview: "b\nc",
            files: 2,
            first_gone: true,
            jobs,
        },
        9,
    )
}

fn jobs_of(store: &Store, id: i64) -> Vec<String> {
    let mut asked = store
        .raw()
        .prepare("SELECT job FROM pending_work WHERE item_id = ?1 ORDER BY job")
        .expect("asked");
    asked
        .query_map([id], |row| row.get(0))
        .expect("read")
        .collect::<rusqlite::Result<_>>()
        .expect("jobs")
}

#[test]
fn the_jobs_asked_for_are_queued_as_the_group_is_narrowed() {
    let store = Store::in_memory().expect("schema");
    let id = stored(&store);

    narrow_with(&store, id, &files("b\nc"), &["thumb", "media"]).expect("narrowed");

    assert_eq!(jobs_of(&store, id), ["media", "thumb"]);
}

#[test]
fn a_job_that_cannot_be_queued_leaves_the_group_as_it_was() {
    let store = Store::in_memory().expect("schema");
    let id = stored(&store);
    let before = store.item(id).expect("read");
    store
        .raw()
        .execute_batch(
            "CREATE TEMP TRIGGER refused BEFORE INSERT ON pending_work
             WHEN NEW.job = 'media'
             BEGIN SELECT RAISE(ABORT, 'refused'); END;",
        )
        .expect("a trigger");

    let said = narrow_with(&store, id, &files("b\nc"), &["thumb", "media"]);

    assert!(said.is_err());
    assert_eq!(store.item(id).expect("read"), before);
    assert_eq!(jobs_of(&store, id), ["ocr"]);
    assert_eq!(
        store.thumb_path(id).expect("read"),
        Some("thumbs/a.png".to_owned())
    );
    assert_eq!(store.ocr_text(id).expect("read"), Some("words".to_owned()));
}

#[test]
fn the_old_thumbnail_is_gone_before_the_job_for_the_new_one_can_be_seen() {
    let dir = tempfile::tempdir().expect("a scratch folder");
    let store = Store::open(&dir.path().join("history.db")).expect("a store");
    let id = stored(&store);
    let thumb = dir.path().join("thumbs").join("1.png");
    std::fs::create_dir(dir.path().join("thumbs")).expect("a folder");
    std::fs::write(&thumb, b"the first file").expect("drawn");
    store
        .set_thumb(id, Some(&thumb.to_string_lossy()), 2)
        .expect("thumb");
    store
        .raw()
        .execute_batch(
            "CREATE TABLE owed (item INTEGER REFERENCES items(id) DEFERRABLE INITIALLY DEFERRED);
             CREATE TRIGGER refused_at_the_commit AFTER INSERT ON pending_work
             BEGIN INSERT INTO owed VALUES (-1); END;",
        )
        .expect("a trigger");

    let said = narrow_with(&store, id, &files("b\nc"), &["thumb"]);

    assert!(said.is_err(), "nothing was committed");
    assert!(!thumb.exists());
}

#[test]
fn losing_the_first_file_never_takes_the_thumbnail_of_another_history() {
    let dir = tempfile::tempdir().expect("a scratch folder");
    let store = Store::open(&dir.path().join("history.db")).expect("a store");
    let id = stored(&store);
    let theirs = dir.path().join("another").join("thumbs").join("1.png");
    std::fs::create_dir_all(theirs.parent().expect("a folder")).expect("a folder");
    std::fs::write(&theirs, b"of another history").expect("drawn");
    store
        .set_thumb(id, Some(&theirs.to_string_lossy()), 2)
        .expect("thumb");

    narrow(&store, id, &files("b\nc"), "b\nc", true);

    assert!(theirs.exists());
    assert_eq!(store.thumb_path(id).expect("read"), None);
}

#[test]
fn losing_another_file_leaves_the_thumbnail_where_it_was() {
    let dir = tempfile::tempdir().expect("a scratch folder");
    let store = Store::open(&dir.path().join("history.db")).expect("a store");
    let id = stored(&store);
    let thumb = dir.path().join("thumbs").join("1.png");
    std::fs::create_dir(dir.path().join("thumbs")).expect("a folder");
    std::fs::write(&thumb, b"the first file").expect("drawn");
    store
        .set_thumb(id, Some(&thumb.to_string_lossy()), 2)
        .expect("thumb");

    narrow(&store, id, &files("a\nc"), "a\nc", false);

    assert!(thumb.exists());
}

#[test]
fn a_blob_that_cannot_be_removed_does_not_undo_a_narrowing() {
    let dir = tempfile::tempdir().expect("a scratch folder");
    let store = Store::open(&dir.path().join("history.db")).expect("a store");
    let mut whole = files("a\nb\nc");
    whole.formats.push(Format {
        id: "public.png".into(),
        payload: Payload::Blob(vec![7; 200_000]),
    });
    let id = store
        .insert_item("uuid-1", &whole, "a\nb\nc", 1)
        .expect("stored");
    let digest = store
        .blobs_of(id)
        .expect("blobs")
        .pop()
        .expect("there is one");
    let blobs = store.blobs().expect("a blob store");
    let blob = blobs.where_it_is(&digest).expect("a real digest");
    std::fs::File::options()
        .write(true)
        .open(&blob)
        .expect("opened")
        .set_modified(std::time::UNIX_EPOCH)
        .expect("aged");
    let writable = std::fs::metadata(&blob).expect("there").permissions();
    let mut locked = writable.clone();
    locked.set_readonly(true);
    std::fs::set_permissions(&blob, locked).expect("locked");

    let said = narrow_with(&store, id, &files("b\nc"), &[]);
    let still_refuses = blobs.remove_if_settled(&digest).is_err();
    std::fs::set_permissions(&blob, writable).expect("unlocked");

    assert!(still_refuses, "the obstacle is one the removal trips on");
    said.expect("what was written stands");
    assert_eq!(store.item(id).expect("read"), Some(files("b\nc")));
    assert!(blob.exists());
}

#[test]
fn a_history_held_by_another_writer_is_told_apart_as_busy() {
    let dir = tempfile::tempdir().expect("a scratch folder");
    let db = dir.path().join("history.db");
    let store = Store::open(&db).expect("a store");
    let id = stored(&store);
    store
        .raw()
        .busy_timeout(std::time::Duration::from_millis(5))
        .expect("a short wait");
    let other = rusqlite::Connection::open(&db).expect("another connection");
    other
        .execute_batch("BEGIN IMMEDIATE;")
        .expect("the write lock is taken");

    let held = narrow_with(&store, id, &files("b\nc"), &[]);
    other.execute_batch("ROLLBACK;").expect("let go");
    let missing = narrow_with(&store, id + 100, &files("b\nc"), &[]);

    assert!(held.expect_err("held").is_busy());
    assert!(!missing.expect_err("not there").is_busy());
}
