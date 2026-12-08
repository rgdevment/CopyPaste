use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

static BEGAN: OnceLock<Instant> = OnceLock::new();

pub const WITHOUT_GOODBYE: &str = "the run before this one ended without saying goodbye";
pub const UPDATED: &str = "CoPanda was updated from";

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Runs {
    pub version: String,
    pub started_ms: i64,
    pub ended: bool,
    pub updated_from: Option<String>,
    pub updated_ms: Option<i64>,
    pub backed_up_ms: Option<i64>,
}

fn place() -> PathBuf {
    crate::note::where_to().with_file_name("cp-gui.runs.json")
}

pub fn read() -> Option<Runs> {
    serde_json::from_slice(&std::fs::read(place()).ok()?).ok()
}

fn write(runs: &Runs) {
    let at = place();
    if let Some(dir) = at.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_vec_pretty(runs) {
        let _ = std::fs::write(&at, text);
        let _ = cp_store::restrict(&at, 0o600);
    }
}

pub fn began() {
    let _ = BEGAN.set(Instant::now());
}

pub fn up() -> Option<Duration> {
    BEGAN.get().map(Instant::elapsed)
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
        })
}

pub fn start(version: &str) {
    let (runs, said) = next(read().as_ref(), version, now_ms());
    for line in said {
        crate::note::note(&line);
    }
    write(&runs);
}

pub fn next(before: Option<&Runs>, version: &str, now_ms: i64) -> (Runs, Vec<String>) {
    let mut said = Vec::new();
    let mut runs = before.cloned().unwrap_or_default();
    if let Some(before) = before {
        if !before.ended {
            said.push(WITHOUT_GOODBYE.to_owned());
        }
        if !before.version.is_empty() && before.version != version {
            said.push(format!("{UPDATED} {} to {version}", before.version));
            runs.updated_from = Some(before.version.clone());
            runs.updated_ms = Some(now_ms);
        }
    }
    runs.version = version.to_owned();
    runs.started_ms = now_ms;
    runs.ended = false;
    (runs, said)
}

pub fn ended() {
    amend(|runs| runs.ended = true);
}

pub fn resumed() {
    amend(|runs| runs.ended = false);
}

pub fn backed_up(at_ms: i64) {
    amend(|runs| runs.backed_up_ms = Some(at_ms));
}

fn amend(change: impl FnOnce(&mut Runs)) {
    if let Some(mut runs) = read() {
        change(&mut runs);
        write(&runs);
    }
}

#[cfg(test)]
#[path = "runs_test.rs"]
mod tests;
