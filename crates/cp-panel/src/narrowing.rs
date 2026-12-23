use crate::here;
use crate::note::note;
use cp_store::Store;
use cp_store::regroup::Narrowed;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const INSISTS_FOR: Duration = Duration::from_secs(60);
const BETWEEN_TRIES: Duration = Duration::from_millis(50);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unwanted {
    pub id: i64,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settled {
    Left(Left),
    Gone,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    pub files: i64,
    pub preview: String,
    pub first_gone: bool,
}

pub struct Narrowing {
    asks: Option<mpsc::Sender<Unwanted>>,
    settled: mpsc::Receiver<(Unwanted, Settled)>,
    waiting: Vec<Unwanted>,
    closing: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Narrowing {
    pub fn start(db: PathBuf, told: impl Fn() + Send + 'static) -> Self {
        let (asks, asked) = mpsc::channel::<Unwanted>();
        let (settles, settled) = mpsc::channel();
        let closing = Arc::new(AtomicBool::new(false));
        let closed = closing.clone();
        let spawned = std::thread::Builder::new()
            .name("narrowing".into())
            .spawn(move || {
                let store = match Store::join(&db) {
                    Ok(store) => store,
                    Err(why) => {
                        note(&format!("nobody takes files out of a group: {why}"));
                        return;
                    }
                };
                for unwanted in asked {
                    let ended = insisted(&store, &unwanted, INSISTS_FOR, &closed);
                    if settles.send((unwanted, ended)).is_err() {
                        return;
                    }
                    told();
                }
            });
        if let Err(why) = &spawned {
            note(&format!("nobody takes files out of a group: {why}"));
        }
        Self {
            asks: Some(asks),
            settled,
            waiting: Vec::new(),
            closing,
            thread: spawned.ok(),
        }
    }

    pub fn waits_for(&self, unwanted: &Unwanted) -> bool {
        self.waiting.contains(unwanted)
    }

    pub fn ask(&mut self, unwanted: Unwanted) -> bool {
        let sent = self
            .asks
            .as_ref()
            .is_some_and(|asks| asks.send(unwanted.clone()).is_ok());
        if sent {
            self.waiting.push(unwanted);
        }
        sent
    }

    pub fn next_settled(&mut self) -> Option<(Unwanted, Settled)> {
        let (unwanted, ended) = self.settled.try_recv().ok()?;
        self.waiting.retain(|one| *one != unwanted);
        Some((unwanted, ended))
    }

    #[cfg(test)]
    pub fn idle(&self) -> bool {
        self.waiting.is_empty()
    }

    pub fn close(&mut self) {
        self.closing.store(true, Ordering::SeqCst);
        self.asks = None;
        if let Some(thread) = self.thread.take()
            && !cp_core::closing::join_soon(thread)
        {
            note("a file was still waiting to be taken out of its group, so it may stay in it");
        }
    }
}

fn insisted(store: &Store, unwanted: &Unwanted, most: Duration, closing: &AtomicBool) -> Settled {
    let id = unwanted.id;
    let began = Instant::now();
    loop {
        match taken_out(store, unwanted) {
            Ok(settled) => return settled,
            Err(cp_store::Error::NoSuchItem { .. }) => return Settled::Gone,
            Err(why)
                if why.is_busy() && began.elapsed() < most && !closing.load(Ordering::SeqCst) =>
            {
                std::thread::sleep(BETWEEN_TRIES);
            }
            Err(why) => {
                note(&format!("a file could not be taken out of {id}: {why}"));
                return Settled::Failed;
            }
        }
    }
}

fn taken_out(store: &Store, unwanted: &Unwanted) -> cp_store::Result<Settled> {
    let id = unwanted.id;
    let Some(item) = store.item(id)? else {
        return Ok(Settled::Gone);
    };
    let mut left = here::content_of(&item, None).paths;
    let Some(at) = left.iter().position(|path| *path == unwanted.path) else {
        return Ok(Settled::Left(Left {
            files: count_of(&left),
            preview: crate::engine::preview_of(&item),
            first_gone: false,
        }));
    };
    if left.len() < 2 {
        note(&format!("the only file left in {id} was not taken out"));
        return Ok(Settled::Failed);
    }
    left.remove(at);
    let narrowed = here::narrowed(&item, &left);
    let preview = crate::engine::preview_of(&narrowed);
    let first_gone = at == 0;
    let jobs = if first_gone {
        crate::engine::jobs_for(&narrowed)
    } else {
        &[]
    };
    let files = count_of(&left);
    store.narrow_files(
        id,
        &Narrowed {
            item: &narrowed,
            preview: &preview,
            files,
            first_gone,
            jobs,
        },
        crate::app::now_ms(),
    )?;
    Ok(Settled::Left(Left {
        files,
        preview,
        first_gone,
    }))
}

fn count_of(paths: &[String]) -> i64 {
    i64::try_from(paths.len()).unwrap_or(i64::MAX)
}

#[cfg(test)]
#[path = "narrowing_test.rs"]
mod tests;
