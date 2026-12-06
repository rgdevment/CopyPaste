use super::*;

impl App {
    pub(super) fn wire_widening(&self, panel: &Panel) {
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_widen(move |index| {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            let state = state.borrow();
            let loaded = state.rows.as_ref().map_or(0, |rows| rows.loaded());
            crate::widening::widen(&ui, &state.store, loaded, index);
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_settled(move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            let mine = Rc::downgrade(&state);
            let balloon = state.borrow().balloon.clone();
            balloon.settled(&ui, move |ui| {
                let Some(state) = mine.upgrade() else {
                    return;
                };
                let held = state.borrow();
                let (kept, lines) = (held.kept.get(), held.metrics.shut_lines);
                crate::balloon::bubble_up(ui, &held.balloon, kept, &held.store, lines);
            });
        });
    }
}
