use super::*;

fn quietly(_what: &str) {}
use cp_core::item::{Format, Item, Payload, SYNTHETIC_IMAGE, SYNTHETIC_TEXT};
use cp_core::kind::Kind;

fn text(what: &str) -> Item {
    Item {
        kind: Some(Kind::Text),
        formats: vec![Format {
            id: SYNTHETIC_TEXT.into(),
            payload: Payload::Inline(what.as_bytes().to_vec()),
        }],
    }
}

fn heavy() -> Item {
    Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: SYNTHETIC_IMAGE.into(),
            payload: Payload::Blob(vec![7u8; cp_core::item::INLINE_UP_TO + 64]),
        }],
    }
}

#[cfg(target_os = "windows")]
fn files(paths: &[&str]) -> Item {
    Item {
        kind: Some(Kind::File),
        formats: vec![Format {
            id: "CF_HDROP".into(),
            payload: Payload::Inline(paths.join("\0").into_bytes()),
        }],
    }
}

#[cfg(not(target_os = "windows"))]
fn files(paths: &[&str]) -> Item {
    let urls = paths
        .iter()
        .map(|path| format!("file://{path}"))
        .collect::<Vec<_>>()
        .join("\n");
    Item {
        kind: Some(Kind::File),
        formats: vec![Format {
            id: "public.file-url".into(),
            payload: Payload::Inline(urls.into_bytes()),
        }],
    }
}

fn somewhere(name: &str) -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join(name)).expect("opened");
    (dir, store)
}

#[test]
fn a_fake_secret_crosses_a_backup_without_being_redacted() {
    let (there, store) = somewhere("history.db");
    let secret = "AKIAFAKEFAKEFAKEFAKE";
    store
        .insert_item("uuid-secret", &text(secret), secret, 1_000)
        .expect("stored");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 1_000).expect("exported");
    drop(store);

    let (_here, landed) = somewhere("history.db");
    let brought = bring(&backup, &landed, 5_000, &quietly).expect("imported");
    assert_eq!(brought.added, 1);
    let id = landed
        .find_by_hash(&text(secret))
        .expect("searched")
        .expect("is here");
    let payload = landed
        .payload_of(id, SYNTHETIC_TEXT)
        .expect("read")
        .expect("the text is there");
    assert_eq!(
        payload,
        secret.as_bytes(),
        "a backup is a full, unfiltered copy; nothing here recognises or strips a secret \
         before it is written to the .cpbackup file"
    );
}

#[test]
fn what_was_kept_travels_whole_from_one_machine_to_another() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("one", &text("the first thing"), "the first thing", 1_000)
        .expect("stored");
    let heavy_id = store
        .insert_item("two", &heavy(), "", 2_000)
        .expect("stored");
    store.set_pinned(heavy_id, true, 2_000).expect("pinned");
    let backup = there.path().join("mine.cpbackup");
    let made = write(&store, &backup, 3_000).expect("exported");
    assert_eq!(made.items, 2);
    assert_eq!(made.blobs, 1, "the blob had to travel along");
    assert!(made.bytes > 0);
    drop(store);

    let taken = read(&backup).expect("read");
    assert_eq!(taken.format, FORMAT);
    assert_eq!(taken.items, 2);
    assert_eq!(taken.written_at, 3_000);

    let (_here, landed) = somewhere("history.db");
    let brought = bring(&backup, &landed, 4_000, &quietly).expect("imported");
    assert_eq!(brought.added, 2);
    assert_eq!(brought.already, 0);
    assert_eq!(landed.count().expect("counted"), 2);
    let page = landed
        .list(&crate::Filter::default(), 10, None)
        .expect("listed");
    let picture = page
        .rows
        .iter()
        .find(|one| one.kind == Some(Kind::Image))
        .expect("the image arrived");
    assert!(picture.pinned, "what was pinned is still pinned");
    let payload = landed
        .payload_of(picture.id, SYNTHETIC_IMAGE)
        .expect("read")
        .expect("the blob is there");
    assert_eq!(payload.len(), cp_core::item::INLINE_UP_TO + 64);
}

#[test]
fn importing_adds_and_never_takes_away_what_was_already_there() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("one", &text("from the backup"), "from the backup", 1_000)
        .expect("stored");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 1_000).expect("exported");
    drop(store);

    let (_here, landed) = somewhere("history.db");
    for (at, what) in [(1, "one"), (2, "two"), (3, "three")] {
        landed
            .insert_item(&format!("v{at}"), &text(what), what, at)
            .expect("stored");
    }
    let brought = bring(&backup, &landed, 5_000, &quietly).expect("imported");
    assert_eq!(brought.added, 1);
    assert_eq!(
        landed.count().expect("counted"),
        4,
        "none of what was already there went away"
    );
}

#[test]
fn the_same_copy_brought_twice_does_not_double_anything() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("one", &text("something"), "something", 1_000)
        .expect("stored");
    store
        .insert_item("two", &text("something else"), "something else", 2_000)
        .expect("stored");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 1_000).expect("exported");
    drop(store);

    let (_here, landed) = somewhere("history.db");
    let first = bring(&backup, &landed, 3_000, &quietly).expect("imported");
    let again = bring(&backup, &landed, 4_000, &quietly).expect("imported again");
    assert_eq!(first.added, 2);
    assert_eq!(again.added, 0);
    assert_eq!(again.already, 2);
    assert_eq!(landed.count().expect("counted"), 2);
}

#[test]
fn a_uuid_already_used_by_different_content_arrives_under_a_fresh_one() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item(
            "shared-uuid",
            &text("from the backup"),
            "from the backup",
            1_000,
        )
        .expect("stored");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 1_000).expect("exported");
    drop(store);

    let (_here, landed) = somewhere("history.db");
    landed
        .insert_item(
            "shared-uuid",
            &text("already here, but different"),
            "already here, but different",
            500,
        )
        .expect("stored");

    let brought = bring(&backup, &landed, 5_000, &quietly).expect("imported");
    assert_eq!(
        brought.refused, 0,
        "a name that is taken is not a reason to lose a copy"
    );
    assert_eq!(brought.added, 1);
    assert_eq!(
        landed.count().expect("counted"),
        2,
        "they are different copies and both are kept"
    );
    let names: Vec<String> = landed
        .raw()
        .prepare("SELECT uuid FROM items ORDER BY uuid")
        .expect("prepared")
        .query_map([], |row| row.get(0))
        .expect("queried")
        .collect::<rusqlite::Result<_>>()
        .expect("read");
    assert!(names.contains(&"shared-uuid".to_owned()));
    assert!(
        names.iter().any(|one| one != "shared-uuid"),
        "the one that arrived got an identity of its own: {names:?}"
    );
}

#[test]
fn a_backup_truncated_halfway_is_refused_not_read_as_garbage() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("one", &text("something"), "something", 1_000)
        .expect("stored");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 1_000).expect("exported");
    drop(store);

    let full_len = std::fs::metadata(&backup).expect("metadata").len();
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(&backup)
        .expect("opened");
    file.set_len(full_len / 2).expect("truncated");
    drop(file);

    assert!(
        read(&backup).is_err(),
        "a backup cut in half must be refused, not read as a shorter history"
    );
}

#[test]
fn a_copy_refuses_to_be_written_over_the_history_it_is_copying() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("one", &text("what is there"), "what is there", 1_000)
        .expect("stored");
    let live = there.path().join("history.db");
    assert!(
        matches!(write(&store, &live, 2_000), Err(Error::OntoItself)),
        "the history cannot be its own copy"
    );
    assert_eq!(store.count().expect("counted"), 1, "and it is still whole");
    drop(store);
    assert_eq!(
        Store::open(&live)
            .expect("reopened")
            .count()
            .expect("counted"),
        1,
        "reopening it from disk confirms it"
    );
}

#[test]
fn a_file_that_can_no_longer_be_found_still_travels_and_still_arrives() {
    let (there, store) = somewhere("history.db");
    let id = store
        .insert_item("one", &files(&["/tmp/gone.txt"]), "/tmp/gone.txt", 1_000)
        .expect("stored");
    store.mark_broken(id, 2_000).expect("marked broken");
    let backup = there.path().join("mine.cpbackup");
    assert_eq!(write(&store, &backup, 3_000).expect("exported").items, 1);
    drop(store);

    let (_here, landed) = somewhere("history.db");
    let brought = bring(&backup, &landed, 4_000, &quietly).expect("imported");
    assert_eq!(
        brought.added, 1,
        "what is broken does not get left out silently"
    );
    assert_eq!(landed.count().expect("counted"), 1);
}

#[test]
fn a_backup_that_cannot_be_written_does_not_take_the_previous_one_with_it() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item(
            "one",
            &text("what was already there"),
            "what was already there",
            1_000,
        )
        .expect("stored");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 1_000).expect("exported");
    let before = std::fs::read(&backup).expect("read");

    let nowhere = there.path().join("dead-end");
    std::fs::write(&nowhere, b"I am not a folder").expect("written");
    assert!(
        write(&store, &nowhere.join("another.cpbackup"), 2_000).is_err(),
        "writing inside a file cannot end well"
    );
    assert_eq!(
        std::fs::read(&backup).expect("read"),
        before,
        "the previous copy is still whole"
    );
}

#[test]
fn a_half_written_backup_never_takes_the_name_of_the_good_one() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("one", &text("something"), "something", 1_000)
        .expect("stored");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 1_000).expect("exported");
    assert!(backup.exists());
    assert!(
        !there.path().join("mine.cpbackup.part").exists(),
        "the half-written file does not stick around"
    );
    assert!(read(&backup).is_ok(), "what is left behind is readable");
}

#[test]
fn a_backup_says_where_it_was_made_so_the_other_system_can_warn() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("one", &text("something"), "something", 1_000)
        .expect("stored");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 1_000).expect("exported");
    assert_eq!(
        read(&backup).expect("read").platform.as_deref(),
        Some(WHERE_IT_WAS_MADE)
    );

    let (_here, landed) = somewhere("history.db");
    let brought = bring(&backup, &landed, 2_000, &quietly).expect("imported");
    assert!(!brought.from_elsewhere, "it comes from this very platform");
}

#[test]
fn a_blob_the_sweep_took_before_it_could_travel_is_counted_and_not_hidden() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("one", &heavy(), "", 1_000)
        .expect("stored");
    for digest in std::fs::read_dir(there.path().join("blobs"))
        .expect("blobs")
        .filter_map(|one| one.ok())
    {
        let _ = std::fs::remove_dir_all(digest.path());
    }
    let backup = there.path().join("mine.cpbackup");
    let made = write(&store, &backup, 2_000).expect("exported");
    assert_eq!(made.blobs, 0);
    assert_eq!(
        made.missing, 1,
        "what went missing gets counted, not hidden"
    );
}

#[test]
fn what_was_opened_to_read_a_backup_is_swept_when_it_is_done() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("one", &text("something"), "something", 1_000)
        .expect("stored");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 1_000).expect("exported");
    drop(store);

    let dir = {
        let opened = Opened::of(&backup, None, there.path()).expect("opened");
        assert!(
            opened.db.exists(),
            "the copy gets materialised so it can be read"
        );
        opened.crib.dir.clone()
    };
    assert!(!dir.exists(), "the opened copy stayed on disk");
}

#[test]
fn what_is_brought_in_is_a_history_and_not_a_backup() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("one", &text("something"), "something", 1_000)
        .expect("stored");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 1_000).expect("exported");
    drop(store);

    let (_here, landed) = somewhere("history.db");
    bring(&backup, &landed, 2_000, &quietly).expect("imported");
    let left: i64 = landed
        .raw()
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name LIKE 'backup_%'",
            [],
            |row| row.get(0),
        )
        .expect("counted");
    assert_eq!(left, 0);
}

#[test]
fn a_file_that_is_not_a_backup_is_refused_before_anything_is_touched() {
    let dir = tempfile::tempdir().expect("a folder");
    let stranger = dir.path().join("anything.cpbackup");
    std::fs::write(&stranger, b"I am not a database").expect("written");
    assert!(read(&stranger).is_err());

    let plain = dir.path().join("plain.db");
    let store = Store::open(&plain).expect("opened");
    store
        .insert_item("one", &text("something"), "something", 1_000)
        .expect("stored");
    drop(store);
    assert!(
        matches!(read(&plain), Err(Error::NotABackup)),
        "a loose database is not a backup"
    );

    let (_here, landed) = somewhere("history.db");
    landed
        .insert_item("mine", &text("mine"), "mine", 1_000)
        .expect("stored");
    assert!(bring(&plain, &landed, 2_000, &quietly).is_err());
    assert_eq!(
        landed.count().expect("counted"),
        1,
        "what was theirs is still there"
    );
}

#[test]
fn exporting_twice_over_the_same_file_simply_writes_it_again() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("one", &text("something"), "something", 1_000)
        .expect("stored");
    let backup = there.path().join("mine.cpbackup");
    let first = write(&store, &backup, 1_000).expect("exported");
    store
        .insert_item("two", &text("something else"), "something else", 2_000)
        .expect("stored");
    let again = write(&store, &backup, 2_000).expect("exported again");
    assert_eq!(first.items, 1);
    assert_eq!(again.items, 2);
    assert_eq!(read(&backup).expect("read").items, 2);
}

#[test]
fn an_empty_history_still_makes_a_backup_that_can_be_brought_back() {
    let (there, store) = somewhere("history.db");
    let backup = there.path().join("empty.cpbackup");
    let made = write(&store, &backup, 1_000).expect("exported");
    assert_eq!(made.items, 0);
    assert_eq!(made.blobs, 0);
    drop(store);

    let (_here, landed) = somewhere("history.db");
    let brought = bring(&backup, &landed, 2_000, &quietly).expect("imported");
    assert_eq!(brought.added, 0);
    assert_eq!(landed.count().expect("counted"), 0);
}

fn a_backup_saying(key: &str, value: u32) -> (tempfile::TempDir, std::path::PathBuf) {
    let (there, store) = somewhere("history.db");
    store
        .insert_item(
            "one",
            &text("from a later version"),
            "from a later version",
            1_000,
        )
        .expect("stored");
    let at = there.path().join("later.cpbackup");
    write(&store, &at, 2_000).expect("exported");
    drop(store);
    let db = Connection::open(&at).expect("opened");
    db.execute(
        "UPDATE backup_note SET value = ?1 WHERE key = ?2",
        rusqlite::params![value.to_string(), key],
    )
    .expect("aged");
    drop(db);
    (there, at)
}

#[test]
fn a_backup_from_a_later_format_is_refused_instead_of_half_read() {
    let (_there, at) = a_backup_saying("format", FORMAT + 1);
    match read(&at) {
        Err(Error::BackupFromTheFuture { found, supported }) => {
            assert_eq!(found, FORMAT + 1);
            assert_eq!(supported, FORMAT);
        }
        other => panic!("a backup written by a later version gave {other:?}"),
    }
}

#[test]
fn a_backup_whose_schema_is_ahead_is_refused_before_anything_is_written() {
    let (_there, at) = a_backup_saying("schema", crate::SCHEMA_VERSION + 1);
    let (_here, landed) = somewhere("landing.db");
    match bring(&at, &landed, 3_000, &quietly) {
        Err(Error::FromTheFuture { found, supported }) => {
            assert_eq!(found, crate::SCHEMA_VERSION + 1);
            assert_eq!(supported, crate::SCHEMA_VERSION);
        }
        other => panic!("a backup from a later schema gave {other:?}"),
    }
    assert_eq!(
        landed
            .list(&crate::Filter::default(), 10, None)
            .expect("listed")
            .rows
            .len(),
        0,
        "and the history it would have landed in is untouched"
    );
}

#[test]
fn everything_the_schema_knows_how_to_keep_crosses_a_backup() {
    let (there, store) = somewhere("history.db");
    let id = store
        .insert_item(
            "uuid-rich",
            &text("worth keeping whole"),
            "worth keeping",
            1_000,
        )
        .expect("stored");
    store.set_source(id, "explorer", 1_100).expect("app");
    store
        .set_label(id, Some("the one I reuse"), 1_200)
        .expect("label");
    store.set_color(id, 3, 1_300).expect("colour");
    store.set_pinned(id, true, 1_400).expect("pinned");
    store.set_group(id, "example.com").expect("group");
    store.set_files(id, 3).expect("files");
    store
        .set_ocr_text(id, "words read inside it", 1_500)
        .expect("ocr");
    store.set_meta(id, "width", "1920").expect("meta");
    store.set_meta(id, "height", "1080").expect("meta");
    store.record_paste(id, 1_600).expect("pasted");
    store.record_paste(id, 1_700).expect("pasted again");
    let before = only_row(&store);

    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 2_000).expect("exported");
    drop(store);

    let (_here, landed) = somewhere("history.db");
    let brought = bring(&backup, &landed, 5_000, &quietly).expect("imported");
    assert_eq!(brought.added, 1);

    let after = only_row(&landed);
    assert_eq!(after.app, before.app, "where it was copied from");
    assert_eq!(after.label, before.label, "the name the person gave it");
    assert_eq!(after.color, before.color, "its colour");
    assert_eq!(after.pinned, before.pinned, "that it was pinned");
    assert_eq!(after.group, before.group, "the group it belongs to");
    assert_eq!(before.files, Some(3));
    assert_eq!(after.files, before.files, "how many files it holds");
    assert_eq!(
        after.paste_count, before.paste_count,
        "how often it was used"
    );
    assert_eq!(
        after.last_used_at, before.last_used_at,
        "when it was last used"
    );
    assert_eq!(
        after.modified_at, before.modified_at,
        "when it last changed"
    );
    assert_eq!(after.created_at, before.created_at, "when it was copied");
    let id = after.id;
    assert_eq!(
        landed.ocr_text(id).expect("read").as_deref(),
        Some("words read inside it"),
        "what was read inside the image"
    );
    assert_eq!(
        landed.all_meta(id).expect("read"),
        vec![
            ("height".to_owned(), "1080".to_owned()),
            ("width".to_owned(), "1920".to_owned())
        ],
        "its measurements"
    );
}

fn only_row(store: &Store) -> crate::Listed {
    let page = store
        .list(&everything(), Store::PAGE, None)
        .expect("listed");
    assert_eq!(page.rows.len(), 1);
    page.rows.into_iter().next().expect("one row")
}

#[test]
#[ignore = "needs a real history: CP_REAL_DB=<path to history.db> cargo test -p cp-store -- --ignored"]
fn a_real_history_crosses_a_backup_without_losing_what_it_knows() {
    let Ok(said) = std::env::var("CP_REAL_DB") else {
        panic!("point CP_REAL_DB at a copy of a real history.db");
    };
    let mine = std::path::PathBuf::from(said);
    let source = Store::open(&mine).expect("the history opens");
    let before = measured(&source);
    assert!(
        before.items > 100,
        "this is meant for a history with some life in it"
    );

    let dir = tempfile::tempdir().expect("a folder");
    let backup = dir.path().join("mine.cpbackup");
    write(&source, &backup, 9_000).expect("exported");
    drop(source);

    let landed = Store::open(&dir.path().join("brought").join("history.db")).expect("a fresh one");
    let brought = bring(&backup, &landed, 9_100, &|what| println!("    {what}")).expect("imported");
    let after = measured(&landed);

    println!("    items {} -> {}", before.items, after.items);
    println!("    con grupo {} -> {}", before.grouped, after.grouped);
    println!("    con recencia {} -> {}", before.used, after.used);
    println!("    pegados {} -> {}", before.pastes, after.pastes);
    println!("    fijados {} -> {}", before.pinned, after.pinned);
    println!("    con nombre {} -> {}", before.labelled, after.labelled);
    println!(
        "    con procedencia {} -> {}",
        before.sourced, after.sourced
    );
    println!("    con medidas {} -> {}", before.meta, after.meta);
    println!("    con texto leido {} -> {}", before.ocr, after.ocr);
    println!("    rechazados {}", brought.refused);

    assert_eq!(
        brought.refused, 0,
        "nothing may be dropped without a reason"
    );
    assert_eq!(after.items, before.items, "every item arrives");
    assert_eq!(after.grouped, before.grouped, "the groups arrive");
    assert_eq!(
        after.used, before.used,
        "when each one was last used arrives"
    );
    assert_eq!(
        after.pastes, before.pastes,
        "how often each was used arrives"
    );
    assert_eq!(after.pinned, before.pinned, "what was pinned stays pinned");
    assert_eq!(after.labelled, before.labelled, "the names arrive");
    assert_eq!(
        after.sourced, before.sourced,
        "where each came from arrives"
    );
    assert_eq!(after.meta, before.meta, "the measurements arrive");
    assert_eq!(after.ocr, before.ocr, "what was read inside arrives");
}

#[cfg(test)]
struct Counted {
    items: i64,
    grouped: i64,
    used: i64,
    pastes: i64,
    pinned: i64,
    labelled: i64,
    sourced: i64,
    meta: i64,
    ocr: i64,
}

#[cfg(test)]
fn measured(store: &Store) -> Counted {
    let one = |sql: &str| -> i64 {
        store
            .raw()
            .query_row(sql, [], |row| row.get(0))
            .expect("counted")
    };
    Counted {
        items: one("SELECT COUNT(*) FROM items WHERE deleted_at IS NULL"),
        grouped: one("SELECT COUNT(*) FROM items WHERE deleted_at IS NULL AND group_key <> ''"),
        used: one(
            "SELECT COUNT(*) FROM items WHERE deleted_at IS NULL AND last_used_at IS NOT NULL",
        ),
        pastes: one("SELECT COALESCE(SUM(paste_count), 0) FROM items WHERE deleted_at IS NULL"),
        pinned: one("SELECT COUNT(*) FROM items WHERE deleted_at IS NULL AND pinned = 1"),
        labelled: one("SELECT COUNT(*) FROM items WHERE deleted_at IS NULL AND label IS NOT NULL"),
        sourced: one(
            "SELECT COUNT(*) FROM items WHERE deleted_at IS NULL AND app_source IS NOT NULL",
        ),
        meta: one("SELECT COUNT(*) FROM item_meta"),
        ocr: one("SELECT COUNT(*) FROM items WHERE deleted_at IS NULL AND ocr_text IS NOT NULL"),
    }
}

#[test]
fn what_was_kept_privately_never_reaches_a_backup() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("open", &text("open"), "open", 1_000)
        .expect("stored");
    let secret = store
        .insert_private("closed", &text("closed"), "closed", 2_000, None)
        .expect("stored");
    store.set_meta(secret, "note", "hidden").expect("meta");
    let backup = there.path().join("mine.cpbackup");
    let made = write(&store, &backup, 3_000).expect("exported");
    assert_eq!(made.items, 1);
    assert_eq!(read(&backup).expect("read").items, 1);

    let copy = Connection::open(&backup).expect("opened");
    let count = |sql: &str| -> i64 { copy.query_row(sql, [], |row| row.get(0)).expect("counted") };
    assert_eq!(count("SELECT COUNT(*) FROM items"), 1);
    assert_eq!(count("SELECT COUNT(*) FROM item_formats"), 1);
    assert_eq!(count("SELECT COUNT(*) FROM item_meta"), 0);
    drop(copy);
    drop(store);

    let (_here, landed) = somewhere("history.db");
    let brought = bring(&backup, &landed, 5_000, &quietly).expect("imported");
    assert_eq!(brought.added, 1);
    assert!(
        landed
            .find_by_hash(&text("open"))
            .expect("searched")
            .is_some()
    );
    assert!(
        landed
            .find_by_hash(&text("closed"))
            .expect("searched")
            .is_none()
    );
}

#[test]
fn a_private_twin_is_made_regular_by_a_backup_and_nothing_is_added() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("open", &text("twin"), "twin", 1_000)
        .expect("stored");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 2_000).expect("exported");
    drop(store);

    let (_here, landed) = somewhere("history.db");
    let twin = landed
        .insert_private("closed", &text("twin"), "twin", 3_000, Some("1:2:3"))
        .expect("stored");
    let brought = bring(&backup, &landed, 4_000, &quietly).expect("imported");
    assert_eq!(brought.added, 0);
    assert_eq!(
        landed.find_kept(&text("twin")).expect("searched"),
        Some(crate::Found {
            id: twin,
            private: false
        })
    );
    assert_eq!(landed.count().expect("counted"), 1);
}

fn seeded(rows: &[(&str, &str, i64)]) -> (tempfile::TempDir, Store) {
    let (dir, store) = somewhere("history.db");
    for (uuid, what, at) in rows {
        store
            .insert_item(uuid, &text(what), what, *at)
            .expect("stored");
    }
    (dir, store)
}

#[test]
fn merging_without_a_mark_brings_everything_once() {
    let (_there, from) = seeded(&[("a", "one", 10), ("b", "two", 20)]);
    let (_here, into) = somewhere("history.db");
    let first = merge(&from, &into, None, 5_000, &quietly).expect("merged");
    assert_eq!((first.added, first.already, first.refused), (2, 0, 0));
    let again = merge(&from, &into, None, 6_000, &quietly).expect("merged again");
    assert_eq!((again.added, again.already), (0, 2));
    assert_eq!(into.count().expect("counted"), 2);
}

#[test]
fn merging_with_a_mark_skips_what_is_at_or_before_it() {
    let (_there, from) = seeded(&[("a", "old", 10), ("b", "edge", 20), ("c", "fresh", 30)]);
    let (_here, into) = somewhere("history.db");
    let brought = merge(&from, &into, Some(20), 5_000, &quietly).expect("merged");
    assert_eq!(brought.added, 1);
    assert_eq!(brought.already, 0, "skipped rows are not even looked at");
    assert_eq!(into.count().expect("counted"), 1);
    assert!(into.find_by_hash(&text("fresh")).expect("found").is_some());
    assert!(into.find_by_hash(&text("edge")).expect("found").is_none());
}

#[test]
fn merging_never_removes_or_duplicates_what_the_target_already_has() {
    let (_there, from) = seeded(&[("a", "same", 10), ("b", "new", 20)]);
    let (_here, into) = seeded(&[("x", "same", 1), ("y", "mine", 2)]);
    let brought = merge(&from, &into, None, 5_000, &quietly).expect("merged");
    assert_eq!((brought.added, brought.already), (1, 1));
    assert_eq!(into.count().expect("counted"), 3);
    assert!(!brought.from_elsewhere);
}

const SOME_WORK: u8 = 10;

fn secret(said: &str) -> SecretString {
    password(said.to_owned())
}

fn kept_text(name: &str, what: &str) -> (tempfile::TempDir, Store) {
    let (dir, store) = somewhere(name);
    store
        .insert_item("one", &text(what), what, 1_000)
        .expect("stored");
    (dir, store)
}

fn sealed_backup(dir: &tempfile::TempDir, store: &Store, said: &str) -> std::path::PathBuf {
    let backup = dir.path().join("mine.cpbackup");
    sealed_at(store, &backup, 2_000, &secret(said), SOME_WORK).expect("sealed");
    backup
}

fn cribs_in(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .expect("listed")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(CRIB))
        .collect()
}

fn leftovers_in(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .expect("listed")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(CRIB) || name.ends_with(".part"))
        .collect()
}

fn changed(path: &Path, change: impl FnOnce(&mut Vec<u8>)) {
    let mut bytes = std::fs::read(path).expect("read");
    change(&mut bytes);
    std::fs::write(path, bytes).expect("written");
}

#[test]
fn a_sealed_backup_comes_back_whole_with_the_right_password() {
    let (there, store) = somewhere("history.db");
    store
        .insert_item("one", &text("the first thing"), "the first thing", 1_000)
        .expect("stored");
    let heavy_id = store
        .insert_item("two", &heavy(), "", 2_000)
        .expect("stored");
    store.set_pinned(heavy_id, true, 2_000).expect("pinned");
    let backup = there.path().join("mine.cpbackup");
    let made = sealed_at(
        &store,
        &backup,
        3_000,
        &secret("correct horse battery"),
        SOME_WORK,
    )
    .expect("sealed");
    assert_eq!(made.items, 2);
    assert_eq!(made.blobs, 1);
    assert_eq!(made.bytes, weighed(&backup));
    drop(store);

    let (here, landed) = somewhere("history.db");
    let brought = bring_with(
        &backup,
        Some(&secret("correct horse battery")),
        &landed,
        4_000,
        &quietly,
    )
    .expect("restored");
    assert_eq!(brought.added, 2);
    assert_eq!(brought.blobs, 1);
    assert_eq!(landed.count().expect("counted"), 2);
    let page = landed
        .list(&crate::Filter::default(), 10, None)
        .expect("listed");
    let picture = page
        .rows
        .iter()
        .find(|row| row.pinned)
        .expect("the pinned image arrived");
    let payload = landed
        .payload_of(picture.id, SYNTHETIC_IMAGE)
        .expect("read")
        .expect("the blob is there");
    assert_eq!(payload.len(), cp_core::item::INLINE_UP_TO + 64);
    assert!(leftovers_in(here.path()).is_empty());
}

#[test]
fn a_sealed_backup_shows_only_the_age_header_and_no_sqlite_inside() {
    let (there, store) = kept_text("history.db", "a very private sentence");
    let backup = sealed_backup(&there, &store, "correct horse battery");
    let bytes = std::fs::read(&backup).expect("read");
    assert!(bytes.starts_with(SEALED));
    assert!(is_sealed(&backup).expect("checked"));
    let has = |needle: &[u8]| bytes.windows(needle.len()).any(|window| window == needle);
    assert!(!has(b"SQLite format 3"), "the plain header leaked");
    assert!(!has(b"a very private sentence"), "the text leaked");
    assert!(!has(b"backup_note"), "the table names leaked");
}

#[test]
fn a_plain_backup_is_not_taken_for_a_sealed_one() {
    let (there, store) = kept_text("history.db", "something");
    let backup = there.path().join("plain.cpbackup");
    write(&store, &backup, 1_000).expect("exported");
    assert!(!is_sealed(&backup).expect("checked"));
}

#[test]
fn reading_a_sealed_backup_says_it_is_sealed() {
    let (there, store) = kept_text("history.db", "something");
    let backup = sealed_backup(&there, &store, "correct horse battery");
    assert!(matches!(read(&backup), Err(Error::Sealed)));
}

#[test]
fn restoring_a_sealed_backup_without_a_password_says_sealed_and_touches_nothing() {
    let (there, store) = kept_text("history.db", "something");
    let backup = sealed_backup(&there, &store, "correct horse battery");
    drop(store);

    let (here, landed) = somewhere("history.db");
    landed
        .insert_item("mine", &text("already here"), "already here", 500)
        .expect("stored");
    let result = bring(&backup, &landed, 4_000, &quietly);
    assert!(matches!(result, Err(Error::Sealed)));
    let result = bring_with(&backup, None, &landed, 4_000, &quietly);
    assert!(matches!(result, Err(Error::Sealed)));
    assert_eq!(landed.count().expect("counted"), 1);
    assert!(leftovers_in(here.path()).is_empty());
}

#[test]
fn a_wrong_password_is_refused_and_touches_nothing() {
    let (there, store) = kept_text("history.db", "something");
    let backup = sealed_backup(&there, &store, "correct horse battery");
    drop(store);

    let (here, landed) = somewhere("history.db");
    let result = bring_with(
        &backup,
        Some(&secret("wrong horse battery")),
        &landed,
        4_000,
        &quietly,
    );
    assert!(matches!(result, Err(Error::WrongPassword)));
    assert_eq!(landed.count().expect("counted"), 0);
    assert!(leftovers_in(here.path()).is_empty());
}

#[test]
fn a_flipped_byte_in_the_payload_is_damage_and_touches_nothing() {
    let (there, store) = kept_text("history.db", "something");
    let backup = sealed_backup(&there, &store, "correct horse battery");
    drop(store);
    changed(&backup, |bytes| {
        let at = bytes.len() - 20;
        bytes[at] ^= 0x01;
    });

    let (here, landed) = somewhere("history.db");
    let result = bring_with(
        &backup,
        Some(&secret("correct horse battery")),
        &landed,
        4_000,
        &quietly,
    );
    assert!(matches!(result, Err(Error::Damaged)), "{result:?}");
    assert_eq!(landed.count().expect("counted"), 0);
    assert!(leftovers_in(here.path()).is_empty());
}

#[test]
fn a_sealed_backup_cut_short_is_damage_and_touches_nothing() {
    let (there, store) = kept_text("history.db", "something");
    let backup = sealed_backup(&there, &store, "correct horse battery");
    drop(store);
    let len = std::fs::metadata(&backup).expect("metadata").len();
    for keep in [len - 10, len / 2] {
        let cut = there.path().join(format!("cut-{keep}.cpbackup"));
        std::fs::copy(&backup, &cut).expect("copied");
        std::fs::OpenOptions::new()
            .write(true)
            .open(&cut)
            .expect("opened")
            .set_len(keep)
            .expect("truncated");
        let (here, landed) = somewhere("history.db");
        let result = bring_with(
            &cut,
            Some(&secret("correct horse battery")),
            &landed,
            4_000,
            &quietly,
        );
        assert!(matches!(result, Err(Error::Damaged)), "{keep}: {result:?}");
        assert_eq!(landed.count().expect("counted"), 0);
        assert!(leftovers_in(here.path()).is_empty());
    }
}

#[test]
fn a_flipped_byte_in_the_header_mac_is_damage_and_one_in_the_stanza_looks_like_a_wrong_password() {
    let (there, store) = kept_text("history.db", "something");
    let backup = sealed_backup(&there, &store, "correct horse battery");
    drop(store);
    let bytes = std::fs::read(&backup).expect("read");
    let mac_line = bytes
        .windows(5)
        .position(|window| window == b"\n--- ")
        .expect("the mac line");
    let stanza_body = bytes
        .windows(7)
        .position(|window| window == b"scrypt ")
        .map(|at| at + 10)
        .expect("the stanza");
    for (name, at, expected) in [
        ("mac", mac_line + 8, "Damaged"),
        ("stanza", stanza_body, "WrongPassword"),
    ] {
        let tampered = there.path().join(format!("{name}.cpbackup"));
        std::fs::write(&tampered, &bytes).expect("written");
        changed(&tampered, |copy| {
            copy[at] = if copy[at] == b'A' { b'B' } else { b'A' };
        });
        let (_here, landed) = somewhere("history.db");
        let result = bring_with(
            &tampered,
            Some(&secret("correct horse battery")),
            &landed,
            4_000,
            &quietly,
        );
        let seen = match &result {
            Err(Error::Damaged) => "Damaged",
            Err(Error::WrongPassword) => "WrongPassword",
            _ => "something else",
        };
        assert_eq!(seen, expected, "{name}: {result:?}");
        assert_eq!(landed.count().expect("counted"), 0);
    }
}

#[test]
fn a_password_of_eleven_characters_is_refused_and_leaves_no_file() {
    let (there, store) = kept_text("history.db", "something");
    let backup = there.path().join("mine.cpbackup");
    for short in ["elevenchars", "ñññññññññññ", "日本語日本語日本語日本"] {
        assert_eq!(short.chars().count(), 11);
        let result = write_sealed(&store, &backup, 2_000, &secret(short));
        assert!(
            matches!(result, Err(Error::ShortPassword { shortest: 12 })),
            "{short}: {result:?}"
        );
        assert!(!backup.exists());
        assert!(!sidecar(&backup, ".part").exists());
    }
    assert!(leftovers_in(there.path()).is_empty());
}

#[test]
fn twelve_characters_are_enough_however_many_bytes_they_take() {
    assert!(long_enough(&secret("ñññññññññññ")).is_err());
    assert!(long_enough(&secret("ññññññññññññ")).is_ok());
    assert!(long_enough(&secret("日本語日本語日本語日本語")).is_ok());
    assert!(long_enough(&secret("twelve chars")).is_ok());
    assert!(long_enough(&secret("")).is_err());
}

#[test]
fn no_plaintext_is_left_beside_the_history_after_a_sealed_export() {
    let (there, store) = kept_text("history.db", "something");
    let backup = there.path().join("out").join("mine.cpbackup");
    sealed_at(
        &store,
        &backup,
        2_000,
        &secret("correct horse battery"),
        SOME_WORK,
    )
    .expect("sealed");
    assert!(cribs_in(there.path()).is_empty());
    assert!(leftovers_in(there.path()).is_empty());
    assert!(leftovers_in(backup.parent().expect("parent")).is_empty());
}

#[test]
fn no_plaintext_is_left_after_a_sealed_restore_good_wrong_or_damaged() {
    let (there, store) = kept_text("history.db", "something");
    let backup = sealed_backup(&there, &store, "correct horse battery");
    drop(store);
    let damaged = there.path().join("damaged.cpbackup");
    std::fs::copy(&backup, &damaged).expect("copied");
    changed(&damaged, |bytes| {
        let at = bytes.len() - 20;
        bytes[at] ^= 0x01;
    });

    let (here, landed) = somewhere("history.db");
    let good = secret("correct horse battery");
    assert!(
        bring_with(
            &backup,
            Some(&secret("not the one at all")),
            &landed,
            1,
            &quietly
        )
        .is_err()
    );
    assert!(leftovers_in(here.path()).is_empty());
    assert!(bring_with(&damaged, Some(&good), &landed, 1, &quietly).is_err());
    assert!(leftovers_in(here.path()).is_empty());
    assert!(bring_with(&backup, None, &landed, 1, &quietly).is_err());
    assert!(leftovers_in(here.path()).is_empty());
    bring_with(&backup, Some(&good), &landed, 1, &quietly).expect("restored");
    assert!(leftovers_in(here.path()).is_empty());
}

#[test]
fn a_crib_left_by_another_process_is_swept_and_one_of_this_process_is_not() {
    let (there, store) = kept_text("history.db", "something");
    let stale = there
        .path()
        .join(format!("{CRIB}{}-x", std::process::id() + 1));
    let ours = there.path().join(format!("{CRIB}{}-x", std::process::id()));
    for dir in [&stale, &ours] {
        std::fs::create_dir_all(dir).expect("made");
        std::fs::write(dir.join("history.db"), b"left over").expect("written");
        std::fs::write(dir.join(IN_USE), b"").expect("nobody holds it");
    }
    let backup = there.path().join("mine.cpbackup");
    sealed_at(
        &store,
        &backup,
        2_000,
        &secret("correct horse battery"),
        SOME_WORK,
    )
    .expect("sealed");
    assert!(!stale.exists(), "the stale crib survived an export");
    assert!(ours.exists(), "a crib of this very process was swept");

    let stale = there
        .path()
        .join(format!("{CRIB}{}-y", std::process::id() + 7));
    std::fs::create_dir_all(&stale).expect("made");
    std::fs::write(stale.join(IN_USE), b"").expect("nobody holds it");
    bring_with(
        &backup,
        Some(&secret("correct horse battery")),
        &store,
        3_000,
        &quietly,
    )
    .expect("restored");
    assert!(!stale.exists(), "the stale crib survived a restore");
    assert!(ours.exists());
}

#[test]
fn a_backup_asking_for_more_work_than_allowed_is_refused_before_it_is_tried() {
    let (there, store) = kept_text("history.db", "something");
    let backup = sealed_backup(&there, &store, "correct horse battery");
    drop(store);
    changed(&backup, |bytes| {
        let at = bytes
            .windows(7)
            .position(|window| window == b"scrypt ")
            .expect("the stanza");
        let end = at
            + bytes[at..]
                .iter()
                .position(|byte| *byte == b'\n')
                .expect("end");
        assert_eq!(&bytes[end - 2..end], b"10");
        bytes[end - 2..end].copy_from_slice(b"21");
    });

    let (here, landed) = somewhere("history.db");
    let started = std::time::Instant::now();
    let result = bring_with(
        &backup,
        Some(&secret("correct horse battery")),
        &landed,
        4_000,
        &quietly,
    );
    assert!(
        matches!(
            result,
            Err(Error::TooMuchWork {
                required: 21,
                most: 20
            })
        ),
        "{result:?}"
    );
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    assert_eq!(landed.count().expect("counted"), 0);
    assert!(leftovers_in(here.path()).is_empty());
}

#[test]
fn a_password_given_for_a_plain_backup_is_simply_not_needed() {
    let (there, store) = kept_text("history.db", "something");
    let backup = there.path().join("plain.cpbackup");
    write(&store, &backup, 1_000).expect("exported");
    drop(store);

    let (here, landed) = somewhere("history.db");
    let brought = bring_with(
        &backup,
        Some(&secret("an unneeded password")),
        &landed,
        4_000,
        &quietly,
    )
    .expect("restored");
    assert_eq!(brought.added, 1);
    assert!(leftovers_in(here.path()).is_empty());
}

#[test]
fn sealing_over_the_live_history_is_refused_like_a_plain_export() {
    let (there, store) = kept_text("history.db", "something");
    let result = sealed_at(
        &store,
        &there.path().join("history.db"),
        1_000,
        &secret("correct horse battery"),
        SOME_WORK,
    );
    assert!(matches!(result, Err(Error::OntoItself)));
    assert!(cribs_in(there.path()).is_empty());
}

#[test]
fn the_work_it_asks_of_a_password_is_never_below_the_least_or_above_the_most() {
    let work = work_here();
    assert!(
        (LEAST_WORK..=MOST_WORK).contains(&work),
        "{work} is outside what a backup can be read back with"
    );
}

#[test]
fn what_the_decryption_refuses_is_told_apart_by_why() {
    let eof = || std::io::Error::from(std::io::ErrorKind::UnexpectedEof);
    let other = || std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    assert!(matches!(
        refused(age::DecryptError::Io(eof())),
        Error::Damaged
    ));
    assert!(matches!(
        refused(age::DecryptError::Io(other())),
        Error::Io(why) if why.kind() == std::io::ErrorKind::PermissionDenied
    ));
    assert!(matches!(
        refused(age::DecryptError::DecryptionFailed),
        Error::WrongPassword
    ));
    assert!(matches!(
        refused(age::DecryptError::NoMatchingKeys),
        Error::WrongPassword
    ));
    assert!(matches!(
        refused(age::DecryptError::InvalidHeader),
        Error::Damaged
    ));
}

#[test]
fn a_scratch_folder_that_someone_already_removed_is_let_go_at_once() {
    let base = tempfile::tempdir().expect("a folder");
    let crib = Crib::within(base.path(), Secrecy::Sealed).expect("made");
    std::fs::remove_dir_all(&crib.dir).expect("taken away");
    let started = std::time::Instant::now();
    drop(crib);
    assert!(
        started.elapsed() < std::time::Duration::from_millis(400),
        "there was nothing to wait for: {:?}",
        started.elapsed()
    );
}

#[test]
fn a_scratch_folder_that_will_not_go_is_retried_with_a_growing_wait_and_then_left() {
    let base = tempfile::tempdir().expect("a folder");
    let stubborn = base.path().join("not-a-folder");
    std::fs::write(&stubborn, b"a file where the folder should be").expect("written");
    let crib = Crib {
        dir: stubborn.clone(),
        secrecy: Secrecy::AsGiven,
        in_use: None,
    };
    let started = std::time::Instant::now();
    drop(crib);
    assert!(
        started.elapsed() >= std::time::Duration::from_millis(590),
        "five tries, waiting 40, 80, 120, 160 and 200 ms in between: {:?}",
        started.elapsed()
    );
    assert!(
        stubborn.exists(),
        "it did not delete what it was not meant to"
    );
}

#[test]
fn removing_a_file_that_is_not_there_is_fine_and_one_that_is_there_goes() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("old.part");
    remove(&file).expect("nothing to remove is not an error");
    std::fs::write(&file, b"left over").expect("written");
    remove(&file).expect("removed");
    assert!(!file.exists());
}

#[test]
fn removing_what_cannot_be_removed_is_an_error_and_not_a_shrug() {
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("a-folder");
    std::fs::create_dir(&folder).expect("made");
    assert!(matches!(remove(&folder), Err(Error::Io(_))));
    assert!(folder.exists());
}

#[test]
fn a_backup_written_over_a_stale_half_written_one_replaces_it() {
    let (dir, store) = seeded(&[("a", "one", 10)]);
    let to = dir.path().join("out.cpbackup");
    for stale in alongside(&sidecar(&to, ".part")) {
        std::fs::write(stale, b"left by a crash").expect("stale");
    }
    let made = write(&store, &to, 1_000).expect("written");
    assert_eq!(made.items, 1);
    assert!(Store::open(&to).is_ok_and(|opened| opened.count().is_ok_and(|n| n == 1)));
    for left in alongside(&sidecar(&to, ".part")) {
        assert!(!left.exists(), "{} was left behind", left.display());
    }
}

#[test]
fn the_size_a_backup_reports_is_the_size_of_the_file() {
    let (dir, store) = seeded(&[("a", "one", 10), ("b", "two", 20)]);
    let to = dir.path().join("out.cpbackup");
    let made = write(&store, &to, 1_000).expect("written");
    let on_disk = std::fs::metadata(&to).expect("there").len();
    assert!(on_disk > 1);
    assert_eq!(made.bytes, on_disk);
    assert_eq!(weighed(&to), on_disk);
    assert_eq!(weighed(&dir.path().join("nothing")), 0);
}

#[test]
fn a_row_that_cannot_be_brought_over_is_told_and_counted_refused() {
    let (_there, from) = seeded(&[("a", "one", 10), ("b", "two", 20)]);
    let (_here, into) = somewhere("history.db");
    into.raw()
        .execute_batch("DROP TABLE items;")
        .expect("nowhere to put them");
    let told = std::cell::RefCell::new(Vec::new());
    let brought = merge(&from, &into, None, 5_000, &|what| {
        told.borrow_mut().push(what.to_owned());
    })
    .expect("merged");
    assert_eq!((brought.added, brought.already, brought.refused), (0, 0, 2));
    let told = told.into_inner();
    assert_eq!(told.len(), 2);
    assert!(
        told.iter()
            .all(|what| what.contains("could not be brought over"))
    );
}

#[test]
fn a_name_already_taken_in_the_target_gets_the_next_free_number() {
    let (_there, from) = seeded(&[("dup", "from the other history", 10)]);
    let (_here, into) = seeded(&[("dup", "mine one", 1), ("dup-1", "mine two", 2)]);
    let brought = merge(&from, &into, None, 5_000, &quietly).expect("merged");
    assert_eq!(brought.added, 1);
    let names: Vec<String> = into
        .raw()
        .prepare("SELECT uuid FROM items ORDER BY id")
        .expect("prepared")
        .query_map([], |row| row.get(0))
        .expect("queried")
        .collect::<rusqlite::Result<_>>()
        .expect("read");
    assert_eq!(names, ["dup", "dup-1", "dup-2"]);
    assert_eq!(free_name(&from, &into, 1, 0), "dup-3");
}

#[test]
fn an_item_is_named_by_its_uuid_or_by_when_and_which_if_it_has_none() {
    let (_there, from) = seeded(&[("the-uuid", "one", 10)]);
    assert_eq!(named(&from, 1, 0xabc), "the-uuid");
    assert_eq!(named(&from, 99, 0xabc), "abc-00000063");
}

fn tagged_with(store: &Store, what: &str, tags: &[&str]) -> i64 {
    let id = store
        .insert_item(what, &text(what), what, 1_000)
        .expect("stored");
    for tag in tags {
        store.add_tag(id, tag, 1_100).expect("tagged");
    }
    id
}

fn tag_pairs(store: &Store) -> Vec<(String, i64)> {
    store
        .known_tags()
        .expect("known")
        .into_iter()
        .map(|one| (one.tag, one.count))
        .collect()
}

fn tags_of_text(store: &Store, what: &str) -> Vec<String> {
    let found = store.find_by_hash(&text(what)).expect("searched");
    store.tags_of(found.expect("there")).expect("tags")
}

#[test]
fn the_tags_of_an_item_cross_a_backup() {
    let (there, store) = somewhere("history.db");
    tagged_with(&store, "one", &["Work", "cmds"]);
    tagged_with(&store, "two", &["work"]);
    tagged_with(&store, "three", &[]);
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 3_000).expect("exported");
    drop(store);

    let (_here, landed) = somewhere("history.db");
    bring(&backup, &landed, 5_000, &quietly).expect("imported");
    assert_eq!(tags_of_text(&landed, "one"), vec!["cmds", "Work"]);
    assert_eq!(tags_of_text(&landed, "two"), vec!["Work"]);
    assert!(tags_of_text(&landed, "three").is_empty());
    let known = landed.known_tags().expect("known");
    assert_eq!(known.len(), 2);
    assert_eq!((known[0].tag.as_str(), known[0].count), ("Work", 2));
}

#[test]
fn the_tags_of_an_item_cross_a_merge() {
    let (_there, from) = somewhere("history.db");
    tagged_with(&from, "one", &["Work", "cmds"]);
    let (_here, into) = somewhere("history.db");
    let brought = merge(&from, &into, None, 5_000, &quietly).expect("merged");
    assert_eq!(brought.added, 1);
    assert_eq!(tags_of_text(&into, "one"), vec!["cmds", "Work"]);
}

#[test]
fn what_was_kept_privately_leaves_its_tags_out_of_a_backup() {
    let (there, store) = somewhere("history.db");
    tagged_with(&store, "open", &["shown"]);
    let secret = store
        .insert_private("closed", &text("closed"), "closed", 2_000, None)
        .expect("stored");
    store.add_tag(secret, "hidden", 2_100).expect("tagged");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 3_000).expect("exported");
    drop(store);

    let copy = Connection::open(&backup).expect("opened");
    let tags: Vec<String> = copy
        .prepare("SELECT value FROM item_meta WHERE key LIKE 'tag:%'")
        .expect("prepared")
        .query_map([], |row| row.get(0))
        .expect("queried")
        .collect::<rusqlite::Result<_>>()
        .expect("read");
    assert_eq!(tags, vec!["shown"]);
    drop(copy);

    let (_here, landed) = somewhere("history.db");
    bring(&backup, &landed, 5_000, &quietly).expect("imported");
    let known: Vec<String> = landed
        .known_tags()
        .expect("known")
        .into_iter()
        .map(|one| one.tag)
        .collect();
    assert_eq!(known, vec!["shown"]);
}

#[test]
fn the_tags_of_an_item_cross_a_sealed_backup() {
    let (there, store) = somewhere("history.db");
    tagged_with(&store, "one", &["Work", "cmds"]);
    tagged_with(&store, "two", &["work"]);
    tagged_with(&store, "three", &[]);
    let backup = sealed_backup(&there, &store, "correct horse battery");
    drop(store);

    let (_here, landed) = somewhere("history.db");
    bring_with(
        &backup,
        Some(&secret("correct horse battery")),
        &landed,
        5_000,
        &quietly,
    )
    .expect("imported");
    assert_eq!(tags_of_text(&landed, "one"), vec!["cmds", "Work"]);
    assert_eq!(tags_of_text(&landed, "two"), vec!["Work"]);
    assert!(tags_of_text(&landed, "three").is_empty());
    let known = landed.known_tags().expect("known");
    assert_eq!(known.len(), 2);
    assert_eq!((known[0].tag.as_str(), known[0].count), ("Work", 2));
}

#[test]
fn an_item_already_here_keeps_its_own_tags_and_the_copy_adds_none() {
    let (there, store) = somewhere("history.db");
    tagged_with(&store, "one", &["Work", "cmds"]);
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 3_000).expect("exported");
    drop(store);

    let (_here, landed) = somewhere("history.db");
    tagged_with(&landed, "one", &[]);
    let brought = bring(&backup, &landed, 5_000, &quietly).expect("imported");
    assert_eq!(brought.added, 0);
    assert_eq!(brought.already, 1);
    assert!(tags_of_text(&landed, "one").is_empty());
    assert!(landed.known_tags().expect("known").is_empty());
}

#[test]
fn the_same_tag_in_another_spelling_is_one_tag_across_a_backup() {
    let (there, store) = somewhere("history.db");
    tagged_with(&store, "b", &["Work"]);
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 3_000).expect("exported");
    drop(store);

    let (_here, landed) = somewhere("history.db");
    tagged_with(&landed, "a", &["work"]);
    bring(&backup, &landed, 5_000, &quietly).expect("imported");
    let known = landed.known_tags().expect("known");
    assert_eq!(known.len(), 1);
    assert_eq!(known[0].count, 2);
    assert_eq!(tags_of_text(&landed, "a"), vec!["work"]);
    assert_eq!(tags_of_text(&landed, "b"), vec!["Work"]);
}

#[test]
fn a_backup_without_tags_takes_none_from_the_ones_already_here() {
    let (there, store) = somewhere("history.db");
    let pinned = tagged_with(&store, "old", &[]);
    store.set_pinned(pinned, true, 2_000).expect("pinned");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 3_000).expect("exported");
    drop(store);

    let (_here, landed) = somewhere("history.db");
    tagged_with(&landed, "mine", &["Work", "cmds"]);
    tagged_with(&landed, "also mine", &["work"]);
    let before = tag_pairs(&landed);
    let brought = bring(&backup, &landed, 5_000, &quietly).expect("imported");
    assert_eq!(brought.added, 1);
    assert!(tags_of_text(&landed, "old").is_empty());
    assert_eq!(tags_of_text(&landed, "mine"), vec!["cmds", "Work"]);
    assert_eq!(tags_of_text(&landed, "also mine"), vec!["Work"]);
    assert_eq!(tag_pairs(&landed), before);
}

#[test]
fn the_tags_in_use_are_the_same_after_a_full_round_trip() {
    let (there, store) = somewhere("history.db");
    tagged_with(&store, "one", &["Work", "cmds", "ideas"]);
    tagged_with(&store, "two", &["work", "cmds"]);
    let three = tagged_with(&store, "three", &[]);
    store
        .set_meta(three, &crate::key_of("WORK"), "WORK")
        .expect("another spelling");
    tagged_with(&store, "four", &["ideas"]);
    let before = tag_pairs(&store);
    assert_eq!(before.len(), 3);
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, 3_000).expect("exported");
    drop(store);

    let (_here, landed) = somewhere("history.db");
    bring(&backup, &landed, 5_000, &quietly).expect("imported");
    assert_eq!(tag_pairs(&landed), before);
    assert_eq!(tags_of_text(&landed, "two"), vec!["cmds", "Work"]);
    assert_eq!(tags_of_text(&landed, "three"), vec!["WORK"]);
}

const TRACE: &str = "trace-of-it.example";

fn holds(path: &Path, what: &str) -> bool {
    std::fs::read(path).is_ok_and(|bytes| {
        bytes
            .windows(what.len())
            .any(|some| some == what.as_bytes())
    })
}

fn with_an_emptied_row() -> (tempfile::TempDir, Store) {
    let (there, store) = kept_text("history.db", "something to keep");
    let id = store
        .insert_item("gone", &text("short lived"), "short lived", 1_500)
        .expect("stored");
    store.mark_deleted(id, 1_600).expect("deleted");
    store
        .raw()
        .execute(
            "UPDATE items SET group_key = ?2 WHERE id = ?1",
            rusqlite::params![id, TRACE],
        )
        .expect("as an earlier version left it");
    (there, store)
}

#[test]
fn a_copy_carries_only_the_rows_that_are_still_kept() {
    let (there, store) = with_an_emptied_row();
    let plain = there.path().join("plain.cpbackup");
    assert_eq!(write(&store, &plain, 2_000).expect("written").items, 1);
    assert!(!holds(&plain, TRACE));
    assert_eq!(
        std::fs::read(&plain).expect("read")[18..20],
        [1, 1],
        "a copy is one file that needs no log beside it"
    );
    assert!(leftovers_in(there.path()).is_empty());
    let rows: i64 = Connection::open(&plain)
        .expect("opened")
        .query_row("SELECT COUNT(*) FROM items", [], |row| row.get(0))
        .expect("counted");
    assert_eq!(rows, 1);
}

#[test]
fn an_earlier_copy_with_an_emptied_row_still_comes_back_without_it() {
    let (there, store) = with_an_emptied_row();
    let earlier = there.path().join("earlier.cpbackup");
    store
        .raw()
        .execute("VACUUM INTO ?1", [&earlier.to_string_lossy()])
        .expect("copied");
    Connection::open(&earlier)
        .expect("opened")
        .execute_batch(
            "CREATE TABLE backup_blobs (digest TEXT PRIMARY KEY, bytes BLOB NOT NULL);
             CREATE TABLE backup_note (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             INSERT INTO backup_note VALUES ('format', '1'), ('schema', '10'), ('items', '2');",
        )
        .expect("as an earlier version wrote it");
    drop(store);
    let (here, landed) = somewhere("history.db");
    let brought = bring(&earlier, &landed, 3_000, &quietly).expect("restored");
    assert_eq!((brought.added, brought.refused), (1, 0));
    landed.checkpoint().expect("written");
    assert!(!holds(&here.path().join("history.db"), TRACE));
}

const NO_ROOM: &str = "CP_BACKUP_WITH_NO_TEMPORARY_FOLDER";

#[test]
fn a_sealed_copy_never_asks_for_the_shared_temporary_folder() {
    let room = tempfile::tempdir().expect("a folder");
    let nowhere = room.path().join("not-there");
    let said = std::process::Command::new(std::env::current_exe().expect("this very program"))
        .args([
            "--exact",
            "backup::tests::sealed_with_no_temporary_folder",
            "--nocapture",
        ])
        .env(NO_ROOM, room.path())
        .envs(["TMP", "TEMP", "TMPDIR", "SQLITE_TMPDIR"].map(|name| (name, &nowhere)))
        .output()
        .expect("ran");
    assert!(
        said.status.success() && room.path().join("mine.cpbackup").exists(),
        "{}{}",
        String::from_utf8_lossy(&said.stdout),
        String::from_utf8_lossy(&said.stderr)
    );
}

#[test]
fn sealed_with_no_temporary_folder() {
    let Some(room) = std::env::var_os(NO_ROOM).map(PathBuf::from) else {
        return;
    };
    let store = Store::open(&room.join("history.db")).expect("opened");
    for turn in 0..6_u8 {
        let mut large = heavy();
        large.formats[0].payload = Payload::Blob(vec![turn + 1; 2 * 1024 * 1024]);
        store
            .insert_item(&format!("picture-{turn}"), &large, "", 1_000)
            .expect("stored");
    }
    let password = secret("correct horse battery");
    let backup = room.join("mine.cpbackup");
    sealed_at(&store, &backup, 2_000, &password, SOME_WORK).expect("sealed");
    let landed = Store::open(&room.join("landed").join("history.db")).expect("opened");
    let brought = bring_with(&backup, Some(&password), &landed, 3_000, &quietly).expect("restored");
    assert_eq!((brought.added, brought.blobs), (6, 6));
}

#[test]
fn a_scratch_folder_is_overwritten_before_it_goes() {
    let base = tempfile::tempdir().expect("a folder");
    let crib = Crib::within(base.path(), Secrecy::Sealed).expect("made");
    let inside = crib.dir.join("blobs").join("ab");
    std::fs::create_dir_all(&inside).expect("made");
    let deep = inside.join("deep");
    std::fs::write(&deep, TRACE).expect("written");
    let twin = base.path().join("twin");
    std::fs::hard_link(&deep, &twin).expect("a second name for the same bytes");
    drop(crib);
    assert!(!deep.exists());
    assert_eq!(
        std::fs::read(&twin).expect("read"),
        vec![0_u8; TRACE.len()],
        "the bytes were zeroed, not only unlinked"
    );
}

#[test]
fn a_scratch_folder_another_process_is_using_is_left_alone() {
    let base = tempfile::tempdir().expect("a folder");
    let theirs = base
        .path()
        .join(format!("{CRIB}{}-0", std::process::id() + 1));
    std::fs::create_dir_all(&theirs).expect("made");
    std::fs::write(theirs.join("whole.db"), TRACE).expect("written");
    let held = std::fs::File::create(theirs.join(IN_USE)).expect("made");
    held.lock().expect("held");
    drop(Crib::within(base.path(), Secrecy::AsGiven).expect("made"));
    assert!(holds(&theirs.join("whole.db"), TRACE));
    drop(held);
    drop(Crib::within(base.path(), Secrecy::AsGiven).expect("made"));
    assert!(!theirs.exists(), "nobody uses it any more");
}

#[test]
fn a_start_clears_what_an_interrupted_copy_left_but_not_one_under_way() {
    let base = tempfile::tempdir().expect("a folder");
    let mut cut = Vec::new();
    for pid in [std::process::id(), std::process::id() + 1] {
        let dir = base.path().join(format!("{CRIB}{pid}-9-dead"));
        std::fs::create_dir_all(dir.join("blobs").join("ab")).expect("made");
        std::fs::write(dir.join("whole.db"), TRACE).expect("written");
        std::fs::write(dir.join(IN_USE), b"").expect("nobody holds it");
        cut.push(dir);
    }
    let history = base.path().join("history.db");
    std::fs::write(&history, b"the history").expect("written");
    let under_way = Crib::within(&base.path().join("."), Secrecy::Sealed).expect("made");
    std::fs::write(under_way.dir.join("whole.db"), TRACE).expect("written");
    std::fs::create_dir_all(&cut[1]).expect("left again");
    std::fs::write(cut[1].join(IN_USE), b"").expect("nobody holds it");
    assert_eq!(sweep_unfinished(base.path()), 2);
    assert!(cut.iter().all(|dir| !dir.exists()));
    assert!(holds(&under_way.dir.join("whole.db"), TRACE));
    assert!(history.exists());
}

#[test]
fn a_sealed_copy_that_cannot_land_leaves_nothing_behind() {
    let (there, store) = kept_text("history.db", "something");
    let out = there.path().join("out");
    let taken = out.join("mine.cpbackup");
    std::fs::create_dir_all(taken.join("in the way")).expect("a folder where the file goes");
    let password = secret("correct horse battery");
    assert!(sealed_at(&store, &taken, 2_000, &password, SOME_WORK).is_err());
    assert!(leftovers_in(there.path()).is_empty());
    assert!(leftovers_in(&out).is_empty());
}

#[cfg(windows)]
fn linked_folder(target: &Path, link: &Path) {
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .expect("ran");
    assert!(made.status.success(), "{made:?}");
}

#[cfg(unix)]
fn linked_folder(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).expect("a link");
}

#[test]
fn a_link_named_like_a_scratch_folder_is_never_followed() {
    let base = tempfile::tempdir().expect("a folder");
    let elsewhere = tempfile::tempdir().expect("another folder");
    let theirs = elsewhere.path().join("letter.txt");
    std::fs::write(&theirs, TRACE).expect("written");
    linked_folder(elsewhere.path(), &base.path().join(format!("{CRIB}1-0-a")));
    assert_eq!(sweep_unfinished(base.path()), 0);
    assert!(holds(&theirs, TRACE));
}

#[test]
fn a_folder_of_theirs_named_like_a_scratch_one_is_left_alone() {
    let base = tempfile::tempdir().expect("a folder");
    let theirs = base.path().join(format!("{CRIB}2026-12-21"));
    std::fs::create_dir(&theirs).expect("made");
    std::fs::write(theirs.join("mine.cpbackup"), TRACE).expect("written");
    assert_eq!(sweep_unfinished(base.path()), 0);
    assert!(holds(&theirs.join("mine.cpbackup"), TRACE));
}

#[test]
fn what_an_older_version_left_goes_but_a_history_they_put_aside_does_not() {
    let base = tempfile::tempdir().expect("a folder");
    let kept = ["2026-12-21", "4120-0-2faf080x", "4120-0-1a2b3c4"].map(|name| {
        let dir = base.path().join(format!("{CRIB}{name}"));
        std::fs::create_dir_all(dir.join("blobs")).expect("made");
        std::fs::write(dir.join("history.db"), TRACE).expect("written");
        dir
    });
    std::fs::write(kept[2].join("notes.txt"), b"theirs").expect("written");
    let left = base.path().join(format!("{CRIB}4120-0-2faf080"));
    std::fs::create_dir_all(left.join("blobs").join("ab")).expect("made");
    std::fs::write(left.join("history.db"), TRACE).expect("written");
    std::fs::write(left.join("history.db-journal"), TRACE).expect("written");
    assert_eq!(sweep_unfinished(base.path()), 1);
    assert!(!left.exists());
    assert!(kept.iter().all(|dir| holds(&dir.join("history.db"), TRACE)));
}

#[test]
fn what_a_restored_backup_loses_to_a_short_time_leaves_the_pinned_and_the_file_alone() {
    use cp_core::keeping::Lasts;
    let day = crate::A_DAY;
    let now = 100 * day;
    let (there, store) = somewhere("history.db");
    store
        .insert_item("uuid-old", &text("from long ago"), "old", day)
        .expect("stored");
    store
        .insert_item("uuid-image", &heavy(), "picture", 2 * day)
        .expect("stored");
    let pinned = store
        .insert_item("uuid-pinned", &text("kept by hand"), "pinned", 3 * day)
        .expect("stored");
    store.set_pinned(pinned, true, 3 * day).expect("pinned");
    let backup = there.path().join("mine.cpbackup");
    write(&store, &backup, now).expect("exported");
    drop(store);
    let before = std::fs::read(&backup).expect("the copy");

    for lasts in [Lasts::Restart, Lasts::Hours(1)] {
        let (_here, landed) = somewhere("history.db");
        let brought = bring(&backup, &landed, now, &quietly).expect("imported");
        assert_eq!(brought.added, 3, "{lasts:?}");
        assert_eq!(
            landed.count().expect("counted"),
            3,
            "bringing alone erases nothing: {lasts:?}"
        );
        let policy = crate::Policy::default()
            .lasting(lasts)
            .ruled_by(Vec::new(), Some(now - 3_600_000));
        let swept = landed.sweep(&policy, now).expect("swept");
        assert_eq!(swept.expired, 2, "{lasts:?}");
        assert_eq!(landed.count().expect("counted"), 1, "{lasts:?}");
        assert!(
            landed
                .find_by_hash(&text("kept by hand"))
                .expect("searched")
                .is_some(),
            "{lasts:?}"
        );
        assert!(
            std::fs::read(&backup).expect("still there") == before,
            "the copy changed: {lasts:?}"
        );
    }
}
