use crate::bubble::{LOOKS, head_of, place, trimmed, worth};
use crate::kept::Bubble as Chosen;
use crate::placing::Area;
use crate::{Bubble, Panel};
use slint::ComponentHandle;
use std::cell::{Cell, OnceCell};

thread_local! {
    static QUIET: Cell<bool> = const { Cell::new(false) };
}

pub fn quiet_now() -> bool {
    QUIET.with(Cell::get)
}

pub struct Balloon {
    window: OnceCell<Bubble>,
    shown: Cell<Option<i32>>,
    watching: slint::Timer,
    resting: slint::Timer,
}

impl Default for Balloon {
    fn default() -> Self {
        Self {
            window: OnceCell::new(),
            shown: Cell::new(None),
            watching: slint::Timer::default(),
            resting: slint::Timer::default(),
        }
    }
}

impl Balloon {
    pub fn settled(&self, ui: &Panel, up: impl FnOnce(&Panel) + 'static) {
        let stays = self.showing().is_some_and(|id| still_worth(ui, id));
        if !stays {
            self.hide();
        } else if let Some(bubble) = self.window.get() {
            self.aim(ui, bubble);
        }
        let later = ui.as_weak();
        let mut up = Some(up);
        self.resting.start(
            slint::TimerMode::SingleShot,
            crate::bubble::RESTS,
            move || {
                if let (Some(ui), Some(up)) = (later.upgrade(), up.take()) {
                    up(&ui);
                }
            },
        );
    }

    pub fn put_away(&self) {
        self.resting.stop();
        self.hide();
    }

    pub fn showing(&self) -> Option<i32> {
        self.shown.get()
    }

    pub fn show(&self, ui: &Panel, id: i32, text: &str, chosen: Chosen, kept: crate::kept::Kept) {
        let Some(bubble) = self.window() else {
            return;
        };
        crate::app::dress_theme(bubble.global::<crate::Theme>(), kept);
        let shown = trimmed(text);
        bubble.set_head(head_of(crate::say::current(), text).into());
        bubble.set_text(shown.into());
        bubble.set_hue(chosen.color.as_str().into());
        bubble.set_corner(chosen.shape.radius());
        bubble.set_points(chosen.shape.points());
        bubble.set_words_size(chosen.size.font());
        bubble.set_wide(chosen.size.width());
        let first = crate::app::handle_of(bubble.window()).is_none();
        if first {
            bubble
                .window()
                .set_position(slint::PhysicalPosition::new(-32_000, -32_000));
            QUIET.with(|quiet| quiet.set(true));
            let opened = bubble.show();
            QUIET.with(|quiet| quiet.set(false));
            if let Err(why) = opened {
                crate::note::note(&format!("the bubble could not be shown: {why}"));
                return;
            }
            if let Some(handle) = crate::app::handle_of(bubble.window()) {
                crate::here::clicks_activate(handle, false);
            }
        }
        self.aim(ui, bubble);
        let quietly = crate::app::handle_of(bubble.window())
            .is_some_and(|handle| crate::here::show_quietly(handle, true));
        if !quietly && !first {
            let _ = bubble.show();
        }
        self.shown.set(Some(id));
        let later = ui.as_weak();
        let watched = id;
        self.watching
            .start(slint::TimerMode::Repeated, LOOKS, move || {
                if let Some(ui) = later.upgrade()
                    && !still_worth(&ui, watched)
                {
                    ui.invoke_settled();
                }
            });
    }

    pub fn hide(&self) {
        self.watching.stop();
        if self.shown.take().is_none() {
            return;
        }
        let Some(bubble) = self.window.get() else {
            return;
        };
        let quietly = crate::app::handle_of(bubble.window())
            .is_some_and(|handle| crate::here::show_quietly(handle, false));
        if !quietly {
            let _ = bubble.hide();
        }
    }

    fn window(&self) -> Option<&Bubble> {
        if let Some(bubble) = self.window.get() {
            return Some(bubble);
        }
        QUIET.with(|quiet| quiet.set(true));
        let made = Bubble::new();
        QUIET.with(|quiet| quiet.set(false));
        match made {
            Ok(bubble) => Some(self.window.get_or_init(|| bubble)),
            Err(why) => {
                crate::note::note(&format!("the bubble could not be drawn: {why}"));
                None
            }
        }
    }

    fn aim(&self, ui: &Panel, bubble: &Bubble) {
        let window = ui.window();
        let scale = f64::from(window.scale_factor());
        let at = window.position();
        let size = window.size();
        let panel = Area {
            left: f64::from(at.x),
            top: f64::from(at.y),
            right: f64::from(at.x) + f64::from(size.width),
            bottom: f64::from(at.y) + f64::from(size.height),
        };
        let card = f64::from(ui.get_list_top())
            + f64::from(ui.get_mark_anchor())
            + f64::from(ui.get_scroll_y())
            + f64::from(ui.get_mark_span()) / 2.0;
        let middle = panel.top + card.clamp(0.0, f64::from(size.height) / scale) * scale;
        let screen = crate::app::handle_of(window)
            .and_then(crate::here::screen_of)
            .map_or(
                Area {
                    left: f64::from(i32::MIN / 2),
                    top: f64::from(i32::MIN / 2),
                    right: f64::from(i32::MAX / 2),
                    bottom: f64::from(i32::MAX / 2),
                },
                |screen| screen.area,
            );
        let own = f64::from(bubble.window().scale_factor());
        let wanted = (
            f64::from(bubble.get_wide()) * own,
            f64::from(bubble.get_wanted_height()) * own,
        );
        let spot = place(panel, middle, wanted, screen, own);
        bubble.set_tail_left(spot.tail_left);
        #[allow(clippy::cast_possible_truncation)]
        bubble.set_tail_y((spot.tail_y / own) as f32);
        #[allow(clippy::cast_possible_truncation)]
        bubble.window().set_position(slint::PhysicalPosition::new(
            spot.x.round() as i32,
            spot.y.round() as i32,
        ));
    }
}

pub fn still_worth(ui: &Panel, id: i32) -> bool {
    let at = ui.get_marked();
    ui.window().is_visible()
        && !ui.get_lingering()
        && !(ui.get_opened() && at == ui.get_current())
        && !ui.get_expanded()
        && !ui.get_sheet_open()
        && ui.get_naming() < 0
        && !(ui.get_layout() == "image" && ui.get_way() != "rows")
        && at >= 0
        && in_view(ui, at)
        && usize::try_from(at)
            .ok()
            .and_then(|at| slint::Model::row_data(&ui.get_cards(), at))
            .is_some_and(|card| card.id == id)
}

fn in_view(ui: &Panel, at: i32) -> bool {
    ui.get_mark_row() == at
        && in_sight(
            ui.get_mark_anchor() + ui.get_scroll_y(),
            ui.get_mark_span(),
            ui.get_viewport_height(),
        )
}

pub fn in_sight(top: f32, span: f32, height: f32) -> bool {
    let middle = top + span / 2.0;
    span > 0.0 && middle >= 0.0 && middle < height
}

pub fn bubble_up(
    ui: &Panel,
    balloon: &Balloon,
    kept: crate::kept::Kept,
    store: &cp_store::Store,
    shut_lines: i32,
) {
    if !kept.look.bubble.on {
        return;
    }
    let Some(card) = usize::try_from(ui.get_marked())
        .ok()
        .and_then(|at| slint::Model::row_data(&ui.get_cards(), at))
    else {
        return;
    };
    if !still_worth(ui, card.id) {
        return;
    }
    let Ok(Some(item)) = store.item(i64::from(card.id)) else {
        return;
    };
    let content = crate::here::content_of(&item, None);
    let Some(text) = content.text.as_deref() else {
        return;
    };
    if !worth(item.kind, text, shut_lines) {
        return;
    }
    let chosen = kept.look.bubble;
    balloon.show(ui, card.id, text, chosen, kept);
}

#[cfg(test)]
#[path = "balloon_test.rs"]
mod tests;
