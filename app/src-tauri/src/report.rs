use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

const TAIL: u64 = 2 * 1024 * 1024;
const LINES: usize = 2_000;
const LOGS: [&str; 4] = [
    "cp-gui.log.1",
    "cp-gui.log",
    "cp-panel.log.1",
    "cp-panel.log",
];

fn logs() -> PathBuf {
    let log = crate::note::where_to();
    log.parent()
        .map_or_else(std::env::temp_dir, Path::to_path_buf)
}

#[tauri::command]
pub fn open_log(app: tauri::AppHandle) -> Result<(), String> {
    let dir = logs();
    std::fs::create_dir_all(&dir).map_err(|why| why.to_string())?;
    let dir = seen_outside(dir);
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|why| why.to_string())
}

#[cfg(windows)]
fn seen_outside(dir: PathBuf) -> PathBuf {
    if crate::update::route() != crate::update::Route::Store {
        return dir;
    }
    cp_win_sys::paths::in_package(&dir)
        .filter(|it| it.exists())
        .unwrap_or(dir)
}

#[cfg(not(windows))]
fn seen_outside(dir: PathBuf) -> PathBuf {
    dir
}

#[tauri::command(async)]
pub fn save_report(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<Option<String>, String> {
    let Some(chosen) = app
        .dialog()
        .file()
        .set_parent(&window)
        .set_file_name(named(&cp_core::stamp::now()))
        .add_filter(
            crate::tray::language_for(
                crate::settings::settings()
                    .ok()
                    .and_then(|one| one.locale)
                    .as_deref(),
            )
            .say(cp_core::words::tray::REPORT_TEXT),
            &["txt"],
        )
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let path = chosen.into_path().map_err(|why| why.to_string())?;
    let version = app.package_info().version.to_string();
    std::fs::write(&path, report(&version)).map_err(|why| why.to_string())?;
    crate::note::note("a report was saved");
    Ok(Some(path.to_string_lossy().into_owned()))
}

pub fn named(stamp: &str) -> String {
    let day = stamp.get(..10).unwrap_or("today");
    format!("copanda-report-{day}.txt")
}

pub const FORMAT: &str = "CoPanda report, format 1";

const DAY_SECS: i64 = 24 * 60 * 60;

fn report(version: &str) -> String {
    let now = cp_core::stamp::now();
    let mut told = String::new();
    let mut lines: Vec<String> = Vec::new();
    let dir = logs();
    for name in LOGS {
        told.push_str(&format!("\n===== {name} =====\n"));
        match tail_of(&dir.join(name), TAIL) {
            Some(text) => {
                let clean = scrub(&text);
                lines.extend(clean.lines().map(str::to_owned));
                told.push_str(&fold(&clean, LINES));
            }
            None => told.push_str("(not there)\n"),
        }
    }
    let facts = Facts {
        version: version.to_owned(),
        now: now.clone(),
        ..gathered()
    };
    let out = format!("{}{told}", summary(&facts, &tally(&lines, &now)));
    let home = std::env::home_dir().map(|at| at.to_string_lossy().into_owned());
    let user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .ok();
    let own = own_folder().map(|at| at.to_string_lossy().into_owned());
    redact(
        &hide_folder(&out, own.as_deref()),
        home.as_deref(),
        user.as_deref(),
    )
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    pub version: String,
    pub arch: String,
    pub route: String,
    pub build: String,
    pub system: String,
    pub runtime: String,
    pub now: String,
    pub up: String,
    pub updated: String,
    pub installed: String,
    pub data: String,
    pub history: String,
    pub backed_up: String,
    pub settings: Vec<(String, String)>,
}

fn gathered() -> Facts {
    let route = match crate::update::route() {
        crate::update::Route::Store => "Microsoft Store",
        crate::update::Route::Download => "download",
    };
    let runs = crate::runs::read();
    let updated = runs.as_ref().and_then(|runs| {
        Some(format!(
            "{}, from {}",
            ms_said(runs.updated_ms?),
            runs.updated_from.as_deref()?
        ))
    });
    let backed_up = runs
        .as_ref()
        .and_then(|runs| runs.backed_up_ms)
        .map(ms_said);
    Facts {
        arch: std::env::consts::ARCH.to_owned(),
        route: route.to_owned(),
        build: env!("COPANDA_BUILD").to_owned(),
        system: system(),
        runtime: format!(
            "Tauri {} · Slint {} · WebView {}",
            tauri::VERSION,
            env!("COPANDA_SLINT"),
            tauri::webview_version().unwrap_or_else(|_| "unknown".to_owned())
        ),
        up: crate::runs::up().map_or_else(|| "unknown".to_owned(), |up| span(up.as_secs())),
        updated: updated.unwrap_or_else(|| "none recorded".to_owned()),
        installed: std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|dir| dir.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "unknown".to_owned()),
        data: data_said(crate::settings::lives()),
        history: history_said(),
        backed_up: backed_up.unwrap_or_else(|| "none recorded".to_owned()),
        settings: crate::settings::settings()
            .map(|kept| settings_said(&kept))
            .unwrap_or_default(),
        ..Facts::default()
    }
}

fn ms_said(ms: i64) -> String {
    cp_core::stamp::said_of(ms.div_euclid(1_000))
}

pub fn span(secs: u64) -> String {
    let (days, hours, minutes) = (secs / 86_400, secs % 86_400 / 3_600, secs % 3_600 / 60);
    if days > 0 {
        return format!("{days} d {hours} h {minutes} min");
    }
    if hours > 0 {
        return format!("{hours} h {minutes} min");
    }
    format!("{minutes} min")
}

fn own_folder() -> Option<PathBuf> {
    match crate::settings::lives()? {
        cp_core::elsewhere::Lives::Usual(_) => None,
        cp_core::elsewhere::Lives::Chosen(dir) | cp_core::elsewhere::Lives::Unreachable(dir) => {
            Some(dir)
        }
    }
}

pub fn data_said(lives: Option<cp_core::elsewhere::Lives>) -> String {
    match lives {
        Some(cp_core::elsewhere::Lives::Usual(dir)) => {
            format!("usual folder, {}", dir.to_string_lossy())
        }
        Some(cp_core::elsewhere::Lives::Chosen(_)) => "own folder, within reach".to_owned(),
        Some(cp_core::elsewhere::Lives::Unreachable(_)) => "own folder, out of reach".to_owned(),
        None => "unknown".to_owned(),
    }
}

fn history_said() -> String {
    match crate::settings::history_if_any() {
        Ok(Some(store)) => match store.usage() {
            Ok(usage) => format!("{} items, {}", usage.items, size_said(usage.bytes)),
            Err(why) => format!("could not be measured: {why}"),
        },
        Ok(None) => "none yet".to_owned(),
        Err(why) => format!("could not be opened: {why}"),
    }
}

pub fn size_said(bytes: i64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    format!("{mb:.1} MB")
}

const SETTINGS_LEFT_OUT: [&str; 3] = ["welcomed", "updates-itself-put-off", "revised"];

const SETTINGS_NAMED: [&str; 3] = ["font", "code-font", "colors"];

pub fn settings_said(kept: &cp_config::Config) -> Vec<(String, String)> {
    let Ok(serde_json::Value::Object(mut fields)) = serde_json::to_value(kept) else {
        return Vec::new();
    };
    without_what_tags_look_for(&mut fields);
    fields
        .into_iter()
        .filter(|(key, _)| !SETTINGS_LEFT_OUT.contains(&key.as_str()))
        .map(|(key, value)| {
            let said = if SETTINGS_NAMED.contains(&key.as_str()) {
                if value.is_null() { "system" } else { "own" }.to_owned()
            } else {
                match value {
                    serde_json::Value::Null => "none".to_owned(),
                    serde_json::Value::String(text) => text,
                    other => other.to_string(),
                }
            };
            (key, said)
        })
        .collect()
}

fn without_what_tags_look_for(fields: &mut serde_json::Map<String, serde_json::Value>) {
    let rules = fields
        .get_mut("tag-rules")
        .and_then(serde_json::Value::as_array_mut);
    for rule in rules.into_iter().flatten() {
        if let Some(rule) = rule.as_object_mut() {
            rule.remove("text");
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tally {
    pub panics: usize,
    pub without_goodbye: usize,
    pub panel_fell: usize,
    pub panel_restarts: usize,
    pub failed_pastes: usize,
    pub slow_pastes: usize,
    pub faults: usize,
    pub library_failures: usize,
    pub library_warnings: usize,
    pub hid: Vec<(String, usize)>,
    pub last_panic: Option<String>,
}

const OLD_PANIC: &str = "panic at ";
const UNPLACED_PANIC: &str = "a panic that could not be placed";
const PANEL_FELL: &str = "the panel closed on its own";
const PANEL_RESTARTS: &str = "the panel is being restarted";
const UNPASTED: [&str; 3] = [
    "it stays on the clipboard, unpasted",
    "no window was left to paste",
    "pasted plain onto the clipboard, unpasted",
];
pub const HID: &str = "the panel hid: ";

pub fn tally(lines: &[String], now: &str) -> Tally {
    let mut tally = Tally::default();
    let since = cp_core::stamp::secs_of(now).map(|now| now - DAY_SECS);
    for line in lines {
        let Some((when, what)) = parted(line) else {
            continue;
        };
        if is_panic(what) {
            let at = cp_core::stamp::secs_of(when);
            let later = tally
                .last_panic
                .as_deref()
                .and_then(parted)
                .and_then(|(was, _)| cp_core::stamp::secs_of(was))
                .is_none_or(|was| at.is_some_and(|at| at >= was));
            if later {
                tally.last_panic = Some(line.clone());
            }
        }
        let recent = matches!((since, cp_core::stamp::secs_of(when)), (Some(since), Some(at)) if at >= since);
        if !recent {
            continue;
        }
        if is_panic(what) {
            tally.panics += 1;
        } else if what.starts_with(crate::runs::WITHOUT_GOODBYE) {
            tally.without_goodbye += 1;
        } else if what.starts_with(PANEL_FELL) {
            tally.panel_fell += 1;
        } else if what.starts_with(PANEL_RESTARTS) {
            tally.panel_restarts += 1;
        } else if UNPASTED.iter().any(|it| what.starts_with(it)) {
            tally.failed_pastes += 1;
        } else if what.starts_with(cp_core::note::SLOW_PASTE) {
            tally.slow_pastes += 1;
        } else if what.starts_with(crate::note::FAULT) {
            tally.faults += 1;
        } else if what.starts_with(cp_core::note::LIBRARY_FAILED) {
            tally.library_failures += 1;
        } else if what.starts_with(cp_core::note::LIBRARY_WARNED) {
            tally.library_warnings += 1;
        } else if let Some(why) = what.strip_prefix(HID) {
            match tally.hid.iter_mut().find(|(said, _)| said == why) {
                Some((_, count)) => *count += 1,
                None => tally.hid.push((why.to_owned(), 1)),
            }
        }
    }
    tally
}

pub fn is_panic(what: &str) -> bool {
    what.starts_with(cp_core::note::PANICKED)
        || what.starts_with(OLD_PANIC)
        || what.starts_with(UNPLACED_PANIC)
}

pub fn parted(line: &str) -> Option<(&str, &str)> {
    let when = line.get(..20)?;
    let rest = line.get(21..)?;
    let (_, what) = rest.split_once(' ')?;
    cp_core::stamp::secs_of(when)?;
    Some((when, what))
}

pub fn summary(facts: &Facts, tally: &Tally) -> String {
    let hid = if tally.hid.is_empty() {
        "none".to_owned()
    } else {
        tally
            .hid
            .iter()
            .map(|(why, count)| format!("{why} {count}"))
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let mut out = format!(
        "{FORMAT}\n\
app: {} · {} · {} · build {}\n\
system: {}\n\
runtime: {}\n\
written: {}\n\
up: {}\n\
last update: {}\n\
installed in: {}\n\
data: {}\n\
history: {}\n\
last backup: {}\n\
last 24 h: panics {} · runs ended without goodbye {} · panel closed on its own {} · panel restarts {} · failed pastes {} · slow pastes {} · settings window faults {} · library errors {} · library warnings {}\n\
panel hid in 24 h: {hid}\n\
last panic: {}\n\
settings:\n",
        facts.version,
        facts.arch,
        facts.route,
        facts.build,
        facts.system,
        facts.runtime,
        facts.now,
        facts.up,
        facts.updated,
        facts.installed,
        facts.data,
        facts.history,
        facts.backed_up,
        tally.panics,
        tally.without_goodbye,
        tally.panel_fell,
        tally.panel_restarts,
        tally.failed_pastes,
        tally.slow_pastes,
        tally.faults,
        tally.library_failures,
        tally.library_warnings,
        tally.last_panic.as_deref().unwrap_or("none"),
    );
    for (key, said) in &facts.settings {
        out.push_str(&format!("  {key}: {said}\n"));
    }
    out
}

const OLD_SECOND_START: &str = "a second start came while this one was starting and was let go";
const OLD_COPY_WRITTEN: &str = "a copy written to ";
const OLD_STARTING_OVER: &str = "starting over ";
const PANEL_SAID: &str = "the panel said: ";
const RELAYED_THREAD: &str = "thread '";
const RELAYED_PANIC: &str = " panicked at ";
const RELAYED_HINT: &str = "note: run with `RUST_BACKTRACE";
const WHERE_LOGS_GO: &str = "anything worth noting is written to";
pub const LEFT_OUT: &str = "(a panic message, left out)";
const PANIC_SPAN_SECS: i64 = 1;
pub const UNTIMED: &str = "  (a line without a time, left out)";

pub fn scrub(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_panic: Option<i64> = None;
    for line in text.lines() {
        let Some((when, what)) = parted(line) else {
            if !line.trim().is_empty() {
                out.push_str(UNTIMED);
                out.push('\n');
            }
            continue;
        };
        let head = &line[..line.len() - what.len()];
        if let Some(said) = what.strip_prefix(PANEL_SAID) {
            if said.starts_with(WHERE_LOGS_GO) {
                continue;
            }
            let at = cp_core::stamp::secs_of(when).unwrap_or_default();
            if in_panic.is_some_and(|began| at - began > PANIC_SPAN_SECS) {
                in_panic = None;
            }
            if said.starts_with(RELAYED_THREAD) && said.contains(RELAYED_PANIC) {
                in_panic = Some(at);
            } else if said.starts_with(RELAYED_HINT) {
                in_panic = None;
            } else if in_panic.is_some() {
                out.push_str(head);
                out.push_str(PANEL_SAID);
                out.push_str(LEFT_OUT);
                out.push('\n');
                continue;
            }
        }
        out.push_str(head);
        out.push_str(&scrubbed(what));
        out.push('\n');
    }
    out
}

pub fn scrubbed(what: &str) -> String {
    if what.starts_with(OLD_SECOND_START) {
        return OLD_SECOND_START.to_owned();
    }
    if let Some(rest) = what.strip_prefix(OLD_COPY_WRITTEN) {
        let items = rest.rsplit_once(": ").map_or("", |(_, items)| items);
        return format!("a copy was written: {items}");
    }
    if what.starts_with("the data moved to ")
        && let Some((_, counts)) = what.rsplit_once(": ")
    {
        return format!("the data moved: {counts}");
    }
    if what.starts_with("the data now lives in ")
        && what.ends_with(", which already held a history")
    {
        return "the data now lives in a folder that already held a history".to_owned();
    }
    if what.starts_with("the folder the history lives in, ")
        && let Some((_, rest)) = what.rsplit_once(", cannot be reached")
    {
        return format!("the folder the history lives in cannot be reached{rest}");
    }
    if what.starts_with(OLD_STARTING_OVER) {
        return "starting over".to_owned();
    }
    if let Some((added, rest)) = what.split_once(" items came from ")
        && let Some((_, already)) = rest.rsplit_once(" and ")
        && already.ends_with(" were already here")
    {
        return format!("{added} items came from a copy and {already}");
    }
    if let Some(rest) = what.strip_prefix(OLD_PANIC)
        && let Some(place) = placed(rest)
    {
        return format!("{OLD_PANIC}{place}: {}", cp_core::note::WITHHELD);
    }
    if what.starts_with(UNPLACED_PANIC) {
        return format!("{UNPLACED_PANIC}: {}", cp_core::note::WITHHELD);
    }
    what.to_owned()
}

fn placed(rest: &str) -> Option<&str> {
    let mut from = 0;
    while let Some(found) = rest[from..].find(": ") {
        let end = from + found;
        let place = &rest[..end];
        if let Some((_, line)) = place.rsplit_once(':')
            && !line.is_empty()
            && line.chars().all(|one| one.is_ascii_digit())
        {
            return Some(place);
        }
        from = end + 2;
    }
    None
}

pub fn scrub_logs() {
    let dir = logs();
    for name in LOGS {
        let at = dir.join(name);
        let Ok(text) = std::fs::read_to_string(&at) else {
            continue;
        };
        let clean = scrub(&text);
        if clean != text {
            let _ = std::fs::write(&at, clean);
        }
    }
}

pub fn hide_folder(text: &str, own: Option<&str>) -> String {
    match own.filter(|it| it.len() > 3) {
        Some(own) => {
            let once = swap(text, own, "<data>", false);
            swap(&once, &own.replace('\\', "/"), "<data>", false)
        }
        None => text.to_owned(),
    }
}

pub fn tail_of(path: &Path, up_to: u64) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    let from = size.saturating_sub(up_to);
    file.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let whole = if from > 0 {
        text.split_once('\n').map_or("", |(_, rest)| rest)
    } else {
        &text
    };
    Some(whole.to_owned())
}

pub fn fold(text: &str, keep: usize) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut said: Option<(String, String)> = None;
    let mut again = 0;
    let mut alike = true;
    for line in text.lines() {
        let what = line.splitn(4, ' ').nth(3).unwrap_or(line);
        let shape = if is_panic(what) {
            line.to_owned()
        } else {
            shape_of(what)
        };
        if let Some((before, before_shape)) = &said
            && *before_shape == shape
        {
            again += 1;
            alike &= before == what;
            continue;
        }
        if again > 0 {
            lines.push(repeated(again, alike));
        }
        again = 0;
        alike = true;
        said = Some((what.to_owned(), shape));
        lines.push(line.to_owned());
    }
    if again > 0 {
        lines.push(repeated(again, alike));
    }
    let from = lines.len().saturating_sub(keep);
    let mut out = lines[from..].join("\n");
    out.push('\n');
    out
}

fn shape_of(what: &str) -> String {
    what.chars()
        .map(|one| if one.is_ascii_digit() { '#' } else { one })
        .collect()
}

fn repeated(again: usize, alike: bool) -> String {
    match (again, alike) {
        (1, true) => "  (the line above, once more)".into(),
        (_, true) => format!("  (the line above, {again} more times)"),
        (1, false) => "  (one more like the line above, with other numbers)".into(),
        (_, false) => format!("  ({again} more like the line above, with other numbers)"),
    }
}

pub fn redact(text: &str, home: Option<&str>, user: Option<&str>) -> String {
    let mut out = text.to_owned();
    if let Some(home) = home.filter(|it| it.len() > 3) {
        out = swap(&out, home, "~", false);
        out = swap(&out, &home.replace('\\', "/"), "~", false);
    }
    if let Some(user) = user.filter(|it| it.len() > 1) {
        out = swap(&out, user, "<user>", true);
    }
    out
}

fn swap(text: &str, needle: &str, with: &str, whole_word: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut kept = 0;
    for (start, _) in text.char_indices() {
        if start < kept {
            continue;
        }
        let Some(end) = found_at(text, start, needle) else {
            continue;
        };
        if whole_word
            && !(bounded(text[..start].chars().next_back()) && bounded(text[end..].chars().next()))
        {
            continue;
        }
        out.push_str(&text[kept..start]);
        out.push_str(with);
        kept = end;
    }
    out.push_str(&text[kept..]);
    out
}

fn found_at(text: &str, start: usize, needle: &str) -> Option<usize> {
    let mut there = text[start..].char_indices();
    let mut end = start;
    for wanted in needle.chars() {
        let (at, got) = there.next()?;
        if got != wanted && !got.to_lowercase().eq(wanted.to_lowercase()) {
            return None;
        }
        end = start + at + got.len_utf8();
    }
    Some(end)
}

fn bounded(next: Option<char>) -> bool {
    next.is_none_or(|it| !it.is_alphanumeric())
}

#[cfg(windows)]
fn system() -> String {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    let Ok(key) = winreg::RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
    else {
        return "Windows".into();
    };
    let read = |name: &str| key.get_value::<String, _>(name).unwrap_or_default();
    let build = read("CurrentBuildNumber");
    let name = read("ProductName");
    let name = if build.parse::<u32>().is_ok_and(|it| it >= 22_000) {
        name.replace("Windows 10", "Windows 11")
    } else {
        name
    };
    let patch = key
        .get_value::<u32, _>("UBR")
        .map(|it| format!(".{it}"))
        .unwrap_or_default();
    format!("{name} {} (build {build}{patch})", read("DisplayVersion"))
}

#[cfg(target_os = "macos")]
fn system() -> String {
    let said = std::process::Command::new("/usr/bin/sw_vers")
        .arg("-productVersion")
        .output()
        .ok()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        .unwrap_or_default();
    format!("macOS {said}")
}

#[cfg(not(any(windows, target_os = "macos")))]
fn system() -> String {
    std::env::consts::OS.into()
}

#[cfg(test)]
#[path = "report_test.rs"]
mod tests;
