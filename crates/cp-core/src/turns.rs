use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
struct Holder {
    number: u64,
    since: Instant,
}

struct State {
    given: u64,
    holder: Option<Holder>,
}

pub struct Turns {
    state: Mutex<State>,
    left: Condvar,
    grace: Duration,
}

pub struct Turn<'a> {
    of: &'a Turns,
    number: u64,
}

impl Turns {
    pub const fn new(grace: Duration) -> Self {
        Self {
            state: Mutex::new(State {
                given: 0,
                holder: None,
            }),
            left: Condvar::new(),
            grace,
        }
    }

    fn held(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn take(&self) -> Turn<'_> {
        let mut state = self.held();
        while let Some(holder) = state.holder {
            let rest = self.grace.saturating_sub(holder.since.elapsed());
            if rest.is_zero() {
                break;
            }
            (state, _) = self
                .left
                .wait_timeout(state, rest)
                .unwrap_or_else(PoisonError::into_inner);
        }
        state.given += 1;
        let number = state.given;
        state.holder = Some(Holder {
            number,
            since: Instant::now(),
        });
        Turn { of: self, number }
    }
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        let mut state = self.of.held();
        if state
            .holder
            .is_some_and(|holder| holder.number == self.number)
        {
            state.holder = None;
            self.of.left.notify_one();
        }
    }
}

#[cfg(test)]
#[path = "turns_test.rs"]
mod tests;
