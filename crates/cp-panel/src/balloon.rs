use crate::bubble::{Pointed, head_of, left_behind, place, pointed, trimmed, worth};
use crate::kept::Bubble as Chosen;
use crate::placing::Area;
use crate::{Bubble, Panel};
use slint::ComponentHandle;
use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

static TELLS: AtomicBool = AtomicBool::new(false);

pub fn tell_its_moves() {
    TELLS.store(true, Ordering::Relaxed);
}

static KEYS_GRANTED: AtomicBool = AtomicBool::new(false);

pub fn grant_keys() {
    KEYS_GRANTED.store(true, Ordering::Relaxed);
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
    inner: Rc<Inner>,
}

pub struct Inner {
    window: OnceCell<Bubble>,
    shown: Cell<Option<i32>>,
    drawn: Cell<bool>,
    aims: Cell<bool>,
    under: Cell<Option<i32>>,
    away: Cell<bool>,
    placed: Cell<Option<(i32, i32, bool, i32)>>,
    born: Cell<bool>,
    waiting: Cell<bool>,
    resting: slint::Timer,
    acting: slint::Timer,
    panel: RefCell<Option<slint::Weak<Panel>>>,
}

impl Default for Balloon {
    fn default() -> Self {
        Self {
            inner: Rc::new(Inner {
                window: OnceCell::new(),
                shown: Cell::new(None),
                drawn: Cell::new(false),
                aims: Cell::new(false),
                under: Cell::new(None),
                away: Cell::new(false),
                placed: Cell::new(None),
                born: Cell::new(false),
                waiting: Cell::new(false),
                resting: slint::Timer::default(),
                acting: slint::Timer::default(),
                panel: RefCell::new(None),
            }),
        }
    }
}

impl std::ops::Deref for Balloon {
    type Target = Inner;

    fn deref(&self) -> &Inner {
        &self.inner
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    Nothing,
    Hide,
    Aim,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whereabouts {
    There,
    Coming,
    Elsewhere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Birth {
    Ready,
    Open,
    Dress,
    Wait,
}

pub fn birth(born: bool, window: Whereabouts, dressed_first: bool) -> Birth {
    if born || (window == Whereabouts::There && !dressed_first) {
        Birth::Ready
    } else if !dressed_first || window == Whereabouts::Elsewhere {
        Birth::Open
    } else if window == Whereabouts::There {
        Birth::Dress
    } else {
        Birth::Wait
    }
}

fn whereabouts(window: &slint::Window) -> Whereabouts {
    use i_slint_backend_winit::WinitWindowAccessor;
    use std::future::Future;
    use std::task::{Context, Poll, Waker};
    let mut asked = std::pin::pin!(window.winit_window());
    match asked.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(Ok(_)) => Whereabouts::There,
        Poll::Ready(Err(_)) => Whereabouts::Elsewhere,
        Poll::Pending => Whereabouts::Coming,
    }
}

pub fn due(shown: bool, drawn: bool, aims: bool) -> Move {
    if !shown {
        if drawn { Move::Hide } else { Move::Nothing }
    } else if aims && drawn {
        Move::Aim
    } else {
        Move::Nothing
    }
}

impl Balloon {
    pub fn settled(&self, ui: &Panel, up: impl FnOnce(&Panel) + 'static) {
        let stays = self.showing().is_some_and(|id| still_worth(ui, id)) && !self.held_back(ui);
        if stays {
            self.aims.set(true);
        } else {
            self.shown.set(None);
        }
        self.panel.replace(Some(ui.as_weak()));
        self.arm();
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

    pub fn put_away_now(&self) {
        self.put_away();
        self.acting.stop();
        self.inner.act();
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

    pub fn hide(&self) {
        self.shown.set(None);
        self.arm();
    }

    fn arm(&self) {
        let inner = Rc::downgrade(&self.inner);
        self.acting
            .start(slint::TimerMode::SingleShot, Duration::ZERO, move || {
                if let Some(inner) = inner.upgrade() {
                    inner.act();
                }
            });
    }

    pub fn make_early(&self, ui: &Panel) {
        if crate::here::BUBBLE_MADE_EARLY
            && let Some(bubble) = self.inner.made(ui)
            && !self.drawn.get()
        {
            self.order(ui, bubble, false);
        }
    }

    pub fn ground(&self) {
        if let Some(handle) = self
            .window
            .get()
            .and_then(|bubble| crate::app::handle_of(bubble.window()))
        {
            crate::here::bubble_grounded(handle);
        }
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
        if self.inner.made(ui).is_none() {
            return;
        }
        if let Some(handle) = crate::app::handle_of(bubble.window()) {
            crate::here::bubble_corner(handle, chosen.shape.radius());
        }
        self.aim(ui, bubble);
        if !self.order(ui, bubble, true) && !first {
            let _ = bubble.show();
        }
        bubble.set_shown(true);
        self.shown.set(Some(id));
        self.aims.set(false);
        if !self.drawn.replace(true) {
            told("the bubble showed");
        }
    }
}

impl Inner {
    fn act(&self) {
        let move_now = due(
            self.shown.get().is_some(),
            self.drawn.get(),
            self.aims.replace(false),
        );
        let Some(bubble) = self.window.get() else {
            return;
        };
        match move_now {
            Move::Nothing => {}
            Move::Hide => {
                self.drawn.set(false);
                bubble.set_shown(false);
                self.placed.set(None);
                let quietly = crate::app::handle_of(bubble.window())
                    .is_some_and(|handle| crate::here::bubble_ordered(handle, None, false));
                if !quietly {
                    let _ = bubble.hide();
                }
                told("the bubble hid");
            }
            Move::Aim => {
                let panel = self.panel.borrow().as_ref().and_then(slint::Weak::upgrade);
                if let Some(ui) = panel {
                    self.aim(&ui, bubble);
                }
            }
        }
    }

    fn order(&self, ui: &Panel, bubble: &Bubble, shown: bool) -> bool {
        crate::app::handle_of(bubble.window()).is_some_and(|handle| {
            crate::here::bubble_ordered(handle, crate::app::handle_of(ui.window()), shown)
        })
    }

    fn made(self: &Rc<Self>, ui: &Panel) -> Option<&Bubble> {
        let bubble = self.window()?;
        let window = whereabouts(bubble.window());
        match birth(self.born.get(), window, crate::here::BUBBLE_DRESSED_FIRST) {
            Birth::Ready => Some(bubble),
            Birth::Open => self.open(ui, bubble).then_some(bubble),
            Birth::Dress => self.dress(Some(ui), bubble).then_some(bubble),
            Birth::Wait if self.wait(ui, bubble) => None,
            Birth::Wait => self.open(ui, bubble).then_some(bubble),
        }
    }

    fn open(&self, ui: &Panel, bubble: &Bubble) -> bool {
        bubble
            .window()
            .set_position(slint::PhysicalPosition::new(-32_000, -32_000));
        if !opened(bubble) {
            return false;
        }
        if let Some(handle) = crate::app::handle_of(bubble.window()) {
            crate::here::bubble_born(handle, bubble.get_corner());
        }
        if crate::here::BUBBLE_TAKES_KEYS && ui.window().is_visible() {
            crate::app::forward(ui);
        }
        true
    }

    fn dress(&self, ui: Option<&Panel>, bubble: &Bubble) -> bool {
        let Some(handle) = crate::app::handle_of(bubble.window()) else {
            return false;
        };
        crate::here::bubble_born(handle, bubble.get_corner());
        bubble
            .window()
            .set_position(slint::PhysicalPosition::new(-32_000, -32_000));
        if !opened(bubble) {
            return false;
        }
        self.born.set(true);
        if !self.drawn.get() {
            crate::here::bubble_ordered(handle, None, false);
            told(match crate::here::bubble_on_screen(handle) {
                Some(false) => "the bubble was dressed and waits off screen",
                Some(true) => "the bubble was dressed but is still on screen",
                None => "the bubble was dressed where it cannot be seen to",
            });
        }
        if crate::here::BUBBLE_TAKES_KEYS
            && let Some(ui) = ui.filter(|ui| ui.window().is_visible())
        {
            crate::app::forward(ui);
        }
        true
    }

    fn wait(self: &Rc<Self>, ui: &Panel, bubble: &Bubble) -> bool {
        use i_slint_backend_winit::WinitWindowAccessor;
        if self.waiting.replace(true) {
            return true;
        }
        let (inner, own, panel) = (Rc::downgrade(self), bubble.as_weak(), ui.as_weak());
        let spawned = slint::spawn_local(async move {
            let Some(bubble) = own.upgrade() else {
                return;
            };
            let there = bubble.window().winit_window().await.is_ok();
            let Some(inner) = inner.upgrade() else {
                return;
            };
            inner.waiting.set(false);
            let ui = panel.upgrade();
            if there
                && !inner.born.get()
                && inner.dress(ui.as_ref(), &bubble)
                && let Some(ui) = ui.filter(|ui| ui.window().is_visible())
            {
                ui.invoke_settled();
            }
        });
        match spawned {
            Ok(_) => true,
            Err(why) => {
                self.waiting.set(false);
                crate::note::note(&format!(
                    "the bubble could not wait for its window, so it opens at once: {why}"
                ));
                false
            }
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
            Ok(bubble) => {
                bubble.set_whole(crate::here::BUBBLE_FILLS_WINDOW);
                Some(self.window.get_or_init(|| bubble))
            }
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
        bubble
            .window()
            .set_position(slint::PhysicalPosition::new(now.0, now.1));
    }
}

fn opened(bubble: &Bubble) -> bool {
    QUIET.with(|quiet| quiet.set(true));
    let opened = bubble.show();
    QUIET.with(|quiet| quiet.set(false));
    if let Err(why) = opened {
        crate::note::note(&format!("the bubble could not be shown: {why}"));
        return false;
    }
    true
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
        return;
    }
    let Some(card) = usize::try_from(ui.get_marked())
        .ok()
        .and_then(|at| slint::Model::row_data(&ui.get_cards(), at))
    else {
        return;
    };
    if !still_worth(ui, card.id) || balloon.held_back(ui) {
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
