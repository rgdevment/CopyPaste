use super::*;
use cp_core::paste::Failure;

pub fn wire(panel: &Panel, state: &Rc<RefCell<State>>) {
    let (ui, state) = (panel.as_weak(), state.clone());
    panel.on_grant_taken(move || {
        if let Some(ui) = ui.upgrade()
            && crate::granting::take(&ui) == crate::granting::Took::Opened
        {
            step_aside(&ui, &state, Leaving::Away);
        }
    });
    let ui = panel.as_weak();
    panel.on_grant_put_away(move || {
        if let Some(ui) = ui.upgrade() {
            crate::granting::put_away(&ui);
        }
    });
}

pub fn unpasted(ui: &Panel, state: &Rc<RefCell<State>>, ahead: isize, why: Failure, going: Going) {
    let _ = state
        .borrow()
        .ahead
        .compare_exchange(0, ahead, Ordering::Relaxed, Ordering::Relaxed);
    let said = crate::excuse::why_not(why, crate::say::current());
    note(&format!(
        "it stays on the clipboard, unpasted: {why:?}: {said}"
    ));
    stop_lingering(ui, &state.borrow().lingering);
    state.borrow_mut().behind = true;
    if ui.show().is_err() {
        return;
    }
    forward(ui);
    appear(ui);
    watch_leaving(ui, state);
    if !crate::granting::offered(why) {
        return complain(ui, said);
    }
    if going == Going::AtOnce {
        return offer_to_grant(ui);
    }
    // the strip moves the cards, and a double click still owes its second one
    let weak = ui.as_weak();
    let lasts = crate::showing::lingering_for(here::double_click());
    slint::Timer::single_shot(lasts, move || {
        if let Some(ui) = weak.upgrade().filter(|ui| ui.window().is_visible()) {
            offer_to_grant(&ui);
        }
    });
}

fn offer_to_grant(ui: &Panel) {
    crate::granting::show(ui);
    ui.invoke_reopened();
}
