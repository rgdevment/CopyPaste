use crate::{Blobs, Error, Result, Store};
use age::secrecy::ExposeSecret;
pub use age::secrecy::SecretString;
use age::secrecy::zeroize::Zeroizing;
use rusqlite::Connection;
use std::path::{Path, PathBuf};

pub const FORMAT: u32 = 1;
pub const EXTENSION: &str = "cpbackup";
pub const SEALED: &[u8] = b"age-encryption.org/v1\n";
pub const SHORTEST_PASSWORD: usize = 12;
const LEAST_WORK: u8 = 18;
const MOST_WORK: u8 = 20;
const PROBE_WORK: u8 = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Made {
    pub items: i64,
    pub blobs: i64,
    pub missing: i64,
    pub bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Brought {
    pub added: i64,
    pub already: i64,
    pub refused: i64,
    pub blobs: i64,
    pub from_elsewhere: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taken {
    pub format: u32,
    pub schema: u32,
    pub items: i64,
    pub written_at: i64,
    pub bytes: u64,
    pub platform: Option<String>,
}

pub fn write(store: &Store, to: &Path, at: i64) -> Result<Made> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(Error::Io)?;
    }
    if lives_at(store.raw()).is_some_and(|live| same_file(&live, to)) {
        return Err(Error::OntoItself);
    }
    let landing = sidecar(to, ".part");
    for path in alongside(&landing) {
        remove(&path)?;
    }
    let made = Crib::within(&beside_the_history(store), Secrecy::AsGiven)
        .and_then(|crib| written_at(store, &crib, &landing, at));
    if made.is_err() {
        for path in alongside(&landing) {
            let _ = remove(&path);
        }
        return made;
    }
    std::fs::rename(&landing, to).map_err(Error::Io)?;
    crate::store::restrict(to, 0o600)?;
    made.map(|made| Made {
        bytes: weighed(to),
        ..made
    })
}

pub fn write_sealed(store: &Store, to: &Path, at: i64, password: &SecretString) -> Result<Made> {
    long_enough(password)?;
    sealed_at(store, to, at, password, work_here())
}

pub fn password(said: String) -> SecretString {
    let said = Zeroizing::new(said);
    SecretString::from(said.as_str().to_owned())
}

fn long_enough(password: &SecretString) -> Result<()> {
    if password.expose_secret().chars().count() < SHORTEST_PASSWORD {
        return Err(Error::ShortPassword {
            shortest: SHORTEST_PASSWORD,
        });
    }
    Ok(())
}

fn sealed_at(store: &Store, to: &Path, at: i64, password: &SecretString, work: u8) -> Result<Made> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(Error::Io)?;
    }
    if lives_at(store.raw()).is_some_and(|live| same_file(&live, to)) {
        return Err(Error::OntoItself);
    }
    let crib = Crib::within(&beside_the_history(store), Secrecy::Sealed)?;
    let plain = crib.dir.join("history.db");
    let made = written_at(store, &crib, &plain, at)?;
    let landing = sidecar(to, ".part");
    remove(&landing)?;
    let sealed = sealed_into(&plain, &landing, password, work);
    drop(crib);
    if let Err(why) = sealed {
        let _ = remove(&landing);
        return Err(why);
    }
    if let Err(why) = std::fs::rename(&landing, to) {
        let _ = remove(&landing);
        return Err(Error::Io(why));
    }
    crate::store::restrict(to, 0o600)?;
    Ok(Made {
        bytes: weighed(to),
        ..made
    })
}

fn work_here() -> u8 {
    let probe = SecretString::from("probe".to_owned());
    let started = std::time::Instant::now();
    let mut sink = std::io::sink();
    let _ = sealed_stream(&mut std::io::empty(), &mut sink, &probe, PROBE_WORK);
    let mut took = started.elapsed();
    let mut work = PROBE_WORK;
    while took < std::time::Duration::from_secs(1) && work < MOST_WORK {
        work += 1;
        took *= 2;
    }
    work.max(LEAST_WORK)
}

fn sealed_into(plain: &Path, to: &Path, password: &SecretString, work: u8) -> Result<()> {
    let mut source = std::fs::File::open(plain).map_err(Error::Io)?;
    let mut sink = private_file(to)?;
    sealed_stream(&mut source, &mut sink, password, work)?;
    sink.sync_all().map_err(Error::Io)?;
    Ok(())
}

fn sealed_stream(
    source: &mut dyn std::io::Read,
    sink: &mut dyn std::io::Write,
    password: &SecretString,
    work: u8,
) -> Result<()> {
    let mut recipient = age::scrypt::Recipient::new(password.clone());
    recipient.set_work_factor(work);
    let encryptor =
        age::Encryptor::with_recipients(std::iter::once(&recipient as &dyn age::Recipient))
            .map_err(|why| Error::Io(std::io::Error::other(why.to_string())))?;
    let mut writer = encryptor.wrap_output(sink).map_err(Error::Io)?;
    std::io::copy(source, &mut writer).map_err(Error::Io)?;
    writer.finish().map_err(Error::Io)?;
    Ok(())
}

pub fn is_sealed(from: &Path) -> Result<bool> {
    use std::io::Read;
    let mut head = Vec::with_capacity(SEALED.len());
    std::fs::File::open(from)
        .map_err(Error::Io)?
        .take(SEALED.len() as u64)
        .read_to_end(&mut head)
        .map_err(Error::Io)?;
    Ok(head == SEALED)
}

fn unsealed_into(from: &Path, to: &Path, password: &SecretString) -> Result<()> {
    let source = std::io::BufReader::new(std::fs::File::open(from).map_err(Error::Io)?);
    let decryptor = age::Decryptor::new(source).map_err(refused)?;
    let mut identity = age::scrypt::Identity::new(password.clone());
    identity.set_max_work_factor(MOST_WORK);
    let mut reader = decryptor
        .decrypt(std::iter::once(&identity as &dyn age::Identity))
        .map_err(refused)?;
    let mut sink = private_file(to)?;
    std::io::copy(&mut reader, &mut sink).map_err(|why| match why.kind() {
        std::io::ErrorKind::InvalidData | std::io::ErrorKind::UnexpectedEof => Error::Damaged,
        _ => Error::Io(why),
    })?;
    sink.sync_all().map_err(Error::Io)?;
    Ok(())
}

fn refused(why: age::DecryptError) -> Error {
    match why {
        age::DecryptError::DecryptionFailed
        | age::DecryptError::KeyDecryptionFailed
        | age::DecryptError::NoMatchingKeys => Error::WrongPassword,
        age::DecryptError::ExcessiveWork { required, .. } => Error::TooMuchWork {
            required,
            most: MOST_WORK,
        },
        age::DecryptError::Io(why) if why.kind() != std::io::ErrorKind::UnexpectedEof => {
            Error::Io(why)
        }
        _ => Error::Damaged,
    }
}

fn private_file(path: &Path) -> Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path).map_err(Error::Io)
}

fn beside_the_history(store: &Store) -> PathBuf {
    lives_at(store.raw())
        .and_then(|live| live.parent().map(Path::to_path_buf))
        .unwrap_or_else(std::env::temp_dir)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Secrecy {
    Sealed,
    AsGiven,
}

struct Crib {
    dir: PathBuf,
    secrecy: Secrecy,
    in_use: Option<std::fs::File>,
}

const CRIB: &str = "cp-backup-";
const IN_USE: &str = "in-use";
const NEVER_A_DATE: usize = 5;

impl Crib {
    fn within(base: &Path, secrecy: Secrecy) -> Result<Self> {
        sweep_left_behind(base);
        let dir = base.join(format!(
            "{CRIB}{}-{}-{:x}",
            std::process::id(),
            TURN.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |since| since.subsec_nanos())
        ));
        std::fs::create_dir_all(&dir).map_err(Error::Io)?;
        let mut crib = Self {
            dir,
            secrecy,
            in_use: None,
        };
        crate::store::restrict(&crib.dir, 0o700)?;
        let in_use = private_file(&crib.dir.join(IN_USE))?;
        if let Err(std::fs::TryLockError::WouldBlock) = in_use.try_lock() {
            return Err(Error::Io(std::io::ErrorKind::ResourceBusy.into()));
        }
        crib.in_use = Some(in_use);
        Ok(crib)
    }
}

impl Drop for Crib {
    fn drop(&mut self) {
        drop(self.in_use.take());
        for attempt in 0..5_u64 {
            if cleared(&self.dir, self.secrecy) || !self.dir.exists() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(40 * (attempt + 1)));
        }
    }
}

fn cleared(dir: &Path, secrecy: Secrecy) -> bool {
    let mark = dir.join(IN_USE);
    for path in crate::blobs::files_under(dir) {
        if path != mark {
            let _ = match secrecy {
                Secrecy::Sealed => crate::blobs::remove_at(&path),
                Secrecy::AsGiven => std::fs::remove_file(&path).map_err(Error::Io),
            };
        }
    }
    crate::blobs::files_under(dir)
        .iter()
        .all(|left| *left == mark)
        && std::fs::remove_dir_all(dir).is_ok()
}

fn was_abandoned(dir: &Path) -> bool {
    std::fs::File::open(dir.join(IN_USE))
        .is_ok_and(|held| !matches!(held.try_lock(), Err(std::fs::TryLockError::WouldBlock)))
}

fn left_by_an_older_version(dir: &Path) -> bool {
    named_by_us(dir)
        && dir.join("history.db").is_file()
        && std::fs::read_dir(dir).is_ok_and(|held| {
            held.flatten().all(|one| {
                let name = one.file_name();
                name == "blobs" || name.to_string_lossy().starts_with("history.db")
            })
        })
}

fn named_by_us(dir: &Path) -> bool {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let parts: Vec<&str> = name
        .strip_prefix(CRIB)
        .map_or_else(Vec::new, |rest| rest.split('-').collect());
    let [pid, turn, nanos] = parts[..] else {
        return false;
    };
    pid.parse::<u32>().is_ok()
        && turn.parse::<u64>().is_ok()
        && nanos.len() >= NEVER_A_DATE
        && u32::from_str_radix(nanos, 16).is_ok()
}

fn sweep_left_behind(base: &Path) {
    let ours = format!("{CRIB}{}-", std::process::id());
    let_go_in(base, |name| !name.starts_with(&ours));
}

pub fn sweep_unfinished(beside: &Path) -> usize {
    let_go_in(beside, |_| true)
}

fn let_go_in(base: &Path, may_go: impl Fn(&str) -> bool) -> usize {
    if base == std::env::temp_dir() {
        return 0;
    }
    let Ok(found) = std::fs::read_dir(base) else {
        return 0;
    };
    let mut gone = 0;
    for entry in found.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let at = entry.path();
        let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        if name.starts_with(CRIB)
            && may_go(&name)
            && is_folder
            && (was_abandoned(&at) || left_by_an_older_version(&at))
            && cleared(&at, Secrecy::Sealed)
        {
            gone += 1;
        }
    }
    gone
}

fn alongside(path: &Path) -> [PathBuf; 4] {
    [
        path.to_path_buf(),
        sidecar(path, "-wal"),
        sidecar(path, "-shm"),
        sidecar(path, "-journal"),
    ]
}

fn written_at(store: &Store, crib: &Crib, to: &Path, at: i64) -> Result<Made> {
    let whole = crib.dir.join("whole.db");
    store
        .raw()
        .execute("VACUUM INTO ?1", [&whole.to_string_lossy()])?;
    crate::store::restrict(&whole, 0o600)?;

    let copy = Connection::open(&whole)?;
    copy.execute_batch(
        "PRAGMA temp_store = MEMORY;
         PRAGMA journal_mode = MEMORY;
         PRAGMA secure_delete = ON;
         CREATE TABLE backup_blobs (digest TEXT PRIMARY KEY, bytes BLOB NOT NULL);
         CREATE TABLE backup_note (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
    )?;
    leave_private_out(&copy)?;
    leave_emptied_out(&copy)?;

    let blobs = store.blobs();
    let mut kept = 0;
    let mut missing = 0;
    if let Some(blobs) = blobs {
        let digests = wanted(&copy)?;
        let mut insert =
            copy.prepare("INSERT OR IGNORE INTO backup_blobs (digest, bytes) VALUES (?1, ?2)")?;
        for digest in digests {
            let Some(bytes) = blobs.get(&digest)? else {
                missing += 1;
                continue;
            };
            insert.execute(rusqlite::params![digest, bytes])?;
            kept += 1;
        }
    }

    let items: i64 = copy.query_row("SELECT COUNT(*) FROM items", [], |row| row.get(0))?;
    for (key, value) in [
        ("format", FORMAT.to_string()),
        ("schema", crate::SCHEMA_VERSION.to_string()),
        ("written_at", at.to_string()),
        ("items", items.to_string()),
        ("platform", WHERE_IT_WAS_MADE.to_owned()),
    ] {
        copy.execute(
            "INSERT OR REPLACE INTO backup_note (key, value) VALUES (?1, ?2)",
            rusqlite::params![key, value],
        )?;
    }
    copy.execute("VACUUM INTO ?1", [&to.to_string_lossy()])?;
    crate::store::restrict(to, 0o600)?;

    Ok(Made {
        items,
        blobs: kept,
        missing,
        bytes: weighed(to),
    })
}

fn leave_private_out(copy: &Connection) -> Result<()> {
    let private = "SELECT item_id FROM item_meta WHERE key = ?1";
    for table in ["item_formats", "pending_work"] {
        copy.execute(
            &format!("DELETE FROM {table} WHERE item_id IN ({private})"),
            [crate::PRIVATE],
        )?;
    }
    copy.execute(
        &format!("DELETE FROM items WHERE id IN ({private})"),
        [crate::PRIVATE],
    )?;
    copy.execute(
        "DELETE FROM item_meta WHERE item_id NOT IN (SELECT id FROM items)",
        [],
    )?;
    Ok(())
}

fn leave_emptied_out(copy: &Connection) -> Result<()> {
    for table in ["item_formats", "item_meta", "pending_work"] {
        copy.execute(
            &format!(
                "DELETE FROM {table}
                 WHERE item_id IN (SELECT id FROM items WHERE deleted_at IS NOT NULL)"
            ),
            [],
        )?;
    }
    copy.execute("DELETE FROM items WHERE deleted_at IS NOT NULL", [])?;
    Ok(())
}

#[cfg(target_os = "windows")]
pub const WHERE_IT_WAS_MADE: &str = "windows";
#[cfg(target_os = "macos")]
pub const WHERE_IT_WAS_MADE: &str = "macos";
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub const WHERE_IT_WAS_MADE: &str = "elsewhere";

pub fn read(from: &Path) -> Result<Taken> {
    if is_sealed(from)? {
        return Err(Error::Sealed);
    }
    taken_from(from, weighed(from))
}

fn taken_from(db: &Path, bytes: u64) -> Result<Taken> {
    let copy = Connection::open_with_flags(db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let format = u32::try_from(noted(&copy, "format")?.ok_or(Error::NotABackup)?)
        .map_err(|_| Error::NotABackup)?;
    if format > FORMAT {
        return Err(Error::BackupFromTheFuture {
            found: format,
            supported: FORMAT,
        });
    }
    Ok(Taken {
        format,
        schema: u32::try_from(noted(&copy, "schema")?.unwrap_or(0)).unwrap_or(0),
        items: noted(&copy, "items")?.unwrap_or(0),
        written_at: noted(&copy, "written_at")?.unwrap_or(0),
        bytes,
        platform: said(&copy, "platform")?,
    })
}

pub fn bring(from: &Path, into: &Store, at: i64, say: &dyn Fn(&str)) -> Result<Brought> {
    bring_with(from, None, into, at, say)
}

pub fn bring_with(
    from: &Path,
    password: Option<&SecretString>,
    into: &Store,
    at: i64,
    say: &dyn Fn(&str),
) -> Result<Brought> {
    let opened = Opened::of(from, password, &beside_the_history(into))?;
    let taken = &opened.taken;
    if taken.schema > crate::SCHEMA_VERSION {
        return Err(Error::FromTheFuture {
            found: taken.schema,
            supported: crate::SCHEMA_VERSION,
        });
    }
    let source = Store::open(&opened.db)?;
    let mut brought = Brought {
        added: 0,
        already: 0,
        refused: 0,
        blobs: opened.blobs,
        from_elsewhere: taken
            .platform
            .as_deref()
            .is_some_and(|made| made != WHERE_IT_WAS_MADE),
    };
    brought_in(&source, into, None, at, say, &mut brought)?;
    Ok(brought)
}

pub fn merge(
    source: &Store,
    into: &Store,
    since: Option<i64>,
    at: i64,
    say: &dyn Fn(&str),
) -> Result<Brought> {
    let mut brought = Brought {
        added: 0,
        already: 0,
        refused: 0,
        blobs: 0,
        from_elsewhere: false,
    };
    brought_in(source, into, since, at, say, &mut brought)?;
    Ok(brought)
}

fn brought_in(
    source: &Store,
    into: &Store,
    since: Option<i64>,
    at: i64,
    say: &dyn Fn(&str),
    brought: &mut Brought,
) -> Result<()> {
    let mut after = None;
    loop {
        let page = source.list(&everything(), Store::PAGE, after)?;
        if page.rows.is_empty() {
            break;
        }
        for row in &page.rows {
            if since.is_some_and(|since| row.created_at <= since) {
                continue;
            }
            match carry(source, into, row, at) {
                Ok(true) => brought.added += 1,
                Ok(false) => brought.already += 1,
                Err(why) => {
                    say(&format!(
                        "what was copied on {} could not be brought over: {why}",
                        row.created_at
                    ));
                    brought.refused += 1;
                }
            }
        }
        after = page.next;
        if after.is_none() {
            break;
        }
    }
    Ok(())
}

fn carry(source: &Store, into: &Store, row: &crate::Listed, at: i64) -> Result<bool> {
    let Some(item) = source.item(row.id)? else {
        return Ok(false);
    };
    if let Some(found) = into.find_kept(&item)? {
        if found.private {
            into.make_regular(found.id)?;
        }
        return Ok(false);
    }
    if !item.is_comparable() && taken(into, &named(source, row.id, at)) {
        return Ok(false);
    }
    let meta = source.all_meta(row.id)?;
    let nothing: &[&str] = &[];
    let more = crate::More {
        came_at: None,
        modified_at: Some(row.modified_at),
        touched_at: Some(at),
        used_at: row.last_used_at,
        app: row.app.as_deref(),
        label: row.label.as_deref(),
        color: row.color,
        pinned: row.pinned,
        pastes: row.paste_count,
        broken: row.broken_since,
        meta: &meta,
        jobs: row
            .kind
            .map_or(nothing, |kind| crate::legacy::jobs_for(kind, true)),
    };
    let id = into.insert_full(
        &free_name(source, into, row.id, at),
        &item,
        &row.preview,
        row.created_at,
        &more,
    )?;
    if !row.group.is_empty() {
        into.set_group(id, &row.group)?;
    }
    if let Some(count) = row.files {
        into.set_files(id, count)?;
    }
    if let Some(text) = source.ocr_text(row.id)? {
        into.set_ocr_text(id, &text, at)?;
    }
    Ok(true)
}

fn free_name(source: &Store, into: &Store, id: i64, at: i64) -> String {
    let said = named(source, id, at);
    if !taken(into, &said) {
        return said;
    }
    let mut turn = 1;
    loop {
        let again = format!("{said}-{turn}");
        if !taken(into, &again) {
            return again;
        }
        turn += 1;
    }
}

fn taken(into: &Store, uuid: &str) -> bool {
    into.raw()
        .query_row("SELECT 1 FROM items WHERE uuid = ?1", [uuid], |_| Ok(()))
        .is_ok()
}

fn named(source: &Store, id: i64, at: i64) -> String {
    source
        .raw()
        .query_row("SELECT uuid FROM items WHERE id = ?1", [id], |row| {
            row.get::<_, String>(0)
        })
        .unwrap_or_else(|_| format!("{at:x}-{id:08x}"))
}

struct Opened {
    db: PathBuf,
    blobs: i64,
    taken: Taken,
    crib: Crib,
}

impl Opened {
    fn of(from: &Path, password: Option<&SecretString>, base: &Path) -> Result<Self> {
        let sealed = is_sealed(from)?;
        let secrecy = if sealed {
            Secrecy::Sealed
        } else {
            Secrecy::AsGiven
        };
        let crib = Crib::within(base, secrecy)?;
        let db = crib.dir.join("history.db");
        let taken = if sealed {
            unsealed_into(from, &db, password.ok_or(Error::Sealed)?)?;
            taken_from(&db, weighed(from))?
        } else {
            let taken = taken_from(from, weighed(from))?;
            std::fs::copy(from, &db).map_err(Error::Io)?;
            taken
        };
        let mut opened = Self {
            db,
            blobs: 0,
            taken,
            crib,
        };
        let blobs = Blobs::at(&opened.crib.dir.join("blobs"))?;
        let coming = Connection::open(&opened.db)?;
        coming.execute_batch("PRAGMA temp_store = MEMORY;")?;
        let mut kept = 0;
        {
            let mut stmt = coming.prepare("SELECT digest, bytes FROM backup_blobs")?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let digest: String = row.get(0)?;
                let bytes: Vec<u8> = row.get(1)?;
                if blobs.put(&bytes)? == digest {
                    kept += 1;
                }
            }
        }
        coming.execute_batch(
            "DROP TABLE IF EXISTS backup_blobs;
             DROP TABLE IF EXISTS backup_note;",
        )?;
        drop(coming);
        opened.blobs = kept;
        Ok(opened)
    }
}

static TURN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn everything() -> crate::Filter {
    crate::Filter {
        broken: crate::Broken::Shown,
        ..Default::default()
    }
}

fn lives_at(db: &Connection) -> Option<std::path::PathBuf> {
    db.query_row(
        "SELECT file FROM pragma_database_list WHERE name = 'main'",
        [],
        |row| row.get::<_, String>(0),
    )
    .ok()
    .filter(|said| !said.is_empty())
    .map(std::path::PathBuf::from)
}

fn same_file(one: &Path, other: &Path) -> bool {
    let settled = |path: &Path| {
        path.canonicalize().unwrap_or_else(|_| {
            path.parent()
                .and_then(|parent| parent.canonicalize().ok())
                .map_or_else(
                    || path.to_path_buf(),
                    |parent| match path.file_name() {
                        Some(name) => parent.join(name),
                        None => parent,
                    },
                )
        })
    };
    settled(one) == settled(other)
}

fn wanted(db: &Connection) -> Result<Vec<String>> {
    let mut stmt =
        db.prepare("SELECT DISTINCT digest FROM item_formats WHERE digest IS NOT NULL")?;
    let found = stmt
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(found)
}

fn noted(db: &Connection, key: &str) -> Result<Option<i64>> {
    Ok(said(db, key)?.and_then(|said| said.parse().ok()))
}

fn said(db: &Connection, key: &str) -> Result<Option<String>> {
    let found: Option<String> = db
        .query_row(
            "SELECT value FROM backup_note WHERE key = ?1",
            [key],
            |row| row.get(0),
        )
        .or_else(|why| match why {
            rusqlite::Error::QueryReturnedNoRows => Ok(None),
            rusqlite::Error::SqliteFailure(_, Some(ref said)) if said.contains("no such table") => {
                Ok(None)
            }
            other => Err(other),
        })?;
    Ok(found)
}

fn sidecar(path: &Path, tail: &str) -> std::path::PathBuf {
    let mut said = path.as_os_str().to_os_string();
    said.push(tail);
    std::path::PathBuf::from(said)
}

fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(why) => Err(Error::Io(why)),
    }
}

fn weighed(path: &Path) -> u64 {
    std::fs::metadata(path).map_or(0, |it| it.len())
}

#[cfg(test)]
#[path = "backup_test.rs"]
mod tests;
