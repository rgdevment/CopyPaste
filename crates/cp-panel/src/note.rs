use cp_core::trouble::Trouble;
use std::path::Path;

pub fn where_to() -> std::path::PathBuf {
    folder().join("cp-panel.log")
}

fn real_folder() -> std::path::PathBuf {
    crate::here::data_dir().map_or_else(std::env::temp_dir, |dir| dir.join("logs"))
}

#[cfg(not(test))]
fn folder() -> std::path::PathBuf {
    real_folder()
}

#[cfg(test)]
const STALE_AFTER: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

#[cfg(test)]
fn folder() -> std::path::PathBuf {
    static OURS: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    OURS.get_or_init(|| {
        let all = std::env::temp_dir().join("cp-panel-tests");
        sweep_stale(&all, STALE_AFTER);
        all.join(std::process::id().to_string())
    })
    .clone()
}

#[cfg(test)]
fn sweep_stale(all: &Path, after: std::time::Duration) {
    let Ok(entries) = std::fs::read_dir(all) else {
        return;
    };
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .is_ok_and(|at| at.elapsed().is_ok_and(|gone| gone > after));
        if !old {
            continue;
        }
        let path = entry.path();
        let _ = if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
    }
}

#[cfg(test)]
thread_local! {
    static HEARD: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
struct Listening {
    before: Option<Option<Vec<String>>>,
}

#[cfg(test)]
impl Listening {
    fn start() -> Self {
        Self {
            before: Some(HEARD.with(|heard| heard.borrow_mut().replace(Vec::new()))),
        }
    }

    fn put_back(&mut self) -> Vec<String> {
        let Some(before) = self.before.take() else {
            return Vec::new();
        };
        HEARD
            .with(|heard| std::mem::replace(&mut *heard.borrow_mut(), before))
            .unwrap_or_default()
    }
}

#[cfg(test)]
impl Drop for Listening {
    fn drop(&mut self) {
        self.put_back();
    }
}

#[cfg(test)]
pub fn heard_during(work: impl FnOnce()) -> String {
    let mut listening = Listening::start();
    work();
    listening.put_back().join("\n")
}

fn guard(at: &Path, mode: u32) {
    let _ = cp_store::restrict(at, mode);
}

#[cfg(test)]
fn hear(what: &str) {
    HEARD.with(|heard| {
        if let Some(lines) = heard.borrow_mut().as_mut() {
            lines.push(what.to_owned());
        }
    });
}

pub fn note(what: &str) {
    #[cfg(test)]
    hear(what);
    cp_core::note::note_to(&where_to(), what, &guard);
}

pub fn tell(what: &str) {
    #[cfg(test)]
    hear(what);
    cp_core::note::said_to(&mut std::io::stdout().lock(), what);
}

pub fn trouble(trouble: Trouble, why: &str) {
    note(why);
    tell(&format!("trouble {}", trouble.key()));
}

pub fn well(trouble: Trouble) {
    tell(&format!("well {}", trouble.key()));
}

pub const ERRANDS: &str = "errands";
pub const COUNTER: &str = "counter";
pub const LINGERING: &str = "lingering";
pub const SCREENSHOTS: &str = "screenshots";
pub const FORMING: &str = "forming";

pub fn spared(thread: Option<&str>) -> bool {
    thread.is_some_and(|name| [ERRANDS, COUNTER, LINGERING, SCREENSHOTS, FORMING].contains(&name))
}

pub fn catch_panics() {
    cp_core::note::catch_panics(note, image_base);
    cp_core::note::listen(note);
}

#[cfg(target_os = "macos")]
fn image_base() -> Option<usize> {
    cp_mac_sys::image::base()
}

#[cfg(not(target_os = "macos"))]
fn image_base() -> Option<usize> {
    None
}

pub fn end_on_panic(end: fn(&str)) {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        before(info);
        if spared(std::thread::current().name()) {
            return;
        }
        end("a panic leaves the panel unsure of itself, so it ends to be started again");
    }));
}

#[cfg(test)]
#[path = "note_test.rs"]
mod tests;
