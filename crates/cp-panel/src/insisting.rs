use crate::note::note;
use std::path::Path;
use std::time::{Duration, Instant};

pub const INSISTS_FOR: Duration = Duration::from_secs(60);
const BETWEEN_TRIES: Duration = Duration::from_millis(50);

pub fn opened(db: &Path, most: Duration) -> cp_store::Result<cp_store::Opened> {
    insisted(db, most, || std::thread::sleep(BETWEEN_TRIES))
}

fn insisted(
    db: &Path,
    most: Duration,
    mut pause: impl FnMut(),
) -> cp_store::Result<cp_store::Opened> {
    let since = Instant::now();
    let mut waiting = false;
    loop {
        let tried = cp_store::open_or_set_aside(db, crate::app::now_ms());
        let busy = tried.as_ref().is_err_and(cp_store::Error::is_busy);
        if !busy {
            return tried;
        }
        if since.elapsed() >= most {
            note(&format!(
                "the history was still held after {:?}, so it is waited for no more",
                since.elapsed()
            ));
            return tried;
        }
        if !waiting {
            waiting = true;
            note(
                "the history has to be written before it is used and another program holds it, so it is waited for",
            );
        }
        pause();
    }
}

#[cfg(test)]
#[path = "insisting_test.rs"]
mod tests;
