use super::*;
use crate::note::heard_during;
use cp_store::{SCHEMA_VERSION, Store};
use std::path::PathBuf;

const PAST_ONE_TRY: Duration = Duration::from_millis(5_500);

fn a_history() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("a folder");
    let db = dir.path().join("history.db");
    drop(Store::open(&db).expect("made"));
    (dir, db)
}

fn an_old_history() -> (tempfile::TempDir, PathBuf) {
    let (dir, db) = a_history();
    rusqlite::Connection::open(&db)
        .expect("opened")
        .execute_batch("PRAGMA user_version = 9;")
        .expect("older");
    (dir, db)
}

fn held(db: &Path) -> rusqlite::Connection {
    let other = rusqlite::Connection::open(db).expect("another hand on the history");
    other
        .execute_batch("BEGIN IMMEDIATE;")
        .expect("the write lock is taken");
    other
}

fn tried(db: &Path, most: Duration) -> (cp_store::Result<cp_store::Opened>, String, Duration) {
    let mut ended = None;
    let began = Instant::now();
    let heard = heard_during(|| ended = Some(opened(db, most)));
    (ended.expect("an end"), heard, began.elapsed())
}

#[test]
fn a_history_up_to_date_and_held_is_opened_at_once_without_a_note() {
    let (_dir, db) = a_history();
    let other = held(&db);

    let (ended, heard, waited) = tried(&db, INSISTS_FOR);

    drop(other);
    assert!(ended.is_ok());
    assert!(waited < Duration::from_secs(3), "waited {waited:?}");
    assert_eq!(heard, "");
}

#[test]
fn an_old_history_held_for_a_while_is_handed_over_once_it_is_let_go() {
    let (_dir, db) = an_old_history();
    let other = held(&db);
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(PAST_ONE_TRY);
        drop(other);
    });

    let (ended, heard, _) = tried(&db, INSISTS_FOR);

    letting_go.join().expect("let go");
    let version: u32 = ended
        .expect("opened once free")
        .store
        .raw()
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read");
    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(
        heard.matches("another program holds it").count(),
        1,
        "{heard}"
    );
    assert!(!heard.contains("waited for no more"), "{heard}");
}

#[test]
fn an_old_history_nobody_lets_go_is_given_up_on_with_a_note() {
    let (_dir, db) = an_old_history();
    let other = held(&db);

    let (ended, heard, _) = tried(&db, Duration::from_millis(10));

    drop(other);
    assert!(ended.is_err_and(|why| why.is_busy()));
    assert!(heard.contains("waited for no more"), "{heard}");
}

#[test]
fn a_damaged_history_is_set_aside_without_insisting() {
    let dir = tempfile::tempdir().expect("a folder");
    let db = dir.path().join("history.db");
    std::fs::write(&db, b"this is not a database at all").expect("damaged");

    let (ended, heard, _) = tried(&db, INSISTS_FOR);

    assert!(ended.expect("opened anew").set_aside.is_some());
    assert_eq!(heard, "");
}

#[test]
fn a_history_from_the_future_is_refused_at_once_without_insisting() {
    let (_dir, db) = a_history();
    rusqlite::Connection::open(&db)
        .expect("opened")
        .execute_batch("PRAGMA user_version = 999;")
        .expect("newer");

    let (ended, heard, waited) = tried(&db, INSISTS_FOR);

    assert!(matches!(
        ended,
        Err(cp_store::Error::FromTheFuture { found: 999, .. })
    ));
    assert!(waited < Duration::from_secs(3), "waited {waited:?}");
    assert_eq!(heard, "");
}
