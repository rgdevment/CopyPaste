use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use cp_core::elsewhere::{CONFIG, HISTORY, Lives, MOVED, POINTER, Source, TAKEN};
use rusqlite::Connection;

use crate::{Error, Result, Store};

const RETRIES: u32 = 10;
const POLL: std::time::Duration = std::time::Duration::from_millis(200);
const LEFT_BEHIND: std::time::Duration = std::time::Duration::from_secs(10 * 60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settled {
    Fresh,
    AlreadyThere,
    Moved,
    Failed(String),
}

pub fn settle(
    new: &Path,
    sources: &[Source],
    fences: &[PathBuf],
    scratch: &Path,
    at: i64,
    say: &dyn Fn(&str),
) -> Settled {
    copies_swept(scratch);
    let settled = match new.exists() {
        true => Settled::AlreadyThere,
        false => moved_in(new, sources, scratch, say),
    };
    if matches!(settled, Settled::Fresh | Settled::Failed(_)) {
        return settled;
    }
    let mut taken = Taken::read(new);
    brought_in(new, sources, &mut taken, scratch, at, say);
    fence_all(new, fences, say);
    settled
}

#[derive(Debug, Default, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Mark {
    pub newest: i64,
    #[serde(default)]
    pub seen: Option<String>,
}

#[derive(Debug, Default)]
struct Taken(BTreeMap<String, Mark>);

impl Taken {
    fn read(home: &Path) -> Self {
        std::fs::read_to_string(home.join(TAKEN))
            .ok()
            .and_then(|said| serde_json::from_str(&said).ok())
            .map_or_else(Self::default, Self)
    }

    fn since(&self, name: &str) -> Option<i64> {
        self.0.get(name).map(|mark| mark.newest)
    }

    fn unchanged(&self, name: &str, seen: &str) -> bool {
        self.0
            .get(name)
            .is_some_and(|mark| mark.seen.as_deref() == Some(seen))
    }

    fn mark(&mut self, name: &str, newest: i64, seen: Option<String>) {
        self.0.insert(name.to_owned(), Mark { newest, seen });
    }

    fn write(&self, home: &Path) -> std::io::Result<()> {
        let said = serde_json::to_string(&self.0).map_err(std::io::Error::other)?;
        let fresh = home.join(format!("{TAKEN}.new"));
        std::fs::write(&fresh, said)?;
        std::fs::rename(&fresh, home.join(TAKEN))
    }
}

pub fn moves(new: &Path, sources: &[Source]) -> bool {
    !new.exists() && sources.iter().any(holds)
}

fn holds(source: &Source) -> bool {
    cp_core::elsewhere::holds_history(&source.db)
        || source
            .layers
            .iter()
            .any(|layer| layer.join(CONFIG).is_file() || layer.join(POINTER).is_file())
}

fn moved_in(new: &Path, sources: &[Source], scratch: &Path, say: &dyn Fn(&str)) -> Settled {
    let holders: Vec<&Source> = sources.iter().filter(|one| holds(one)).collect();
    if holders.is_empty() {
        return Settled::Fresh;
    }
    let Some(parent) = new.parent() else {
        return Settled::Failed("the shared folder has no parent".to_owned());
    };
    let leaf = new.file_name().map_or_else(
        || "home".to_owned(),
        |one| one.to_string_lossy().into_owned(),
    );
    parts_swept(parent, &leaf);
    let part = parent.join(format!("{leaf}.part-{}", std::process::id()));
    let mut taken = Taken::default();
    let made = gathered(&part, new, &holders, &mut taken, scratch, say).and_then(|()| {
        taken.write(&part).map_err(Error::Io)?;
        landed(&part, new).map_err(Error::Io)
    });
    match made {
        Ok(()) => Settled::Moved,
        Err(why) => {
            let _ = std::fs::remove_dir_all(&part);
            match new.exists() {
                true => Settled::AlreadyThere,
                false => Settled::Failed(why.to_string()),
            }
        }
    }
}

fn gathered(
    part: &Path,
    new: &Path,
    holders: &[&Source],
    taken: &mut Taken,
    scratch: &Path,
    say: &dyn Fn(&str),
) -> Result<()> {
    std::fs::create_dir_all(part).map_err(Error::Io)?;
    let layers: Vec<&Path> = holders
        .iter()
        .flat_map(|one| one.layers.iter().map(PathBuf::as_path))
        .collect();
    let mut pointers: Vec<String> = layers
        .iter()
        .filter_map(|layer| pointing(layer, new))
        .collect();
    pointers.dedup();
    if let Some(pointer) = pointers.first() {
        for other in pointers.iter().skip(1).filter(|other| *other != pointer) {
            say(&format!(
                "the data also pointed at {other}, which is left as it was; it now lives in {pointer}"
            ));
        }
        std::fs::write(part.join(POINTER), pointer).map_err(Error::Io)?;
        for left in holders
            .iter()
            .filter(|one| cp_core::elsewhere::holds_history(&one.db))
        {
            taken.mark(left.name, i64::MAX, None);
        }
        return Ok(());
    }
    let base = holders
        .iter()
        .filter(|one| cp_core::elsewhere::holds_history(&one.db))
        .max_by_key(|one| written(&one.db.join(HISTORY)));
    let ours: Vec<&Path> = base.map_or_else(
        || layers.clone(),
        |base| base.layers.iter().map(PathBuf::as_path).collect(),
    );
    if let Some(config) = ours
        .iter()
        .map(|layer| layer.join(CONFIG))
        .find(|at| at.is_file())
    {
        std::fs::copy(config, part.join(CONFIG)).map_err(Error::Io)?;
    }
    for folder in ["blobs", "thumbs"] {
        for layer in &ours {
            missing_copied(&layer.join(folder), &part.join(folder))?;
        }
    }
    let Some(base) = base else {
        return Ok(());
    };
    let copy = Copied::of(base, scratch)?;
    copy.read()?
        .execute("VACUUM INTO ?1", [part.join(HISTORY).to_string_lossy()])?;
    thumbs_rehomed(
        &part.join(HISTORY),
        &part.join("thumbs"),
        &new.join("thumbs"),
    )?;
    if let Some(newest) = copy.newest()? {
        taken.mark(base.name, newest, seen(base));
    }
    Ok(())
}

fn pointing(layer: &Path, new: &Path) -> Option<String> {
    let said = std::fs::read_to_string(layer.join(POINTER)).ok()?;
    let said = said.trim();
    let at = Path::new(said);
    (at.is_absolute() && !cp_core::elsewhere::same_folder(at, new)).then(|| said.to_owned())
}

fn seen(source: &Source) -> Option<String> {
    let of = |at: PathBuf| {
        let meta = std::fs::metadata(&at).ok()?;
        let when = meta
            .modified()
            .ok()?
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_nanos();
        Some(format!("{}@{when}", meta.len()))
    };
    let wal = source
        .wal
        .iter()
        .map(|dir| dir.join(format!("{HISTORY}-wal")))
        .find(|at| at.is_file())
        .and_then(of)
        .unwrap_or_default();
    Some(format!("{};{wal}", of(source.db.join(HISTORY))?))
}

fn written(at: &Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(at).and_then(|meta| meta.modified()).ok()
}

fn thumbs_rehomed(db: &Path, landed: &Path, home: &Path) -> Result<()> {
    let db = Connection::open(db)?;
    let said: Vec<(i64, String)> = {
        let mut stmt =
            db.prepare("SELECT id, thumb_path FROM items WHERE thumb_path IS NOT NULL")?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.collect::<std::result::Result<_, _>>()?
    };
    for (id, was) in said {
        let now = Path::new(&was)
            .file_name()
            .filter(|name| landed.join(name).is_file())
            .map(|name| home.join(name).to_string_lossy().into_owned());
        db.execute(
            "UPDATE items SET thumb_path = ?2 WHERE id = ?1",
            rusqlite::params![id, now],
        )?;
    }
    Ok(())
}

fn brought_in(
    new: &Path,
    sources: &[Source],
    taken: &mut Taken,
    scratch: &Path,
    at: i64,
    say: &dyn Fn(&str),
) {
    let target = match cp_core::elsewhere::lives(new.to_path_buf(), &[]) {
        Lives::Usual(dir) | Lives::Chosen(dir) => dir,
        Lives::Unreachable(_) => return,
    };
    let mut into = None;
    for source in sources {
        if !cp_core::elsewhere::holds_history(&source.db)
            || cp_core::elsewhere::same_folder(&source.db, &target)
        {
            continue;
        }
        if let Err(why) = one_brought(source, &target, &mut into, taken, scratch, at, say) {
            say(&format!(
                "the history in {} was not brought in yet: {why}",
                source.db.display()
            ));
            continue;
        }
        if let Err(why) = taken.write(new) {
            say(&format!("what was brought in could not be noted: {why}"));
        }
    }
}

fn one_brought(
    source: &Source,
    target: &Path,
    into: &mut Option<Store>,
    taken: &mut Taken,
    scratch: &Path,
    at: i64,
    say: &dyn Fn(&str),
) -> Result<()> {
    let seen = seen(source);
    if seen
        .as_deref()
        .is_some_and(|seen| taken.unchanged(source.name, seen))
    {
        return Ok(());
    }
    let copy = Copied::of(source, scratch)?;
    let since = taken.since(source.name);
    let Some(newest) = copy.newest()? else {
        taken.mark(source.name, since.unwrap_or(i64::MIN), seen);
        return Ok(());
    };
    if since.is_some_and(|since| newest <= since) {
        taken.mark(source.name, since.unwrap_or(newest), seen);
        return Ok(());
    }
    let blobs = target.join("blobs");
    for layer in &source.layers {
        missing_copied(&layer.join("blobs"), &blobs)?;
    }
    let into = match into {
        Some(store) => store,
        None => into.insert(Store::open(&target.join(HISTORY))?),
    };
    let from = Store::open_beside(&copy.at, &blobs)?;
    let brought = crate::backup::merge(&from, into, since, at, say)?;
    say(&format!(
        "{} brought in from {}, {} already here, {} refused",
        brought.added,
        source.db.display(),
        brought.already,
        brought.refused
    ));
    taken.mark(source.name, newest, seen);
    Ok(())
}

pub fn fence_all(new: &Path, fences: &[PathBuf], say: &dyn Fn(&str)) {
    let target = match cp_core::elsewhere::lives(new.to_path_buf(), &[]) {
        Lives::Usual(dir) | Lives::Chosen(dir) | Lives::Unreachable(dir) => dir,
    };
    let Some(said) = target.to_str() else {
        return;
    };
    for dir in fences.iter().filter(|dir| dir.is_dir()) {
        if let Err(why) = fence(dir, said) {
            say(&format!(
                "{} could not be told where the data lives now: {why}",
                dir.display()
            ));
        }
    }
}

fn fence(dir: &Path, said: &str) -> std::io::Result<()> {
    let pointer = dir.join(POINTER);
    if std::fs::read_to_string(&pointer).map_or(true, |was| was.trim() != said) {
        std::fs::write(&pointer, said)?;
    }
    let note = dir.join(MOVED);
    if !note.exists() {
        std::fs::write(
            note,
            format!(
                "CoPanda keeps its history in {said} now.\r\nWhat is left here is a copy from before, left as it was.\r\n"
            ),
        )?;
    }
    Ok(())
}

fn missing_copied(from: &Path, into: &Path) -> Result<()> {
    let Ok(entries) = std::fs::read_dir(from) else {
        return Ok(());
    };
    std::fs::create_dir_all(into).map_err(Error::Io)?;
    for entry in entries.filter_map(std::result::Result::ok) {
        let kind = entry.file_type().map_err(Error::Io)?;
        let landing = into.join(entry.file_name());
        if kind.is_dir() {
            missing_copied(&entry.path(), &landing)?;
        } else if kind.is_file() && !landing.exists() {
            std::fs::copy(entry.path(), &landing).map_err(Error::Io)?;
        }
    }
    Ok(())
}

fn parts_swept(parent: &Path, leaf: &str) {
    let prefix = format!("{leaf}.part-");
    let Ok(entries) = std::fs::read_dir(parent) else {
        return;
    };
    for entry in entries.filter_map(std::result::Result::ok) {
        if entry.file_name().to_string_lossy().starts_with(&prefix) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

fn copies_swept(scratch: &Path) {
    let ours = format!("{}-", std::process::id());
    let Ok(entries) = std::fs::read_dir(scratch) else {
        return;
    };
    for entry in entries.filter_map(std::result::Result::ok) {
        let mine = entry.file_name().to_string_lossy().starts_with(&ours);
        if !mine && settled_long_ago(&entry.path()) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

fn settled_long_ago(at: &Path) -> bool {
    written(at)
        .and_then(|when| when.elapsed().ok())
        .is_some_and(|since| since >= LEFT_BEHIND)
}

fn landed(part: &Path, new: &Path) -> std::io::Result<()> {
    let mut last = None;
    for _ in 0..RETRIES {
        if new.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "taken",
            ));
        }
        match std::fs::rename(part, new) {
            Ok(()) => return Ok(()),
            Err(why) => last = Some(why),
        }
        std::thread::sleep(POLL);
    }
    Err(last.unwrap_or_else(|| std::io::Error::other("the rename never ran")))
}

struct Copied {
    dir: PathBuf,
    at: PathBuf,
    db: Option<Connection>,
}

impl Copied {
    fn of(source: &Source, scratch: &Path) -> Result<Self> {
        let dir = scratch.join(format!(
            "{}-{}",
            std::process::id(),
            TURN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).map_err(Error::Io)?;
        crate::store::restrict(&dir, 0o700)?;
        let at = dir.join(HISTORY);
        let made = Self::filled(source, &at).and_then(|()| Ok(Connection::open(&at)?));
        match made {
            Ok(db) => Ok(Self {
                dir,
                at,
                db: Some(db),
            }),
            Err(why) => {
                let _ = std::fs::remove_dir_all(&dir);
                Err(why)
            }
        }
    }

    fn filled(source: &Source, at: &Path) -> Result<()> {
        std::fs::copy(source.db.join(HISTORY), at).map_err(Error::Io)?;
        let wal = format!("{HISTORY}-wal");
        let db_written = written(&source.db.join(HISTORY));
        if let Some(found) = source
            .wal
            .iter()
            .map(|dir| (dir == &source.db, dir.join(&wal)))
            .filter(|(own, one)| one.is_file() && (*own || written(one) >= db_written))
            .map(|(_, one)| one)
            .next()
        {
            std::fs::copy(found, at.with_file_name(&wal)).map_err(Error::Io)?;
        }
        Ok(())
    }

    fn read(&self) -> Result<&Connection> {
        self.db
            .as_ref()
            .ok_or_else(|| Error::Io(std::io::Error::other("the copy was closed")))
    }

    fn newest(&self) -> Result<Option<i64>> {
        Ok(self
            .read()?
            .query_row("SELECT MAX(created_at) FROM items", [], |row| row.get(0))?)
    }
}

impl Drop for Copied {
    fn drop(&mut self) {
        drop(self.db.take());
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

static TURN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[cfg(test)]
#[path = "homing_test.rs"]
mod tests;
