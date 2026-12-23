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
            super::arriving::freed(&ui, &state);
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
            if index >= 0 {
                let balloon = state.borrow().balloon.clone();
                balloon.pointed(&ui, index);
            }
            ui.set_hovered(index.max(-1));
        });
        let state = self.state.clone();
        panel.on_row_at(move |y| {
            let state = state.borrow();
            let row = state.rows.as_ref().and_then(|rows| rows.row_at(y));
            row.and_then(|at| i32::try_from(at).ok()).unwrap_or(-1)
        });
        self.wire_rail(panel);
        let ui = self.ui.clone();
        panel.on_look_again(move |x, y| {
            if let Some(ui) = ui.upgrade() {
                let position = slint::LogicalPosition::new(x, y);
                ui.window()
                    .dispatch_event(slint::platform::WindowEvent::PointerMoved { position });
            }
        });
    }

    fn wire_rail(&self, panel: &Panel) {
        let state = self.state.clone();
        panel.on_row_top(move |at| {
            let state = state.borrow();
            let at = usize::try_from(at).unwrap_or(0);
            let span = state.rows.as_ref().and_then(|rows| rows.span_of(at));
            span.map_or(0.0, |(top, _)| top)
        });
        let state = self.state.clone();
        panel.on_standing_at(move |grid, first, above, visible, total, _| {
            let state = state.borrow();
            let stands = state.rows.as_ref().map(|rows| {
                let first = usize::try_from(first).unwrap_or(0);
                rows.standing(grid, first, above, visible, total)
            });
            let stands = stands.unwrap_or_default();
            crate::Standing {
                share: stands.share,
                knob: stands.knob,
            }
        });
        let state = self.state.clone();
        panel.on_aim_at(move |grid, share, visible, total| {
            let rows = state.borrow().rows.clone();
            rows.map(|rows| rows.aim(grid, share, visible, total))
                .unwrap_or_default()
        });
    }
}
