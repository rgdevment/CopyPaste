use std::time::Duration;

pub struct Pending<T> {
    hear: std::sync::mpsc::Receiver<T>,
}

pub enum Waited<T> {
    Answered(T),
    StillRunning,
    Gone,
}

impl<T> Pending<T> {
    pub fn wait(&self, patience: Duration) -> Option<T> {
        match self.waited(patience) {
            Waited::Answered(what) => Some(what),
            Waited::StillRunning | Waited::Gone => None,
        }
    }

    pub fn waited(&self, patience: Duration) -> Waited<T> {
        match self.hear.recv_timeout(patience) {
            Ok(what) => Waited::Answered(what),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Waited::StillRunning,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => Waited::Gone,
        }
    }
}

pub fn begin<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Pending<T> {
    let (tell, hear) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tell.send(work());
    });
    Pending { hear }
}

pub fn anything_within<T: Send + 'static>(
    patience: Duration,
    work: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    begin(work).wait(patience)
}

struct Freed(&'static std::sync::atomic::AtomicBool);

impl Drop for Freed {
    fn drop(&mut self) {
        self.0.store(false, std::sync::atomic::Ordering::Release);
    }
}

pub fn alone_within<T: Send + 'static>(
    busy: &'static std::sync::atomic::AtomicBool,
    patience: Duration,
    work: impl FnOnce() -> Option<T> + Send + 'static,
) -> Option<T> {
    use std::sync::atomic::Ordering;
    let until = std::time::Instant::now() + patience;
    while busy
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        if std::time::Instant::now() >= until {
            return None;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let left = until.saturating_duration_since(std::time::Instant::now());
    begin(move || {
        let _freed = Freed(busy);
        work()
    })
    .wait(left)
    .flatten()
}

#[cfg(test)]
#[path = "reading_test.rs"]
mod tests;
