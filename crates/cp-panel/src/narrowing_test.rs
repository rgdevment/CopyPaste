use super::*;
use crate::note::heard_during;
use cp_core::item::{Format, Item, Payload};

const BRIEF: Duration = Duration::from_millis(5);
const LONG: Duration = Duration::from_secs(30);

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
    db: PathBuf,
    store: Store,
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
        store.raw().busy_timeout(BRIEF).expect("a short wait");
        Self {
            db,
            store,
            id,
            paths,
            _dir: dir,
        }
    }

    fn unwanted(&self, path: &str) -> Unwanted {
        Unwanted {
            id: self.id,
            path: path.to_owned(),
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

    fn asked(&self, path: &str, most: Duration, closing: bool) -> (Settled, String) {
        let unwanted = self.unwanted(path);
        let closing = AtomicBool::new(closing);
        let mut ended = None;
        let heard = heard_during(|| {
            ended = Some(insisted(&self.store, &unwanted, most, &closing));
        });
        (ended.expect("an answer"), heard)
    }
}

#[test]
fn a_history_held_past_the_limit_fails_and_leaves_a_note() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let _other = kept.held();
    let most = Duration::from_millis(120);
    let began = Instant::now();

    let (ended, heard) = kept.asked(&kept.paths[0], most, false);

    assert_eq!(ended, Settled::Failed);
    assert!(began.elapsed() >= most, "it insisted until the limit");
    assert!(heard.contains("could not be taken out"), "{heard}");
}

#[test]
fn a_panel_that_is_closing_tries_only_once() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let _other = kept.held();
    let began = Instant::now();

    let (ended, _) = kept.asked(&kept.paths[0], LONG, true);

    assert_eq!(ended, Settled::Failed);
    assert!(began.elapsed() < LONG);
}

#[test]
fn a_path_no_longer_there_answers_what_is_kept_without_writing() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let before = kept.item();
    let _other = kept.held();

    let (ended, _) = kept.asked("nowhere.txt", Duration::ZERO, false);

    assert_eq!(
        ended,
        Settled::Left(Left {
            files: 2,
            preview: crate::engine::preview_of(&before),
            first_gone: false,
        })
    );
    assert_eq!(kept.item(), before);
}

#[test]
fn an_item_that_is_not_there_is_gone() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let unwanted = Unwanted {
        id: kept.id + 100,
        path: kept.paths[0].clone(),
    };

    let ended = insisted(
        &kept.store,
        &unwanted,
        Duration::ZERO,
        &AtomicBool::new(false),
    );

    assert_eq!(ended, Settled::Gone);
}

#[test]
fn the_only_file_is_never_taken_out() {
    let kept = Kept::of(&["a.txt"]);
    let before = kept.item();
    let _other = kept.held();

    let (ended, heard) = kept.asked(&kept.paths[0], Duration::ZERO, false);

    assert_eq!(ended, Settled::Failed);
    assert!(heard.contains("the only file left"), "{heard}");
    assert_eq!(kept.item(), before);
}

#[test]
fn closing_with_nothing_asked_ends_the_thread_and_takes_no_more() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let mut narrowing = Narrowing::start(kept.db.clone(), || {});

    let heard = heard_during(|| narrowing.close());

    assert_eq!(heard, "", "nothing was left waiting");
    assert!(narrowing.thread.is_none());
    assert!(!narrowing.ask(kept.unwanted(&kept.paths[0])));
    assert!(narrowing.idle());
}

#[test]
fn a_history_that_cannot_be_joined_takes_no_asks() {
    let dir = tempfile::tempdir().expect("a scratch folder");
    let db = dir.path().join("nowhere").join("history.db");
    let mut narrowing = Narrowing::start(db, || {});
    let began = Instant::now();
    while narrowing
        .thread
        .as_ref()
        .is_some_and(|thread| !thread.is_finished())
    {
        assert!(began.elapsed() < LONG, "the thread never gave up");
        std::thread::sleep(BRIEF);
    }

    let asked = narrowing.ask(Unwanted {
        id: 1,
        path: "a.txt".into(),
    });

    assert!(!asked);
    assert!(narrowing.idle());
}
