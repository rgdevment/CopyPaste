use super::*;
use cp_store::Seen;

#[derive(Clone, Copy)]
pub(super) enum Touched {
    Gone(Seen),
    Pinned(Seen, bool),
}

impl Touched {
    pub(super) fn id(self) -> i64 {
        match self {
            Self::Gone(seen) | Self::Pinned(seen, _) => seen.id,
        }
    }
}

pub(super) fn in_place(ui: &Panel, state: &Rc<RefCell<State>>, touched: &[Touched]) {
    let Some(rows) = state.borrow().rows.clone() else {
        return keeping_place(ui, state);
    };
    let mut listed = true;
    let mut next_is_chosen = false;
    for one in touched {
        match *one {
            Touched::Gone(seen) => next_is_chosen |= let_go(ui, &rows, seen),
            Touched::Pinned(seen, false) if rows.only_pinned() => {
                next_is_chosen |= let_go(ui, &rows, seen);
            }
            Touched::Pinned(seen, on) => listed &= rows.pinned(seen, on),
        }
    }
    if !listed || rows.loaded() == 0 {
        return keeping_place(ui, state);
    }
    if next_is_chosen && ui.get_hovered() < 0 {
        at_once(ui, || ui.invoke_moved(ui.get_current()));
    }
    tagging::recount(state);
    ui.invoke_settled();
}

pub(super) fn bring_into_view(ui: &Panel, state: &Rc<RefCell<State>>, index: usize) {
    let Some(rows) = state.borrow().rows.clone() else {
        return;
    };
    rows.open_at(ui.get_opened().then_some(index));
    let (tall, stands) = (ui.get_viewport_height(), -ui.invoke_exact_top());
    let Some(wanted) = rows.reveal_of(index, stands, tall) else {
        return;
    };
    let off = wanted - stands;
    ui.set_scroll_y(if off.abs() < tall {
        ui.get_scroll_y() + off
    } else {
        wanted
    });
}

fn keep_the_next_in_sight(ui: &Panel, rows: &Rows, next: usize) {
    let cut = -ui.get_first_above();
    if rows.span_of(next).is_some_and(|(_, tall)| tall <= cut) {
        at_once(ui, || ui.set_scroll_y(ui.get_scroll_y() + cut));
        ui.set_first_above(0.0);
    }
}

fn at_once(ui: &Panel, move_the_list: impl FnOnce()) {
    let gliding = ui.get_gliding();
    ui.set_gliding(false);
    move_the_list();
    ui.set_gliding(gliding);
}

fn let_go(ui: &Panel, rows: &Rc<Rows>, seen: Seen) -> bool {
    let chosen = ui.get_current();
    let in_sight = ui.invoke_in_sight(chosen);
    let Some(at) = rows.forget(seen) else {
        return false;
    };
    let gone = i32::try_from(at).unwrap_or(i32::MAX);
    let (first, last) = (ui.get_first_seen(), ui.get_last_seen());
    if gone < first {
        ui.set_first_seen(first - 1);
    }
    if gone < last {
        ui.set_last_seen(last - 1);
    }
    if gone == first && ui.get_scroll_y() < 0.0 {
        keep_the_next_in_sight(ui, rows, at);
    }
    ui.set_grid_lines(ModelRc::from(crate::paired::Paired::over(rows.clone())));
    let left = i32::try_from(rows.loaded()).unwrap_or(i32::MAX);
    if gone < chosen {
        ui.set_current(chosen - 1);
    } else if gone == chosen {
        ui.set_opened(false);
        ui.set_expanded(false);
        ui.set_current(chosen.min(left - 1));
    }
    if ui.get_hovered() >= 0 {
        look_under_the_pointer(ui);
    }
    gone == chosen && in_sight
}

fn look_under_the_pointer(ui: &Panel) {
    let weak = ui.as_weak();
    slint::Timer::single_shot(NEXT_FRAME, move || {
        if let Some(ui) = weak.upgrade()
            && ui.get_hovered() >= 0
            && !ui.get_rolling()
        {
            ui.invoke_look_under();
        }
    });
}

#[cfg(test)]
#[path = "app_staying_test.rs"]
mod tests;
