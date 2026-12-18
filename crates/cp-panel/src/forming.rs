use crate::note::note;
use cp_core::item::Item;
use cp_core::kind::Kind;
use cp_core::paste_as::{Form, Rendered};
use cp_store::Store;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::{Duration, Instant};

pub const INSTANT_MS: f64 = 16.0;
pub const SHOWS_WORK_AFTER: Duration = Duration::from_millis(200);
pub const SHOWS_PROGRESS_AFTER: Duration = Duration::from_millis(1_000);
pub const SLOW_MS: f64 = 1_000.0;
const NEARLY_DONE: f32 = 0.95;
pub const MADE_ASIDE_FROM: usize = 256 * 1024;
pub const READ_MS_PER_MB: f64 = 6.0;
const ROOM: usize = 256 * 1024;
const ROW_BYTES: usize = 32;
const WARMED: usize = 20;
const LISTENS_FOR: Duration = Duration::from_millis(500);

pub type Stamp = (i64, i64);

#[derive(Debug, Clone, PartialEq)]
pub enum Glimpse {
    Ready(String),
    Later { ms: f64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub form: Option<Form>,
    pub glimpse: Glimpse,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    pub stamp: Stamp,
    pub kind: Option<Kind>,
    pub shown: Vec<Shown>,
}

impl Made {
    fn bytes(&self) -> usize {
        self.shown
            .iter()
            .map(|one| match &one.glimpse {
                Glimpse::Ready(text) => text.len() + ROW_BYTES,
                Glimpse::Later { .. } => ROW_BYTES,
            })
            .sum()
    }
}

pub struct Shelf {
    kept: HashMap<i64, (Made, u64)>,
    tick: u64,
    bytes: usize,
    room: usize,
}

impl Shelf {
    pub fn new(room: usize) -> Self {
        Self {
            kept: HashMap::new(),
            tick: 0,
            bytes: 0,
            room,
        }
    }

    pub fn get(&mut self, id: i64, stamp: Stamp) -> Option<Made> {
        self.tick += 1;
        let tick = self.tick;
        match self.kept.get_mut(&id) {
            Some((made, used)) if made.stamp == stamp => {
                *used = tick;
                Some(made.clone())
            }
            Some(_) => {
                self.forget(id);
                None
            }
            None => None,
        }
    }

    pub fn put(&mut self, id: i64, made: Made) {
        self.forget(id);
        let bytes = made.bytes();
        if bytes > self.room {
            return;
        }
        self.tick += 1;
        self.bytes += bytes;
        self.kept.insert(id, (made, self.tick));
        while self.bytes > self.room {
            let Some(oldest) = self
                .kept
                .iter()
                .min_by_key(|(_, (_, used))| *used)
                .map(|(id, _)| *id)
            else {
                break;
            };
            self.forget(oldest);
        }
    }

    pub fn forget(&mut self, id: i64) {
        if let Some((made, _)) = self.kept.remove(&id) {
            self.bytes -= made.bytes();
        }
    }

    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        self.bytes
    }
}

fn shelf() -> &'static Mutex<Shelf> {
    static SHELF: OnceLock<Mutex<Shelf>> = OnceLock::new();
    SHELF.get_or_init(|| Mutex::new(Shelf::new(ROOM)))
}

pub fn kept(id: i64, stamp: Stamp) -> Option<Made> {
    shelf().lock().ok()?.get(id, stamp)
}

pub fn keep(id: i64, made: Made) {
    if let Ok(mut shelf) = shelf().lock() {
        shelf.put(id, made);
    }
}

pub fn forget(id: i64) {
    if let Ok(mut shelf) = shelf().lock() {
        shelf.forget(id);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pace {
    times: f64,
}

impl Pace {
    const LEARNS: f64 = 0.3;
    const SLOWEST: f64 = 8.0;
    const FASTEST: f64 = 0.25;
    const TRUSTED_FROM_MS: f64 = 5.0;

    pub fn new() -> Self {
        Self { times: 1.0 }
    }

    pub fn of(&self, guessed_ms: f64) -> f64 {
        guessed_ms * self.times
    }

    pub fn learn(&mut self, guessed_ms: f64, took: Duration) {
        if guessed_ms < Self::TRUSTED_FROM_MS {
            return;
        }
        let seen = (took.as_secs_f64() * 1_000.0 / guessed_ms).clamp(Self::FASTEST, Self::SLOWEST);
        self.times += (seen - self.times) * Self::LEARNS;
    }
}

impl Default for Pace {
    fn default() -> Self {
        Self::new()
    }
}

fn pace() -> &'static Mutex<Pace> {
    static PACE: OnceLock<Mutex<Pace>> = OnceLock::new();
    PACE.get_or_init(|| Mutex::new(Pace::new()))
}

pub fn paced(guessed_ms: f64) -> f64 {
    pace().lock().map_or(guessed_ms, |pace| pace.of(guessed_ms))
}

pub fn learn(guessed_ms: f64, took: Duration) {
    if let Ok(mut pace) = pace().lock() {
        pace.learn(guessed_ms, took);
    }
}

pub fn read_ms(bytes: usize) -> f64 {
    READ_MS_PER_MB * bytes as f64 / (1024.0 * 1024.0)
}

pub fn worth_keeping(menu_ms: f64) -> bool {
    paced(menu_ms) > INSTANT_MS
}

const READ_AT_MOST: usize = 3;

pub fn prepared(store: &Store, id: i64, asked: bool) -> bool {
    prepared_as(store, id, asked, &mut || {
        store.content_stamp(id).ok().flatten()
    })
}

pub fn prepared_as(
    store: &Store,
    id: i64,
    asked: bool,
    stamped: &mut dyn FnMut() -> Option<Stamp>,
) -> bool {
    for _ in 0..READ_AT_MOST {
        let Some(stamp) = stamped() else {
            forget(id);
            return false;
        };
        if kept(id, stamp).is_some() || store.is_private(id).unwrap_or(true) {
            return false;
        }
        let Ok(Some(item)) = store.item(id) else {
            return false;
        };
        let ocr = store.ocr_text(id).ok().flatten();
        let content = crate::here::content_of(&item, ocr.as_deref());
        if !asked && content.image.is_some() {
            return false;
        }
        let guessed =
            cp_core::paste_as::previews_ms(&content, &cp_core::paste_as::likely_forms(&content));
        if !asked && !worth_keeping(guessed + read_ms(item_bytes(&item))) {
            return false;
        }
        let began = Instant::now();
        let shown = crate::handing::made(&content);
        learn(guessed, began.elapsed());
        if stamped() == Some(stamp) {
            keep(
                id,
                Made {
                    stamp,
                    kind: item.kind,
                    shown,
                },
            );
            return true;
        }
    }
    note(&format!(
        "{id} kept changing while its forms were prepared, so they are made as its menu opens"
    ));
    false
}

pub fn item_bytes(item: &Item) -> usize {
    item.formats
        .iter()
        .map(|format| match &format.payload {
            cp_core::item::Payload::Inline(bytes) | cp_core::item::Payload::Blob(bytes) => {
                bytes.len()
            }
            _ => 0,
        })
        .sum()
}

#[derive(Debug, Default)]
pub struct Owed {
    gone: bool,
    menus: HashSet<i64>,
}

impl Owed {
    pub fn taken(&mut self, id: i64, sent: impl FnOnce() -> bool) -> bool {
        let taken = !self.gone && sent();
        if taken {
            self.menus.insert(id);
        }
        taken
    }

    pub fn settled(&mut self, id: i64) -> bool {
        self.menus.remove(&id)
    }

    pub fn left(&mut self) -> Vec<i64> {
        self.gone = true;
        self.menus.drain().collect()
    }

    pub fn gone(&self) -> bool {
        self.gone
    }
}

pub struct Asking {
    sender: Mutex<mpsc::Sender<(i64, bool)>>,
    closed: AtomicBool,
    owed: Mutex<Owed>,
}

impl Asking {
    pub fn new() -> (Self, mpsc::Receiver<(i64, bool)>) {
        let (sender, heard) = mpsc::channel();
        let asking = Self {
            sender: Mutex::new(sender),
            closed: AtomicBool::new(false),
            owed: Mutex::new(Owed::default()),
        };
        (asking, heard)
    }

    pub fn close(&self) {
        self.closed.store(true, Ordering::Relaxed);
    }

    fn closed(&self) -> bool {
        self.closed.load(Ordering::Relaxed)
    }

    fn sent(&self, id: i64, asked: bool) -> bool {
        self.sender
            .lock()
            .is_ok_and(|sender| sender.send((id, asked)).is_ok())
    }

    pub fn ask(&self, id: i64) {
        if self.owed.lock().is_ok_and(|owed| !owed.gone()) {
            self.sent(id, false);
        }
    }

    pub fn ask_now(&self, id: i64) -> bool {
        !self.closed()
            && self
                .owed
                .lock()
                .is_ok_and(|mut owed| owed.taken(id, || self.sent(id, true)))
    }

    fn answered(&self, store: &Store, id: i64, asked: bool) -> bool {
        let kept = prepared(store, id, asked);
        let owed = asked && self.owed.lock().is_ok_and(|mut owed| owed.settled(id));
        kept || owed
    }

    fn left(&self) -> Vec<i64> {
        let owed = self
            .owed
            .lock()
            .map(|mut owed| owed.left())
            .unwrap_or_default();
        if !self.closed() {
            note(
                "nobody prepares the forms of large clips any more: each is made as its menu opens",
            );
        }
        owed
    }
}

struct Leaving<'a> {
    asking: &'a Asking,
    tell: &'a dyn Fn(i64),
}

impl Drop for Leaving<'_> {
    fn drop(&mut self) {
        for id in self.asking.left() {
            (self.tell)(id);
        }
    }
}

pub fn work(
    asking: &Asking,
    store: &Store,
    heard: &mpsc::Receiver<(i64, bool)>,
    tell: &dyn Fn(i64),
) {
    let _leaving = Leaving { asking, tell };
    warm(asking, store, tell);
    serve(asking, store, heard, tell);
}

fn asking() -> &'static OnceLock<Asking> {
    static ASKING: OnceLock<Asking> = OnceLock::new();
    &ASKING
}

pub fn start(db: &Path) -> bool {
    if asking().get().is_some() {
        return true;
    }
    let store = match Store::open(db) {
        Ok(store) => store,
        Err(why) => {
            note(&format!("nobody prepares the forms of large clips: {why}"));
            return false;
        }
    };
    let (made, heard) = Asking::new();
    if asking().set(made).is_err() {
        return true;
    }
    let Some(asking) = asking().get() else {
        return false;
    };
    let spawned = std::thread::Builder::new()
        .name(crate::note::FORMING.to_owned())
        .spawn(move || work(asking, &store, &heard, &told));
    if let Err(why) = spawned {
        note(&format!("nobody prepares the forms of large clips: {why}"));
        asking.left();
        return false;
    }
    true
}

pub fn close() {
    if let Some(asking) = asking().get() {
        asking.close();
    }
    let listeners = LISTENERS.with(|listeners| std::mem::take(&mut *listeners.borrow_mut()));
    let waiting = WAITING.with(|waiting| std::mem::take(&mut *waiting.borrow_mut()));
    RUNNING.with(|running| running.borrow_mut().clear());
    drop((listeners, waiting));
}

pub fn ask(id: i64) {
    if let Some(asking) = asking().get() {
        asking.ask(id);
    }
}

pub fn ask_now(id: i64) -> bool {
    asking().get().is_some_and(|asking| asking.ask_now(id))
}

fn warm(asking: &Asking, store: &Store, tell: &dyn Fn(i64)) {
    match store.list(&cp_store::Filter::default(), WARMED, None) {
        Ok(page) => {
            for row in page.rows {
                if asking.closed() {
                    return;
                }
                if asking.answered(store, row.id, false) {
                    tell(row.id);
                }
            }
        }
        Err(why) => note(&format!(
            "the newest clips could not be read to prepare their forms: {why}"
        )),
    }
}

fn serve(asking: &Asking, store: &Store, heard: &mpsc::Receiver<(i64, bool)>, tell: &dyn Fn(i64)) {
    while !asking.closed() {
        let first = match heard.recv_timeout(LISTENS_FOR) {
            Ok(id) => id,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        for (id, asked) in newest_first(first, heard.try_iter()) {
            if asking.closed() {
                return;
            }
            if asking.answered(store, id, asked) {
                tell(id);
            }
        }
    }
}

pub fn newest_first(
    first: (i64, bool),
    more: impl Iterator<Item = (i64, bool)>,
) -> Vec<(i64, bool)> {
    let mut asked: Vec<(i64, bool)> = std::iter::once(first).chain(more).collect();
    asked.reverse();
    let mut seen = HashMap::new();
    for (id, now) in &asked {
        *seen.entry(*id).or_insert(false) |= *now;
    }
    asked
        .into_iter()
        .filter_map(|(id, _)| seen.remove(&id).map(|now| (id, now)))
        .collect()
}

type Listener = Box<dyn Fn(i64)>;

thread_local! {
    static LISTENERS: RefCell<Vec<Listener>> = RefCell::new(Vec::new());
    static WAITING: RefCell<HashMap<u64, Waiter>> = RefCell::new(HashMap::new());
    static RUNNING: RefCell<HashMap<What, Running>> = RefCell::new(HashMap::new());
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct What {
    id: i64,
    form: Form,
    stamp: Stamp,
    picked: Vec<String>,
}

fn sealed(form: Form, stamp: Stamp) -> Stamp {
    if form == Form::ImageJpeg {
        (stamp.0, 0)
    } else {
        stamp
    }
}

impl What {
    pub fn of(id: i64, form: Form, stamp: Stamp, picked: Option<&[String]>) -> Self {
        Self {
            id,
            form,
            stamp: sealed(form, stamp),
            picked: picked.unwrap_or_default().to_vec(),
        }
    }

    pub fn holds(&self, now: Option<Stamp>) -> bool {
        now.is_some_and(|now| sealed(self.form, now) == self.stamp)
    }
}

#[derive(Debug, PartialEq)]
pub struct Formed {
    what: What,
    made: Option<Rendered>,
}

impl Formed {
    #[cfg(test)]
    pub fn of(what: What, made: Option<Rendered>) -> Self {
        Self { what, made }
    }

    pub fn id(&self) -> i64 {
        self.what.id
    }

    pub fn while_it_holds(self, now: Option<Stamp>) -> Option<Option<Rendered>> {
        self.what.holds(now).then_some(self.made)
    }
}

struct Running {
    ticket: Ticket,
    guessed: Option<f64>,
}

struct Waiter {
    guessed: std::rc::Rc<dyn Fn(f64)>,
    landed: Box<dyn FnOnce(Formed)>,
}

pub fn listen(heard: impl Fn(i64) + 'static) {
    LISTENERS.with(|listeners| listeners.borrow_mut().push(Box::new(heard)));
}

fn told(id: i64) {
    let _ = slint::invoke_from_event_loop(move || heard(id));
}

pub fn heard(id: i64) {
    LISTENERS.with(|listeners| {
        for listener in listeners.borrow().iter() {
            listener(id);
        }
    });
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ticket(u64);

pub fn make_aside(
    what: What,
    item: Item,
    ocr: Option<String>,
    guessed: impl Fn(f64) + 'static,
    landed: impl FnOnce(Formed) + 'static,
) -> Option<Ticket> {
    let waiter = Waiter {
        guessed: std::rc::Rc::new(guessed),
        landed: Box::new(landed),
    };
    let waiter = match rejoined(&what, waiter) {
        Ok(ticket) => return Some(ticket),
        Err(waiter) => waiter,
    };
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let ticket = Ticket(NEXT.fetch_add(1, Ordering::Relaxed));
    WAITING.with(|waiting| waiting.borrow_mut().insert(ticket.0, waiter));
    RUNNING.with(|running| {
        running.borrow_mut().insert(
            what.clone(),
            Running {
                ticket,
                guessed: None,
            },
        )
    });
    let (form, made_of) = (what.form, what.clone());
    let spawned = std::thread::Builder::new()
        .name(crate::note::FORMING.to_owned())
        .spawn(move || {
            let content = crate::here::content_of(&item, ocr.as_deref());
            let guess = cp_core::paste_as::render_ms(form, &content);
            let paced = paced(guess);
            let _ = slint::invoke_from_event_loop(move || guessed_for(ticket, paced));
            let began = Instant::now();
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                cp_core::paste_as::render(form, &content)
            }))
            .ok()
            .flatten();
            learn(guess, began.elapsed());
            let formed = Formed {
                what: made_of,
                made,
            };
            let _ = slint::invoke_from_event_loop(move || landed_for(ticket, formed));
        });
    if let Err(why) = spawned {
        note(&format!("{} could not be made aside: {why}", form.as_str()));
        WAITING.with(|waiting| waiting.borrow_mut().remove(&ticket.0));
        RUNNING.with(|running| running.borrow_mut().remove(&what));
        return None;
    }
    Some(ticket)
}

fn rejoined(what: &What, waiter: Waiter) -> Result<Ticket, Waiter> {
    let unheard = RUNNING.with(|running| {
        running
            .borrow()
            .get(what)
            .filter(|one| !WAITING.with(|waiting| waiting.borrow().contains_key(&one.ticket.0)))
            .map(|one| (one.ticket, one.guessed))
    });
    let Some((ticket, guessed)) = unheard else {
        return Err(waiter);
    };
    WAITING.with(|waiting| waiting.borrow_mut().insert(ticket.0, waiter));
    if let Some(ms) = guessed {
        let _ = slint::invoke_from_event_loop(move || guessed_for(ticket, ms));
    }
    note(&format!(
        "{} is still being made from before, so it is waited for again",
        what.form.as_str()
    ));
    Ok(ticket)
}

pub fn cancel(ticket: Ticket) -> bool {
    WAITING.with(|waiting| waiting.borrow_mut().remove(&ticket.0).is_some())
}

pub fn guessed_for(ticket: Ticket, ms: f64) {
    RUNNING.with(|running| {
        if let Some(one) = running
            .borrow_mut()
            .values_mut()
            .find(|one| one.ticket == ticket)
        {
            one.guessed = Some(ms);
        }
    });
    let guessed = WAITING.with(|waiting| {
        waiting
            .borrow()
            .get(&ticket.0)
            .map(|waiter| waiter.guessed.clone())
    });
    if let Some(guessed) = guessed {
        guessed(ms);
    }
}

pub fn landed_for(ticket: Ticket, formed: Formed) {
    RUNNING.with(|running| running.borrow_mut().retain(|_, one| one.ticket != ticket));
    let waiter = WAITING.with(|waiting| waiting.borrow_mut().remove(&ticket.0));
    if let Some(waiter) = waiter {
        (waiter.landed)(formed);
    }
}

const TICKS: Duration = Duration::from_millis(100);

pub struct Making {
    pub ticket: Ticket,
    pub id: i64,
    pub key: String,
    pub began: Instant,
    pub guessed: Option<f64>,
    pub ticking: slint::Timer,
}

impl Making {
    pub fn new(ticket: Ticket, id: i64, key: &str, tick: impl FnMut() + 'static) -> Self {
        let making = Self {
            ticket,
            id,
            key: key.to_owned(),
            began: Instant::now(),
            guessed: None,
            ticking: slint::Timer::default(),
        };
        making
            .ticking
            .start(slint::TimerMode::Repeated, TICKS, tick);
        making
    }

    pub fn look(&self) -> Look {
        look_at(self.began.elapsed(), self.guessed)
    }
}

pub fn renew_rows(shown: &slint::ModelRc<crate::FormRow>, rows: Vec<crate::FormRow>) -> Option<()> {
    use slint::Model;
    let same = shown.row_count() == rows.len()
        && rows
            .iter()
            .enumerate()
            .all(|(at, row)| shown.row_data(at).is_some_and(|was| was.key == row.key));
    if !same {
        return None;
    }
    for (at, row) in rows.into_iter().enumerate() {
        if shown.row_data(at).as_ref() != Some(&row) {
            shown.set_row_data(at, row);
        }
    }
    Some(())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub busy: bool,
    pub slow: bool,
    pub progress: f32,
    pub left: Option<f64>,
}

pub fn look_at(elapsed: Duration, guessed: Option<f64>) -> Look {
    let busy = elapsed >= SHOWS_WORK_AFTER;
    let long = guessed.is_some_and(|ms| ms >= SLOW_MS);
    let spent = elapsed.as_secs_f64() * 1_000.0;
    let (progress, left) = match guessed.filter(|ms| *ms > 0.0) {
        Some(ms) => (
            ((spent / ms) as f32).min(NEARLY_DONE),
            Some((ms - spent).max(0.0)),
        ),
        None => ((spent / (spent + SLOW_MS)) as f32 * NEARLY_DONE, None),
    };
    Look {
        busy,
        slow: elapsed >= SHOWS_PROGRESS_AFTER || (busy && long),
        progress,
        left,
    }
}

pub fn wait_said(left: Option<f64>) -> String {
    let language = crate::say::current();
    match left {
        Some(ms) => language.fill(
            cp_core::words::panel::FORM_MAKING,
            &[("seconds", &crate::handing::seconds_of(ms))],
        ),
        None => String::new(),
    }
}

#[cfg(test)]
#[path = "forming_test.rs"]
mod tests;
