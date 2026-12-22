use super::*;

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
                    if panel.window().is_visible() && !panel.get_sheet_open() {
                        panel.invoke_arrived();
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
    let language = crate::say::current();
    let loose = crate::emptying::loose_of(&state.borrow().store, now_ms());
    match loose.map(|loose| crate::emptying::sure_of(language, &loose, key)) {
        Err(_) => complain(ui, crate::emptying::failed(language)),
        Ok(crate::emptying::Sure::Say(said)) => complain(ui, &said),
        Ok(crate::emptying::Sure::Skip) => {}
        Ok(crate::emptying::Sure::Ask(rows)) => {
            state.borrow_mut().asking = Asking::Confirming;
            open_sheet(ui, crate::emptying::sure_title(language), rows);
            ui.set_sheet_empties(true);
            ui.set_sheet_sure(true);
            arm_sheet(state, ui);
        }
    }
}

pub(super) fn empty_asked(ui: &Panel, state: &Rc<RefCell<State>>, span: crate::emptying::Span) {
    let language = crate::say::current();
    let Some(gone) = empty_out(ui, state, span) else {
        complain(ui, crate::emptying::failed(language));
        return;
    };
    if span != crate::emptying::Span::All {
        complain(ui, &crate::emptying::cleared(language, gone));
        return;
    }
    let pinned = state
        .borrow()
        .store
        .loose_and_pinned()
        .map_or(0, |(_, pinned)| pinned);
    complain(ui, &crate::emptying::done(language, pinned));
}

pub(super) fn empty_out(
    ui: &Panel,
    state: &Rc<RefCell<State>>,
    span: crate::emptying::Span,
) -> Option<i64> {
    let store = state.borrow().store.clone();
    let now = now_ms();
    let cleared = match span {
        crate::emptying::Span::All => store.clear_all_unpinned(now),
        crate::emptying::Span::Since(cutoff) => store.clear_since(cutoff, now),
        crate::emptying::Span::Kind(kind) => store.clear_kind(kind, now),
    };
    let emptied = match cleared {
        Ok(gone) => {
            note(&format!("{gone} unpinned items were emptied out"));
            crate::note::tell(&format!("emptied {gone}"));
            crate::copies::drop_private(&crate::copies::root());
            Some(i64::try_from(gone).unwrap_or(i64::MAX))
        }
        Err(why) => {
            crate::note::trouble(
                cp_core::trouble::Trouble::Unemptied,
                &format!("the history could not be emptied: {why}"),
            );
            None
        }
    };
    refresh(ui, state);
    emptied
}
