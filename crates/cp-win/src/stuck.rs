use cp_core::capture::Captured;
use cp_win_sys::clipboard::{Blocked, Holder};
use std::cell::Cell;
use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

const REMEMBERED: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Opening(Option<Blocked>),
    Listing,
    Reading(u32),
    Transcoding,
    Fetching,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Read {
    id: u64,
    began: Instant,
    stage: Stage,
    since: Instant,
    ended: Option<(Duration, &'static str)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stuck {
    pub id: u64,
    pub stage: Stage,
    pub at_stage: Duration,
    pub in_all: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Latest {
    Running(Stuck),
    Answered {
        id: u64,
        took: Duration,
        with: &'static str,
    },
}

pub struct Reads {
    next: AtomicU64,
    kept: Mutex<VecDeque<Read>>,
}

impl Reads {
    pub const fn new() -> Self {
        Self {
            next: AtomicU64::new(1),
            kept: Mutex::new(VecDeque::new()),
        }
    }

    pub fn begin(&self, now: Instant) -> u64 {
        let id = self.next.fetch_add(1, Ordering::SeqCst);
        let mut kept = self.lock();
        if kept.len() == REMEMBERED {
            let oldest_ended = kept.iter().position(|one| one.ended.is_some());
            kept.remove(oldest_ended.unwrap_or(0));
        }
        kept.push_back(Read {
            id,
            began: now,
            stage: Stage::Opening(None),
            since: now,
            ended: None,
        });
        id
    }

    pub fn at(&self, id: u64, stage: Stage, now: Instant) {
        if let Some(read) = self.lock().iter_mut().find(|one| one.id == id) {
            if !same_step(read.stage, stage) {
                read.since = now;
            }
            read.stage = stage;
        }
    }

    pub fn end(&self, id: u64, outcome: &'static str, now: Instant) {
        if let Some(read) = self.lock().iter_mut().find(|one| one.id == id) {
            read.ended = Some((now.saturating_duration_since(read.began), outcome));
        }
    }

    pub fn latest(&self, now: Instant) -> Option<Latest> {
        self.lock()
            .iter()
            .max_by_key(|one| one.id)
            .map(|one| match one.ended {
                Some((took, with)) => Latest::Answered {
                    id: one.id,
                    took,
                    with,
                },
                None => Latest::Running(Stuck {
                    id: one.id,
                    stage: one.stage,
                    at_stage: now.saturating_duration_since(one.since),
                    in_all: now.saturating_duration_since(one.began),
                }),
            })
    }

    pub fn ended(&self, id: u64) -> Option<(Duration, &'static str)> {
        self.lock()
            .iter()
            .find(|one| one.id == id)
            .and_then(|one| one.ended)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, VecDeque<Read>> {
        self.kept
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl Default for Reads {
    fn default() -> Self {
        Self::new()
    }
}

fn same_step(was: Stage, now: Stage) -> bool {
    matches!((was, now), (Stage::Opening(_), Stage::Opening(_))) || was == now
}

static READS: Reads = Reads::new();

thread_local! {
    static CURRENT: Cell<u64> = const { Cell::new(0) };
}

pub struct Track {
    id: u64,
}

pub fn track() -> Track {
    let id = READS.begin(Instant::now());
    CURRENT.with(|current| current.set(id));
    Track { id }
}

impl Track {
    pub fn ended(self, captured: &Captured) {
        READS.end(self.id, outcome_of(captured), Instant::now());
    }
}

impl Drop for Track {
    fn drop(&mut self) {
        CURRENT.with(|current| current.set(0));
        if READS.ended(self.id).is_none() {
            READS.end(self.id, "nothing, as it broke off", Instant::now());
        }
    }
}

pub fn at(stage: Stage) {
    let id = CURRENT.with(Cell::get);
    if id != 0 {
        READS.at(id, stage, Instant::now());
    }
}

pub fn latest_now() -> Option<Latest> {
    READS.latest(Instant::now())
}

pub fn ended(id: u64) -> Option<(Duration, &'static str)> {
    READS.ended(id)
}

pub fn outcome_of(captured: &Captured) -> &'static str {
    match captured {
        Captured::Kept(_) => "a copy",
        Captured::Private(..) => "a private copy",
        Captured::Refused(_) => "a refusal",
        Captured::Nothing => "nothing",
        Captured::TooSlow => "a timeout",
        Captured::Busy => "the clipboard still held by someone else",
        Captured::Superseded => "a newer copy",
    }
}

pub fn told(stuck: &Stuck, format: impl Fn(u32) -> String, holder: Option<String>) -> String {
    let at_stage = stuck.at_stage.as_millis();
    let doing = match stuck.stage {
        Stage::Opening(None) => format!("was still opening the clipboard after {at_stage} ms"),
        Stage::Opening(Some(Blocked::OurWrite)) => {
            format!("was waiting {at_stage} ms for a write of ours to finish")
        }
        Stage::Opening(Some(Blocked::OurOtherRead)) => {
            format!("was waiting {at_stage} ms for another read of ours to let go")
        }
        Stage::Opening(Some(Blocked::Held)) => format!(
            "could not open the clipboard for {at_stage} ms, as {} held it",
            holder.as_deref().unwrap_or("someone")
        ),
        Stage::Listing => format!("was listing the formats for {at_stage} ms"),
        Stage::Reading(id) => format!("was reading {} for {at_stage} ms", format(id)),
        Stage::Transcoding => format!("was turning the bitmap into a PNG for {at_stage} ms"),
        Stage::Fetching => format!("was fetching the virtual files for {at_stage} ms"),
    };
    format!("{doing}, {} ms after it began", stuck.in_all.as_millis())
}

pub fn holder_named(holder: Holder, name: impl Fn(u32) -> Option<String>) -> String {
    match holder {
        Holder::NoWindow => {
            "nobody by now, or a program without a window (ourselves included)".to_owned()
        }
        Holder::Window(Some(pid)) => match name(pid) {
            Some(named) => format!("{named} (process {pid})"),
            None => format!("process {pid}"),
        },
        Holder::Window(None) => "a window whose process could not be named".to_owned(),
    }
}

pub fn told_now(stuck: &Stuck) -> String {
    let holder = matches!(stuck.stage, Stage::Opening(Some(Blocked::Held))).then(|| {
        holder_named(cp_win_sys::clipboard::holder(), |pid| {
            cp_win_sys::source::name_of(pid)
                .map(|path| path.rsplit(['\\', '/']).next().unwrap_or(&path).to_owned())
        })
    });
    told(stuck, cp_win_sys::formats::name_of, holder)
}

#[cfg(test)]
#[path = "stuck_test.rs"]
mod tests;
