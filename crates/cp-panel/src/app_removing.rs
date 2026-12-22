use super::*;

pub(super) fn pin_now(ui: &Panel, state: &Rc<RefCell<State>>, id: i64, on: bool) {
    let pinned = state.borrow().store.set_pinned(id, on, now_ms());
    keeping_place(ui, state);
    if let Err(why) = pinned {
        let what = if on { "pinned" } else { "unpinned" };
        note(&format!("{id} could not be {what}: {why}"));
        complain(ui, crate::excuse::cannot_pin(on));
    }
}

pub(super) fn remove_asked(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) {
    let pinned = state.borrow().store.pinned_of(id);
    match pinned {
        Ok(Some(true)) => {}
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
    let store = state.borrow().store.clone();
    let private = crate::reaching::is_private(&store, id);
    let removed = store.mark_deleted(id, now_ms());
    if removed.is_ok() {
        if private {
            crate::copies::drop_private(&crate::copies::root());
        }
        crate::forming::forget(id);
    }
    keeping_place(ui, state);
    if let Err(why) = removed {
        note(&format!("{id} could not be deleted: {why}"));
        complain(ui, crate::excuse::cannot_remove());
    }
}

fn card_of(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) -> Option<(i32, crate::Card)> {
    let at = state.borrow().rows.as_ref()?.index_of(id)?;
    let card = ui.get_cards().row_data(at)?;
    let at = i32::try_from(at).ok()?;
    (i64::from(card.id) == id).then_some((at, card))
}
