use slint::{Rgba8Pixel, SharedPixelBuffer};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Weak;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, OnceLock, PoisonError};

use crate::model::Rows;

pub const AROUND: usize = 8;
const WAITING_AT_MOST: usize = 48;

static HELD_AT_MOST: AtomicUsize = AtomicUsize::new(cp_config::ThumbQuality::Medium.held_bytes());
static NEXT_SHELF: AtomicU64 = AtomicU64::new(1);

pub type Pixels = SharedPixelBuffer<Rgba8Pixel>;

pub fn hold_at_most(bytes: usize) {
    HELD_AT_MOST.store(bytes.max(1), Ordering::Relaxed);
}

pub fn held_at_most() -> usize {
    HELD_AT_MOST.load(Ordering::Relaxed)
}

pub fn next_shelf() -> u64 {
    NEXT_SHELF.fetch_add(1, Ordering::Relaxed)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub shelf: u64,
    pub id: i64,
    pub epoch: u64,
    pub path: String,
}

pub fn read(path: &str) -> Option<Pixels> {
    let bytes = std::fs::read(path).ok()?;
    let drawn = cp_core::thumbnail::pixels_of(&bytes, 0)?;
    Some(SharedPixelBuffer::clone_from_slice(
        &drawn.rgba,
        drawn.width,
        drawn.height,
    ))
}

#[derive(Default)]
pub struct Waiting {
    asked: Vec<Asked>,
}

impl Waiting {
    pub fn push(&mut self, asked: Asked) -> Option<Asked> {
        self.asked
            .retain(|one| one.shelf != asked.shelf || one.id != asked.id);
        self.asked.push(asked);
        (self.asked.len() > WAITING_AT_MOST).then(|| self.asked.remove(0))
    }

    pub fn drop_shelf(&mut self, shelf: u64) {
        self.asked.retain(|one| one.shelf != shelf);
    }

    pub fn next(&mut self) -> Option<Asked> {
        self.asked.pop()
    }
}

type Queue = (Mutex<Waiting>, Condvar);

fn queue() -> &'static Queue {
    static QUEUE: OnceLock<Queue> = OnceLock::new();
    QUEUE.get_or_init(|| {
        let spawned = std::thread::Builder::new()
            .name("thumbnails".to_owned())
            .spawn(drawer);
        if let Err(why) = spawned {
            crate::note::note(&format!("nobody reads the thumbnails: {why}"));
        }
        (Mutex::new(Waiting::default()), Condvar::new())
    })
}

pub fn ask(asked: Asked) {
    let (waiting, ring) = queue();
    let dropped = waiting
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(asked);
    ring.notify_one();
    if let Some(dropped) = dropped {
        let _ = slint::invoke_from_event_loop(move || forgotten(&dropped));
    }
}

fn drawer() {
    loop {
        let asked = {
            let (waiting, ring) = queue();
            let mut waiting = waiting.lock().unwrap_or_else(PoisonError::into_inner);
            loop {
                if let Some(asked) = waiting.next() {
                    break asked;
                }
                waiting = ring.wait(waiting).unwrap_or_else(PoisonError::into_inner);
            }
        };
        let drawn = read(&asked.path);
        let _ = slint::invoke_from_event_loop(move || deliver(&asked, drawn));
    }
}

thread_local! {
    static SHELVES: RefCell<HashMap<u64, Weak<Rows>>> = RefCell::new(HashMap::new());
}

pub fn shelve(shelf: u64, rows: Weak<Rows>) {
    SHELVES.with(|shelves| shelves.borrow_mut().insert(shelf, rows));
}

pub fn unshelve(shelf: u64) {
    SHELVES.with(|shelves| shelves.borrow_mut().remove(&shelf));
    let (waiting, _) = queue();
    waiting
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .drop_shelf(shelf);
}

fn shelved(shelf: u64) -> Option<std::rc::Rc<Rows>> {
    SHELVES.with(|shelves| shelves.borrow().get(&shelf).and_then(Weak::upgrade))
}

fn forgotten(asked: &Asked) {
    if let Some(rows) = shelved(asked.shelf) {
        rows.not_asked(asked.id, asked.epoch);
    }
}

fn deliver(asked: &Asked, drawn: Option<Pixels>) {
    if let Some(rows) = shelved(asked.shelf) {
        rows.landed(asked.id, asked.epoch, drawn);
    }
}

#[derive(Debug, Default)]
pub struct Held {
    used: usize,
    ticks: u64,
    kept: HashMap<i64, (usize, u64)>,
}

impl Held {
    pub fn hold(&mut self, id: i64, bytes: usize, at_most: usize) -> Vec<i64> {
        self.forget(id);
        self.ticks += 1;
        self.kept.insert(id, (bytes, self.ticks));
        self.used += bytes;
        let mut let_go = Vec::new();
        while self.used > at_most && self.kept.len() > 1 {
            let Some(oldest) = self
                .kept
                .iter()
                .filter(|(one, _)| **one != id)
                .min_by_key(|(_, (_, tick))| *tick)
                .map(|(one, _)| *one)
            else {
                break;
            };
            self.forget(oldest);
            let_go.push(oldest);
        }
        let_go
    }

    pub fn touch(&mut self, id: i64) {
        self.ticks += 1;
        if let Some((_, tick)) = self.kept.get_mut(&id) {
            *tick = self.ticks;
        }
    }

    pub fn forget(&mut self, id: i64) {
        if let Some((bytes, _)) = self.kept.remove(&id) {
            self.used -= bytes;
        }
    }

    #[cfg(test)]
    pub fn used(&self) -> usize {
        self.used
    }
}

#[cfg(test)]
#[path = "pictures_test.rs"]
mod tests;
