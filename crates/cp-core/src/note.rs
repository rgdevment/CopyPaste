use std::io::Write;
use std::path::Path;

pub const UP_TO: u64 = 1024 * 1024;

pub fn rotate(path: &Path, up_to: u64) -> bool {
    if std::fs::metadata(path).map_or(0, |it| it.len()) <= up_to {
        return false;
    }
    std::fs::rename(path, path.with_extension("log.1")).is_ok()
}

pub fn line_of(what: &str) -> String {
    format!("{} {} {what}", crate::stamp::now(), std::process::id())
}

pub fn note_to(path: &Path, what: &str, guard: &dyn Fn(&Path, u32)) {
    let line = line_of(what);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
        guard(dir, 0o700);
    }
    rotate(path, UP_TO);
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        guard(path, 0o600);
        let _ = writeln!(file, "{line}");
    }
}

pub fn said_to(out: &mut impl Write, what: &str) {
    let _ = writeln!(out, "{what}");
    let _ = out.flush();
}

pub const PANICKED: &str = "panic in thread";

pub const WITHHELD: &str = "its message was put together while running, so it is left out";

const FRAMES: usize = 48;

pub const SLOW_PASTE: &str = "the paste took";

pub const SLOW_AFTER: std::time::Duration = std::time::Duration::from_millis(600);

const _: () = assert!(
    SLOW_AFTER.as_millis()
        < (crate::paste::RACE_RETRIES as u128 + 1) * crate::paste::SETTLE.as_millis()
);

pub fn slow_paste(took: std::time::Duration) -> Option<String> {
    (took >= SLOW_AFTER).then(|| format!("{SLOW_PASTE} {} ms", took.as_millis()))
}

pub const LIBRARY_WARNED: &str = "a library warned";
pub const LIBRARY_FAILED: &str = "a library failed";

const HEARD_AT_MOST: usize = 200;
const SAID_AT_MOST: usize = 300;

pub const HEARD_FROM: [&str; 20] = [
    "tauri",
    "tao",
    "wry",
    "winit",
    "softbuffer",
    "wgpu",
    "wgpu_core",
    "wgpu_hal",
    "naga",
    "gpu_allocator",
    "reqwest",
    "rustls",
    "hyper",
    "rfd",
    "tauri_plugin_updater",
    "tauri_plugin_single_instance",
    "tauri_plugin_shell",
    "tauri_plugin_global_shortcut",
    "tauri_plugin_opener",
    "tauri_plugin_dialog",
];

pub fn heard_from(target: &str) -> bool {
    let root = target.split("::").next().unwrap_or(target);
    HEARD_FROM.contains(&root)
}

pub fn library_line(failed: bool, target: &str, said: &str) -> String {
    let what = if failed {
        LIBRARY_FAILED
    } else {
        LIBRARY_WARNED
    };
    let said: String = said
        .chars()
        .map(|one| if one.is_control() { ' ' } else { one })
        .take(SAID_AT_MOST)
        .collect();
    format!("{what}, {target}: {said}")
}

struct Listener {
    note: fn(&str),
    heard: std::sync::atomic::AtomicUsize,
}

impl log::Log for Listener {
    fn enabled(&self, meta: &log::Metadata) -> bool {
        meta.level() <= log::Level::Warn && heard_from(meta.target())
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let heard = self
            .heard
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if heard < HEARD_AT_MOST {
            (self.note)(&library_line(
                record.level() == log::Level::Error,
                record.target(),
                &record.args().to_string(),
            ));
        } else if heard == HEARD_AT_MOST {
            (self.note)("the libraries said too much, so the rest of this run is not written down");
        }
    }

    fn flush(&self) {}
}

pub fn listen(note: fn(&str)) {
    let listener = Listener {
        note,
        heard: std::sync::atomic::AtomicUsize::new(0),
    };
    if log::set_boxed_logger(Box::new(listener)).is_ok() {
        log::set_max_level(log::LevelFilter::Warn);
    }
}

pub const IMAGE_AT_MOST: usize = 0x1000_0000;

pub fn catch_panics(note: impl Fn(&str) + Send + Sync + 'static, base: fn() -> Option<usize>) {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if cfg!(debug_assertions) && std::io::IsTerminal::is_terminal(&std::io::stderr()) {
            before(info);
        }
        let at = info
            .location()
            .map(|at| (at.file(), at.line(), at.column()));
        let thread = std::thread::current();
        let frames = frames_of(&backtrace::Backtrace::new_unresolved(), base());
        note(&panic_line(
            thread.name(),
            at,
            &said_in(info.payload()),
            &frames,
        ));
    }));
}

pub fn panic_line(
    thread: Option<&str>,
    at: Option<(&str, u32, u32)>,
    said: &str,
    frames: &str,
) -> String {
    let whose = thread.unwrap_or("without a name");
    let place = at.map_or_else(
        || "an unknown place".to_owned(),
        |(file, line, column)| format!("{file}:{line}:{column}"),
    );
    format!("{PANICKED} '{whose}' at {place}: {said} · frames {frames}")
}

pub fn said_in(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(said) = payload.downcast_ref::<&'static str>() {
        return (*said).to_owned();
    }
    if payload.is::<String>() {
        return WITHHELD.to_owned();
    }
    "with nothing said".to_owned()
}

pub fn frames_of(trace: &backtrace::Backtrace, base: Option<usize>) -> String {
    let places: Vec<(usize, Option<usize>)> = trace
        .frames()
        .iter()
        .map(|frame| {
            (
                frame.ip() as usize,
                frame.module_base_address().map(|base| base as usize),
            )
        })
        .collect();
    offsets(&places, base)
}

pub fn offsets(places: &[(usize, Option<usize>)], base: Option<usize>) -> String {
    let ours = places.first().and_then(|(_, base)| *base).or(base);
    let said: Vec<String> = places
        .iter()
        .take(FRAMES)
        .map(|(ip, its)| match ours {
            Some(ours) if its.is_none_or(|its| its == ours) && within(*ip, ours) => {
                format!("+{:x}", ip - ours)
            }
            _ => "?".to_owned(),
        })
        .collect();
    if said.is_empty() {
        return "none".to_owned();
    }
    said.join(" ")
}

fn within(ip: usize, base: usize) -> bool {
    ip >= base && ip - base < IMAGE_AT_MOST
}

#[cfg(test)]
#[path = "note_test.rs"]
mod tests;
