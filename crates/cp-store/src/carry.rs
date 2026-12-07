use std::path::{Path, PathBuf};

use crate::legacy::{OURS_ALONE, THEIR_LOGS, THEIR_SPARE};
use crate::{Error, Result};

const LOGS: &str = "logs";

const OURS: [&str; 9] = [
    "history.db",
    "history.db-wal",
    "history.db-shm",
    "config.toml",
    "update.json",
    "update-package",
    LOGS,
    "blobs",
    "thumbs",
];

#[derive(Debug, Default)]
pub struct Carried {
    pub files: i64,
    pub bytes: u64,
    pairs: Vec<(PathBuf, PathBuf)>,
}

fn left_alone(name: &str) -> bool {
    [
        cp_core::elsewhere::POINTER,
        cp_core::elsewhere::MOVED,
        cp_core::elsewhere::TAKEN,
        cp_core::elsewhere::TUCKED,
    ]
    .contains(&name)
        || name.starts_with("clipboard.db")
        || name.starts_with(THEIR_SPARE)
        || OURS_ALONE.contains(&name)
}

fn named(at: &Path) -> &str {
    at.file_name().and_then(|name| name.to_str()).unwrap_or("")
}

pub fn ours_in(dir: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut ours = Vec::new();
    for at in read
        .filter_map(std::result::Result::ok)
        .map(|one| one.path())
    {
        let name = named(&at);
        if left_alone(name) || is_link(&at) {
            continue;
        }
        if name == LOGS && at.is_dir() {
            ours.extend(
                std::fs::read_dir(&at)
                    .into_iter()
                    .flatten()
                    .filter_map(std::result::Result::ok)
                    .map(|one| one.path())
                    .filter(|log| !named(log).starts_with(THEIR_LOGS)),
            );
            continue;
        }
        ours.push(at);
    }
    ours.sort();
    ours
}

pub fn holds_only_ours(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|read| {
        read.filter_map(std::result::Result::ok).all(|one| {
            let name = one.file_name();
            let name = name.to_str().unwrap_or("");
            left_alone(name) || OURS.contains(&name)
        })
    })
}

pub fn is_free(to: &Path, usual: &Path) -> bool {
    if cp_core::elsewhere::same_folder(to, usual) {
        return ours_in(to).is_empty();
    }
    std::fs::read_dir(to).map_or(true, |mut read| read.next().is_none())
}

fn holds(outer: &Path, inner: &Path) -> bool {
    match (outer.canonicalize(), inner.canonicalize()) {
        (Ok(outer), Ok(inner)) => inner.starts_with(outer),
        _ => false,
    }
}

pub fn copy_over(from: &Path, to: &Path, usual: &Path) -> Result<Carried> {
    if !is_free(to, usual) {
        return Err(Error::FolderInUse {
            path: to.to_string_lossy().into_owned(),
        });
    }
    let existed = to.exists();
    std::fs::create_dir_all(to)?;
    if holds(from, to) || holds(to, from) {
        if !existed {
            let _ = std::fs::remove_dir(to);
        }
        return Err(Error::IntoItself);
    }
    let mut carried = Carried::default();
    for one in ours_in(from) {
        let Ok(rest) = one.strip_prefix(from) else {
            continue;
        };
        let landing = to.join(rest);
        carried.pairs.push((one.clone(), landing.clone()));
        if let Err(why) = copied(&one, &landing, &mut carried) {
            undo(to, &carried, existed);
            return Err(why.into());
        }
    }
    Ok(carried)
}

pub fn undo(to: &Path, carried: &Carried, existed: bool) {
    for (_, landing) in carried.pairs.iter().rev() {
        let _ = removed(landing);
    }
    let _ = std::fs::remove_dir(to.join(LOGS));
    if !existed {
        let _ = std::fs::remove_dir(to);
    }
}

fn is_link(at: &Path) -> bool {
    std::fs::symlink_metadata(at).is_ok_and(|meta| meta.file_type().is_symlink())
}

fn copied(from: &Path, to: &Path, carried: &mut Carried) -> std::io::Result<()> {
    let kind = std::fs::symlink_metadata(from)?.file_type();
    if kind.is_symlink() {
        return Ok(());
    }
    if kind.is_dir() {
        std::fs::create_dir_all(to)?;
        for one in std::fs::read_dir(from)? {
            let one = one?;
            copied(&one.path(), &to.join(one.file_name()), carried)?;
        }
        return Ok(());
    }
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)?;
    }
    carried.bytes += std::fs::copy(from, to)?;
    carried.files += 1;
    Ok(())
}

fn removed(at: &Path) -> std::io::Result<()> {
    if at.is_dir() {
        std::fs::remove_dir_all(at)
    } else {
        std::fs::remove_file(at)
    }
}

pub fn clear_out(from: &Path, carried: &Carried) -> i64 {
    let mut stayed = 0;
    for (one, _) in &carried.pairs {
        if removed(one).is_err() {
            stayed += 1;
        }
    }
    let _ = std::fs::remove_dir(from.join(LOGS));
    let _ = std::fs::remove_dir(from);
    stayed
}

#[cfg(test)]
#[path = "carry_test.rs"]
mod tests;
