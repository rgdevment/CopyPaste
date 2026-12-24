use super::*;
use std::sync::mpsc;
use std::time::Duration;

const AT: i64 = 5_000;

fn noted(text: &str) -> Item {
    Item {
        kind: Some(Kind::Text),
        formats: vec![cp_core::item::Format {
            id: cp_core::item::SYNTHETIC_TEXT.into(),
            payload: Payload::stored(text.as_bytes().to_vec()),
        }],
    }
}

// what a connection does first is what finds out whether it waits, so each one is opened anew
fn first_done_while_held<T>(first: impl FnOnce(&Store) -> T) -> T {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("history.db");
    drop(Store::open(&path).expect("made"));
    let store = Store::open(&path).expect("opened again");
    let (told, holds) = mpsc::channel();
    let other = std::thread::spawn({
        let path = path.clone();
        move || {
            let other = Store::join(&path).expect("another hand on the history");
            let held = other.writing().expect("held");
            told.send(()).expect("told");
            std::thread::sleep(Duration::from_millis(400));
            held.commit().expect("let go");
        }
    });
    holds.recv().expect("it is held");
    let done = first(&store);
    other.join().expect("it ended");
    done
}

#[test]
fn the_first_copy_of_a_history_opened_again_waits_for_whoever_holds_it() {
    let id =
        first_done_while_held(|store| store.insert_item("first", &noted("first"), "first", AT));
    assert!(id.is_ok(), "{id:?}");
}

#[test]
fn the_first_private_copy_waits_too() {
    let id = first_done_while_held(|store| {
        store.insert_private("first", &noted("first"), "first", AT, None)
    });
    assert!(id.is_ok(), "{id:?}");
}
