use crate::bubble::{Pointed, head_of, left_behind, place, pointed, trimmed, worth};
use crate::kept::Bubble as Chosen;
use crate::placing::Area;
use crate::{Bubble, Panel};
use slint::ComponentHandle;
use std::cell::{Cell, OnceCell};
use std::sync::atomic::{AtomicBool, Ordering};

static TELLS: AtomicBool = AtomicBool::new(false);

pub fn tell_its_moves() {
    TELLS.store(true, Ordering::Relaxed);
}

static KEYS_GRANTED: AtomicBool = AtomicBool::new(false);

pub fn grant_keys() {
    KEYS_GRANTED.store(true, Ordering::Relaxed);
}

fn traced(what: &str) {
    if !TELLS.load(Ordering::Relaxed) {
        return;
    }
    const WANTED: [&str; 23] = [
        "runloop::fired",
        "change_tracker",
        "run_change_handlers",
        "DisplayLinkTarget",
        "display_link",
        "update_timers_and_animations",
        "activate_timers",
        "window_event",
        "user_event",
        "new_events",
        "about_to_wait",
        "handle_redraw",
        "handle_event",
        "draw_contents",
        "fn draw",
        "process_mouse_input",
        "process_key_input",
        "ensure_tree_instantiated",
        "update_animations",
        "invoke_settled",
        "balloon::",
        "showing::",
        "maybe_queue",
    ];
    let trace = std::backtrace::Backtrace::force_capture().to_string();
    let chain: Vec<String> = trace
        .lines()
        .filter_map(|line| {
            let (_, name) = line.trim_start().split_once(": ")?;
            let name = name.trim();
            WANTED.iter().any(|want| name.contains(want)).then(|| {
                let name = name.rsplit_once("::h").map_or(name, |(head, _)| head);
                name.rsplit("::")
                    .take(2)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect::<Vec<_>>()
                    .join("::")
            })
        })
        .collect();
    crate::note::note(&format!("the bubble {what} from {}", chain.join(" < ")));
}

fn told(what: &str) {
    if TELLS.load(Ordering::Relaxed) {
        crate::note::note(what);
    }
}

thread_local! {
    static QUIET: Cell<bool> = const { Cell::new(false) };
}

pub fn quiet_now() -> bool {
    QUIET.with(Cell::get)
}

pub struct Balloon {
    window: OnceCell<Bubble>,
    shown: Cell<Option<i32>>,
    under: Cell<Option<i32>>,
    away: Cell<bool>,
    placed: Cell<Option<(i32, i32, bool, i32)>>,
    resting: slint::Timer,
}

impl Default for Balloon {
    fn default() -> Self {
        Self {
            window: OnceCell::new(),
            shown: Cell::new(None),
            under: Cell::new(None),
            away: Cell::new(false),
            placed: Cell::new(None),
            resting: slint::Timer::default(),
        }
    }
}

impl Balloon {
    pub fn settled(&self, ui: &Panel, up: impl FnOnce(&Panel) + 'static) {
        let stays = self.showing().is_some_and(|id| still_worth(ui, id)) && !self.held_back(ui);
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

    pub fn pointed(&self, ui: &Panel, row: i32) {
        self.away.set(false);
        let was_under = self.under.replace(Some(row));
        match pointed(row, ui.get_marked(), was_under) {
            Pointed::Elsewhere => self.put_away(),
            Pointed::Back => ui.invoke_settled(),
            Pointed::Still => {}
        }
    }

    pub fn let_go(&self, row: i32) {
        if self.under.get() == Some(row) {
            self.under.set(None);
            self.put_away();
        }
    }

    pub fn unfocused(&self) {
        self.away.set(true);
        self.put_away();
    }

    pub fn focused(&self) {
        self.away.set(false);
    }

    fn held_back(&self, ui: &Panel) -> bool {
        (self.away.get() && !KEYS_GRANTED.load(Ordering::Relaxed))
            || left_behind(self.under.get(), ui.get_marked(), ui.get_hovered())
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
            if crate::here::BUBBLE_TAKES_KEYS && ui.window().is_visible() {
                crate::app::forward(ui);
            }
        }
        self.aim(ui, bubble);
        let quietly = crate::app::handle_of(bubble.window())
            .is_some_and(|handle| crate::here::show_quietly(handle, true));
        if !quietly && !first {
            let _ = bubble.show();
        }
        bubble.set_shown(true);
        if self.shown.replace(Some(id)).is_none() {
            told("the bubble showed");
        }
    }

    pub fn hide(&self) {
        if self.shown.take().is_none() {
            return;
        }
        let Some(bubble) = self.window.get() else {
            return;
        };
        traced("hides");
        bubble.set_shown(false);
        self.placed.set(None);
        let quietly = crate::app::handle_of(bubble.window())
            .is_some_and(|handle| crate::here::show_quietly(handle, false));
        if !quietly {
            let _ = bubble.hide();
        }
        told("the bubble hid");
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
        #[allow(clippy::cast_possible_truncation)]
        let now = (
            spot.x.round() as i32,
            spot.y.round() as i32,
            spot.tail_left,
            spot.tail_y.round() as i32,
        );
        if self.placed.replace(Some(now)) == Some(now) {
            return;
        }
        bubble.set_tail_left(spot.tail_left);
        #[allow(clippy::cast_possible_truncation)]
        bubble.set_tail_y((spot.tail_y / own) as f32);
        traced("moves");
        bubble
            .window()
            .set_position(slint::PhysicalPosition::new(now.0, now.1));
    }
}

pub fn still_worth(ui: &Panel, id: i32) -> bool {
    let at = ui.get_marked();
    ui.window().is_visible()
        && ui.get_shown() > 0.0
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
        told("the bubble waits: off");
        return;
    }
    let Some(card) = usize::try_from(ui.get_marked())
        .ok()
        .and_then(|at| slint::Model::row_data(&ui.get_cards(), at))
    else {
        return;
    };
    if !still_worth(ui, card.id) || balloon.held_back(ui) {
        told(&format!(
            "the bubble waits: visible {} shown {} lingering {} opened {} current {} marked {} expanded {} sheet {} naming {} layout {} way {} row {} anchor {} span {} scroll {} height {} away {} under {:?} hovered {}",
            ui.window().is_visible(),
            ui.get_shown(),
            ui.get_lingering(),
            ui.get_opened(),
            ui.get_current(),
            ui.get_marked(),
            ui.get_expanded(),
            ui.get_sheet_open(),
            ui.get_naming(),
            ui.get_layout(),
            ui.get_way(),
            ui.get_mark_row(),
            ui.get_mark_anchor(),
            ui.get_mark_span(),
            ui.get_scroll_y(),
            ui.get_viewport_height(),
            balloon.away.get(),
            balloon.under.get(),
            ui.get_hovered()
        ));
        return;
    }
    let Ok(Some(item)) = store.item(i64::from(card.id)) else {
        told("the bubble waits: no item");
        return;
    };
    let content = crate::here::content_of(&item, None);
    let Some(text) = content.text.as_deref() else {
        told("the bubble waits: no text");
        return;
    };
    if !worth(item.kind, text, shut_lines) {
        told(&format!(
            "the bubble waits: not worth {:?} {shut_lines}",
            item.kind
        ));
        return;
    }
    let chosen = kept.look.bubble;
    balloon.show(ui, card.id, text, chosen, kept);
}

#[cfg(test)]
#[path = "balloon_test.rs"]
mod tests;
