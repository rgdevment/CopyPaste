use super::*;
use crate::forming::{self, Making, Ticket};
use crate::handing::{Asked, Awaited, paste_as_soon, paste_formed};

impl App {
    pub(super) fn wire_forms(&self, panel: &Panel) {
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_sheet_cancel(move || {
            if let Some(ui) = ui.upgrade() {
                cancel(&ui, &state);
            }
        });
        let (ui, held) = (self.ui.clone(), Rc::downgrade(&self.state));
        forming::listen(move |id| {
            if let (Some(ui), Some(state)) = (ui.upgrade(), held.upgrade()) {
                renew(&ui, &state, id);
            }
        });
    }
}

pub(super) fn paste_form(ui: &Panel, state: &Rc<RefCell<State>>, id: i64, key: &str) {
    if state.borrow().making.is_some() {
        return;
    }
    let (store, engine, towards) = aimed(state);
    let picked = picked_now(state, id);
    let guessing = Rc::downgrade(state);
    let landing = (ui.as_weak(), Rc::downgrade(state));
    let awaited = Awaited {
        guessed: Box::new(move |ms| {
            if let Some(state) = guessing.upgrade()
                && let Some(making) = state.borrow_mut().making.as_mut()
            {
                making.guessed = Some(ms);
            }
        }),
        landed: Box::new(move |made| {
            if let (Some(ui), Some(state)) = (landing.0.upgrade(), landing.1.upgrade()) {
                landed(&ui, &state, made);
            }
        }),
    };
    match paste_as_soon(
        &store,
        engine.as_deref(),
        (id, key),
        towards,
        picked.as_deref(),
        awaited,
    ) {
        Asked::Done(done) => {
            ui.set_sheet_open(false);
            match done {
                Ok(()) => deliver(ui, state, Going::AtOnce),
                Err(refused) => complain(ui, refused.said()),
            }
        }
        Asked::Aside(ticket) => begin(ui, state, ticket, id, key),
    }
}

fn begin(ui: &Panel, state: &Rc<RefCell<State>>, ticket: Ticket, id: i64, key: &str) {
    let (weak, held) = (ui.as_weak(), Rc::downgrade(state));
    let making = Making::new(ticket, id, key, move || {
        if let (Some(ui), Some(state)) = (weak.upgrade(), held.upgrade()) {
            tick(&ui, &state);
        }
    });
    ui.set_sheet_cancel_said(crate::say::say(panel::FORM_CANCEL).into());
    ui.set_sheet_making(key.into());
    state.borrow_mut().making = Some(making);
}

fn tick(ui: &Panel, state: &Rc<RefCell<State>>) {
    let look = {
        let held = state.borrow();
        let Some(making) = held.making.as_ref() else {
            return;
        };
        making.look()
    };
    ui.set_sheet_busy(look.busy);
    ui.set_sheet_slow(look.slow);
    ui.set_sheet_progress(look.progress);
    ui.set_sheet_wait(forming::wait_said(look.left).into());
}

fn ended(ui: &Panel, state: &Rc<RefCell<State>>) -> Option<Making> {
    let making = state.borrow_mut().making.take()?;
    making.ticking.stop();
    ui.set_sheet_making(Default::default());
    ui.set_sheet_busy(false);
    ui.set_sheet_slow(false);
    ui.set_sheet_progress(0.0);
    ui.set_sheet_wait(Default::default());
    Some(making)
}

fn cancel(ui: &Panel, state: &Rc<RefCell<State>>) {
    if let Some(making) = ended(ui, state) {
        forming::cancel(making.ticket);
        note("a form that took long to make was given up before it was pasted");
    }
}

fn landed(ui: &Panel, state: &Rc<RefCell<State>>, formed: forming::Formed) {
    let Some(making) = ended(ui, state) else {
        return;
    };
    let still = ui.window().is_visible()
        && ui.get_sheet_open()
        && state.borrow().asking == Asking::Forms(making.id);
    if !still {
        note("a form was made after its menu had gone, so it was not pasted");
        return;
    }
    let store = state.borrow().store.clone();
    let engine = state.borrow().engine.clone();
    let done = paste_formed(&store, engine.as_deref(), making.key.as_str(), formed);
    ui.set_sheet_open(false);
    match done {
        Ok(()) => deliver(ui, state, Going::AtOnce),
        Err(refused) => complain(ui, refused.said()),
    }
}

pub(super) fn renew(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) {
    if !ui.get_sheet_open() || state.borrow().asking != Asking::Forms(id) {
        return;
    }
    let picked = picked_now(state, id);
    let rows = crate::handing::forms_answered(&state.borrow().store, id, picked.as_deref());
    if rows.is_empty() {
        return;
    }
    let current = ui
        .get_sheet_rows()
        .row_data(usize::try_from(ui.get_sheet_current()).unwrap_or(0))
        .map(|row| row.key);
    forming::renew_rows(&ui.get_sheet_rows(), rows.clone()).unwrap_or_else(|| {
        let at = current
            .and_then(|key| rows.iter().position(|row| row.key == key))
            .unwrap_or(0);
        ui.set_sheet_rows(ModelRc::from(Rc::new(slint::VecModel::from(rows))));
        ui.set_sheet_current(i32::try_from(at).unwrap_or(0));
    });
}
