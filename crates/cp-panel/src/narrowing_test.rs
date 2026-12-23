use super::*;
use crate::note::heard_during;
use cp_core::item::{Format, Item, Payload};

#[cfg(windows)]
fn files_item(paths: &[String]) -> Item {
    Item {
        kind: Some(cp_core::kind::Kind::File),
        formats: vec![Format {
            id: "CF_HDROP".into(),
            payload: Payload::Inline(cp_win::drop::drop_of(paths)),
        }],
    }
}

#[cfg(target_os = "macos")]
fn files_item(paths: &[String]) -> Item {
    let urls: Vec<String> = paths.iter().map(|one| format!("file://{one}")).collect();
    Item {
        kind: Some(cp_core::kind::Kind::File),
        formats: vec![Format {
            id: "public.file-url".into(),
            payload: Payload::Inline(urls.join("\n").into_bytes()),
        }],
    }
}

struct Kept {
    store: Store,
    db: std::path::PathBuf,
    id: i64,
    paths: Vec<String>,
    _dir: tempfile::TempDir,
}

impl Kept {
    fn of(names: &[&str]) -> Self {
        let dir = tempfile::tempdir().expect("a scratch folder");
        let paths: Vec<String> = names
            .iter()
            .map(|name| dir.path().join(name).to_string_lossy().into_owned())
            .collect();
        let db = dir.path().join("history.db");
        let store = Store::open(&db).expect("a store");
        let id = store
            .insert_item("u1", &files_item(&paths), &paths.join("\n"), 1)
            .expect("files");
        store
            .raw()
            .busy_timeout(std::time::Duration::from_millis(5))
            .expect("a short wait");
        Self {
            db,
            store,
            id,
            paths,
            _dir: dir,
        }
    }

    fn held(&self) -> rusqlite::Connection {
        let other = rusqlite::Connection::open(&self.db).expect("another connection");
        other
            .execute_batch("BEGIN IMMEDIATE;")
            .expect("the write lock is taken");
        other
    }

    fn item(&self) -> Item {
        self.store.item(self.id).expect("read").expect("there")
    }

    fn asked(&self, id: i64, path: &str) -> (Settled, String) {
        let unwanted = Unwanted {
            id,
            path: path.to_owned(),
        };
        let mut ended = None;
        let heard = heard_during(|| {
            ended = Some(taken_out(&self.store, &unwanted, 9).expect("an answer"));
        });
        (ended.expect("an answer"), heard)
    }
}

#[test]
fn a_path_no_longer_there_answers_what_is_kept_without_writing() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let before = kept.item();
    let other = kept.held();

    let (ended, _) = kept.asked(kept.id, "nowhere.txt");

    assert_eq!(
        ended,
        Settled::Left(Left {
            files: 2,
            preview: crate::engine::preview_of(&before),
            first_gone: false,
        })
    );
    assert_eq!(kept.item(), before);
    drop(other);
}

#[test]
fn an_item_that_is_not_there_is_gone() {
    let kept = Kept::of(&["a.txt", "b.txt"]);

    let (ended, _) = kept.asked(kept.id + 100, &kept.paths[0]);

    assert_eq!(ended, Settled::Gone);
}

#[test]
fn the_only_file_is_never_taken_out() {
    let kept = Kept::of(&["a.txt"]);
    let before = kept.item();
    let other = kept.held();

    let (ended, heard) = kept.asked(kept.id, &kept.paths[0]);

    assert_eq!(ended, Settled::Failed);
    assert!(heard.contains("the only file left"), "{heard}");
    assert_eq!(kept.item(), before);
    drop(other);
}
