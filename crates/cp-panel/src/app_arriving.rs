use super::*;

impl App {
    pub(super) fn wire_arriving(&self, panel: &Panel) {
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_arrived(move |keeps_the_mark| {
            if let Some(ui) = ui.upgrade() {
                arrived(&ui, &state, keeps_the_mark);
            }
        });
    }
}

fn arrived(ui: &Panel, state: &Rc<RefCell<State>>, keeps_the_mark: bool) {
    let busy = busy(ui);
    if busy || keeps_the_mark {
        state.borrow_mut().behind = true;
    }
    if !busy {
        catch_up(ui, state);
    }
}

pub(super) fn freed(ui: &Panel, state: &Rc<RefCell<State>>) {
    let behind = state.borrow().behind;
    if behind && ui.window().is_visible() && !ui.get_rolling() && !busy(ui) {
        catch_up(ui, state);
    }
}

pub(super) fn busy(ui: &Panel) -> bool {
    ui.get_expanded() || answering(ui)
}

pub(super) fn answering(ui: &Panel) -> bool {
    ui.get_sheet_open() || ui.get_tags_open() || naming_in_sight(ui)
}

fn naming_in_sight(ui: &Panel) -> bool {
    let naming = i64::from(ui.get_naming());
    naming != -1
        && (0..ui.get_cards().row_count())
            .filter_map(|at| i32::try_from(at).ok())
            .any(|at| ui.invoke_in_sight(at) && id_at(ui, at) == Some(naming))
}

fn catch_up(ui: &Panel, state: &Rc<RefCell<State>>) {
    if !ui.get_rolling() {
        hold_the_marked(ui);
    }
    let held = ui.get_current();
    let (id, opened) = (id_at(ui, held), ui.get_opened());
    keeping_place(ui, state);
    let now = ui.get_current();
    if id.is_none() || id_at(ui, now) != id {
        return;
    }
    if opened {
        ui.set_opened(true);
        ui.invoke_moved(now);
    }
    let grid = ui.get_layout() == "image" && ui.get_way() != "rows";
    if !grid {
        ui.invoke_bring_row(now);
    }
}

fn hold_the_marked(ui: &Panel) {
    let hovered = ui.get_hovered();
    if hovered < 0 {
        return;
    }
    if hovered != ui.get_current() && id_at(ui, hovered).is_some() {
        ui.set_current(hovered);
        ui.set_opened(false);
    }
    ui.set_hovered(-1);
    ui.set_quiet(true);
    ui.set_rest_x(-1.0);
}

#[cfg(test)]
#[path = "app_arriving_test.rs"]
mod tests;
