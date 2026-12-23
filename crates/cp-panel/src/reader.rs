use cp_core::ocr_lines::Unread;
use cp_core::reading::{Pending, Waited};
use std::sync::Arc;
use std::time::{Duration, Instant};

type Answer = Result<Option<String>, Unread>;

pub(crate) type Read = dyn Fn(&[u8]) -> Result<Option<String>, Unread> + Send + Sync;

// The first reading after a system update can take minutes, while the system prepares its model.
pub(crate) const GIVES_UP_AFTER: Duration = Duration::from_secs(600);
const MOST_HUNG: usize = 3;

pub(crate) struct Reader {
    read: Arc<Read>,
    gives_up_after: Duration,
    running: Option<Running>,
    hung: Vec<Pending<Answer>>,
}

struct Running {
    id: i64,
    was: i64,
    since: Instant,
    answer: Pending<Answer>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Landed {
    pub(crate) id: i64,
    pub(crate) was: i64,
    pub(crate) found: Result<Option<String>, &'static str>,
}

impl Reader {
    pub(crate) fn new(
        read: impl Fn(&[u8]) -> Result<Option<String>, Unread> + Send + Sync + 'static,
        gives_up_after: Duration,
    ) -> Self {
        Self {
            read: Arc::new(read),
            gives_up_after,
            running: None,
            hung: Vec::new(),
        }
    }

    pub(crate) fn free(&mut self) -> bool {
        self.hung
            .retain(|one| matches!(one.waited(Duration::ZERO), Waited::StillRunning));
        self.running.is_none() && self.hung.len() < MOST_HUNG
    }

    pub(crate) fn begin(&mut self, id: i64, was: i64, image: Vec<u8>) {
        let read = self.read.clone();
        self.running = Some(Running {
            id,
            was,
            since: Instant::now(),
            answer: cp_core::reading::begin(move || read(&image)),
        });
    }

    pub(crate) fn landed(&mut self, patience: Duration) -> Option<Landed> {
        let Running {
            id,
            was,
            since,
            answer,
        } = self.running.take()?;
        let found = match answer.waited(patience) {
            Waited::Answered(Ok(text)) => Ok(text),
            Waited::Answered(Err(Unread)) => Err("the system could not read it"),
            Waited::Gone => Err("reading it did not survive"),
            Waited::StillRunning if since.elapsed() >= self.gives_up_after => {
                self.hung.push(answer);
                Err("reading it never ended")
            }
            Waited::StillRunning => {
                self.running = Some(Running {
                    id,
                    was,
                    since,
                    answer,
                });
                return None;
            }
        };
        Some(Landed { id, was, found })
    }
}

#[cfg(test)]
#[path = "reader_test.rs"]
mod tests;
