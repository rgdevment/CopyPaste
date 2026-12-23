use super::*;

const TRIES: usize = 30;

impl App {
    pub(super) fn wire_moving(&self, panel: &Panel) {
        panel.on_ends_at(ends_at);
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_leap(move |how| {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            match how.as_str() {
                "first" => land(&ui, 0),
                "last" => to_the_last(&ui, &state),
                "up" => turn_page(&ui, &state, false),
                _ => turn_page(&ui, &state, true),
            }
        });
    }
}

pub(super) fn list_anew(ui: &Panel, state: &Rc<RefCell<State>>) {
    refresh(ui, state);
    ui.set_hovered(-1);
    ui.set_quiet(true);
    ui.set_rest_x(-1.0);
}

pub fn ends_at(text: slint::SharedString, at: i32) -> bool {
    usize::try_from(at).is_ok_and(|at| at >= text.len())
}

fn land(ui: &Panel, at: usize) {
    let at = i32::try_from(at).unwrap_or(i32::MAX);
    ui.invoke_choose_by_key(at);
    let at = ui.get_current();
    if at >= 0 {
        ui.invoke_bring_row(at);
        next_frame(ui, at, move |ui| settle(ui, at, TRIES));
    }
}

fn turn_page(ui: &Panel, state: &Rc<RefCell<State>>, down: bool) {
    let Some(rows) = state.borrow().rows.clone() else {
        return;
    };
    let Ok(from) = usize::try_from(ui.get_marked()) else {
        return;
    };
    let grid = ui.get_layout() == "image" && ui.get_way() != "rows";
    land(ui, rows.page_from(from, grid, ui.get_page_tall(), down));
}

fn to_the_last(ui: &Panel, state: &Rc<RefCell<State>>) {
    let Some(rows) = state.borrow().rows.clone() else {
        return;
    };
    let whole = rows.load_some();
    land(ui, rows.loaded().saturating_sub(1));
    let (at, held) = (ui.get_current(), Rc::downgrade(state));
    next_frame(ui, at, move |ui| {
        let Some(state) = held.upgrade() else {
            return;
        };
        let same = (state.borrow().rows.as_ref()).is_some_and(|now| Rc::ptr_eq(now, &rows));
        if same && whole {
            settle(ui, at, TRIES);
        } else if same {
            to_the_last(ui, &state);
        }
    });
}

fn settle(ui: &Panel, at: i32, tries: usize) {
    if tries == 0 || ui.invoke_in_sight(at) {
        return;
    }
    ui.invoke_bring_row(at);
    next_frame(ui, at, move |ui| settle(ui, at, tries - 1));
}

fn next_frame(ui: &Panel, at: i32, then: impl FnOnce(&Panel) + 'static) {
    let weak = ui.as_weak();
    slint::Timer::single_shot(crate::showing::NEXT_FRAME, move || {
        if let Some(ui) = weak.upgrade()
            && ui.get_marked() == at
            && ui.window().is_visible()
            && !ui.get_rolling()
        {
            then(&ui);
        }
    });
}

#[cfg(test)]
#[path = "app_moving_test.rs"]
mod tests;
