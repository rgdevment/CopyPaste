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
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_nudge(move |dx, dy| {
            if let Some(ui) = ui.upgrade() {
                let balloon = state.borrow().balloon.clone();
                balloon.put_away();
                crate::showing::nudge(&ui, dx, dy);
                ui.invoke_settled();
            }
        });
        let state = self.state.clone();
        panel.on_let_go(move |row| {
            let balloon = state.borrow().balloon.clone();
            balloon.let_go(row);
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_stirred(move |index| {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            if index < 0 {
                state.borrow().pointing.stop();
                ui.set_hovered(-1);
                return;
            }
            let balloon = state.borrow().balloon.clone();
            balloon.pointed(&ui, index);
            let later = ui.as_weak();
            state
                .borrow()
                .pointing
                .start(slint::TimerMode::SingleShot, RESTS, move || {
                    if let Some(ui) = later.upgrade() {
                        ui.set_hovered(index);
                    }
                });
        });
    }
}
