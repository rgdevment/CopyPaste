use super::*;
use crate::note::heard_during;
use cp_core::item::{Format, Item, Payload};

const BRIEF: Duration = Duration::from_millis(5);
const LONG: Duration = Duration::from_secs(30);
const SLACK: Duration = Duration::from_secs(1);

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
    db: PathBuf,
    id: i64,
    paths: Vec<String>,
    dir: tempfile::TempDir,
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
        Self {
            store,
            db,
            id,
            paths,
            dir,
        }
    }

    fn seen(&self) -> Seen {
        self.store.seen_of(self.id).expect("read").expect("there")
    }

    fn unwanted(&self, path: &str) -> What {
        What::Drop(Unwanted {
            id: self.id,
            path: path.to_owned(),
        })
    }

    fn held(&self) -> rusqlite::Connection {
        let other = rusqlite::Connection::open(&self.db).expect("another connection");
        other
            .execute_batch("BEGIN IMMEDIATE;")
            .expect("the write lock is taken");
        other
    }

    fn asked(
        &self,
        what: What,
        since: Instant,
        most: Duration,
        closing: bool,
    ) -> (Settled, String) {
        let ask = Ask { what, at: 9, since };
        let signal = OnceLock::new();
        if closing {
            signal.set(Instant::now()).expect("the signal");
        }
        let mut ended = None;
        let heard = heard_during(|| {
            ended = Some(insisted(&self.store, &ask, most, &signal));
        });
        (ended.expect("an answer"), heard)
    }

    fn now(&self, what: What) -> Settled {
        self.asked(what, Instant::now(), LONG, false).0
    }
}

fn answered(writer: &Writer) -> (What, Settled) {
    let began = Instant::now();
    loop {
        if let Some(one) = writer.next_settled() {
            return one;
        }
        assert!(began.elapsed() < LONG, "nobody answered");
        std::thread::sleep(BRIEF);
    }
}

fn queued(writer: &Writer) -> usize {
    writer.waiting.borrow().len()
}

#[test]
fn a_history_held_past_the_limit_fails_and_leaves_a_note() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let other = kept.held();
    let most = Duration::from_millis(400);
    let began = Instant::now();

    let (ended, heard) = kept.asked(kept.unwanted(&kept.paths[0]), began, most, false);

    assert_eq!(ended, Settled::Failed);
    assert!(began.elapsed() >= most, "it insisted until the limit");
    assert!(heard.contains("could not be taken out"), "{heard}");
    drop(other);
}

#[test]
fn the_limit_runs_from_when_it_was_asked_and_not_from_when_it_is_tried() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let other = kept.held();
    let began = Instant::now();
    let since = began
        .checked_sub(Duration::from_secs(61))
        .expect("an earlier moment");

    let (ended, _) = kept.asked(
        What::Pin(kept.seen(), true),
        since,
        Duration::from_secs(60),
        false,
    );

    assert_eq!(ended, Settled::Failed);
    assert!(began.elapsed() < LONG, "{:?}", began.elapsed());
    drop(other);
}

#[test]
fn a_history_freed_within_the_limit_is_written() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let other = kept.held();
    let what = What::Pin(kept.seen(), true);
    let freeing = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(400));
        other.execute_batch("ROLLBACK;").expect("let go");
    });

    let ended = kept.now(what);

    freeing.join().expect("freed");
    assert_eq!(ended, Settled::Done);
    assert_eq!(kept.store.pinned_of(kept.id).expect("read"), Some(true));
}

#[test]
fn a_panel_that_is_closing_insists_only_a_moment_more() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let other = kept.held();
    let began = Instant::now();

    let (ended, _) = kept.asked(kept.unwanted(&kept.paths[0]), began, LONG, true);

    assert_eq!(ended, Settled::Failed);
    assert!(began.elapsed() >= LAST_CHANCE, "{:?}", began.elapsed());
    assert!(began.elapsed() < LONG, "{:?}", began.elapsed());
    drop(other);
}

#[test]
fn a_file_of_an_item_that_is_not_there_is_gone() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let unwanted = What::Drop(Unwanted {
        id: kept.id + 100,
        path: kept.paths[0].clone(),
    });

    assert_eq!(kept.now(unwanted), Settled::Gone);
}

#[test]
fn what_was_asked_of_an_item_that_was_replaced_is_gone_and_touches_nothing() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let old = Seen {
        created_at: kept.seen().created_at + 1,
        ..kept.seen()
    };
    for what in [
        What::Pin(old, true),
        What::Remove {
            seen: old,
            private: false,
        },
        What::Name(old, Some("name".into())),
        What::Broken(old),
        What::Tag(old, "work".into()),
        What::Untag(old, "work".into()),
        What::Used(old),
    ] {
        let said = format!("{what:?}");
        assert_eq!(kept.now(what), Settled::Gone, "{said}");
    }
    assert_eq!(kept.store.pinned_of(kept.id).expect("read"), Some(false));
    assert_eq!(kept.store.label_of(kept.id).expect("read"), None);
    assert!(kept.store.tags_of(kept.id).expect("read").is_empty());
}

#[test]
fn every_kind_of_ask_is_written_when_nothing_is_in_the_way() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let seen = kept.seen();
    for what in [
        What::Pin(seen, true),
        What::Name(seen, Some("name".into())),
        What::Broken(seen),
        What::Tag(seen, "work".into()),
        What::Untag(seen, "work".into()),
        What::Used(seen),
    ] {
        let said = format!("{what:?}");
        assert_eq!(kept.now(what), Settled::Done, "{said}");
    }
    assert_eq!(
        kept.now(What::Empty(Emptied::Everything, vec![seen])),
        Settled::Cleared(0),
        "a pinned one is not loose"
    );
    assert_eq!(kept.now(What::Expired(Vec::new())), Settled::Cleared(0));
    assert_eq!(
        kept.now(What::Remove {
            seen,
            private: false
        }),
        Settled::Done
    );
    assert_eq!(kept.store.seen_of(kept.id).expect("read"), None);
}

#[test]
fn closing_with_nothing_asked_ends_the_thread_and_takes_no_more() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let writer = Writer::start(kept.db.clone(), || {});

    let heard = heard_during(|| writer.close());

    assert_eq!(heard, "", "nothing was left waiting");
    assert!(writer.thread.take().is_none());
    assert!(!writer.ask(kept.unwanted(&kept.paths[0])));
    assert!(writer.idle());
    drop(writer);
    drop(kept.store);
    drop(kept.dir);
}

#[test]
fn a_history_that_cannot_be_joined_takes_no_asks() {
    let dir = tempfile::tempdir().expect("a scratch folder");
    let writer = Writer::start(dir.path().join("nowhere").join("history.db"), || {});
    let began = Instant::now();
    loop {
        let thread = writer.thread.take().expect("a thread");
        let over = thread.is_finished();
        writer.thread.set(Some(thread));
        if over {
            break;
        }
        assert!(began.elapsed() < LONG, "the thread never gave up");
        std::thread::sleep(BRIEF);
    }

    let asked = writer.ask(What::Expired(Vec::new()));

    assert!(!asked);
    assert!(writer.idle());
}

#[test]
fn the_same_ask_twice_is_queued_once() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let seen = kept.seen();
    for what in [
        kept.unwanted(&kept.paths[0]),
        What::Pin(seen, true),
        What::Name(seen, Some("a".into())),
        What::Broken(seen),
        What::Tag(seen, "work".into()),
        What::Remove {
            seen,
            private: false,
        },
        What::Empty(Emptied::Everything, vec![seen]),
        What::Expired(vec![seen]),
    ] {
        let other = kept.held();
        let writer = Writer::start(kept.db.clone(), || {});
        let said = format!("{what:?}");

        assert!(writer.ask(what.clone()), "{said}");
        assert!(writer.ask(what), "{said}");

        assert_eq!(queued(&writer), 1, "{said}");
        writer.close();
        drop(other);
    }
}

#[test]
fn a_change_of_mind_is_queued_and_the_last_word_wins() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let seen = kept.seen();
    let other = kept.held();
    let writer = Writer::start(kept.db.clone(), || {});
    let name = |said: &str| What::Name(seen, Some(said.into()));

    for what in [name("A"), name("B"), name("A")] {
        writer.ask(what);
    }

    assert_eq!(queued(&writer), 3);
    other.execute_batch("ROLLBACK;").expect("let go");
    for said in ["A", "B", "A"] {
        assert_eq!(answered(&writer), (name(said), Settled::Done));
    }
    assert!(writer.idle());
    assert_eq!(
        kept.store.label_of(kept.id).expect("read").as_deref(),
        Some("A")
    );
    writer.close();
    drop(other);
}

#[test]
fn every_use_is_queued_even_when_it_looks_like_the_last() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let seen = kept.seen();
    let other = kept.held();
    let writer = Writer::start(kept.db.clone(), || {});

    writer.ask(What::Used(seen));
    writer.ask(What::Used(seen));

    assert_eq!(queued(&writer), 2);
    writer.close();
    drop(other);
}

#[test]
fn a_pin_still_waiting_is_known_until_it_is_answered() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let seen = kept.seen();
    let other = kept.held();
    let writer = Writer::start(kept.db.clone(), || {});

    writer.ask(What::Pin(seen, true));

    assert!(writer.will_pin(kept.id));
    assert!(!writer.will_pin(kept.id + 1));
    assert!(writer.waits_for(&What::Pin(seen, true)));
    other.execute_batch("ROLLBACK;").expect("let go");
    answered(&writer);
    assert!(!writer.will_pin(kept.id));
    writer.close();
    drop(other);
}

#[test]
fn each_answer_is_told_as_it_lands() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let (told, heard) = mpsc::channel();
    let writer = Writer::start(kept.db.clone(), move || {
        let _ = told.send(());
    });

    writer.ask(What::Pin(kept.seen(), true));

    heard.recv_timeout(LONG).expect("told");
    assert!(writer.next_settled().is_some());
    writer.close();
}

#[test]
fn closing_as_the_history_is_let_go_still_writes_what_waited() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let other = kept.held();
    let writer = Writer::start(kept.db.clone(), || {});
    writer.ask(What::Pin(kept.seen(), true));
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(500));
        drop(other);
    });

    writer.close();

    letting_go.join().expect("let go");
    assert_eq!(kept.store.pinned_of(kept.id).expect("read"), Some(true));
}

#[test]
fn once_the_last_chance_is_over_nothing_more_is_written() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let signal = OnceLock::new();
    signal
        .set(Instant::now() - LAST_CHANCE)
        .expect("the signal");
    let ask = Ask {
        what: What::Pin(kept.seen(), true),
        at: 9,
        since: Instant::now(),
    };

    let ended = insisted(&kept.store, &ask, LONG, &signal);

    assert_eq!(ended, Settled::Failed);
    assert_eq!(kept.store.pinned_of(kept.id).expect("read"), Some(false));
}

#[test]
fn the_wait_to_close_counts_from_the_signal() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let other = kept.held();
    let writer = Writer::start(kept.db.clone(), || {});
    for _ in 0..20 {
        writer.ask(What::Used(kept.seen()));
    }
    writer.take_no_more();
    let began = Instant::now();
    std::thread::sleep(Duration::from_millis(1_200));

    writer.close();

    let took = began.elapsed();
    assert!(took < PATIENCE + SLACK, "{took:?}");
    drop(other);
}

#[test]
fn closing_over_a_held_history_returns_soon() {
    let kept = Kept::of(&["a.txt", "b.txt"]);
    let seen = kept.seen();
    let other = kept.held();
    let writer = Writer::start(kept.db.clone(), || {});
    writer.ask(What::Pin(seen, true));
    writer.ask(What::Used(seen));
    let began = Instant::now();

    writer.close();

    assert!(began.elapsed() < PATIENCE + SLACK, "{:?}", began.elapsed());
    drop(other);
    assert_eq!(kept.store.pinned_of(kept.id).expect("read"), Some(false));
}
