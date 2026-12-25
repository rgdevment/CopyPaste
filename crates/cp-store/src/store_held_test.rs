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
fn first_done_while_held<T>(prepared: impl FnOnce(&Store), first: impl FnOnce(&Store) -> T) -> T {
    first_done_meanwhile(prepared, |_| {}, first)
}

fn first_done_meanwhile<T>(
    prepared: impl FnOnce(&Store),
    meanwhile: impl FnOnce(&Store) + Send + 'static,
    first: impl FnOnce(&Store) -> T,
) -> T {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("history.db");
    prepared(&Store::open(&path).expect("made"));
    let store = Store::open(&path).expect("opened again");
    let (told, holds) = mpsc::channel();
    let other = std::thread::spawn({
        let path = path.clone();
        move || {
            let other = Store::join(&path).expect("another hand on the history");
            let held = other.writing().expect("held");
            told.send(()).expect("told");
            std::thread::sleep(Duration::from_millis(400));
            meanwhile(&other);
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
    let id = first_done_while_held(
        |_| {},
        |store| store.insert_item("first", &noted("first"), "first", AT),
    );
    assert!(id.is_ok(), "{id:?}");
}

#[test]
fn the_first_private_copy_waits_too() {
    let id = first_done_while_held(
        |_| {},
        |store| store.insert_private("first", &noted("first"), "first", AT, None),
    );
    assert!(id.is_ok(), "{id:?}");
}

#[test]
fn a_text_rewritten_first_of_all_waits_too() {
    let done = first_done_while_held(
        |store| {
            store.insert_text("one", "before", 1).expect("kept");
        },
        |store| store.update_text(1, "after", AT),
    );
    assert!(done.is_ok(), "{done:?}");
}

#[test]
fn what_broke_long_ago_goes_once_the_history_is_let_go() {
    let gone = first_done_while_held(
        |store| {
            let id = store.insert_text("one", "broken", 1).expect("kept");
            store.mark_broken(id, 1).expect("broken");
        },
        |store| store.purge_broken_before(AT),
    );
    assert_eq!(gone.expect("waited"), 1);
}

#[test]
fn what_came_back_while_the_history_was_held_stays() {
    let gone = first_done_meanwhile(
        |store| {
            let id = store.insert_text("one", "broken", 1).expect("kept");
            store.mark_broken(id, 1).expect("broken");
        },
        |other| other.mark_present(1).expect("back"),
        |store| store.purge_broken_before(AT),
    );
    assert_eq!(gone.expect("waited"), 0);
}

#[test]
fn a_repeat_with_new_styles_waits_too() {
    let done = first_done_while_held(
        |store| {
            store.insert_text("one", "before", 1).expect("kept");
        },
        |store| store.restyle(1, &noted("before"), AT),
    );
    assert!(done.is_ok(), "{done:?}");
}

#[test]
fn a_rule_that_tags_first_of_all_waits_too() {
    let rule = crate::ruled::TagRule {
        tag: "work".to_owned(),
        matcher: cp_core::matching::Matcher::read(cp_core::matching::How::Contains, "before")
            .expect("read"),
    };
    let tagged = first_done_while_held(
        |store| {
            store.insert_text("one", "before", 1).expect("kept");
        },
        |store| store.tag_by_rules(1, &[rule], AT),
    );
    assert_eq!(tagged.expect("waited"), 1);
}

fn brought(store: &Store, text: &str) -> Result<i64> {
    let more = More {
        came_at: Some(AT),
        ..More::default()
    };
    store.insert_full(text, &noted(text), text, AT, &more)
}

#[test]
fn what_is_brought_from_a_backup_first_of_all_waits_too() {
    let id = first_done_while_held(|_| {}, |store| brought(store, "first"));
    assert!(id.is_ok(), "{id:?}");
}

#[test]
fn a_batch_brought_first_of_all_waits_too() {
    let ids = first_done_while_held(
        |_| {},
        |store| store.all_or_nothing(|| Ok([brought(store, "one")?, brought(store, "two")?])),
    );
    assert!(ids.is_ok(), "{ids:?}");
}

#[test]
fn a_batch_that_fails_halfway_leaves_nothing_and_lets_go() {
    let store = Store::in_memory().expect("schema");
    let done = store.all_or_nothing(|| {
        brought(&store, "one")?;
        brought(&store, "one")
    });
    assert!(done.is_err(), "two of the same name do not fit");
    assert!(store.raw().is_autocommit());
    assert_eq!(store.usage().expect("counted").items, 0);
    assert!(brought(&store, "one").is_ok());
}

#[test]
fn one_that_does_not_fit_in_a_batch_leaves_the_rest() {
    let store = Store::in_memory().expect("schema");
    store
        .all_or_nothing(|| {
            brought(&store, "one")?;
            assert!(brought(&store, "one").is_err());
            brought(&store, "two")
        })
        .expect("kept");
    assert_eq!(store.usage().expect("counted").items, 2);
}
