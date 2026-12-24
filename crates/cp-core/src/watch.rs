use std::sync::{Mutex, PoisonError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    Nothing,
    Ours,
    Fresh { skipped: Option<u64> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cadence {
    OnePerCopy,
    Opaque,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retry {
    pub attempts: u8,
    pub pause: std::time::Duration,
}

pub const RETRY: Retry = Retry {
    attempts: 5,
    pause: std::time::Duration::from_millis(150),
};

const _: () = assert!(RETRY.attempts >= 2);

const LONGEST_WRITE: i64 = 16;

const _: () = assert!(LONGEST_WRITE >= 8);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Retried<T> {
    Done(T),
    Superseded,
    Exhausted,
}

pub fn insist<T>(
    retry: Retry,
    count: impl Fn() -> i64,
    mut attempt: impl FnMut() -> Option<T>,
    pause: impl Fn(std::time::Duration),
) -> Retried<T> {
    let started_at = count();
    for done in 0..retry.attempts.max(1) {
        if done > 0 {
            pause(retry.pause);
            if count() != started_at {
                return Retried::Superseded;
            }
        }
        if let Some(got) = attempt() {
            return Retried::Done(got);
        }
    }
    Retried::Exhausted
}

#[derive(Debug)]
pub struct Watcher {
    last: Option<i64>,
    ours: Option<(i64, Option<i64>)>,
    before_writing: Option<i64>,
    missed: u64,
    cadence: Cadence,
}

impl Watcher {
    pub fn new(cadence: Cadence) -> Self {
        Self {
            last: None,
            ours: None,
            before_writing: None,
            missed: 0,
            cadence,
        }
    }

    pub fn writing(&mut self, from: i64) {
        self.before_writing = self.last;
        self.ours = Some((from, None));
    }

    pub fn abandoned(&mut self) {
        if self.ours.take().is_some() {
            self.last = self.before_writing.take();
        }
    }

    pub fn wrote(&mut self, count: i64) {
        let from = self.ours.map_or(count, |(from, _)| from);
        self.ours = Some((from, Some(count)));
    }

    pub fn writing_ours(&self) -> bool {
        self.ours.is_some()
    }

    pub fn settled(&mut self, count: Option<i64>) {
        if count.is_some() {
            self.last = count;
        }
    }

    pub fn tick(&mut self, count: i64) -> Seen {
        let Some(last) = self.last else {
            self.last = Some(count);
            return Seen::Nothing;
        };
        if count == last {
            return Seen::Nothing;
        }
        self.last = Some(count);
        if let Some((from, through)) = self.ours {
            let within = through.map_or_else(
                || count <= from.saturating_add(LONGEST_WRITE),
                |end| count <= end,
            );
            if count >= from && within {
                if through.is_some_and(|end| count >= end) {
                    self.ours = None;
                }
                return Seen::Ours;
            }
            self.ours = None;
        }
        let skipped = match self.cadence {
            Cadence::OnePerCopy => {
                let skipped = count.saturating_sub(last).saturating_sub(1).max(0) as u64;
                self.missed = self.missed.saturating_add(skipped);
                Some(skipped)
            }
            Cadence::Opaque => None,
        };
        Seen::Fresh { skipped }
    }

    pub fn missed(&self) -> Option<u64> {
        match self.cadence {
            Cadence::OnePerCopy => Some(self.missed),
            Cadence::Opaque => None,
        }
    }

    pub fn cadence(&self) -> Cadence {
        self.cadence
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Known {
    #[default]
    Nothing,
    NeverWritten,
    Written,
}

#[derive(Debug, Default)]
pub struct Counter {
    known: Mutex<Known>,
}

impl Counter {
    // Windows counts 0 before the first copy of a session, and also while the clipboard is out of reach.
    pub fn read(&self, count: Option<i64>, never_written: impl FnOnce() -> bool) -> Option<i64> {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        if count.is_some() {
            *known = Known::Written;
            return count;
        }
        if *known == Known::Nothing && never_written() {
            *known = Known::NeverWritten;
        }
        (*known == Known::NeverWritten).then_some(0)
    }
}

#[cfg(test)]
#[path = "watch_insisting_test.rs"]
mod insisting;

#[cfg(test)]
#[path = "watch_test.rs"]
mod tests;

#[cfg(test)]
#[path = "watch_windows_counter_test.rs"]
mod windows_counter;

#[cfg(test)]
#[path = "watch_properties_test.rs"]
mod properties;
