use crate::narrowing::{self, Left, Unwanted};
use crate::note::note;
use cp_core::closing::PATIENCE;
use cp_store::{Seen, Store};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const INSISTS_FOR: Duration = Duration::from_secs(60);
const EACH_TRY: Duration = Duration::from_millis(250);
const BETWEEN_TRIES: Duration = Duration::from_millis(50);
const LAST_CHANCE: Duration = Duration::from_millis(1_000);

const _: () = assert!(LAST_CHANCE.as_millis() + EACH_TRY.as_millis() < PATIENCE.as_millis());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emptied {
    Everything,
    APart,
    FromSettings(Option<u64>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    Drop(Unwanted),
    Pin(Seen, bool),
    Remove { seen: Seen, private: bool },
    Name(Seen, Option<String>),
    Broken(Seen),
    Tag(Seen, String),
    Untag(Seen, String),
    Used(Seen),
    Empty(Emptied, Vec<Seen>),
    Expired(Vec<Seen>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settled {
    Done,
    Left(Left),
    Cleared(usize),
    Gone,
    Failed,
}

impl What {
    fn on_the_same_matter(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Drop(one), Self::Drop(two)) => one == two,
            (Self::Pin(one, _), Self::Pin(two, _))
            | (Self::Remove { seen: one, .. }, Self::Remove { seen: two, .. })
            | (Self::Name(one, _), Self::Name(two, _))
            | (Self::Broken(one), Self::Broken(two)) => one.id == two.id,
            (
                Self::Tag(one, said) | Self::Untag(one, said),
                Self::Tag(two, other) | Self::Untag(two, other),
            ) => one.id == two.id && cp_store::same_tag(said, other),
            (Self::Empty(..), Self::Empty(..)) | (Self::Expired(_), Self::Expired(_)) => true,
            _ => false,
        }
    }

    fn undone(&self) -> String {
        match self {
            Self::Drop(unwanted) => format!("a file could not be taken out of {}", unwanted.id),
            Self::Pin(seen, true) => format!("{} could not be pinned", seen.id),
            Self::Pin(seen, false) => format!("{} could not be unpinned", seen.id),
            Self::Remove { seen, .. } => format!("{} could not be deleted", seen.id),
            Self::Name(seen, _) => format!("{} could not be named", seen.id),
            Self::Broken(seen) => format!("{} could not be marked as gone", seen.id),
            Self::Tag(seen, _) | Self::Untag(seen, _) => {
                format!("the tags of {} could not change", seen.id)
            }
            Self::Used(seen) => format!("{} was pasted and nobody wrote it down", seen.id),
            Self::Empty(..) => "the history could not be emptied".to_owned(),
            Self::Expired(_) => {
                "what was copied in a private window could not be let go".to_owned()
            }
        }
    }
}

struct Ask {
    what: What,
    at: i64,
    since: Instant,
}

pub struct Writer {
    asks: RefCell<Option<mpsc::Sender<Ask>>>,
    settled: mpsc::Receiver<(What, Settled)>,
    waiting: RefCell<Vec<What>>,
    closing: Arc<OnceLock<Instant>>,
    thread: Cell<Option<JoinHandle<()>>>,
}

impl Writer {
    pub fn start(db: PathBuf, told: impl Fn() + Send + 'static) -> Self {
        let (asks, asked) = mpsc::channel::<Ask>();
        let (settles, settled) = mpsc::channel();
        let closing = Arc::new(OnceLock::new());
        let closed = closing.clone();
        let spawned = std::thread::Builder::new()
            .name("writer".into())
            .spawn(move || {
                let store = match Store::join(&db) {
                    Ok(store) => store,
                    Err(why) => {
                        note(&format!("nobody writes what the panel is asked for: {why}"));
                        return;
                    }
                };
                for ask in asked {
                    let ended = insisted(&store, &ask, INSISTS_FOR, &closed);
                    if settles.send((ask.what, ended)).is_err() {
                        return;
                    }
                    told();
                }
            });
        if let Err(why) = &spawned {
            note(&format!("nobody writes what the panel is asked for: {why}"));
        }
        Self {
            asks: RefCell::new(Some(asks)),
            settled,
            waiting: RefCell::new(Vec::new()),
            closing,
            thread: Cell::new(spawned.ok()),
        }
    }

    pub fn ask(&self, what: What) -> bool {
        if self.last_about(&what).as_ref() == Some(&what) {
            return true;
        }
        let ask = Ask {
            what: what.clone(),
            at: crate::app::now_ms(),
            since: Instant::now(),
        };
        let sent = self
            .asks
            .borrow()
            .as_ref()
            .is_some_and(|asks| asks.send(ask).is_ok());
        if sent {
            self.waiting.borrow_mut().push(what);
        }
        sent
    }

    fn last_about(&self, what: &What) -> Option<What> {
        let waiting = self.waiting.borrow();
        waiting
            .iter()
            .rev()
            .find(|one| one.on_the_same_matter(what))
            .cloned()
    }

    pub fn waits_for(&self, what: &What) -> bool {
        self.waiting.borrow().contains(what)
    }

    pub fn will_pin(&self, id: i64) -> bool {
        let waiting = self.waiting.borrow();
        waiting
            .iter()
            .any(|one| matches!(one, What::Pin(seen, true) if seen.id == id))
    }

    pub fn next_settled(&self) -> Option<(What, Settled)> {
        let (what, ended) = self.settled.try_recv().ok()?;
        let mut waiting = self.waiting.borrow_mut();
        if let Some(at) = waiting.iter().position(|one| *one == what) {
            waiting.remove(at);
        }
        Some((what, ended))
    }

    #[cfg(test)]
    pub fn idle(&self) -> bool {
        self.waiting.borrow().is_empty()
    }

    pub fn take_no_more(&self) {
        let _ = self.closing.set(Instant::now());
        self.asks.borrow_mut().take();
    }

    pub fn close(&self) {
        self.take_no_more();
        let waited = self.closing.get().map_or(Duration::ZERO, Instant::elapsed);
        let left = PATIENCE.saturating_sub(waited);
        if let Some(thread) = self.thread.take()
            && !cp_core::closing::join_within(thread, left)
        {
            note("something was still waiting to be written, so it may be as it was");
        }
    }
}

fn insisted(store: &Store, ask: &Ask, most: Duration, closing: &OnceLock<Instant>) -> Settled {
    let given_up = || closing.get().is_some_and(|at| at.elapsed() >= LAST_CHANCE);
    loop {
        if given_up() {
            note(&format!("{}: the panel is closing", ask.what.undone()));
            return Settled::Failed;
        }
        let _ = store.raw().busy_timeout(EACH_TRY);
        match written(store, &ask.what, ask.at) {
            Ok(settled) => return settled,
            Err(cp_store::Error::NoSuchItem { .. }) => return Settled::Gone,
            Err(why) if why.is_busy() && ask.since.elapsed() < most => {
                std::thread::sleep(BETWEEN_TRIES);
            }
            Err(why) => {
                note(&format!("{}: {why}", ask.what.undone()));
                return Settled::Failed;
            }
        }
    }
}

fn written(store: &Store, what: &What, at: i64) -> cp_store::Result<Settled> {
    let landed = match what {
        What::Drop(unwanted) => return narrowing::taken_out(store, unwanted, at),
        What::Empty(_, seen) => return store.clear_seen(seen, at).map(Settled::Cleared),
        What::Expired(seen) => return store.forget_seen(seen, at).map(Settled::Cleared),
        What::Remove { seen, .. } => store.delete_seen(*seen, at)?.then_some(true),
        What::Pin(seen, on) => store.on_the_same(*seen, |store| {
            store.set_pinned(seen.id, *on, at).map(|()| true)
        })?,
        What::Name(seen, name) => {
            store.on_the_same(*seen, |store| store.set_label(seen.id, name.as_deref(), at))?
        }
        What::Broken(seen) => {
            store.on_the_same(*seen, |store| store.mark_broken(seen.id, at).map(|()| true))?
        }
        What::Tag(seen, tag) => {
            store.on_the_same(*seen, |store| store.add_tag(seen.id, tag, at))?
        }
        What::Untag(seen, tag) => store.on_the_same(*seen, |store| {
            store.drop_tag(seen.id, tag, at).map(|_| true)
        })?,
        What::Used(seen) => store.on_the_same(*seen, |store| {
            store.record_paste(seen.id, at).map(|()| true)
        })?,
    };
    Ok(match landed {
        Some(true) => Settled::Done,
        Some(false) => Settled::Failed,
        None => Settled::Gone,
    })
}

#[cfg(test)]
#[path = "writer_test.rs"]
mod tests;
