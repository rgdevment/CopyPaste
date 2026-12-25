use crate::dressing::Copied;
use crate::here;
use crate::note::note;
use crate::reader::{GIVES_UP_AFTER, Landed, Reader};
use crate::rounds::{A_MINUTE_MS, Since, looks_every};
use cp_core::capture::{Captured, Late, Unreadable};
use cp_core::formats::Refusal;
use cp_core::item::{Item, Payload};
use cp_core::keeping::AN_HOUR_MS;
use cp_core::kind::Kind;
use cp_core::resting::Rest;
use cp_core::trouble::Trouble;
use cp_store::Store;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::Instant;

pub struct Engine {
    watching: here::Watching,
    rest: Arc<Rest>,
    asked: Arc<Asked>,
    errands: std::sync::Mutex<Option<std::thread::JoinHandle<()>>>,
    lingering: std::sync::Mutex<Option<std::thread::JoinHandle<()>>>,
    shots: Option<crate::shots::Shots>,
}

type Told = Arc<dyn Fn(i64, Option<Copied>, Instant) + Send + Sync>;

type Asked = std::sync::Mutex<Option<Box<dyn FnOnce(usize) + Send>>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kept {
    pub id: i64,
    pub new: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Watch {
    id: i64,
    at: i64,
}

impl Engine {
    pub fn start(
        db: &Path,
        fresh: impl Fn(i64, Option<Copied>, Instant) + Send + Sync + 'static,
        changed: impl Fn(i64) + Send + 'static,
    ) -> Result<Self, cp_store::Error> {
        let store = patient(Store::open(db)?);
        let rest = Arc::new(Rest::new());
        let waking = rest.clone();
        let fresh: Told = Arc::new(fresh);
        let (watches, lingering) = match here::LINGERS {
            true => lingering(db, rest.clone(), fresh.clone()),
            false => (None, None),
        };
        let shots = match here::WATCHES_SCREENSHOTS {
            true => screenshots(db, rest.clone(), fresh.clone()),
            false => None,
        };
        let mut notice = Notice::default();
        let mut ruler = crate::ruled::Ruler::default();
        let watching = here::watch_start(move || {
            let heard = Instant::now();
            if let Some((kept, copied)) = kept(&store, &mut notice) {
                if let Some(config) = settings() {
                    ruler.tag(&store, kept.id, config.tag_rules, crate::app::now_ms());
                }
                waking.wake();
                fresh(kept.id, copied, heard);
                if let (true, Some(watches), Some(at)) = (kept.new, &watches, here::kept_at()) {
                    let _ = watches.send(Watch { id: kept.id, at });
                }
            }
        });
        let asked = Arc::new(Asked::default());
        let errands = errands(db, rest.clone(), asked.clone(), Box::new(changed));
        Ok(Self {
            watching,
            rest,
            asked,
            errands: std::sync::Mutex::new(errands),
            lingering: std::sync::Mutex::new(lingering),
            shots,
        })
    }

    pub fn close(&self) {
        self.rest.close();
        if let Some(shots) = &self.shots {
            shots.close();
        }
        if !self.watching.close() {
            note("the clipboard watcher would not stop and was left behind");
        }
        let Ok(mut held) = self.errands.lock() else {
            note("the errands thread could not be reached to stop it");
            return;
        };
        if let Some(thread) = held.take()
            && !cp_core::closing::join_soon(thread)
        {
            note("the errands thread would not stop and was left behind");
        }
        drop(held);
        let Ok(mut held) = self.lingering.lock() else {
            note("the thread that waits for late markers could not be reached to stop it");
            return;
        };
        if let Some(thread) = held.take()
            && !cp_core::closing::join_soon(thread)
        {
            note("the thread that waits for late markers would not stop and was left behind");
        }
    }

    pub fn wake(&self) {
        self.rest.wake();
    }

    pub fn sweep_now(&self, done: impl FnOnce(usize) + Send + 'static) {
        ask_to_sweep(&self.asked, &self.rest, done);
    }

    pub fn writing(&self) -> bool {
        self.watching.writing()
    }

    pub fn caught_up(&self) {
        if !self
            .watching
            .caught_up_within(cp_core::watching::CAUGHT_UP_WITHIN)
        {
            note("the newest copy was still being kept, so the one before it may be taken");
        }
    }

    pub fn ours(&self) -> bool {
        self.watching.ours()
    }

    pub fn abandoned(&self) -> bool {
        self.watching.abandoned()
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.close();
    }
}

const SIDE: u32 = cp_core::thumbnail::MAX_SIDE;
const WAVE_WIDE: u32 = 384;
const WAVE_HIGH: u32 = 64;
const RECHECK: std::time::Duration = std::time::Duration::from_secs(5);
const LATER: i64 = 60_000;
const SWEEPS_EVERY: i64 = AN_HOUR_MS;
const REHASH_AT_A_TIME: usize = 16;

const WAITS_TO_KEEP: std::time::Duration = std::time::Duration::from_secs(15);

type Changed = Box<dyn Fn(i64) + Send>;

// a copy is not asked for twice, and a slow disk can hold the history for more than five seconds
fn patient(store: Store) -> Store {
    if let Err(why) = store.raw().busy_timeout(WAITS_TO_KEEP) {
        note(&format!("a copy will not wait as long as it should: {why}"));
    }
    store
}

fn screenshots(db: &Path, waking: Arc<Rest>, fresh: Told) -> Option<crate::shots::Shots> {
    let store = match Store::join(db) {
        Ok(store) => patient(store),
        Err(why) => {
            note(&format!("nobody watches for screenshots: {why}"));
            return None;
        }
    };
    crate::shots::start(move |item| {
        let heard = Instant::now();
        if let Some(kept) = keep(&store, &item, crate::app::now_ms(), None, None) {
            waking.wake();
            fresh(kept.id, None, heard);
        }
    })
}

fn errands(
    db: &Path,
    rest: Arc<Rest>,
    asked: Arc<Asked>,
    changed: Changed,
) -> Option<std::thread::JoinHandle<()>> {
    let store = match Store::join(db) {
        Ok(store) => store,
        Err(why) => {
            note(&format!("nobody enriches what was copied: {why}"));
            return None;
        }
    };
    let Some(thumbs) = here::thumbs_dir() else {
        note("there is nowhere to leave the thumbnails");
        return None;
    };
    let spawned = std::thread::Builder::new()
        .name(crate::note::ERRANDS.to_owned())
        .spawn(move || {
            // before any file goes, or the first copy made meanwhile pays for it
            let _ = store.start_the_log();
            forget_private(&store);
            // what went just now left the log empty again
            let _ = store.start_the_log();
            catch_up(&store);
            serve(&store, &thumbs, &rest, &asked, RECHECK, &changed);
        });
    if let Err(why) = &spawned {
        note(&format!("nobody enriches what was copied: {why}"));
    }
    spawned.ok()
}

fn ask_to_sweep(asked: &Asked, rest: &Rest, done: impl FnOnce(usize) + Send + 'static) {
    *asked
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Box::new(done));
    rest.wake();
}

fn serve(
    store: &Store,
    thumbs: &Path,
    rest: &Rest,
    asked: &Asked,
    recheck: std::time::Duration,
    changed: &dyn Fn(i64),
) -> usize {
    let mut looked_past = Since::default();
    let mut tidying = Tidying::default();
    let mut rounds = 0;
    let mut side = SIDE;
    let mut queued_for = None;
    let mut looked = Instant::now() - recheck;
    let mut reader = Reader::new(here::text_in, GIVES_UP_AFTER);
    while !rest.closed() {
        rounds += 1;
        if looked.elapsed() >= recheck {
            side = thumb_side();
            queued_for = sized_as(store, queued_for, side);
            looked = Instant::now();
        }
        let done = asked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        let now = crate::app::now_ms();
        if done.is_some() || looked_past.past(A_MINUTE_MS, now) {
            looked_past.mark(now);
            let private = forget_private(store);
            let gone = here::data_dir().map_or(0, |dir| {
                with_their_private_copies(store, &crate::copies::root(), || {
                    tidying.turn(store, &cp_config::at(&dir), thumbs, now, done.is_some())
                })
            });
            if let Some(done) = done {
                done(private + gone);
            }
        }
        if !errand_sized(store, thumbs, changed, side, &mut reader) {
            rest.rest(recheck);
        }
    }
    rounds
}

const WAITS_FOR_A_WATCH: std::time::Duration = std::time::Duration::from_millis(250);

fn lingering(
    db: &Path,
    rest: Arc<Rest>,
    told: Told,
) -> (
    Option<mpsc::Sender<Watch>>,
    Option<std::thread::JoinHandle<()>>,
) {
    let store = match Store::open(db) {
        Ok(store) => store,
        Err(why) => {
            note(&format!(
                "nobody takes back a copy marked a moment late: {why}"
            ));
            return (None, None);
        }
    };
    let (watches, heard) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name(crate::note::LINGERING.to_owned())
        .spawn(move || {
            linger(&heard, &rest, |watch| {
                let late = here::marked_late_since(watch.at, || rest.closed());
                withdrawn_if_marked(&store, watch.id, late, crate::app::now_ms(), &*told)
            });
        });
    match spawned {
        Ok(thread) => (Some(watches), Some(thread)),
        Err(why) => {
            note(&format!(
                "nobody takes back a copy marked a moment late: {why}"
            ));
            (None, None)
        }
    }
}

fn linger(
    heard: &mpsc::Receiver<Watch>,
    rest: &Rest,
    mut watch: impl FnMut(Watch) -> bool,
) -> usize {
    let mut withdrawn = 0;
    while !rest.closed() {
        let mut newest = match heard.recv_timeout(WAITS_FOR_A_WATCH) {
            Ok(one) => one,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        while let Ok(newer) = heard.try_recv() {
            newest = newer;
        }
        if watch(newest) {
            withdrawn += 1;
        }
    }
    withdrawn
}

fn withdrawn_if_marked(
    store: &Store,
    id: i64,
    late: Late,
    at: i64,
    told: &dyn Fn(i64, Option<Copied>, Instant),
) -> bool {
    let Late::Marked(refusal) = late else {
        return false;
    };
    if let Err(why) = store.mark_deleted(id, at) {
        note(&format!(
            "{id} was marked as not to be kept a moment after it was stored, and could not be taken back out: {why}"
        ));
        leave_if_away();
        return false;
    }
    note(&format!(
        "{id} was taken back out: a moment after it was stored, the app it came from marked it with {}",
        refusal.marker()
    ));
    told(id, None, Instant::now());
    true
}

const CATCH_UP: usize = 500;

fn catch_up(store: &Store) {
    if here::ocr_available() {
        unread_again(store);
    }
    for (kinds, key, job) in [
        (&["image"][..], crate::media::WIDTH, "thumb"),
        (&["video", "audio"][..], crate::media::DURATION, "media"),
    ] {
        match store.missing_meta(kinds, key, CATCH_UP) {
            Ok(waiting) => {
                for id in waiting {
                    if let Err(why) = store.enqueue(id, job) {
                        note(&format!("{id} was left without {job} queued: {why}"));
                        break;
                    }
                }
            }
            Err(why) => note(&format!("what is unmeasured could not be looked at: {why}")),
        }
    }
}

fn unread_again(store: &Store) {
    match store.pending_ocr(OCR_ROUND, here::FILE_LISTS, CATCH_UP) {
        Ok(waiting) => {
            for id in waiting {
                if let Err(why) = store.enqueue(id, "ocr") {
                    note(&format!("{id} was left without ocr queued: {why}"));
                    break;
                }
            }
        }
        Err(why) => note(&format!(
            "what was never read could not be looked at: {why}"
        )),
    }
}

fn forget_private(store: &Store) -> usize {
    let gone = crate::private::forget(
        store,
        crate::app::now_ms(),
        crate::private::span_now(),
        here::still_open,
    );
    if gone > 0 {
        note(&format!(
            "{gone} copied in a private window went, their window closed or their time was up"
        ));
        crate::copies::drop_private(&crate::copies::root());
    }
    crate::copies::sweep(&crate::copies::root(), std::time::SystemTime::now());
    match store.let_go_of_the_young() {
        // one that is held is tried every minute, and the sweep of each hour tells it
        Ok(_) | Err(cp_store::Error::Io(_)) => {}
        Err(why) => note(&format!(
            "a file already deleted could not be let go: {why}"
        )),
    }
    gone
}

fn with_their_private_copies(store: &Store, root: &Path, tidied: impl FnOnce() -> usize) -> usize {
    let private = || {
        store.private_ones().unwrap_or_else(|why| {
            note(&format!("what is private could not be looked at: {why}"));
            Vec::new()
        })
    };
    let before = private();
    let gone = tidied();
    if before.is_empty() {
        return gone;
    }
    let after = private();
    if before.iter().any(|one| !after.contains(one)) {
        crate::copies::drop_private(root);
    }
    gone
}

fn rehashed_some(store: &Store) -> bool {
    let waiting = match store.take_pending(cp_store::REHASH, crate::app::now_ms(), REHASH_AT_A_TIME)
    {
        Ok(waiting) => waiting,
        Err(why) => {
            note(&format!(
                "what needs its identity again could not be looked at: {why}"
            ));
            return false;
        }
    };
    for id in &waiting {
        if let Err(why) = store.rehash(*id) {
            note(&format!("{id} kept its old identity: {why}"));
        }
        if !done(store, *id, cp_store::REHASH) {
            return false;
        }
    }
    !waiting.is_empty()
}

#[derive(Default)]
struct Tidying {
    swept: Since,
    expired: Since,
}

impl Tidying {
    fn turn(
        &mut self,
        store: &Store,
        kept_at: &Path,
        thumbs: &Path,
        now: i64,
        asked: bool,
    ) -> usize {
        if !asked && !self.swept.past(SWEEPS_EVERY, now) {
            return self.expire(store, kept_at, now);
        }
        let Some(gone) = sweep_as_kept(store, kept_at, thumbs, now) else {
            self.swept = Since::default();
            return 0;
        };
        self.swept.mark(now);
        self.expired.mark(now);
        gone
    }

    fn expire(&mut self, store: &Store, kept_at: &Path, now: i64) -> usize {
        let Ok(kept) = cp_config::read(kept_at) else {
            return 0;
        };
        let policy = policy_of(&kept);
        let every = looks_every(policy.shortest());
        if every >= SWEEPS_EVERY || !self.expired.past(every, now) {
            return 0;
        }
        match store.expire_past(&policy, now) {
            Ok(gone) => {
                self.expired.mark(now);
                if gone > 0 {
                    note(&format!("{gone} went by age"));
                }
                gone
            }
            Err(why) => {
                note(&format!("what is past its time could not be let go: {why}"));
                0
            }
        }
    }
}

fn sweep_as_kept(store: &Store, path: &Path, thumbs: &Path, now: i64) -> Option<usize> {
    if path.try_exists().is_ok_and(|there| !there) {
        return Some(0);
    }
    let kept = match cp_config::read(path) {
        Ok(kept) => kept,
        Err(why) => {
            note(&format!("what to keep could not be read: {why}"));
            return matches!(why, cp_config::Error::Malformed(_)).then_some(0);
        }
    };
    let policy = policy_of(&kept);
    let swept = match store.sweep(&policy, now) {
        Ok(swept) => swept,
        Err(why) => {
            note(&format!("room could not be made: {why}"));
            return None;
        }
    };
    if let Some(why) = swept.stuck {
        note(&format!(
            "a file already deleted could not be let go: {why}"
        ));
    }
    let drawings = match store.sweep_thumbs(thumbs) {
        Ok(gone) => gone,
        Err(why) => {
            note(&format!(
                "the thumbnails nobody shows could not be let go: {why}"
            ));
            0
        }
    };
    if swept.expired + swept.over_bytes + swept.orphans + drawings > 0 {
        note(&format!(
            "{} went by age, {} by room, {} blobs were left loose and {} thumbnails had no owner",
            swept.expired, swept.over_bytes, swept.orphans, drawings
        ));
    }
    Some(swept.expired + swept.over_bytes)
}

fn policy_of(kept: &cp_config::Config) -> cp_store::Policy {
    let booted_at = kept.goes_at_a_restart().then(here::booted_at).flatten();
    cp_store::Policy::keeping(None, kept.images_quota_mb)
        .lasting(kept.lasts())
        .ruled_by(kept.keep_rules(), booted_at)
}

fn thumb_side() -> u32 {
    here::data_dir()
        .and_then(|dir| cp_config::read(&cp_config::at(&dir)).ok())
        .map_or(SIDE, |kept| kept.thumb_quality.side())
}

fn sized_as(store: &Store, was: Option<u32>, side: u32) -> Option<u32> {
    if was != Some(side) {
        match store.queue_rethumbs(side, SIDE) {
            Ok(0) => {}
            Ok(queued) => note(&format!(
                "{queued} thumbnails will be drawn again at {side}"
            )),
            Err(why) => {
                note(&format!("the thumbnails could not be queued again: {why}"));
                return was;
            }
        }
    }
    Some(side)
}

#[cfg(test)]
fn errand(store: &Store, thumbs: &Path, changed: &dyn Fn(i64)) -> bool {
    let mut reader = Reader::new(|_| Ok(None), GIVES_UP_AFTER);
    errand_sized(store, thumbs, changed, SIDE, &mut reader)
}

fn errand_sized(
    store: &Store,
    thumbs: &Path,
    changed: &dyn Fn(i64),
    side: u32,
    reader: &mut Reader,
) -> bool {
    let at = crate::app::now_ms();
    let drawing = Drawing {
        thumbs,
        side,
        changed,
    };
    if let Some(id) = first_waiting(store, "thumb", at) {
        return thumbed(store, id, at, "thumb", &drawing);
    }
    if let Some(landed) = reader.landed(std::time::Duration::ZERO) {
        return read_landed(store, landed, at);
    }
    if reader.free()
        && let Some(id) = first_waiting(store, "ocr", at)
    {
        return read_out(store, id, at, reader);
    }
    if let Some(id) = first_waiting(store, "media", at) {
        return measured(store, id, at, changed);
    }
    if let Some(id) = first_waiting(store, "folder", at) {
        return walked(store, id, at, changed);
    }
    if let Some(id) = first_waiting(store, cp_store::RETHUMB, at) {
        return thumbed(store, id, at, cp_store::RETHUMB, &drawing);
    }
    grouped_some(store) || rehashed_some(store)
}

fn first_waiting(store: &Store, job: &str, at: i64) -> Option<i64> {
    match store.take_pending(job, at, 1) {
        Ok(waiting) => waiting.into_iter().next(),
        Err(why) => {
            note(&format!("the {job} queue could not be looked at: {why}"));
            None
        }
    }
}

struct Drawing<'a> {
    thumbs: &'a Path,
    side: u32,
    changed: &'a dyn Fn(i64),
}

fn drawn_at(store: &Store, id: i64) -> u32 {
    store
        .meta(id, cp_store::THUMB_SIDE)
        .ok()
        .flatten()
        .and_then(|said| said.parse().ok())
        .unwrap_or(SIDE)
}

fn stamped(store: &Store, id: i64, side: u32) {
    if let Err(why) = store.set_meta(id, cp_store::THUMB_SIDE, &side.to_string()) {
        note(&format!(
            "{id} has a thumbnail of a size nobody wrote down: {why}"
        ));
    }
}

fn thumbed(store: &Store, id: i64, at: i64, job: &str, drawing: &Drawing<'_>) -> bool {
    let Drawing {
        thumbs,
        side,
        changed,
    } = *drawing;
    if job == cp_store::RETHUMB && drawn_at(store, id) == side {
        return done(store, id, job);
    }
    let was = store.content_stamp(id).ok().flatten();
    let copied = copied_again(store, id);
    let item = store.item(id).ok().flatten();
    let version = item
        .as_ref()
        .and_then(image_file_of)
        .and_then(|path| asked_of(path, version_of));
    if job != cp_store::RETHUMB
        && let Some(version) = &version
        && already_drawn(store, id, version)
    {
        return done(store, id, job);
    }
    let picture = item.as_ref().and_then(picture_in);
    if let Some(sides) = picture.as_deref().and_then(cp_core::thumbnail::size_of) {
        measured_sides(store, id, sides.width, sides.height);
    }
    let png = item
        .as_ref()
        .and_then(|one| thumb_of(one, picture.as_deref(), side));
    let Some((png, (was, _))) = png.zip(was) else {
        if job != cp_store::RETHUMB && version.is_some() {
            undressed(store, id, at, changed);
        }
        return given_up(store, id, job, side, "the thumbnail could not be drawn", at);
    };
    if picture.is_none()
        && let Some(item) = item.as_ref().filter(|one| one.kind == Some(Kind::Image))
    {
        measured_file(store, id, item);
    }
    let Some(landed) = written(thumbs, id, &png) else {
        return given_up(
            store,
            id,
            job,
            side,
            "the thumbnail could not be stored",
            at,
        );
    };
    match store.land_thumb(id, was, (&landed, side), job, at) {
        Ok(true) => {
            changed(id);
            if let Some(version) = version {
                if let Err(why) = store.set_meta(id, DRAWN_FROM, &version) {
                    note(&format!("{id} may be drawn again when copied: {why}"));
                }
                // landing also took off the queue the job of a copy made meanwhile
                if copied_again(store, id) != copied
                    && let Err(why) = store.enqueue(id, "thumb")
                {
                    note(&format!("{id} may show what its file was before: {why}"));
                }
            }
            true
        }
        Ok(false) => left_behind(store, id, &landed),
        Err(why) => {
            note(&format!("{id} has a thumbnail nobody wrote down: {why}"));
            false
        }
    }
}

fn left_behind(store: &Store, id: i64, landed: &str) -> bool {
    if matches!(store.thumb_path(id), Ok(None)) {
        let _ = cp_store::blobs::remove_at(Path::new(landed));
    }
    true
}

fn given_up(store: &Store, id: i64, job: &str, side: u32, why: &str, at: i64) -> bool {
    if job != cp_store::RETHUMB {
        return give_up(store, id, job, why, at);
    }
    match store.work_failed(id, job, why, at + LATER) {
        Ok(true) => true,
        Ok(false) => {
            stamped(store, id, side);
            note(&format!("{id} keeps the thumbnail it had: {why}"));
            true
        }
        Err(trouble) => {
            note(&format!(
                "the {job} failure of {id} went unwritten: {trouble}"
            ));
            false
        }
    }
}

fn measured(store: &Store, id: i64, at: i64, changed: &dyn Fn(i64)) -> bool {
    let Some(path) = store
        .item(id)
        .ok()
        .flatten()
        .as_ref()
        .and_then(crate::media::first_path_of)
    else {
        return done(store, id, "media");
    };
    let said = here::media_of(std::path::Path::new(&path));
    if said.is_empty() {
        return give_up(store, id, "media", "the shell knows nothing about it", at);
    }
    let mut written = false;
    for (key, value) in said {
        match store.set_meta(id, key, &value) {
            Ok(()) => written = true,
            Err(why) => note(&format!("{id} has a {key} nobody wrote down: {why}")),
        }
    }
    if written {
        changed(id);
    }
    done(store, id, "media")
}

fn grouped_some(store: &Store) -> bool {
    let waiting = match store.ungrouped(crate::group::AT_A_TIME) {
        Ok(waiting) => waiting,
        Err(why) => {
            note(&format!("what has no group could not be looked at: {why}"));
            return false;
        }
    };
    if waiting.is_empty() {
        return false;
    }
    for (id, kind, preview) in &waiting {
        let key = crate::group::key_of(*kind, preview);
        let key = if key.is_empty() {
            crate::group::UNKNOWN
        } else {
            key.as_str()
        };
        if let Err(why) = store.set_group(*id, key) {
            note(&format!("{id} was left without a group: {why}"));
            return false;
        }
    }
    true
}

fn walked(store: &Store, id: i64, at: i64, changed: &dyn Fn(i64)) -> bool {
    let Some(path) = store
        .item(id)
        .ok()
        .flatten()
        .as_ref()
        .and_then(crate::media::first_path_of)
    else {
        return done(store, id, "folder");
    };
    let counting =
        cp_core::reading::begin(move || crate::folder::counted_in(std::path::Path::new(&path)));
    match counting.waited(crate::folder::PATIENCE) {
        cp_core::reading::Waited::Answered(Some(seen)) => {
            match store.set_meta(id, crate::folder::ENTRIES, &seen.to_string()) {
                Ok(()) => changed(id),
                Err(why) => note(&format!("{id} was counted and nobody wrote it down: {why}")),
            }
            done(store, id, "folder")
        }
        cp_core::reading::Waited::Answered(None) => {
            give_up(store, id, "folder", "the folder could not be read", at)
        }
        cp_core::reading::Waited::StillRunning => {
            give_up(store, id, "folder", "the folder did not answer in time", at)
        }
        cp_core::reading::Waited::Gone => give_up(
            store,
            id,
            "folder",
            "counting the folder did not survive",
            at,
        ),
    }
}

fn read_out(store: &Store, id: i64, at: i64, reader: &mut Reader) -> bool {
    if !here::ocr_available() {
        return done(store, id, "ocr");
    }
    let unreachable = |why| format!("it could not be read in order to read it: {why}");
    let was = match store.content_stamp(id) {
        Ok(Some((hash, _))) => hash,
        Ok(None) => return done(store, id, "ocr"),
        Err(why) => return give_up(store, id, "ocr", &unreachable(why), at),
    };
    let item = match store.item(id) {
        Ok(Some(item)) => item,
        Ok(None) => return done(store, id, "ocr"),
        Err(why) => return give_up(store, id, "ocr", &unreachable(why), at),
    };
    let Ok(image) = image_to_read(&item) else {
        return give_up(store, id, "ocr", "its file did not answer in time", at);
    };
    let Some(image) = image else {
        return read_through(store, id);
    };
    reader.begin(id, was, image.into_owned());
    match reader.landed(READS_FOR) {
        Some(landed) => read_landed(store, landed, at),
        None => true,
    }
}

fn read_landed(store: &Store, landed: Landed, at: i64) -> bool {
    let Landed { id, was, found } = landed;
    if let Ok(Some((hash, _))) = store.content_stamp(id)
        && hash != was
    {
        return true;
    }
    match found {
        Err(why) => return unread(store, id, why, at),
        Ok(Some(text)) => {
            if let Err(why) = store.set_ocr_text(id, &text, at) {
                note(&format!("{id} was read and nobody wrote it down: {why}"));
                return done(store, id, "ocr");
            }
        }
        Ok(None) => {}
    }
    read_through(store, id)
}

fn read_through(store: &Store, id: i64) -> bool {
    if let Err(why) = store.set_meta(id, cp_store::OCR_ROUND, OCR_ROUND) {
        note(&format!("{id} was read and may be read again: {why}"));
    }
    done(store, id, "ocr")
}

fn unread(store: &Store, id: i64, why: &str, at: i64) -> bool {
    match store.work_failed(id, "ocr", why, at + LATER) {
        Ok(true) => true,
        Ok(false) => {
            note(&format!("{id} stays unread until the next launch: {why}"));
            done(store, id, "ocr")
        }
        Err(trouble) => {
            note(&format!(
                "the ocr failure of {id} went unwritten: {trouble}"
            ));
            false
        }
    }
}

struct Unanswered;

const OCR_ROUND: &str = "2";
const READS_FOR: std::time::Duration = std::time::Duration::from_secs(2);
const READS_A_FILE_FOR: std::time::Duration = std::time::Duration::from_secs(5);

fn image_to_read(item: &Item) -> Result<Option<std::borrow::Cow<'_, [u8]>>, Unanswered> {
    let content = here::content_of(item, None);
    if let Some(image) = content.image {
        return Ok(Some(std::borrow::Cow::Borrowed(image)));
    }
    if item.kind != Some(Kind::Image) {
        return Ok(None);
    }
    let Some(path) = content.paths.into_iter().next() else {
        return Ok(None);
    };
    let reading = cp_core::reading::begin(move || image_file(Path::new(&path)));
    match reading.waited(READS_A_FILE_FOR) {
        cp_core::reading::Waited::Answered(bytes) => Ok(bytes.map(std::borrow::Cow::Owned)),
        cp_core::reading::Waited::StillRunning | cp_core::reading::Waited::Gone => Err(Unanswered),
    }
}

fn image_file(path: &Path) -> Option<Vec<u8>> {
    let size = std::fs::metadata(path)
        .ok()
        .filter(std::fs::Metadata::is_file)?
        .len();
    if size == 0 || size > cp_core::item::BLOB_UP_TO as u64 {
        return None;
    }
    std::fs::read(path)
        .ok()
        .filter(|bytes| !too_many_pixels(bytes))
}

const READS_UP_TO_PIXELS: u64 = 64_000_000;

fn too_many_pixels(bytes: &[u8]) -> bool {
    cp_core::thumbnail::size_of(bytes)
        .is_some_and(|sides| u64::from(sides.width) * u64::from(sides.height) > READS_UP_TO_PIXELS)
}

fn thumb_of(item: &Item, picture: Option<&[u8]>, side: u32) -> Option<Vec<u8>> {
    if let Some(image) = picture {
        return cp_core::thumbnail::of_image(image, side);
    }
    let content = here::content_of(item, None);
    let first = content.paths.first()?;
    if item.kind == Some(Kind::Audio) {
        let bars = crate::wave::bars_of(Path::new(first))?;
        return cp_core::thumbnail::of_wave(&bars, crate::wave::TALLEST, WAVE_WIDE, WAVE_HIGH);
    }
    here::thumb_of_file(Path::new(first), i32::try_from(side).ok()?)
}

fn image_file_of(item: &Item) -> Option<PathBuf> {
    if here::THUMBNAILS_FILES || item.kind != Some(Kind::Image) {
        return None;
    }
    let content = here::content_of(item, None);
    let first = content.paths.first().filter(|_| content.image.is_none())?;
    Some(PathBuf::from(first))
}

fn asked_of<T: Send + 'static>(path: PathBuf, ask: fn(&Path) -> Option<T>) -> Option<T> {
    cp_core::reading::anything_within(READS_A_FILE_FOR, move || ask(&path)).flatten()
}

fn picture_in(item: &Item) -> Option<std::borrow::Cow<'_, [u8]>> {
    if let Some(image) = here::content_of(item, None).image {
        return Some(image.into());
    }
    let read = |path: &Path| {
        (!here::left_in_the_cloud(path))
            .then(|| image_file(path))
            .flatten()
    };
    asked_of(image_file_of(item)?, read).map(std::borrow::Cow::Owned)
}

const DRAWN_FROM: &str = "thumb-from";

fn version_of(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    let since = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH);
    Some(format!("{}-{}", meta.len(), since.ok()?.as_nanos()))
}

fn already_drawn(store: &Store, id: i64, version: &str) -> bool {
    matches!(store.thumb_path(id), Ok(Some(_)))
        && matches!(store.meta(id, DRAWN_FROM), Ok(Some(was)) if was == version)
}

fn undressed(store: &Store, id: i64, at: i64, changed: &dyn Fn(i64)) {
    if !matches!(store.thumb_path(id), Ok(Some(_))) {
        return;
    }
    match store.set_thumb(id, None, at) {
        Ok(()) => changed(id),
        Err(why) => note(&format!("{id} shows what its file was before: {why}")),
    }
}

const COPIED_AGAIN: &str = "thumb-asked";

fn copied_again(store: &Store, id: i64) -> Option<String> {
    store.meta(id, COPIED_AGAIN).ok().flatten()
}

fn look_at_the_file_again(store: &Store, id: i64, at: i64) {
    let asked = store.all_or_nothing(|| {
        store.set_meta(id, COPIED_AGAIN, &at.to_string())?;
        store.work_done(id, "thumb")?;
        store.enqueue(id, "thumb")
    });
    if let Err(why) = asked {
        note(&format!("{id} keeps the thumbnail it had: {why}"));
    }
}

fn measured_file(store: &Store, id: i64, item: &Item) {
    let said = crate::media::first_path_of(item)
        .map(|path| here::media_of(Path::new(&path)))
        .unwrap_or_default();
    sized_as_said(store, id, &said);
}

fn sized_as_said(store: &Store, id: i64, said: &[(&'static str, String)]) {
    let side = |wanted: &str| {
        said.iter()
            .find(|(key, _)| *key == wanted)
            .and_then(|(_, value)| value.parse().ok())
            .unwrap_or(0)
    };
    let (width, height) = (side(crate::media::WIDTH), side(crate::media::HEIGHT));
    measured_sides(store, id, width, height);
    // with nothing written, every start would draw it again to measure it
    if width == 0
        && matches!(store.meta(id, crate::media::WIDTH), Ok(None))
        && let Err(why) = store.set_meta(id, crate::media::WIDTH, crate::media::UNMEASURABLE)
    {
        note(&format!("{id} will be measured again: {why}"));
    }
}

fn measured_sides(store: &Store, id: i64, width: u32, height: u32) {
    for (key, value) in [(crate::media::WIDTH, width), (crate::media::HEIGHT, height)] {
        if value > 0
            && let Err(why) = store.set_meta(id, key, &value.to_string())
        {
            note(&format!("{id} has a {key} nobody wrote down: {why}"));
        }
    }
}

fn written(dir: &Path, id: i64, png: &[u8]) -> Option<String> {
    std::fs::create_dir_all(dir).ok()?;
    let _ = cp_store::restrict(dir, 0o700);
    let landed = dir.join(format!("{id}.png"));
    let drafted = dir.join(format!("{id}.png.part"));
    if std::fs::write(&drafted, png).is_ok() && std::fs::rename(&drafted, &landed).is_ok() {
        let _ = cp_store::restrict(&landed, 0o600);
        return Some(landed.to_string_lossy().into_owned());
    }
    let _ = std::fs::remove_file(&drafted);
    std::fs::write(&landed, png).ok()?;
    let _ = cp_store::restrict(&landed, 0o600);
    Some(landed.to_string_lossy().into_owned())
}

fn done(store: &Store, id: i64, job: &str) -> bool {
    match store.work_done(id, job) {
        Ok(()) => true,
        Err(why) => {
            note(&format!("{id} is still in the {job} queue: {why}"));
            false
        }
    }
}

fn give_up(store: &Store, id: i64, job: &str, why: &str, at: i64) -> bool {
    match store.work_failed(id, job, why, at + LATER) {
        Ok(true) => true,
        Ok(false) => {
            note(&format!("{id} goes without {job} for good: {why}"));
            true
        }
        Err(trouble) => {
            note(&format!(
                "the {job} failure of {id} went unwritten: {trouble}"
            ));
            false
        }
    }
}

fn kept(store: &Store, notice: &mut Notice) -> Option<(Kept, Option<Copied>)> {
    let before = here::sequence();
    let front = here::front_now();
    let from = here::copied_from();
    let captured = privately_if_asked(here::capture_insisting(), keeps_private);
    let lost = captured == Captured::TooSlow;
    let taken = taken(captured, here::unreadable, notice);
    if lost {
        here::tell_the_stuck_read();
    }
    let (item, private) = taken?;
    if left_out(&item, from.as_deref(), settings) {
        return None;
    }
    let window = private.and_then(|owner| here::tie(front, owner));
    let private = private.map(|_| (window.as_deref(), crate::private::span_now()));
    let kept = keep(store, &item, crate::app::now_ms(), from.as_deref(), private)?;
    let id = kept.id;
    let copied = Copied::of(before, here::sequence(), id, &item);
    if copied.is_none() && item.kind == Some(Kind::Image) && before.is_some() {
        note(&format!(
            "{id} changed while it was read, so a terminal gets no path for it"
        ));
    }
    Some((kept, copied))
}

fn privately_if_asked(captured: Captured, keeps: fn() -> bool) -> Captured {
    match captured {
        Captured::Refused(Refusal::Declined(_)) if keeps() => here::capture_private(),
        other => other,
    }
}

fn settings() -> Option<cp_config::Config> {
    here::data_dir().and_then(|dir| cp_config::read(&cp_config::at(&dir)).ok())
}

fn left_out(item: &Item, from: Option<&str>, settings: fn() -> Option<cp_config::Config>) -> bool {
    let Some(kept) = settings() else {
        return false;
    };
    if from.is_some() && cp_core::keeping::left_out(&kept.keep_rules(), from, item.kind) {
        note("a copy was not stored, its app is one a rule leaves out");
        return true;
    }
    false
}

fn keeps_private() -> bool {
    here::KEEPS_PRIVATE
        && here::data_dir()
            .and_then(|dir| cp_config::read(&cp_config::at(&dir)).ok())
            .is_some_and(|kept| kept.keeps_private_windows)
}

fn taken(
    captured: Captured,
    unreadable: fn() -> Option<Unreadable>,
    notice: &mut Notice,
) -> Option<(Item, Option<Option<u32>>)> {
    let item = match captured {
        Captured::Kept(item) => {
            notice.readable_again();
            (item, None)
        }
        Captured::Private(item, owner) => {
            notice.readable_again();
            (item, Some(owner))
        }
        Captured::Refused(_) => {
            let from = here::in_front().unwrap_or_else(|| "an unknown app".to_owned());
            note(&format!(
                "a copy was dropped because the app it came from asked for that; in front was {from}"
            ));
            return None;
        }
        Captured::TooSlow => {
            note("a read of the clipboard never came back, however much we insisted");
            return None;
        }
        Captured::Busy => {
            note("the clipboard was held by another program every time we asked");
            return None;
        }
        Captured::Nothing => {
            notice.unreadable(unreadable());
            return None;
        }
        Captured::Superseded => return None,
    };
    Some(item)
}

#[derive(Default)]
struct Notice {
    told: bool,
    asked: bool,
}

impl Notice {
    fn readable_again(&mut self) {
        if std::mem::take(&mut self.told) {
            crate::note::well(Trouble::ClipboardDenied);
        }
    }

    fn unreadable(&mut self, blocked: Option<Unreadable>) {
        match blocked {
            Some(Unreadable::Denied) if !std::mem::replace(&mut self.told, true) => {
                crate::note::trouble(Trouble::ClipboardDenied, Unreadable::Denied.said());
            }
            Some(Unreadable::Asks) if !std::mem::replace(&mut self.asked, true) => {
                note(Unreadable::Asks.said());
            }
            _ => {}
        }
    }
}

fn leave_if_away() {
    if let Some(cp_core::elsewhere::Lives::Unreachable(_)) = here::lives() {
        crate::note::trouble(
            Trouble::Unreachable,
            "the folder the history lives in cannot be reached any more",
        );
        std::process::exit(cp_core::elsewhere::ENDS_WHILE_AWAY);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Restyle {
    Never,
    IfItBringsNewStyles,
    Whole,
}

impl Restyle {
    fn for_copy(found_private: bool, copied_privately: bool) -> Self {
        match (found_private, copied_privately) {
            (false, true) => Restyle::Never,
            (true, false) => Restyle::Whole,
            _ => Restyle::IfItBringsNewStyles,
        }
    }
}

fn restyled(store: &Store, id: i64, item: &Item, at: i64, restyle: Restyle) {
    let wanted = match restyle {
        Restyle::Never => false,
        Restyle::Whole => true,
        Restyle::IfItBringsNewStyles => brings_new_styles(store, id, item),
    };
    if wanted && let Err(why) = store.restyle(id, item, at) {
        note(&format!("{id} kept its old styles: {why}"));
    }
}

fn brings_new_styles(store: &Store, id: i64, item: &Item) -> bool {
    if item.plain_text().is_none() || item.styles().is_empty() {
        return false;
    }
    match store.item(id) {
        Ok(Some(kept)) => item.brings_styles_beyond(&kept),
        Ok(None) => false,
        Err(why) => {
            note(&format!("the styles {id} had could not be read: {why}"));
            false
        }
    }
}

fn keep(
    store: &Store,
    item: &Item,
    at: i64,
    from: Option<&str>,
    private: Option<(Option<&str>, cp_config::PrivateFor)>,
) -> Option<Kept> {
    if !item.is_comparable() {
        note(&nothing_to_keep(item));
        return None;
    }
    if let Some((_, span)) = private
        && crate::private::forget(store, at, span, here::still_open) > 0
    {
        crate::copies::drop_private(&crate::copies::root());
    }
    match store.find_kept(item) {
        Ok(Some(found)) => {
            let id = found.id;
            if found.private
                && private.is_none()
                && let Err(why) = store.make_regular(id)
            {
                note(&format!(
                    "{id} stayed private though it was copied in the open: {why}"
                ));
            }
            if found.private
                && let Some((Some(window), _)) = private
                && let Err(why) = store.set_meta(id, cp_store::PRIVATE_WINDOW, window)
            {
                note(&format!(
                    "{id} stayed tied to the window it was first copied in: {why}"
                ));
            }
            let restyle = Restyle::for_copy(found.private, private.is_some());
            restyled(store, id, item, at, restyle);
            let rose = store.reactivate(id, at);
            if let Err(why) = &rose {
                note(&format!("the repeat of {id} did not rise: {why}"));
                leave_if_away();
            }
            count_files(store, id, item);
            if rose.is_ok() && image_file_of(item).is_some() {
                look_at_the_file_again(store, id, at);
            }
            return Some(Kept { id, new: false });
        }
        Ok(None) => {}
        Err(why) => note(&format!(
            "whether it was already here could not be looked up: {why}"
        )),
    }
    let inserted = if let Some((window, _)) = private {
        store.insert_private(&name_for(at, item), item, &preview_of(item), at, window)
    } else {
        store.insert_item(&name_for(at, item), item, &preview_of(item), at)
    };
    let id = match inserted {
        Ok(id) => id,
        Err(why) => {
            note(&format!("what was copied could not be stored: {why}"));
            leave_if_away();
            return None;
        }
    };
    if let Some(from) = from
        && let Err(why) = store.set_source(id, from, at)
    {
        note(&format!(
            "{id} was left not knowing where it came from: {why}"
        ));
    }
    count_files(store, id, item);
    let key = crate::group::key_of(item.kind, &preview_of(item));
    if !key.is_empty()
        && let Err(why) = store.set_group(id, &key)
    {
        note(&format!("{id} was left without a group: {why}"));
    }
    for job in jobs_for(item) {
        if let Err(why) = store.enqueue(id, job) {
            note(&format!("{id} was left without {job} queued: {why}"));
        }
    }
    Some(Kept { id, new: true })
}

fn nothing_to_keep(item: &Item) -> String {
    let too_big = item
        .formats
        .iter()
        .filter_map(|one| match one.payload {
            Payload::TooBig { size } => Some((size, one.id.as_str())),
            _ => None,
        })
        .max();
    match too_big {
        Some((size, id)) => format!(
            "a copy was not stored because of its size: its {id} takes {} MB, more than is kept",
            size.div_ceil(1024 * 1024)
        ),
        None => {
            "a copy with nothing readable in it was not stored, there was nothing to paste back"
                .to_owned()
        }
    }
}

fn count_files(store: &Store, id: i64, item: &Item) {
    let Some(count) = files_worth_counting(here::files_in(item)) else {
        return;
    };
    if let Err(why) = store.set_files(id, count) {
        note(&format!(
            "{id} was left not knowing how many files it holds: {why}"
        ));
    }
}

pub fn files_worth_counting(count: usize) -> Option<i64> {
    (count > 0).then(|| i64::try_from(count).unwrap_or(i64::MAX))
}

pub fn preview_of(item: &Item) -> String {
    let content = here::content_of(item, None);
    if let Some(text) = content.text {
        return text.into_owned();
    }
    if !content.paths.is_empty() {
        return content.paths.join("\n");
    }
    String::new()
}

fn name_for(at: i64, _item: &Item) -> String {
    static TURN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let turn = TURN.fetch_add(1, Ordering::Relaxed);
    let since = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |it| it.subsec_nanos());
    format!("{at:x}-{since:08x}{turn:08x}")
}

pub fn jobs_for(item: &Item) -> &'static [&'static str] {
    match item.kind {
        Some(Kind::Image) => &["thumb", "ocr", "media"],
        Some(Kind::Video) => &["thumb", "media"],
        Some(Kind::Audio) => &["thumb", "media"],
        Some(Kind::Folder) if here::THUMBNAILS_FILES => &["thumb", "folder"],
        Some(Kind::Folder) => &["folder"],
        Some(Kind::File) if here::THUMBNAILS_FILES => &["thumb"],
        _ => &[],
    }
}

#[cfg(test)]
#[path = "engine_test.rs"]
mod tests;

#[cfg(all(test, target_os = "windows"))]
#[path = "engine_chain_test.rs"]
mod chain_tests;

#[cfg(test)]
#[path = "engine_ruled_test.rs"]
mod ruled_tests;

#[cfg(test)]
#[path = "engine_ocr_test.rs"]
mod ocr_tests;
