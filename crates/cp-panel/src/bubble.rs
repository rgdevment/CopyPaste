use crate::kept::Bubble as Chosen;
use crate::placing::Area;
use crate::say::Language;
use crate::{Bubble, Panel};
use cp_core::kind::Kind;
use cp_core::words::panel;
use slint::ComponentHandle;
use std::cell::{Cell, OnceCell};
use std::time::Duration;

pub const RESTS: Duration = Duration::from_millis(380);
pub const LOOKS: Duration = Duration::from_millis(120);
pub const MOST_CHARS: usize = 4_000;
const SHUT_CHARS_PER_LINE: usize = 52;
const GAP: f64 = 8.0;
const EDGE: f64 = 8.0;
const TAIL_ROOM: f64 = 24.0;

thread_local! {
    static QUIET: Cell<bool> = const { Cell::new(false) };
}

pub fn quiet_now() -> bool {
    QUIET.with(Cell::get)
}

pub fn worth(kind: Option<Kind>, text: &str, shut_lines: i32) -> bool {
    if !matches!(kind, None | Some(Kind::Text | Kind::Code | Kind::Json)) {
        return false;
    }
    let said = text.trim();
    let shut = usize::try_from(shut_lines.max(1)).unwrap_or(1);
    said.lines().count() > shut || said.chars().count() > SHUT_CHARS_PER_LINE * shut
}

pub fn lines_in(text: &str) -> i64 {
    i64::try_from(text.trim().lines().count().max(1)).unwrap_or(i64::MAX)
}

pub fn trimmed(text: &str) -> String {
    let said = text.trim();
    match said.char_indices().nth(MOST_CHARS) {
        Some((cut, _)) => format!("{}…", &said[..cut]),
        None => said.to_owned(),
    }
}

pub fn head_of(language: Language, text: &str) -> String {
    language.count(panel::BUBBLE_LINES, lines_in(text), &[])
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub tail_left: bool,
    pub tail_y: f64,
}

pub fn place(panel: Area, card_middle: f64, size: (f64, f64), screen: Area, unit: f64) -> Spot {
    let (width, height) = size;
    let gap = GAP * unit;
    let edge = EDGE * unit;
    let right = panel.right + gap;
    let left = panel.left - gap - width;
    let tail_left = right + width <= screen.right || left < screen.left;
    let x = if tail_left { right } else { left };
    let y = (card_middle - TAIL_ROOM * unit)
        .min(screen.bottom - edge - height)
        .max(screen.top + edge);
    Spot {
        x: x.min(screen.right - width).max(screen.left),
        y,
        tail_left,
        tail_y: (card_middle - y).clamp(0.0, height),
    }
}

pub struct Balloon {
    window: OnceCell<Bubble>,
    shown: Cell<Option<i32>>,
    watching: slint::Timer,
}

impl Default for Balloon {
    fn default() -> Self {
        Self {
            window: OnceCell::new(),
            shown: Cell::new(None),
            watching: slint::Timer::default(),
        }
    }
}

impl Balloon {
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
            + f64::from(ui.get_sheet_anchor())
            + f64::from(ui.get_scroll_y())
            + f64::from(ui.get_sheet_span()) / 2.0;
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
    let at = ui.get_current();
    ui.window().is_visible()
        && !ui.get_lingering()
        && !ui.get_opened()
        && !ui.get_expanded()
        && !ui.get_sheet_open()
        && ui.get_naming() < 0
        && !(ui.get_layout() == "image" && ui.get_way() != "rows")
        && at >= 0
        && usize::try_from(at)
            .ok()
            .and_then(|at| slint::Model::row_data(&ui.get_cards(), at))
            .is_some_and(|card| card.id == id)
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
    let Some(card) = usize::try_from(ui.get_current())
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
#[path = "bubble_test.rs"]
mod tests;
