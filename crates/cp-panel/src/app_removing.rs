use super::*;

pub(super) fn remove_asked(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) {
    let Some((at, card)) = card_of(ui, state, id).filter(|(_, card)| card.pinned) else {
        remove_now(ui, state, id);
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
    crate::forming::forget(id);
    if let Err(why) = state.borrow().store.mark_deleted(id, now_ms()) {
        note(&format!("{id} could not be deleted: {why}"));
    }
    keeping_place(ui, state);
}

fn card_of(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) -> Option<(i32, crate::Card)> {
    let at = state.borrow().rows.as_ref()?.index_of(id)?;
    let card = ui.get_cards().row_data(at)?;
    let at = i32::try_from(at).ok()?;
    (i64::from(card.id) == id).then_some((at, card))
}
