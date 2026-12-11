use crate::formats::Refusal;
use crate::item::Item;
use crate::reading::{Pending, Waited};
use crate::watch::{Retried, Retry, insist};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Captured {
    Kept(Item),
    Private(Item, Option<u32>),
    Refused(Refusal),
    Nothing,
    TooSlow,
    Busy,
    Superseded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreadable {
    Asks,
    Denied,
}

impl Unreadable {
    pub fn said(self) -> &'static str {
        match self {
            Unreadable::Asks => "the system asks before CoPanda may read the clipboard",
            Unreadable::Denied => "the system does not let CoPanda read the clipboard",
        }
    }
}

impl Captured {
    pub fn kept(self) -> Option<Item> {
        match self {
            Captured::Kept(item) => Some(item),
            _ => None,
        }
    }
}

pub const LATE: std::time::Duration = std::time::Duration::from_secs(15);

pub fn insisting(
    retry: Retry,
    count: impl Fn() -> i64,
    mut once: impl FnMut() -> Captured,
) -> Captured {
    let attempt = || match once() {
        Captured::TooSlow | Captured::Busy => None,
        other => Some(other),
    };
    match insist(retry, count, attempt, std::thread::sleep) {
        Retried::Done(captured) => captured,
        Retried::Superseded => Captured::Superseded,
        Retried::Exhausted => Captured::TooSlow,
    }
}

pub fn insisting_afresh(
    retry: Retry,
    patience: std::time::Duration,
    late: std::time::Duration,
    count: impl Fn() -> i64,
    mut afresh: impl FnMut() -> Pending<Captured>,
) -> Captured {
    let started = count();
    let mut pending = afresh();
    let mut left = retry.attempts;
    let mut last = Captured::TooSlow;
    let got = insisting(retry, &count, || {
        left = left.saturating_sub(1);
        match pending.waited(patience) {
            Waited::StillRunning => {
                last = Captured::TooSlow;
                Captured::TooSlow
            }
            Waited::Answered(Captured::TooSlow | Captured::Busy) | Waited::Gone => {
                if left > 0 && count() == started {
                    pending = afresh();
                }
                last = Captured::Busy;
                Captured::Busy
            }
            Waited::Answered(other) => other,
        }
    });
    let got = match got {
        Captured::TooSlow if matches!(last, Captured::TooSlow) => {
            answered_late(&pending, patience, late, &count, started)
        }
        Captured::TooSlow => last,
        other => other,
    };
    match got {
        Captured::Nothing | Captured::Busy if count() != started => Captured::Superseded,
        other => other,
    }
}

pub const MID_WRITE: Retry = Retry {
    attempts: 10,
    pause: std::time::Duration::from_millis(50),
};

const _: () = assert!(MID_WRITE.attempts as u128 * MID_WRITE.pause.as_millis() <= 1_000);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    pub captured: Captured,
    pub rereads: u8,
    pub waited: std::time::Duration,
}

pub fn once_written(
    retry: Retry,
    count: impl Fn() -> i64,
    unfinished: impl Fn(&Captured) -> bool,
    mut read: impl FnMut() -> Captured,
    pause: impl Fn(std::time::Duration),
    elapsed: impl Fn() -> std::time::Duration,
) -> Finished {
    let budget = retry.pause * u32::from(retry.attempts);
    let started = count();
    let mut captured = read();
    let mut rereads = 0;
    let mut waited = std::time::Duration::ZERO;
    while unfinished(&captured) && rereads < retry.attempts && elapsed() < budget {
        pause(retry.pause);
        waited += retry.pause;
        if count() != started {
            captured = Captured::Superseded;
            break;
        }
        captured = read();
        rereads += 1;
    }
    Finished {
        captured,
        rereads,
        waited,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Steady {
    pub pause: std::time::Duration,
    pub rounds: u8,
}

pub const STEADY: Steady = Steady {
    pause: std::time::Duration::from_millis(25),
    rounds: 4,
};

const _: () = assert!(STEADY.rounds >= 1);
const _: () = assert!(STEADY.pause.as_millis() * STEADY.rounds as u128 <= 100);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub count: i64,
    pub types: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Steadied {
    Offer(Offer),
    Refused(Refusal),
    Moving,
}

pub fn steadied(
    steady: Steady,
    look: impl Fn() -> Offer,
    refusal: impl Fn(&[String]) -> Option<Refusal>,
    pause: impl Fn(std::time::Duration),
) -> Steadied {
    let mut seen = look();
    for _ in 0..steady.rounds.max(1) {
        if let Some(refused) = refusal(&seen.types) {
            return Steadied::Refused(refused);
        }
        pause(steady.pause);
        let now = look();
        if now == seen {
            return Steadied::Offer(now);
        }
        seen = now;
    }
    match refusal(&seen.types) {
        Some(refused) => Steadied::Refused(refused),
        None => Steadied::Moving,
    }
}

pub fn confirmed(
    captured: Captured,
    offered: &Offer,
    look: impl Fn() -> Offer,
    refusal: impl Fn(&[String]) -> Option<Refusal>,
) -> Captured {
    if !matches!(captured, Captured::Kept(_) | Captured::Private(..)) {
        return captured;
    }
    let now = look();
    if let Some(refused) = refusal(&now.types) {
        return Captured::Refused(refused);
    }
    if now.count != offered.count {
        return Captured::Superseded;
    }
    captured
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lingering {
    pub pause: std::time::Duration,
    pub span: std::time::Duration,
}

pub const LINGERING: Lingering = Lingering {
    pause: std::time::Duration::from_millis(25),
    span: std::time::Duration::from_secs(2),
};

const _: () = assert!(LINGERING.pause.as_millis() >= 10);
const _: () = assert!(LINGERING.span.as_millis() >= 10 * LINGERING.pause.as_millis());
const _: () = assert!(LINGERING.span.as_millis() <= 5_000);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Late {
    Marked(Refusal),
    Moved,
    Quiet,
    Stopped,
}

pub fn marked_late(
    lingering: Lingering,
    kept_at: i64,
    look: impl Fn() -> Offer,
    refusal: impl Fn(&[String]) -> Option<Refusal>,
    pause: impl Fn(std::time::Duration),
    elapsed: impl Fn() -> std::time::Duration,
    stop: impl Fn() -> bool,
) -> Late {
    loop {
        if stop() {
            return Late::Stopped;
        }
        let now = look();
        if now.count != kept_at {
            return Late::Moved;
        }
        if let Some(refused) = refusal(&now.types) {
            return match look().count == kept_at {
                true => Late::Marked(refused),
                false => Late::Moved,
            };
        }
        if elapsed() >= lingering.span {
            return Late::Quiet;
        }
        pause(lingering.pause);
    }
}

fn answered_late(
    pending: &Pending<Captured>,
    patience: std::time::Duration,
    late: std::time::Duration,
    count: &impl Fn() -> i64,
    started: i64,
) -> Captured {
    let deadline = std::time::Instant::now() + late;
    while count() == started && std::time::Instant::now() < deadline {
        match pending.waited(patience) {
            Waited::StillRunning => {}
            Waited::Answered(Captured::Busy) => return Captured::Busy,
            Waited::Answered(Captured::TooSlow) | Waited::Gone => return Captured::TooSlow,
            Waited::Answered(answer) => {
                return if count() == started {
                    answer
                } else {
                    Captured::Superseded
                };
            }
        }
    }
    match count() == started {
        true => Captured::TooSlow,
        false => Captured::Superseded,
    }
}

#[cfg(test)]
#[path = "capture_test.rs"]
mod tests;
