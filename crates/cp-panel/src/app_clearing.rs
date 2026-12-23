use super::*;
use crate::emptying::Span;
use crate::writer::{Emptied, Settled};

impl App {
    pub(super) fn wire_sweeping(&self, panel: &Panel) {
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_sweep_asked(move || {
            let Some(engine) = state.borrow().engine.clone() else {
                return;
            };
            let ui = ui.clone();
            engine.sweep_now(move |gone| {
                crate::note::tell(&format!("emptied {gone}"));
                let _ = ui.upgrade_in_event_loop(|panel| {
                    if panel.window().is_visible() {
                        panel.invoke_arrived(false);
                    }
                });
            });
        });
    }
}

pub(super) fn ask_to_empty(ui: &Panel, state: &Rc<RefCell<State>>) {
    let language = crate::say::current();
    let Ok(loose) = crate::emptying::loose_of(&state.borrow().store, now_ms()) else {
        complain(ui, crate::emptying::failed(language));
        return;
    };
    if loose.all == 0 {
        ui.set_can_empty(false);
        complain(ui, &crate::emptying::done(language, loose.pinned));
        return;
    }
    state.borrow_mut().asking = Asking::Emptying;
    ui.set_sheet_anchor(0.0);
    ui.set_sheet_span(0.0);
    ui.set_sheet_subject(crate::emptying::warning(language).into());
    ui.set_sheet_kind(Default::default());
    open_sheet(
        ui,
        crate::emptying::title(language),
        crate::emptying::rows(language, &loose),
    );
    ui.set_sheet_empties(true);
    arm_sheet(state, ui);
}

pub(super) fn ask_if_sure(ui: &Panel, state: &Rc<RefCell<State>>, key: &str) {
    let (language, now) = (crate::say::current(), now_ms());
    let loose = crate::emptying::loose_of(&state.borrow().store, now);
    match loose.map(|loose| crate::emptying::sure_of(language, &loose, key)) {
        Err(_) => complain(ui, crate::emptying::failed(language)),
        Ok(crate::emptying::Sure::Say(said)) => complain(ui, &said),
        Ok(crate::emptying::Sure::Skip) => {}
        Ok(crate::emptying::Sure::Ask(rows)) => {
            let Some(doomed) = doomed_by(state, key, now) else {
                complain(ui, crate::emptying::failed(language));
                return;
            };
            let mut held = state.borrow_mut();
            held.doomed = doomed;
            held.asking = Asking::Confirming;
            drop(held);
            open_sheet(ui, crate::emptying::sure_title(language), rows);
            ui.set_sheet_empties(true);
            ui.set_sheet_sure(true);
            arm_sheet(state, ui);
        }
    }
}

fn doomed_by(state: &Rc<RefCell<State>>, key: &str, now: i64) -> Option<Vec<cp_store::Seen>> {
    match state.borrow().store.loose_in(span_of(key, now)?) {
        Ok(doomed) => Some(doomed),
        Err(why) => {
            note(&format!("what would be emptied could not be read: {why}"));
            None
        }
    }
}

pub(super) fn empty_asked(ui: &Panel, state: &Rc<RefCell<State>>, key: &str) {
    let emptied = match span_of(key, now_ms()) {
        None => return,
        Some(Span::All) => Emptied::Everything,
        Some(_) => Emptied::APart,
    };
    let doomed = std::mem::take(&mut state.borrow_mut().doomed);
    if !state.borrow().writer.ask(What::Empty(emptied, doomed)) {
        emptied_out(ui, state, emptied, &Settled::Failed);
    }
}

pub(super) fn empty_from_settings(ui: &Panel, state: &Rc<RefCell<State>>, key: &str) {
    let (key, number) = cp_core::emptying::without_number(key);
    let emptied = Emptied::FromSettings(number);
    let asked = doomed_by(state, key, now_ms())
        .is_some_and(|doomed| state.borrow().writer.ask(What::Empty(emptied, doomed)));
    if !asked {
        emptied_out(ui, state, emptied, &Settled::Failed);
    }
}

pub(super) fn emptied_out(
    ui: &Panel,
    state: &Rc<RefCell<State>>,
    emptied: Emptied,
    settled: &Settled,
) {
    let language = crate::say::current();
    if let Emptied::FromSettings(Some(number)) = emptied {
        let done = matches!(settled, Settled::Cleared(_));
        crate::note::tell(&cp_core::emptying::answer(number, done));
    }
    let Settled::Cleared(gone) = settled else {
        crate::note::trouble(
            cp_core::trouble::Trouble::Unemptied,
            "the history was not emptied",
        );
        if !matches!(emptied, Emptied::FromSettings(_)) {
            settling::say(ui, state, crate::emptying::failed(language));
        }
        return;
    };
    note(&format!("{gone} unpinned items were emptied out"));
    crate::note::tell(&format!("emptied {gone}"));
    crate::note::well(cp_core::trouble::Trouble::Unemptied);
    crate::copies::drop_private(&crate::copies::root());
    let left = state.borrow().store.loose_and_pinned();
    let said = match (emptied, left) {
        (Emptied::FromSettings(_), _) => return,
        (Emptied::Everything, Ok((0, pinned))) => crate::emptying::done(language, pinned),
        _ => crate::emptying::cleared(language, i64::try_from(*gone).unwrap_or(i64::MAX)),
    };
    if ui.window().is_visible() {
        complain(ui, &said);
    }
}

#[cfg(test)]
#[path = "app_clearing_test.rs"]
mod tests;
