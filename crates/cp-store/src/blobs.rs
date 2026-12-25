use crate::{Error, Result};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

pub const IN_A_DIGEST: usize = blake3::OUT_LEN * 2;

pub fn is_a_digest(said: &str) -> bool {
    said.len() == IN_A_DIGEST
        && said
            .bytes()
            .all(|one| one.is_ascii_digit() || (b'a'..=b'f').contains(&one))
}

pub struct Blobs {
    root: PathBuf,
}

static WRITES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

static YOUNG: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

static BUSY: Mutex<BTreeSet<OsString>> = Mutex::new(BTreeSet::new());
static FREED: Condvar = Condvar::new();

// one hand at a time on each file, by its name, and nobody waits for a file that is not theirs
struct Alone(OsString);

impl Alone {
    fn with(path: &Path) -> Self {
        let name = path.file_name().unwrap_or_default().to_owned();
        let mut busy = BUSY.lock().unwrap_or_else(PoisonError::into_inner);
        while !busy.insert(name.clone()) {
            busy = FREED.wait(busy).unwrap_or_else(PoisonError::into_inner);
        }
        Self(name)
    }
}

impl Drop for Alone {
    fn drop(&mut self) {
        BUSY.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.0);
        FREED.notify_all();
    }
}

fn taken_up(path: &Path, bytes: &[u8]) -> Result<bool> {
    let _alone = Alone::with(path);
    let opened = std::fs::File::options().read(true).write(true).open(path);
    let Ok(mut file) = opened else {
        return Ok(false);
    };
    let renewed = file.set_modified(std::time::SystemTime::now());
    // an erase that was cut short leaves zeros under a good name
    if !holds(&mut file, bytes) {
        return Ok(false);
    }
    renewed.map(|()| true).map_err(Error::Io)
}

fn holds(file: &mut std::fs::File, bytes: &[u8]) -> bool {
    use std::io::Read;
    let mut held = Vec::with_capacity(bytes.len());
    file.read_to_end(&mut held).is_ok() && held == bytes
}

fn young() -> MutexGuard<'static, BTreeSet<PathBuf>> {
    YOUNG.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Blobs {
    pub fn at(root: &Path) -> Result<Self> {
        std::fs::create_dir_all(root).map_err(Error::Io)?;
        crate::store::restrict(root, 0o700)?;
        Ok(Self {
            root: root.to_path_buf(),
        })
    }

    pub(crate) fn beside(&self, folder: &str) -> Option<PathBuf> {
        Some(self.root.parent()?.join(folder))
    }

    fn path_of(&self, digest: &str) -> PathBuf {
        self.root
            .join(&digest[0..2])
            .join(&digest[2..4])
            .join(digest)
    }

    fn path_for(&self, digest: &str) -> Option<PathBuf> {
        is_a_digest(digest).then(|| self.path_of(digest))
    }

    pub fn put(&self, bytes: &[u8]) -> Result<String> {
        let digest = blake3::hash(bytes).to_hex().to_string();
        Self::placed(&self.path_of(&digest), bytes)?;
        Ok(digest)
    }

    fn placed(path: &Path, bytes: &[u8]) -> Result<()> {
        if taken_up(path, bytes)? {
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(Error::Io)?;
            crate::store::restrict(parent, 0o700)?;
        }
        let temporary = path.with_extension(format!(
            "{}-{}.partial",
            std::process::id(),
            WRITES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::write(&temporary, bytes).map_err(Error::Io)?;
        crate::store::restrict(&temporary, 0o600)?;
        let _alone = Alone::with(path);
        std::fs::rename(&temporary, path).map_err(Error::Io)
    }

    pub fn get(&self, digest: &str) -> Result<Option<Vec<u8>>> {
        let Some(path) = self.path_for(digest) else {
            return Ok(None);
        };
        match std::fs::read(&path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(why) => Err(Error::Io(why)),
        }
    }

    pub fn remove_if_settled(&self, digest: &str) -> Result<bool> {
        let Some(path) = self.path_for(digest) else {
            return Ok(false);
        };
        let _alone = Alone::with(&path);
        if !path.exists() {
            return Ok(false);
        }
        if is_fresh(&path) {
            young().insert(path);
            return Ok(false);
        }
        gone_or_later(&path)
    }

    pub fn let_go_of_the_young(&self, referenced: &dyn Fn(&str) -> Result<bool>) -> Result<usize> {
        let mut gone = 0;
        let mut failed = None;
        for digest in self.no_longer_young() {
            let removed = referenced(&digest).and_then(|held| {
                if held {
                    Ok(false)
                } else {
                    self.remove_if_settled(&digest)
                }
            });
            match removed {
                Ok(removed) => gone += usize::from(removed),
                Err(why) => failed = Some(why),
            }
        }
        failed.map_or(Ok(gone), Err)
    }

    fn no_longer_young(&self) -> Vec<String> {
        let mut grown = Vec::new();
        young().retain(|path| {
            let stays = !path.starts_with(&self.root) || is_fresh(path);
            if !stays && let Some(digest) = path.file_name().and_then(|name| name.to_str()) {
                grown.push(digest.to_owned());
            }
            stays
        });
        grown
    }

    pub fn where_it_is(&self, digest: &str) -> Option<PathBuf> {
        self.path_for(digest)
    }

    pub fn exists(&self, digest: &str) -> bool {
        self.path_for(digest).is_some_and(|path| path.exists())
    }

    pub const GRACE: std::time::Duration = std::time::Duration::from_secs(60);

    pub fn sweep(&self, referenced: &dyn Fn(&str) -> Result<bool>) -> Result<usize> {
        let mut removed = 0;
        let mut failed = None;
        for path in files_under(&self.root) {
            let name = path.file_name().and_then(|name| name.to_str());
            let Some((digest, partial)) = name.and_then(digest_of) else {
                continue;
            };
            if !partial && referenced(digest)? {
                continue;
            }
            match swept(&path, digest, partial) {
                Ok(gone) => removed += usize::from(gone),
                Err(why) => failed = Some(why),
            }
        }
        failed.map_or(Ok(removed), Err)
    }
}

fn swept(path: &Path, digest: &str, partial: bool) -> Result<bool> {
    let _alone = Alone::with(Path::new(digest));
    if std::fs::symlink_metadata(path).is_err() {
        return Ok(false);
    }
    if is_fresh(path) {
        if !partial {
            young().insert(path.to_path_buf());
        }
        return Ok(false);
    }
    if partial {
        return remove_at(path).map(|()| true);
    }
    gone_or_later(path)
}

// what another program holds now is tried again with the young ones, in a minute
fn gone_or_later(path: &Path) -> Result<bool> {
    remove_at(path).map(|()| true).inspect_err(|_| {
        young().insert(path.to_path_buf());
    })
}

pub(crate) fn is_fresh(path: &Path) -> bool {
    let settled = std::time::SystemTime::now() - Blobs::GRACE;
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .is_ok_and(|modified| modified >= settled)
}

fn digest_of(name: &str) -> Option<(&str, bool)> {
    let (digest, partial) = match name.strip_suffix(".partial") {
        Some(rest) => (rest.split('.').next().unwrap_or(rest), true),
        None => (name, false),
    };
    is_a_digest(digest).then_some((digest, partial))
}

const AT_A_TIME: usize = 64 * 1024;

pub fn remove_at(path: &Path) -> Result<()> {
    use std::io::Write;
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return Ok(());
    };
    if metadata.file_type().is_symlink() {
        std::fs::remove_file(path).map_err(Error::Io)?;
        return Ok(());
    }
    if !metadata.is_file() {
        return Ok(());
    }
    let mut file = std::fs::File::options()
        .write(true)
        .open(path)
        .map_err(Error::Io)?;
    let zeros = [0u8; AT_A_TIME];
    let mut left = metadata.len();
    while left > 0 {
        let now = usize::try_from(left).unwrap_or(AT_A_TIME).min(AT_A_TIME);
        file.write_all(&zeros[..now]).map_err(Error::Io)?;
        left -= now as u64;
    }
    file.sync_all().map_err(Error::Io)?;
    drop(file);
    let removed = std::fs::remove_file(path);
    if removed.is_err() && metadata.len() > 0 {
        // what stays is not written whole again at every try
        let _ = std::fs::File::options()
            .write(true)
            .truncate(true)
            .open(path);
    }
    removed.map_err(Error::Io)
}

pub(crate) fn files_under(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(root) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            found.extend(files_under(&path));
        } else {
            found.push(path);
        }
    }
    found
}

#[cfg(test)]
#[path = "blobs_test.rs"]
mod tests;
