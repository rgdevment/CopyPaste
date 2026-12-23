use super::*;
use crate::writer::Settled;
use cp_store::Seen;

pub(super) fn pin_now(ui: &Panel, state: &Rc<RefCell<State>>, id: i64, on: bool) {
    if !ask_about(state, id, |seen| What::Pin(seen, on)) {
        keeping_place(ui, state);
        complain(ui, crate::excuse::cannot_pin(on));
    }
}

pub(super) fn remove_asked(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) {
    let pinned = state.borrow().store.pinned_of(id);
    match pinned {
        Ok(Some(true)) => {}
        Ok(Some(false)) if state.borrow().writer.will_pin(id) => {}
        Ok(Some(false)) => return remove_now(ui, state, id),
        Ok(None) => return keeping_place(ui, state),
        Err(why) => {
            note(&format!("{id} could not be looked up to delete it: {why}"));
            return complain(ui, crate::excuse::cannot_remove());
        }
    }
    let Some((at, card)) = card_of(ui, state, id).or_else(|| {
        keeping_place(ui, state);
        card_of(ui, state, id)
    }) else {
        return;
    };
    let language = crate::say::current();
    state.borrow_mut().asking = Asking::Removing(id);
    if at != ui.get_current() {
        ui.set_opened(false);
        ui.set_current(at);
        ui.invoke_moved(at);
    }
    ui.set_hovered(-1);
    ui.set_sheet_subject(slint::format!("{} · {}", card.title, card.source));
    ui.set_sheet_kind(card.kind.clone());
    open_sheet(
        ui,
        crate::removing::title(language),
        crate::removing::rows(language),
    );
    ui.set_sheet_empties(true);
    ui.set_sheet_sure(true);
    arm_sheet(state, ui);
}

pub(super) fn remove_now(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) {
    let private = crate::reaching::is_private(&state.borrow().store, id);
    if !ask_about(state, id, |seen| What::Remove { seen, private }) {
        keeping_place(ui, state);
        complain(ui, crate::excuse::cannot_remove());
    }
}

pub(super) fn removed(
    ui: &Panel,
    state: &Rc<RefCell<State>>,
    seen: Seen,
    private: bool,
    settled: &Settled,
) -> bool {
    match settled {
        Settled::Done => {
            if private {
                crate::copies::drop_private(&crate::copies::root());
            }
            crate::forming::forget(seen.id);
            true
        }
        Settled::Gone if !still_kept(state, seen) => true,
        _ => {
            settling::say(ui, state, crate::excuse::cannot_remove());
            false
        }
    }
}

fn still_kept(state: &Rc<RefCell<State>>, seen: Seen) -> bool {
    let now = state.borrow().store.seen_of(seen.id).ok().flatten();
    now.is_some_and(|now| now.created_at == seen.created_at)
}

fn card_of(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) -> Option<(i32, crate::Card)> {
    let at = state.borrow().rows.as_ref()?.index_of(id)?;
    let card = ui.get_cards().row_data(at)?;
    let at = i32::try_from(at).ok()?;
    (i64::from(card.id) == id).then_some((at, card))
}
