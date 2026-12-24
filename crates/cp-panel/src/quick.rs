use crate::Chooser;
use crate::forming::{self, Making, Ticket};
use crate::handing::{
    Asked, Awaited, By, PLAIN, forms_answered, forms_of, newest, paste_as, paste_as_soon,
    paste_formed,
};
use crate::here;
use crate::note::note;
use cp_core::paste::Failure;
use cp_store::{Listed, Store};
use slint::{ComponentHandle, Model, ModelRc};
use std::cell::{Cell, OnceCell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::Duration;

const COMPLAINS_FOR: Duration = Duration::from_millis(2_200);
const LOOKS_AGAIN: Duration = Duration::from_millis(150);

pub struct Aim {
    pub store: Rc<Store>,
    pub engine: Option<Rc<crate::engine::Engine>>,
    pub writer: Rc<crate::writer::Writer>,
    pub kept: crate::kept::Kept,
}

pub type Reach = Rc<dyn Fn() -> Aim>;

impl Aim {
    fn by(&self) -> By<'_> {
        By {
            engine: self.engine.as_deref(),
            writer: Some(&self.writer),
        }
    }

    fn newest(&self, back: usize) -> Option<(Listed, bool)> {
        let now = crate::app::now_ms();
        let past = crate::private::past(&self.store, now, self.kept.private_for, here::still_open);
        newest(
            &self.store,
            back,
            past.into_iter().map(|one| one.id).collect(),
        )
    }
}

fn caught_up(aim: &Aim) {
    if let Some(engine) = aim.engine.as_deref() {
        engine.caught_up();
    }
}

pub struct Quick {
    chooser: OnceCell<Chooser>,
    reach: Reach,
    back: Cell<usize>,
    ahead: Arc<AtomicIsize>,
    showing: Cell<Option<i64>>,
    making: RefCell<Option<Making>>,
}

impl Quick {
    pub fn new(reach: Reach, ahead: Arc<AtomicIsize>) -> Rc<Self> {
        let quick = Rc::new(Self {
            chooser: OnceCell::new(),
            reach,
            back: Cell::new(0),
            ahead,
            showing: Cell::new(None),
            making: RefCell::new(None),
        });
        let weak = Rc::downgrade(&quick);
        forming::listen(move |id| {
            if let Some(quick) = weak.upgrade() {
                quick.renew(id);
            }
        });
        quick
    }

    pub fn plain(self: &Rc<Self>) {
        self.hide();
        let ahead = self.ahead.swap(0, Ordering::Relaxed);
        if ahead == 0 {
            note("nothing to paste plain into: no other window is in front");
            return;
        }
        let aim = (self.reach)();
        caught_up(&aim);
        let Some((row, _)) = aim.newest(0) else {
            note("nothing to paste plain: the history is empty");
            return;
        };
        let towards = crate::landing::Towards::Elsewhere;
        if let Err(refused) = paste_as(&aim.store, aim.by(), row.id, PLAIN, towards) {
            self.ahead.store(ahead, Ordering::Relaxed);
            self.explain(refused.said());
            return;
        }
        let later = Rc::downgrade(self);
        here::paste_into(
            ahead,
            || {},
            move |sent| match sent {
                here::Sent::Done => {}
                here::Sent::Nobody => note("no window was left to paste plain into"),
                here::Sent::Degraded(why) => {
                    let said = crate::excuse::why_not(why, crate::say::current());
                    note(&format!(
                        "pasted plain onto the clipboard, unpasted: {why:?}"
                    ));
                    if let Some(quick) = later.upgrade() {
                        quick.ahead.store(ahead, Ordering::Relaxed);
                        quick.excuse(why, said);
                    }
                }
            },
        );
    }

    pub fn choose(self: &Rc<Self>) {
        let Some(chooser) = self.chooser() else {
            return;
        };
        self.cancel(chooser);
        self.back.set(0);
        chooser.set_telling(false);
        if !self.fill(chooser) {
            note("nothing to paste as: the history is empty");
            return;
        }
        crate::dress::dress(chooser.global::<crate::Theme>(), (self.reach)().kept);
        crate::app::spoken::dress(&chooser.global::<crate::Words>());
        chooser.set_complaint(Default::default());
        chooser.set_hints(crate::say::say(cp_core::words::panel::QUICK_HINTS).into());
        appear(chooser);
    }

    pub fn draw(self: &Rc<Self>) -> bool {
        self.chooser().is_some()
    }

    pub fn ground(&self) {
        if let Some(handle) = self
            .chooser
            .get()
            .and_then(|chooser| crate::app::handle_of(chooser.window()))
        {
            here::ground(handle);
        }
    }

    fn explain(self: &Rc<Self>, said: &str) {
        self.choose();
        if let Some(chooser) = self.chooser.get().filter(|one| one.window().is_visible()) {
            complain(chooser, said);
        }
    }

    fn excuse(self: &Rc<Self>, why: Failure, said: &str) {
        self.choose();
        if let Some(chooser) = self.chooser.get().filter(|one| one.window().is_visible()) {
            excuse(chooser, why, said);
        }
    }

    fn hide(&self) {
        if let Some(chooser) = self.chooser.get() {
            self.cancel(chooser);
            let _ = chooser.hide();
        }
    }

    fn renew(&self, id: i64) {
        let Some(chooser) = self.chooser.get() else {
            return;
        };
        if !chooser.window().is_visible() || self.showing.get() != Some(id) {
            return;
        }
        let aim = (self.reach)();
        let rows = forms_answered(&aim.store, id, None);
        if rows.is_empty() {
            return;
        }
        if forming::renew_rows(&chooser.get_rows(), rows.clone()).is_none() {
            let current = chooser
                .get_rows()
                .row_data(usize::try_from(chooser.get_current()).unwrap_or(0))
                .map(|row| row.key);
            let at = current
                .and_then(|key| rows.iter().position(|row| row.key == key))
                .unwrap_or(0);
            chooser.set_rows(ModelRc::from(Rc::new(slint::VecModel::from(rows))));
            chooser.set_current(i32::try_from(at).unwrap_or(0));
        }
    }

    fn begin(self: &Rc<Self>, chooser: &Chooser, ticket: Ticket, id: i64, key: &str) {
        let (weak, own) = (Rc::downgrade(self), chooser.as_weak());
        let making = Making::new(ticket, id, key, move || {
            if let (Some(quick), Some(chooser)) = (weak.upgrade(), own.upgrade()) {
                quick.tick(&chooser);
            }
        });
        chooser.set_cancel_said(crate::say::say(cp_core::words::panel::FORM_CANCEL).into());
        chooser.set_making(key.into());
        *self.making.borrow_mut() = Some(making);
    }

    fn tick(&self, chooser: &Chooser) {
        let Some(look) = self.making.borrow().as_ref().map(Making::look) else {
            return;
        };
        chooser.set_busy(look.busy);
        chooser.set_slow(look.slow);
        chooser.set_progress(look.progress);
        chooser.set_wait(forming::wait_said(look.left).into());
    }

    fn ended(&self, chooser: &Chooser) -> Option<Making> {
        let making = self.making.borrow_mut().take()?;
        making.ticking.stop();
        chooser.set_making(Default::default());
        chooser.set_busy(false);
        chooser.set_slow(false);
        chooser.set_progress(0.0);
        chooser.set_wait(Default::default());
        Some(making)
    }

    fn cancel(&self, chooser: &Chooser) {
        if let Some(making) = self.ended(chooser) {
            forming::cancel(making.ticket);
            note("a form that took long to make was given up before it was pasted");
        }
    }

    fn landed(self: &Rc<Self>, formed: forming::Formed) {
        let Some(chooser) = self.chooser.get().map(ComponentHandle::clone_strong) else {
            return;
        };
        let Some(making) = self.ended(&chooser) else {
            return;
        };
        let ahead = self.ahead.load(Ordering::Relaxed);
        if !chooser.window().is_visible() || self.showing.get() != Some(making.id) {
            note("a form was made after its card had gone, so it was not pasted");
            return;
        }
        let aim = (self.reach)();
        if let Err(refused) = paste_formed(&aim.store, aim.by(), making.key.as_str(), formed) {
            complain(&chooser, refused.said());
            return;
        }
        self.send(&chooser, ahead);
    }

    fn chooser(self: &Rc<Self>) -> Option<&Chooser> {
        if let Some(chooser) = self.chooser.get() {
            return Some(chooser);
        }
        let chooser = match Chooser::new() {
            Ok(chooser) => chooser,
            Err(why) => {
                note(&format!("the paste as card could not be drawn: {why}"));
                return None;
            }
        };
        wire(self, &chooser);
        Some(self.chooser.get_or_init(|| chooser))
    }

    fn fill(&self, chooser: &Chooser) -> bool {
        let aim = (self.reach)();
        caught_up(&aim);
        let back = self.back.get();
        let Some((row, older)) = aim.newest(back) else {
            return false;
        };
        chooser.set_rows(ModelRc::from(Rc::new(slint::VecModel::from(forms_of(
            &aim.store, row.id,
        )))));
        chooser.set_current(0);
        chooser.set_kind(row.kind.map_or("text", cp_core::kind::Kind::as_str).into());
        chooser.set_subject(subject_of(&row).into());
        chooser.set_spoken(crate::view::card_of(&row, crate::app::now_ms(), None, 1).spoken);
        chooser.set_said_when(
            crate::age::age_text(crate::app::now_ms(), crate::view::touched_of(&row)).into(),
        );
        chooser.set_newer(back > 0);
        chooser.set_older(older);
        self.showing.set(Some(row.id));
        true
    }

    fn step(&self, chooser: &Chooser, by: i32) {
        self.cancel(chooser);
        let was = self.back.get();
        let Some(back) = was.checked_add_signed(by as isize) else {
            return;
        };
        self.back.set(back);
        if !self.fill(chooser) {
            self.back.set(was);
            return;
        }
        crate::showing::kept_inside(chooser.window(), size_of(chooser));
    }

    fn chosen(self: &Rc<Self>, chooser: &Chooser, key: &str) {
        let Some(id) = self.showing.get() else {
            return;
        };
        if self.making.borrow().is_some() {
            return;
        }
        let aim = (self.reach)();
        let ahead = self.ahead.load(Ordering::Relaxed);
        let towards = here::towards(ahead);
        let (guessing, landing) = (Rc::downgrade(self), Rc::downgrade(self));
        let awaited = Awaited {
            guessed: Box::new(move |ms| {
                if let Some(quick) = guessing.upgrade()
                    && let Some(making) = quick.making.borrow_mut().as_mut()
                {
                    making.guessed = Some(ms);
                }
            }),
            landed: Box::new(move |made| {
                if let Some(quick) = landing.upgrade() {
                    quick.landed(made);
                }
            }),
        };
        match paste_as_soon(&aim.store, aim.by(), (id, key), towards, None, awaited) {
            Asked::Done(Ok(())) => self.send(chooser, ahead),
            Asked::Done(Err(refused)) => complain(chooser, refused.said()),
            Asked::Aside(ticket) => self.begin(chooser, ticket, id, key),
        }
    }

    fn send(self: &Rc<Self>, chooser: &Chooser, ahead: isize) {
        self.ahead.store(0, Ordering::Relaxed);
        let hiding = chooser.as_weak();
        let hide = move || {
            if let Some(chooser) = hiding.upgrade() {
                let _ = chooser.hide();
            }
        };
        let later = Rc::downgrade(self);
        slint::Timer::single_shot(Duration::ZERO, move || {
            here::paste_into(ahead, hide, move |sent| delivered(&later, ahead, sent));
        });
    }
}

fn delivered(later: &Weak<Quick>, ahead: isize, sent: here::Sent) {
    let Some(quick) = later.upgrade() else {
        return;
    };
    let Some(chooser) = quick.chooser.get().map(ComponentHandle::clone_strong) else {
        return;
    };
    match sent {
        here::Sent::Done => {}
        here::Sent::Nobody => {
            note("no window was left to paste into, it stays on the clipboard");
            let _ = chooser.hide();
        }
        here::Sent::Degraded(why) => {
            let said = crate::excuse::why_not(why, crate::say::current());
            note(&format!(
                "it stays on the clipboard, unpasted: {why:?}: {said}"
            ));
            quick.ahead.store(ahead, Ordering::Relaxed);
            appear(&chooser);
            excuse(&chooser, why, said);
        }
    }
}

fn wire(quick: &Rc<Quick>, chooser: &Chooser) {
    let (weak, own) = (Rc::downgrade(quick), chooser.as_weak());
    chooser.on_chosen(move |key| {
        if let (Some(quick), Some(chooser)) = (weak.upgrade(), own.upgrade()) {
            quick.chosen(&chooser, key.as_str());
        }
    });
    let (weak, own) = (Rc::downgrade(quick), chooser.as_weak());
    chooser.on_step(move |by| {
        if let (Some(quick), Some(chooser)) = (weak.upgrade(), own.upgrade()) {
            quick.step(&chooser, by);
        }
    });
    let (weak, own) = (Rc::downgrade(quick), chooser.as_weak());
    chooser.on_cancel(move || {
        if let (Some(quick), Some(chooser)) = (weak.upgrade(), own.upgrade()) {
            quick.cancel(&chooser);
        }
    });
    let (weak, own) = (Rc::downgrade(quick), chooser.as_weak());
    chooser.on_grant_taken(move || {
        if let (Some(quick), Some(chooser)) = (weak.upgrade(), own.upgrade())
            && crate::granting::take(&chooser) == crate::granting::Took::Opened
        {
            quick.hide();
        }
    });
    let own = chooser.as_weak();
    chooser.on_grant_put_away(move || {
        if let Some(chooser) = own.upgrade() {
            crate::granting::dismiss(&chooser);
        }
    });
    let weak: Weak<Quick> = Rc::downgrade(quick);
    chooser.on_dismiss(move || {
        if let Some(quick) = weak.upgrade() {
            quick.hide();
            here::hand_back(quick.ahead.swap(0, Ordering::Relaxed));
        }
    });
    leave_when_left(chooser, quick.ahead.clone());
}

fn appear(chooser: &Chooser) {
    crate::granting::show_if_owed(chooser);
    let told = chooser.as_weak();
    slint::Timer::single_shot(crate::showing::TELLS_AFTER, move || {
        if let Some(chooser) = told.upgrade() {
            chooser.set_telling(true);
        }
    });
    place(chooser);
    if chooser.show().is_err() {
        return;
    }
    crate::showing::rescaled(chooser.window(), kept_zoom(chooser));
    place(chooser);
    match crate::app::handle_of(chooser.window()) {
        Some(handle) => here::forward(handle),
        None => note("the paste as card had no window yet to bring forward"),
    }
    chooser.invoke_focus_keys();
    let later = chooser.as_weak();
    slint::Timer::single_shot(LOOKS_AGAIN, move || {
        if let Some(chooser) = later.upgrade() {
            still_ahead(&chooser);
        }
    });
}

fn still_ahead(chooser: &Chooser) {
    if !chooser.window().is_visible() {
        return;
    }
    let Some(handle) = crate::app::handle_of(chooser.window()) else {
        return;
    };
    if here::holds_front(handle) {
        return;
    }
    note(&format!(
        "the paste as card showed but {} kept the keys, so it is brought forward again",
        whoever_is_in_front()
    ));
    here::forward(handle);
    chooser.invoke_focus_keys();
}

fn excuse(chooser: &Chooser, why: Failure, said: &str) {
    if !crate::granting::offered(why) {
        return complain(chooser, said);
    }
    crate::granting::show_unmarked(chooser);
    let grown = chooser.as_weak();
    slint::Timer::single_shot(crate::showing::NEXT_FRAME, move || {
        if let Some(chooser) = grown.upgrade().filter(|one| one.window().is_visible()) {
            place(&chooser);
        }
    });
}

fn complain(chooser: &Chooser, said: &str) {
    chooser.set_complaint(said.into());
    let weak = chooser.as_weak();
    slint::Timer::single_shot(COMPLAINS_FOR, move || {
        if let Some(chooser) = weak.upgrade() {
            chooser.set_complaint(Default::default());
        }
    });
}

fn leave_when_left(chooser: &Chooser, ahead: Arc<AtomicIsize>) {
    use i_slint_backend_winit::winit::event::WindowEvent;
    use i_slint_backend_winit::{EventResult, WinitWindowAccessor};
    let weak = chooser.as_weak();
    chooser.window().on_winit_window_event(move |_, event| {
        if let WindowEvent::Focused(false) = event
            && let Some(chooser) = weak.upgrade()
        {
            left(&chooser, ahead.clone(), here::activated);
        }
        if let WindowEvent::KeyboardInput { event, .. } = event
            && let Some(chooser) = weak.upgrade()
        {
            chooser.set_digit(crate::digits::struck(event));
        }
        EventResult::Propagate
    });
}

fn left(chooser: &Chooser, ahead: Arc<AtomicIsize>, ours: impl Fn() -> bool + 'static) {
    if !chooser.window().is_visible() {
        return;
    }
    let later = chooser.as_weak();
    slint::Timer::single_shot(Duration::ZERO, move || {
        if !ours() {
            ahead.store(0, Ordering::Relaxed);
            note(&format!(
                "the paste as card was left for {}",
                whoever_is_in_front()
            ));
        }
        if let Some(chooser) = later.upgrade() {
            let _ = chooser.hide();
        }
    });
}

fn whoever_is_in_front() -> String {
    here::in_front().unwrap_or_else(|| "another app".to_owned())
}

fn kept_zoom(chooser: &Chooser) -> f32 {
    chooser.global::<crate::Theme>().get_zoom()
}

fn subject_of(row: &Listed) -> String {
    if let Some(label) = row.label.as_deref().filter(|one| !one.trim().is_empty()) {
        return label.trim().to_owned();
    }
    let folder = crate::view::folder_of(row);
    let said = crate::view::headline_of(row, &crate::view::body_of(row), folder.as_ref());
    if said.is_empty() {
        crate::view::label_of(row.kind).to_owned()
    } else {
        said
    }
}

fn size_of(chooser: &Chooser) -> (f64, f64) {
    let zoom = f64::from(kept_zoom(chooser));
    (
        f64::from(chooser.get_wide()) * zoom,
        f64::from(chooser.get_tall()) * zoom,
    )
}

fn place(chooser: &Chooser) {
    crate::showing::beside_pointer(chooser.window(), size_of(chooser));
}

#[cfg(test)]
#[path = "quick_test.rs"]
mod tests;
