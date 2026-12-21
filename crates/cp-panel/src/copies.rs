use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub const KEPT_FOR: Duration = Duration::from_secs(60 * 60);
pub const PRIVATE_KEPT_FOR: Duration = Duration::from_secs(5 * 60);

const PRIVATE: &str = "private";
const OPENED: &str = "seen";
const DRAGGED: &str = "dragged";

pub fn root() -> PathBuf {
    std::env::temp_dir().join("CopyPaste")
}

fn room(private: bool) -> PathBuf {
    if private {
        root().join(PRIVATE)
    } else {
        root()
    }
}

pub fn opened(private: bool) -> PathBuf {
    room(private).join(OPENED)
}

pub fn dragged(private: bool) -> PathBuf {
    room(private).join(DRAGGED)
}

#[cfg(windows)]
pub fn pasted(private: bool) -> PathBuf {
    room(private)
}

pub fn sweep(root: &Path, now: SystemTime) -> usize {
    swept(root, KEPT_FOR, now) + swept(&root.join(PRIVATE), PRIVATE_KEPT_FOR, now)
}

pub fn drop_private(root: &Path) {
    let _ = std::fs::remove_dir_all(root.join(PRIVATE));
}

fn swept(room: &Path, kept_for: Duration, now: SystemTime) -> usize {
    let pasted = held_in(room)
        .into_iter()
        .filter(|one| is_a_pasted_folder(one))
        .filter(|one| let_one_go(one, kept_for, now))
        .count();
    pasted + let_go(&room.join(OPENED), kept_for, now) + let_go(&room.join(DRAGGED), kept_for, now)
}

pub fn let_go(dir: &Path, kept_for: Duration, now: SystemTime) -> usize {
    held_in(dir)
        .iter()
        .filter(|one| let_one_go(one, kept_for, now))
        .count()
}

fn held_in(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .map(|read| read.flatten().map(|one| one.path()).collect())
        .unwrap_or_default()
}

fn is_a_pasted_folder(at: &Path) -> bool {
    at.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.len() == 16 && name.bytes().all(|one| one.is_ascii_hexdigit()))
}

fn let_one_go(at: &Path, kept_for: Duration, now: SystemTime) -> bool {
    let old = last_touched(at)
        .and_then(|touched| now.duration_since(touched).ok())
        .is_some_and(|since| since > kept_for);
    old && if is_a_folder(at) {
        std::fs::remove_dir_all(at).is_ok()
    } else {
        std::fs::remove_file(at).is_ok()
    }
}

fn is_a_folder(at: &Path) -> bool {
    std::fs::symlink_metadata(at).is_ok_and(|meta| meta.is_dir())
}

pub fn last_touched(at: &Path) -> Option<SystemTime> {
    let own = std::fs::symlink_metadata(at)
        .and_then(|meta| meta.modified())
        .ok();
    let inside = is_a_folder(at)
        .then(|| held_in(at))
        .into_iter()
        .flatten()
        .filter_map(|one| last_touched(&one));
    own.into_iter().chain(inside).max()
}

pub fn renewed(at: &Path, now: SystemTime) {
    let _ = std::fs::File::options()
        .append(true)
        .open(at)
        .and_then(|file| file.set_modified(now));
}

#[cfg(test)]
#[path = "copies_test.rs"]
mod tests;
