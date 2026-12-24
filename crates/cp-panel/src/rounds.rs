use cp_core::keeping::AN_HOUR_MS;

pub const A_MINUTE_MS: i64 = 60_000;

const LATE_BY_AT_MOST: i64 = 60;

pub fn looks_every(shortest: Option<i64>) -> i64 {
    shortest.map_or(AN_HOUR_MS, |span| {
        (span / LATE_BY_AT_MOST).clamp(A_MINUTE_MS, AN_HOUR_MS)
    })
}

// told by the wall clock: on macOS an Instant stands still while the computer sleeps
#[derive(Debug, Default)]
pub struct Since(Option<i64>);

impl Since {
    pub fn past(&self, every: i64, now: i64) -> bool {
        self.0.is_none_or(|last| now < last || now - last >= every)
    }

    pub fn mark(&mut self, now: i64) {
        self.0 = Some(now);
    }
}

#[cfg(test)]
#[path = "rounds_test.rs"]
mod tests;
