use crate::landing::Landing;
use cp_core::item::Item;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime};

pub const KEPT_FOR: Duration = Duration::from_secs(60 * 60);
pub const PRIVATE_KEPT_FOR: Duration = Duration::from_secs(5 * 60);

const OURS: &str = "CopyPaste";
const PRIVATE: &str = "private";
const OPENED: &str = "seen";
const DRAGGED: &str = "dragged";

pub fn root() -> PathBuf {
    crate::here::room().join(OURS)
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

pub fn pasted(private: bool) -> PathBuf {
    room(private)
}

struct Handed {
    write: i64,
    copies: Vec<PathBuf>,
}

static HANDED: Mutex<Option<Handed>> = Mutex::new(None);

static OWED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

pub fn handed(write: Option<i64>, item: &Item, landing: &Landing) {
    let mut copies = landing.files.clone();
    copies.push(pasted(landing.private).join(format!("{:016x}", item.fingerprint())));
    *HANDED.lock().unwrap_or_else(PoisonError::into_inner) =
        write.map(|write| Handed { write, copies });
}

fn in_hand(write: Option<i64>) -> Vec<PathBuf> {
    HANDED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .filter(|handed| Some(handed.write) == write)
        .map(|handed| handed.copies.clone())
        .unwrap_or_default()
}

pub fn sweep(root: &Path, now: SystemTime) -> usize {
    let spared = in_hand(crate::here::clipboard_now());
    let_the_owed_go(root, &spared);
    sweep_but(root, now, &spared)
}

fn let_the_owed_go(root: &Path, spared: &[PathBuf]) {
    OWED.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .retain(|one| {
            let stays = !one.starts_with(root) || spared.contains(one);
            stays || (!removed(one) && one.exists())
        });
}

fn sweep_but(root: &Path, now: SystemTime, spared: &[PathBuf]) -> usize {
    swept(root, KEPT_FOR, now, spared) + swept(&root.join(PRIVATE), PRIVATE_KEPT_FOR, now, spared)
}

pub fn drop_private(root: &Path) {
    drop_private_but(root, &in_hand(crate::here::clipboard_now()));
}

fn drop_private_but(root: &Path, spared: &[PathBuf]) {
    let private = root.join(PRIVATE);
    let held = |at: &Path| spared.iter().any(|one| one.starts_with(at));
    OWED.lock().unwrap_or_else(PoisonError::into_inner).extend(
        spared
            .iter()
            .filter(|one| one.starts_with(&private))
            .cloned(),
    );
    for one in held_in(&private)
        .into_iter()
        .chain(held_in(&private.join(OPENED)))
        .chain(held_in(&private.join(DRAGGED)))
    {
        if !held(&one) {
            let _ = removed(&one);
        }
    }
    if !held(&private) {
        let _ = std::fs::remove_dir_all(private);
    }
}

fn swept(room: &Path, kept_for: Duration, now: SystemTime, spared: &[PathBuf]) -> usize {
    held_in(room)
        .into_iter()
        .filter(|one| is_a_pasted_folder(one))
        .chain(held_in(&room.join(OPENED)))
        .chain(held_in(&room.join(DRAGGED)))
        .filter(|one| let_one_go(one, kept_for, now, spared))
        .count()
}

pub fn let_go(dir: &Path, kept_for: Duration, now: SystemTime) -> usize {
    let spared = in_hand(crate::here::clipboard_now());
    held_in(dir)
        .iter()
        .filter(|one| let_one_go(one, kept_for, now, &spared))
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

fn let_one_go(at: &Path, kept_for: Duration, now: SystemTime, spared: &[PathBuf]) -> bool {
    let old = last_touched(at)
        .and_then(|touched| now.duration_since(touched).ok())
        .is_some_and(|since| since > kept_for);
    old && !spared.iter().any(|one| one.starts_with(at)) && removed(at)
}

fn removed(at: &Path) -> bool {
    if is_a_folder(at) {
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
