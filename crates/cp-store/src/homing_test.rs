use super::*;

#[test]
fn nothing_held_anywhere_is_a_fresh_start() {
    let root = tempfile::tempdir().expect("a folder");
    let new = root.path().join(".copanda");
    let source = Source {
        name: "local",
        db: root.path().join("old"),
        wal: vec![root.path().join("old")],
        layers: vec![root.path().join("old")],
    };
    assert_eq!(
        settle(&new, &[source], &[], &scratch_of(&new), 0, &|_| {}),
        Settled::Fresh
    );
    assert!(!new.exists());
}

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

fn local(old: &Path) -> Source {
    Source {
        name: "local",
        db: old.to_path_buf(),
        wal: vec![old.to_path_buf()],
        layers: vec![old.to_path_buf()],
    }
}

fn from_store(store: &Path, old: &Path) -> Source {
    Source {
        name: "store",
        db: store.to_path_buf(),
        wal: vec![store.to_path_buf()],
        layers: vec![store.to_path_buf(), old.to_path_buf()],
    }
}

fn open(dir: &Path) -> Store {
    Store::open_beside(&dir.join(HISTORY), &dir.join("blobs")).expect("opened")
}

fn add(dir: &Path, uuid: &str, what: &str, at: i64) {
    open(dir)
        .insert_item(uuid, &text(what), what, at)
        .expect("stored");
}

fn kept(dir: &Path) -> Vec<String> {
    let store = open(dir);
    let filter = crate::Filter {
        broken: crate::Broken::Shown,
        ..Default::default()
    };
    let mut seen: Vec<String> = store
        .list(&filter, 1000, None)
        .expect("listed")
        .rows
        .into_iter()
        .map(|row| row.preview)
        .collect();
    seen.sort();
    seen
}

fn quiet(_what: &str) {}

fn scratch_of(new: &Path) -> PathBuf {
    new.parent().expect("a parent").join("scratch")
}

fn settled_at(new: &Path, sources: &[Source], fences: &[PathBuf]) -> Settled {
    settle(new, sources, fences, &scratch_of(new), 9_000_000, &quiet)
}

fn bytes_of(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(here) = pending.pop() {
        for entry in std::fs::read_dir(&here).expect("read").flatten() {
            let at = entry.path();
            if at.is_dir() {
                pending.push(at);
                continue;
            }
            let name = at
                .strip_prefix(dir)
                .expect("inside")
                .to_string_lossy()
                .into_owned();
            all.insert(name, std::fs::read(&at).expect("bytes"));
        }
    }
    all
}

fn dir_of_parts(parent: &Path) -> Vec<String> {
    std::fs::read_dir(parent)
        .expect("read")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(".part-"))
        .collect()
}

fn older_folder(root: &Path) -> PathBuf {
    let old = root.join("old");
    std::fs::create_dir_all(&old).expect("old");
    old
}

#[test]
fn only_the_old_real_folder_is_moved_whole_and_left_exactly_as_it_was() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let store = root.path().join("store");
    let new = root.path().join(".copanda");
    add(&old, "u1", "one", 100);
    add(&old, "u2", "two", 200);
    let picture = {
        let seen = open(&old);
        seen.insert_item("u3", &heavy(), "picture", 300)
            .expect("heavy")
    };
    std::fs::create_dir_all(old.join("thumbs")).expect("thumbs");
    std::fs::write(old.join("thumbs").join("t1.png"), b"thumb").expect("thumb");
    open(&old)
        .set_thumb(
            picture,
            Some(&old.join("thumbs").join("t1.png").to_string_lossy()),
            300,
        )
        .expect("set");
    std::fs::write(old.join(CONFIG), b"theme = 1").expect("config");
    let before = bytes_of(&old);

    let sources = [local(&old), from_store(&store, &old)];
    assert_eq!(settled_at(&new, &sources, &[]), Settled::Moved);

    assert_eq!(kept(&new), vec!["one", "picture", "two"]);
    assert_eq!(
        std::fs::read(new.join(CONFIG)).expect("config"),
        b"theme = 1"
    );
    assert!(new.join("thumbs").join("t1.png").is_file());
    let seen = open(&new);
    let id = seen
        .list(&crate::Filter::default(), 10, None)
        .expect("listed")
        .rows
        .into_iter()
        .find(|row| row.kind == Some(Kind::Image))
        .expect("the picture")
        .id;
    assert_eq!(
        seen.payload_of(id, SYNTHETIC_IMAGE)
            .expect("read")
            .expect("blob")
            .len(),
        cp_core::item::INLINE_UP_TO + 64
    );
    assert_eq!(
        PathBuf::from(seen.thumb_path(id).expect("path").expect("kept")),
        new.join("thumbs").join("t1.png")
    );
    let taken: BTreeMap<String, Mark> =
        serde_json::from_slice(&std::fs::read(new.join(TAKEN)).expect("taken")).expect("json");
    assert_eq!(taken.get("local").map(|mark| mark.newest), Some(300));
    assert_eq!(bytes_of(&old), before, "the old folder was not written");
    assert!(dir_of_parts(root.path()).is_empty());
}

#[test]
fn a_thumbnail_that_did_not_travel_loses_its_path_instead_of_pointing_nowhere() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    add(&old, "u1", "one", 100);
    {
        let seen = open(&old);
        let id = seen
            .insert_item("u2", &text("two"), "two", 200)
            .expect("two");
        seen.set_thumb(
            id,
            Some(&old.join("thumbs").join("gone.png").to_string_lossy()),
            200,
        )
        .expect("set");
    }
    assert_eq!(settled_at(&new, &[local(&old)], &[]), Settled::Moved);
    let seen = open(&new);
    let rows = seen
        .list(&crate::Filter::default(), 10, None)
        .expect("listed")
        .rows;
    for row in rows {
        assert_eq!(seen.thumb_path(row.id).expect("path"), None);
    }
}

#[test]
fn only_the_store_folder_is_moved_with_its_layers_under_the_real_one() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let store = root.path().join("store");
    let new = root.path().join(".copanda");
    std::fs::create_dir_all(&store).expect("store");
    add(&store, "u1", "from the store", 100);
    std::fs::write(old.join(CONFIG), b"from the real folder").expect("config");
    std::fs::create_dir_all(old.join("blobs")).expect("blobs");

    let sources = [local(&old), from_store(&store, &old)];
    assert_eq!(settled_at(&new, &sources, &[]), Settled::Moved);

    assert_eq!(kept(&new), vec!["from the store"]);
    assert_eq!(
        std::fs::read(new.join(CONFIG)).expect("config"),
        b"from the real folder"
    );
}

#[test]
fn what_only_the_store_wal_holds_still_arrives_with_the_old_history() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let store = root.path().join("store");
    let work = root.path().join("work");
    let new = root.path().join(".copanda");
    for dir in [&store, &work] {
        std::fs::create_dir_all(dir).expect("dir");
    }
    {
        let live = open(&work);
        live.insert_item("u1", &text("in the database"), "in the database", 100)
            .expect("one");
        live.checkpoint().expect("checkpointed");
        std::fs::copy(work.join(HISTORY), old.join(HISTORY)).expect("db");
        live.insert_item("u2", &text("only in the wal"), "only in the wal", 200)
            .expect("two");
        std::fs::copy(work.join("history.db-wal"), store.join("history.db-wal")).expect("wal");
    }
    let later = std::fs::metadata(old.join(HISTORY))
        .and_then(|meta| meta.modified())
        .expect("written")
        + std::time::Duration::from_secs(1);
    std::fs::File::options()
        .write(true)
        .open(store.join("history.db-wal"))
        .and_then(|wal| wal.set_modified(later))
        .expect("newer");
    assert!(!old.join("history.db-wal").exists());
    let mixed = Source {
        name: "local",
        db: old.clone(),
        wal: vec![old.clone(), store.clone()],
        layers: vec![old.clone()],
    };

    assert_eq!(settled_at(&new, &[mixed], &[]), Settled::Moved);

    assert_eq!(kept(&new), vec!["in the database", "only in the wal"]);
}

#[test]
fn two_separate_histories_both_arrive_once_and_the_newest_gives_the_config() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let store = root.path().join("store");
    let new = root.path().join(".copanda");
    std::fs::create_dir_all(&store).expect("store");
    add(&old, "a", "only old", 10);
    add(&old, "b", "both", 20);
    add(&store, "c", "both", 25);
    add(&store, "d", "only store", 30);
    std::fs::write(old.join(CONFIG), b"old config").expect("config");
    std::fs::write(store.join(CONFIG), b"store config").expect("config");
    let past = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    std::fs::OpenOptions::new()
        .write(true)
        .open(old.join(HISTORY))
        .expect("open")
        .set_modified(past)
        .expect("older");

    let sources = [local(&old), from_store(&store, &old)];
    assert_eq!(settled_at(&new, &sources, &[]), Settled::Moved);

    assert_eq!(kept(&new), vec!["both", "only old", "only store"]);
    assert_eq!(
        std::fs::read(new.join(CONFIG)).expect("config"),
        b"store config"
    );
    assert_eq!(settled_at(&new, &sources, &[]), Settled::AlreadyThere);
    assert_eq!(kept(&new), vec!["both", "only old", "only store"]);
}

#[test]
fn a_pointer_to_a_chosen_folder_is_carried_alone_and_the_chosen_folder_is_not_touched() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let chosen = root.path().join("chosen");
    let new = root.path().join(".copanda");
    add(&chosen, "u1", "chosen item", 100);
    std::fs::write(old.join(POINTER), chosen.to_string_lossy().as_bytes()).expect("pointer");
    let before = bytes_of(&chosen);

    assert_eq!(
        settled_at(&new, &[local(&old)], std::slice::from_ref(&old)),
        Settled::Moved
    );

    assert_eq!(
        std::fs::read_to_string(new.join(POINTER)).expect("pointer"),
        chosen.to_string_lossy()
    );
    assert!(!new.join(HISTORY).exists());
    assert!(!new.join(CONFIG).exists());
    assert_eq!(bytes_of(&chosen), before);
    assert_eq!(kept(&chosen), vec!["chosen item"]);
}

#[test]
fn a_pointer_back_at_the_new_home_is_ignored() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    add(&old, "u1", "one", 100);
    std::fs::write(old.join(POINTER), new.to_string_lossy().as_bytes()).expect("pointer");

    assert_eq!(settled_at(&new, &[local(&old)], &[]), Settled::Moved);

    assert_eq!(kept(&new), vec!["one"]);
    assert!(!new.join(POINTER).exists());
}

#[test]
fn a_stale_half_built_folder_from_an_earlier_start_is_swept() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    let stale = root.path().join(".copanda.part-123");
    std::fs::create_dir_all(&stale).expect("stale");
    std::fs::write(stale.join("history.db"), b"half").expect("half");
    add(&old, "u1", "one", 100);

    assert_eq!(settled_at(&new, &[local(&old)], &[]), Settled::Moved);

    assert!(!stale.exists());
    assert_eq!(kept(&new), vec!["one"]);
}

#[test]
fn a_second_start_with_nothing_new_changes_nothing() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    add(&old, "u1", "one", 100);
    add(&old, "u2", "two", 200);
    assert_eq!(
        settled_at(&new, &[local(&old)], std::slice::from_ref(&old)),
        Settled::Moved
    );
    let taken = std::fs::read(new.join(TAKEN)).expect("taken");

    assert_eq!(
        settled_at(&new, &[local(&old)], std::slice::from_ref(&old)),
        Settled::AlreadyThere
    );

    assert_eq!(kept(&new), vec!["one", "two"]);
    assert_eq!(std::fs::read(new.join(TAKEN)).expect("taken"), taken);
}

#[test]
fn an_item_deleted_in_the_new_home_does_not_come_back_from_the_old_folder() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    add(&old, "u1", "keep", 100);
    add(&old, "u2", "delete me", 200);
    assert_eq!(settled_at(&new, &[local(&old)], &[]), Settled::Moved);
    {
        let seen = open(&new);
        let doomed = seen
            .list(&crate::Filter::default(), 10, None)
            .expect("listed")
            .rows
            .into_iter()
            .find(|row| row.preview == "delete me")
            .expect("there");
        seen.mark_deleted(doomed.id, 300).expect("deleted");
    }
    assert_eq!(kept(&new), vec!["keep"]);

    assert_eq!(settled_at(&new, &[local(&old)], &[]), Settled::AlreadyThere);

    assert_eq!(kept(&new), vec!["keep"]);
}

#[test]
fn an_old_build_writing_after_the_move_gets_only_that_item_brought_over() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    add(&old, "u1", "one", 100);
    add(&old, "u2", "two", 200);
    assert_eq!(
        settled_at(&new, &[local(&old)], std::slice::from_ref(&old)),
        Settled::Moved
    );
    add(&old, "u3", "written by the old build", 500);
    let lines = std::cell::RefCell::new(Vec::new());

    let again = settle(
        &new,
        &[local(&old)],
        std::slice::from_ref(&old),
        &scratch_of(&new),
        9_000_000,
        &|said| {
            lines.borrow_mut().push(said.to_owned());
        },
    );

    assert_eq!(again, Settled::AlreadyThere);
    assert_eq!(kept(&new), vec!["one", "two", "written by the old build"]);
    assert!(
        lines
            .borrow()
            .iter()
            .any(|said| said.starts_with("1 brought in")),
        "{:?}",
        lines.borrow()
    );
    let taken: BTreeMap<String, Mark> =
        serde_json::from_slice(&std::fs::read(new.join(TAKEN)).expect("taken")).expect("json");
    assert_eq!(taken.get("local").map(|mark| mark.newest), Some(500));
    assert_eq!(
        settled_at(&new, &[local(&old)], std::slice::from_ref(&old)),
        Settled::AlreadyThere
    );
    assert_eq!(kept(&new).len(), 3);
}

#[test]
fn old_folders_are_fenced_with_a_pointer_and_a_note_after_the_move() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let store = root.path().join("store");
    let absent = root.path().join("absent");
    let new = root.path().join(".copanda");
    std::fs::create_dir_all(&store).expect("store");
    add(&old, "u1", "one", 100);

    let fences = [old.clone(), store.clone(), absent.clone()];
    assert_eq!(settled_at(&new, &[local(&old)], &fences), Settled::Moved);

    for dir in [&old, &store] {
        assert_eq!(
            std::fs::read_to_string(dir.join(POINTER)).expect("pointer"),
            new.to_string_lossy()
        );
        assert!(dir.join(MOVED).is_file());
    }
    assert!(!absent.exists());
}

#[test]
fn fencing_again_after_the_user_chose_another_folder_rewrites_the_pointer() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let chosen = root.path().join("chosen");
    let new = root.path().join(".copanda");
    add(&old, "u1", "one", 100);
    assert_eq!(
        settled_at(&new, &[local(&old)], std::slice::from_ref(&old)),
        Settled::Moved
    );
    std::fs::create_dir_all(&chosen).expect("chosen");
    std::fs::write(new.join(POINTER), chosen.to_string_lossy().as_bytes()).expect("chose");
    std::fs::write(old.join(MOVED), b"my own words").expect("note");

    fence_all(&new, std::slice::from_ref(&old), &quiet);

    assert_eq!(
        std::fs::read_to_string(old.join(POINTER)).expect("pointer"),
        chosen.to_string_lossy()
    );
    assert_eq!(
        std::fs::read(old.join(MOVED)).expect("note"),
        b"my own words",
        "the note is written once"
    );
}

#[test]
fn a_history_that_is_not_a_database_fails_and_leaves_nothing_behind() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    std::fs::write(
        old.join(HISTORY),
        b"this is not a database at all, just text",
    )
    .expect("junk");
    std::fs::write(old.join(CONFIG), b"theme").expect("config");

    let said = settled_at(&new, &[local(&old)], std::slice::from_ref(&old));

    assert!(matches!(said, Settled::Failed(_)), "{said:?}");
    assert!(!new.exists());
    assert!(dir_of_parts(root.path()).is_empty());
    assert!(
        !old.join(POINTER).exists(),
        "nothing is fenced after a failure"
    );
}

#[test]
fn a_history_left_behind_a_pointer_is_never_merged_into_the_chosen_folder() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let chosen = root.path().join("chosen");
    let new = root.path().join(".copanda");
    add(&chosen, "u1", "chosen item", 100);
    add(&old, "u2", "left behind", 50);
    std::fs::write(old.join(POINTER), chosen.to_string_lossy().as_bytes()).expect("pointer");

    assert_eq!(settled_at(&new, &[local(&old)], &[]), Settled::Moved);
    assert_eq!(settled_at(&new, &[local(&old)], &[]), Settled::AlreadyThere);

    assert_eq!(kept(&chosen), vec!["chosen item"]);
}

#[test]
fn an_old_history_that_did_not_change_is_not_copied_again() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    add(&old, "u1", "one", 100);
    assert_eq!(settled_at(&new, &[local(&old)], &[]), Settled::Moved);
    let taken = Taken::read(&new);
    assert!(
        taken
            .0
            .get("local")
            .and_then(|mark| mark.seen.as_ref())
            .is_some()
    );

    let said = std::cell::RefCell::new(Vec::new());
    let say = |what: &str| said.borrow_mut().push(what.to_owned());
    std::fs::remove_file(new.join(HISTORY)).expect("gone");
    assert_eq!(
        settle(
            &new,
            &[local(&old)],
            &[],
            &scratch_of(&new),
            9_000_000,
            &say
        ),
        Settled::AlreadyThere
    );

    assert!(
        !new.join(HISTORY).exists(),
        "nothing was brought: {:?}",
        said.borrow()
    );
}

#[test]
fn an_image_whose_blob_and_config_sit_only_in_the_store_folder_still_arrives_whole() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let store = root.path().join("store");
    let work = root.path().join("work");
    let new = root.path().join(".copanda");
    std::fs::create_dir_all(&store).expect("store");
    {
        let live = open(&work);
        live.insert_item("u1", &heavy(), "picture", 100)
            .expect("heavy");
        live.checkpoint().expect("checkpointed");
    }
    std::fs::copy(work.join(HISTORY), old.join(HISTORY)).expect("db");
    missing_copied(&work.join("blobs"), &store.join("blobs")).expect("blobs");
    assert!(store.join("blobs").is_dir());
    assert!(!old.join("blobs").exists());
    std::fs::write(store.join(CONFIG), b"from the store").expect("config");
    let mixed = Source {
        name: "local",
        db: old.clone(),
        wal: vec![old.clone(), store.clone()],
        layers: vec![old.clone(), store.clone()],
    };

    assert_eq!(settled_at(&new, &[mixed], &[]), Settled::Moved);

    assert_eq!(kept(&new), vec!["picture"]);
    assert_eq!(
        std::fs::read(new.join(CONFIG)).expect("config"),
        b"from the store"
    );
    let seen = open(&new);
    let id = seen
        .list(&crate::Filter::default(), 10, None)
        .expect("listed")
        .rows
        .remove(0)
        .id;
    assert_eq!(
        seen.payload_of(id, SYNTHETIC_IMAGE)
            .expect("read")
            .expect("the blob came along")
            .len(),
        cp_core::item::INLINE_UP_TO + 64
    );
}

#[test]
fn a_store_pointer_carries_over_and_the_history_both_builds_had_left_stays_out() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let store = root.path().join("store");
    let chosen = root.path().join("chosen");
    let new = root.path().join(".copanda");
    std::fs::create_dir_all(&store).expect("store");
    add(&chosen, "c1", "already chosen", 50);
    add(&old, "o1", "left in the old folder", 100);
    std::fs::write(store.join(POINTER), chosen.to_string_lossy().as_bytes()).expect("pointer");

    let sources = [local(&old), from_store(&store, &old)];
    assert_eq!(settled_at(&new, &sources, &[]), Settled::Moved);

    assert_eq!(
        std::fs::read_to_string(new.join(POINTER)).expect("pointer"),
        chosen.to_string_lossy()
    );
    assert!(!new.join(HISTORY).exists());
    assert_eq!(kept(&chosen), vec!["already chosen"]);
    assert_eq!(settled_at(&new, &sources, &[]), Settled::AlreadyThere);
    assert_eq!(kept(&chosen), vec!["already chosen"]);
}

#[test]
fn a_wal_in_another_folder_older_than_the_history_is_ignored() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let store = root.path().join("store");
    let work = root.path().join("work");
    let new = root.path().join(".copanda");
    for dir in [&store, &work] {
        std::fs::create_dir_all(dir).expect("dir");
    }
    {
        let live = open(&work);
        live.insert_item("u1", &text("in the database"), "in the database", 100)
            .expect("one");
        live.checkpoint().expect("checkpointed");
        std::fs::copy(work.join(HISTORY), old.join(HISTORY)).expect("db");
        live.insert_item("u2", &text("stale"), "stale", 200)
            .expect("two");
        std::fs::copy(work.join("history.db-wal"), store.join("history.db-wal")).expect("wal");
    }
    let hours =
        |ago: u64| std::time::SystemTime::now() - std::time::Duration::from_secs(ago * 3600);
    let stamp = |at: &Path, when| {
        std::fs::OpenOptions::new()
            .write(true)
            .open(at)
            .expect("open")
            .set_modified(when)
            .expect("stamped");
    };
    stamp(&store.join("history.db-wal"), hours(5));
    stamp(&old.join(HISTORY), hours(1));
    let mixed = Source {
        name: "local",
        db: old.clone(),
        wal: vec![old.clone(), store.clone()],
        layers: vec![old.clone(), store.clone()],
    };

    let said = settled_at(&new, &[mixed], &[]);

    assert_eq!(said, Settled::Moved);
    assert_eq!(kept(&new), vec!["in the database"]);
}

#[test]
fn a_leftover_temp_copy_from_an_earlier_start_is_swept_by_a_move() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    let stale = scratch_of(&new).join("999-0");
    std::fs::create_dir_all(&stale).expect("stale");
    std::fs::write(stale.join(HISTORY), b"left behind").expect("left");
    aged(&stale, 3600);
    add(&old, "u1", "one", 100);

    assert_eq!(settled_at(&new, &[local(&old)], &[]), Settled::Moved);

    assert!(!stale.exists());
}

#[test]
fn a_second_pointer_to_another_folder_is_said_and_left_as_it_was() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let store = root.path().join("store");
    let first = root.path().join("first");
    let second = root.path().join("second");
    let new = root.path().join(".copanda");
    std::fs::create_dir_all(&store).expect("store");
    add(&first, "f1", "in the first", 50);
    add(&second, "s1", "in the second", 60);
    std::fs::write(old.join(POINTER), first.to_string_lossy().as_bytes()).expect("pointer");
    std::fs::write(store.join(POINTER), second.to_string_lossy().as_bytes()).expect("pointer");
    let said = std::cell::RefCell::new(Vec::new());
    let say = |what: &str| said.borrow_mut().push(what.to_owned());

    assert_eq!(
        settle(
            &new,
            &[local(&old), from_store(&store, &old)],
            &[],
            &scratch_of(&new),
            9_000_000,
            &say
        ),
        Settled::Moved
    );

    assert_eq!(
        std::fs::read_to_string(new.join(POINTER)).expect("pointer"),
        first.to_string_lossy()
    );
    assert!(
        said.borrow()
            .iter()
            .any(|one| one.contains(&*second.to_string_lossy())),
        "{:?}",
        said.borrow()
    );
    assert_eq!(kept(&second), vec!["in the second"]);
}

#[test]
fn a_leftover_temp_copy_is_swept_even_when_nothing_moves() {
    let root = tempfile::tempdir().expect("root");
    let new = root.path().join(".copanda");
    std::fs::create_dir_all(&new).expect("home");
    let stale = scratch_of(&new).join("998-0");
    std::fs::create_dir_all(&stale).expect("stale");
    aged(&stale, 3600);

    assert_eq!(settled_at(&new, &[], &[]), Settled::AlreadyThere);

    assert!(!stale.exists());
}

#[test]
fn a_fresh_install_has_nothing_to_move() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let store = root.path().join("store");
    let new = root.path().join(".copanda");
    assert!(!moves(&new, &[local(&old), from_store(&store, &old)]));
}

#[test]
fn nothing_moves_once_the_shared_folder_exists_even_with_old_history_left() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    add(&old, "u1", "one", 100);
    std::fs::create_dir_all(&new).expect("new");
    assert!(!moves(&new, &[local(&old)]));
}

#[test]
fn a_start_moves_when_only_the_old_folder_holds_a_history() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let store = root.path().join("store");
    let new = root.path().join(".copanda");
    add(&old, "u1", "one", 100);
    assert!(moves(&new, &[local(&old), from_store(&store, &old)]));
}

#[test]
fn a_start_moves_when_only_a_config_is_there() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    std::fs::write(old.join(CONFIG), b"theme = 1").expect("config");
    assert!(moves(&new, &[local(&old)]));
}

#[test]
fn a_start_moves_when_only_a_lives_in_pointer_is_there() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    std::fs::write(old.join(POINTER), b"elsewhere").expect("pointer");
    assert!(moves(&new, &[local(&old)]));
}

#[test]
fn a_start_moves_when_only_the_store_folder_holds_a_history() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let store = root.path().join("store");
    let new = root.path().join(".copanda");
    std::fs::create_dir_all(&store).expect("store");
    add(&store, "u1", "one", 100);
    assert!(moves(&new, &[local(&old), from_store(&store, &old)]));
}

#[test]
fn nothing_moves_after_the_data_was_moved() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    add(&old, "u1", "one", 100);
    let sources = [local(&old)];
    assert!(moves(&new, &sources));
    assert_eq!(settled_at(&new, &sources, &[]), Settled::Moved);
    assert!(!moves(&new, &sources));
}

fn aged(dir: &Path, seconds: u64) {
    let long_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(seconds);
    #[cfg(windows)]
    let opened = {
        use std::os::windows::fs::OpenOptionsExt;
        std::fs::File::options()
            .access_mode(0x100)
            .custom_flags(0x0200_0000)
            .open(dir)
    };
    #[cfg(not(windows))]
    let opened = std::fs::File::open(dir);
    opened
        .and_then(|handle| handle.set_modified(long_ago))
        .expect("aged");
}

#[test]
fn a_fresh_temp_copy_of_another_start_is_left_alone() {
    let root = tempfile::tempdir().expect("root");
    let new = root.path().join(".copanda");
    std::fs::create_dir_all(&new).expect("home");
    let busy = scratch_of(&new).join("997-0");
    std::fs::create_dir_all(&busy).expect("busy");
    let working = scratch_of(&new).join("996-0");
    std::fs::create_dir_all(&working).expect("working");
    aged(&working, 5 * 60);

    assert_eq!(settled_at(&new, &[], &[]), Settled::AlreadyThere);

    assert!(busy.exists());
    assert!(working.exists());
}

#[test]
fn nothing_outside_the_scratch_folder_is_swept() {
    let root = tempfile::tempdir().expect("root");
    let new = root.path().join(".copanda");
    std::fs::create_dir_all(&new).expect("home");
    let beside = root.path().join("999-0");
    std::fs::create_dir_all(&beside).expect("beside");
    aged(&beside, 3600);

    assert_eq!(settled_at(&new, &[], &[]), Settled::AlreadyThere);

    assert!(beside.exists());
}

#[test]
fn an_unchanged_old_history_is_not_even_opened_again() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    add(&old, "u1", "one", 100);
    assert_eq!(settled_at(&new, &[local(&old)], &[]), Settled::Moved);
    let db = old.join(HISTORY);
    let when = std::fs::metadata(&db)
        .and_then(|meta| meta.modified())
        .expect("written");
    let size = std::fs::metadata(&db).expect("size").len();
    std::fs::write(&db, vec![0u8; usize::try_from(size).expect("fits")]).expect("blank");
    std::fs::File::options()
        .write(true)
        .open(&db)
        .and_then(|file| file.set_modified(when))
        .expect("same time");
    let said = std::cell::RefCell::new(Vec::new());
    let say = |what: &str| said.borrow_mut().push(what.to_owned());

    assert_eq!(
        settle(
            &new,
            &[local(&old)],
            &[],
            &scratch_of(&new),
            9_000_000,
            &say
        ),
        Settled::AlreadyThere
    );

    assert!(said.borrow().is_empty(), "{:?}", said.borrow());
}

#[test]
fn a_source_without_a_history_or_living_where_the_data_lives_is_left_alone() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    add(&old, "u1", "one", 100);
    assert_eq!(settled_at(&new, &[local(&old)], &[]), Settled::Moved);
    let bare = root.path().join("bare");
    std::fs::create_dir_all(&bare).expect("bare");
    std::fs::write(bare.join(CONFIG), b"").expect("config");
    let taken = std::fs::read(new.join(TAKEN)).expect("taken");
    let said = std::cell::RefCell::new(Vec::new());
    let say = |what: &str| said.borrow_mut().push(what.to_owned());

    assert_eq!(
        settle(
            &new,
            &[local(&bare), local(&new)],
            &[],
            &scratch_of(&new),
            9_000_000,
            &say
        ),
        Settled::AlreadyThere
    );

    assert!(said.borrow().is_empty(), "{:?}", said.borrow());
    assert_eq!(std::fs::read(new.join(TAKEN)).expect("taken"), taken);
    assert_eq!(kept(&new), vec!["one"]);
}

#[test]
fn a_file_already_in_place_is_never_overwritten_by_one_carried_in() {
    let root = tempfile::tempdir().expect("root");
    let from = root.path().join("from");
    let into = root.path().join("into");
    std::fs::create_dir_all(from.join("ab")).expect("from");
    std::fs::create_dir_all(into.join("ab")).expect("into");
    std::fs::write(from.join("ab").join("one"), b"carried").expect("carried");
    std::fs::write(from.join("ab").join("two"), b"new").expect("new");
    std::fs::write(into.join("ab").join("one"), b"kept").expect("kept");

    missing_copied(&from, &into).expect("copied");

    assert_eq!(
        std::fs::read(into.join("ab").join("one")).expect("one"),
        b"kept"
    );
    assert_eq!(
        std::fs::read(into.join("ab").join("two")).expect("two"),
        b"new"
    );
}

fn left_in(scratch: &Path) -> Vec<String> {
    std::fs::read_dir(scratch)
        .map(|read| {
            read.flatten()
                .map(|one| one.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn no_temp_copy_of_a_history_outlives_the_start_that_made_it() {
    let root = tempfile::tempdir().expect("root");
    let old = older_folder(root.path());
    let new = root.path().join(".copanda");
    let scratch = scratch_of(&new);
    add(&old, "u1", "one", 100);
    assert_eq!(
        settled_at(&new, &[local(&old)], std::slice::from_ref(&old)),
        Settled::Moved
    );
    assert_eq!(left_in(&scratch), Vec::<String>::new());
    add(&old, "u2", "written by the old build", 500);

    assert_eq!(
        settled_at(&new, &[local(&old)], std::slice::from_ref(&old)),
        Settled::AlreadyThere
    );

    assert_eq!(kept(&new), vec!["one", "written by the old build"]);
    assert_eq!(left_in(&scratch), Vec::<String>::new());
}
