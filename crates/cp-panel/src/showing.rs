use crate::Panel;
use cp_core::watching::CAUGHT_UP_WITHIN;
use slint::ComponentHandle;
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub const NEXT_FRAME: Duration = Duration::from_millis(16);
const OUT: Duration = if cfg!(target_os = "macos") {
    Duration::ZERO
} else {
    Duration::from_millis(130)
};
const DRAWN_EARLY: bool = cfg!(target_os = "windows");
pub const SLOW: Duration = Duration::from_millis(100);
const LINGERS_AT_MOST: Duration = Duration::from_millis(500);
pub const TELLS_AFTER: Duration = Duration::from_millis(700);
const LOOKS: Duration = Duration::from_millis(250);

thread_local! {
    static CURTAIN: slint::Timer = slint::Timer::default();
    static TELLS: slint::Timer = slint::Timer::default();
    static OPENED: Cell<Option<Instant>> = const { Cell::new(None) };
}

pub fn was_open_before(heard: Instant) -> bool {
    OPENED
        .get()
        .is_some_and(|opened| heard.saturating_duration_since(opened) > CAUGHT_UP_WITHIN)
}

fn fit(panel: &Panel, screen: Option<crate::here::Pointer>) {
    let theme = panel.global::<crate::Theme>();
    let Some(screen) = screen else {
        return;
    };
    let (width, height) = crate::sizing::fitted(
        (theme.get_wanted_width(), theme.get_wanted_height()),
        theme.get_zoom(),
        crate::sizing::room_of(screen.area, screen.scale),
    );
    theme.set_width(width);
    theme.set_height(height);
}

pub fn ready(panel: &Panel) {
    crate::ideographs::steer(crate::say::current());
    crate::view::dress_words(panel);
    panel.invoke_fresh_start();
    resize(panel, crate::here::pointer().or_else(|| own_screen(panel)));
}

pub fn place(panel: &Panel) {
    fit(panel, crate::here::pointer());
    let theme = panel.global::<crate::Theme>();
    let zoom = f64::from(theme.get_zoom());
    let size = (
        f64::from(theme.get_width()) * zoom,
        f64::from(theme.get_height()) * zoom,
    );
    beside_pointer(panel.window(), size);
}

pub fn kept_inside(window: &slint::Window, (width, height): (f64, f64)) {
    let Some(screen) = crate::app::handle_of(window).and_then(crate::here::screen_of) else {
        return;
    };
    let now = window.position();
    let (x, y) = crate::placing::kept_within(
        (f64::from(now.x), f64::from(now.y)),
        (width * screen.scale, height * screen.scale),
        screen.area,
    );
    #[allow(clippy::cast_possible_truncation)]
    window.set_position(slint::PhysicalPosition::new(
        x.round() as i32,
        y.round() as i32,
    ));
}

pub fn beside_pointer(window: &slint::Window, (width, height): (f64, f64)) {
    let Some(pointer) = crate::here::pointer() else {
        return;
    };
    let scale = pointer.scale;
    if pointer.physical {
        let (x, y) = crate::placing::beside(
            pointer.at,
            pointer.area,
            (width * scale, height * scale),
            scale,
        );
        #[allow(clippy::cast_possible_truncation)]
        window.set_position(slint::PhysicalPosition::new(
            x.round() as i32,
            y.round() as i32,
        ));
    } else {
        let (x, y) = crate::placing::beside(pointer.at, pointer.area, (width, height), 1.0);
        #[allow(clippy::cast_possible_truncation)]
        window.set_position(slint::LogicalPosition::new(x as f32, y as f32));
    }
}

pub fn rescaled(window: &slint::Window, zoom: f32) -> Option<f32> {
    use i_slint_backend_winit::WinitWindowAccessor;
    let device = window.with_winit_window(|winit| winit.scale_factor())?;
    #[allow(clippy::cast_possible_truncation)]
    let wanted = (device * f64::from(zoom)) as f32;
    if (window.scale_factor() - wanted).abs() < 0.001 {
        return None;
    }
    window.dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged {
        scale_factor: wanted,
    });
    Some(wanted)
}

fn own_screen(panel: &Panel) -> Option<crate::here::Pointer> {
    crate::app::handle_of(panel.window()).and_then(crate::here::screen_of)
}

pub fn zoom(panel: &Panel) {
    resize(panel, own_screen(panel).or_else(crate::here::pointer));
}

// what the first drawing prepares is kept, so the first opening does not wait for it
pub fn draw_early(panel: &Panel) {
    if !DRAWN_EARLY || panel.window().is_visible() {
        return;
    }
    zoom(panel);
    let _ = panel.window().take_snapshot();
}

fn resize(panel: &Panel, screen: Option<crate::here::Pointer>) {
    use i_slint_backend_winit::WinitWindowAccessor;
    fit(panel, screen);
    let window = panel.window();
    let theme = panel.global::<crate::Theme>();
    let wanted = rescaled(window, theme.get_zoom()).unwrap_or_else(|| window.scale_factor());
    let side = |logical: f32| (logical * wanted).round().max(1.0) as u32;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let size = slint::PhysicalSize::new(side(theme.get_width()), side(theme.get_height()));
    let bound = i_slint_backend_winit::winit::dpi::PhysicalSize::new(size.width, size.height);
    window.with_winit_window(|winit| {
        winit.set_min_inner_size(Some(bound));
        winit.set_max_inner_size(Some(bound));
    });
    window.set_size(size);
    let zoom = f64::from(theme.get_zoom());
    kept_inside(
        window,
        (
            f64::from(theme.get_width()) * zoom,
            f64::from(theme.get_height()) * zoom,
        ),
    );
}

pub fn nudge(panel: &Panel, dx: f32, dy: f32) {
    let window = panel.window();
    let at = window.position();
    let scale = window.scale_factor();
    #[allow(clippy::cast_possible_truncation)]
    window.set_position(slint::PhysicalPosition::new(
        at.x + (dx * scale).round() as i32,
        at.y + (dy * scale).round() as i32,
    ));
}

pub fn appear(ui: &Panel) {
    crate::note::tell("shown");
    OPENED.set(Some(Instant::now()));
    ui.set_shown(0.0);
    ui.set_notice_at(-1);
    crate::granting::show_if_owed(ui);
    ui.set_telling(false);
    let told = ui.as_weak();
    TELLS.with(|timer| {
        timer.start(slint::TimerMode::SingleShot, TELLS_AFTER, move || {
            if let Some(ui) = told.upgrade() {
                ui.set_telling(true);
            }
        });
    });
    ui.invoke_settled();
    let weak = ui.as_weak();
    CURTAIN.with(|timer| {
        timer.stop();
        timer.start(slint::TimerMode::SingleShot, NEXT_FRAME, move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_shown(1.0);
            }
        });
    });
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gone {
    Asked,
    ForAnotherPaste,
    FocusLeft,
    FrontLeft,
    Pasting,
    Lingered,
    SteppedAside,
    NobodyToPaste,
}

impl Gone {
    pub fn said(self) -> &'static str {
        match self {
            Self::Asked => "it was asked to hide",
            Self::ForAnotherPaste => "a plain or chosen paste was asked",
            Self::FocusLeft => "the keys went to another app",
            Self::FrontLeft => "another app came to the front",
            Self::Pasting => "it pastes into the app ahead",
            Self::Lingered => "it lingered after a paste",
            Self::SteppedAside => "it stepped aside",
            Self::NobodyToPaste => "no window was left to paste into",
        }
    }
}

pub fn hidden(ui: &Panel, why: Gone) {
    TELLS.with(slint::Timer::stop);
    ui.set_telling(false);
    if ui.window().is_visible() {
        crate::note::note(&format!("the panel hid: {}", why.said()));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Blur {
    pub visible: bool,
    pub lingering: bool,
    pub hides: bool,
    pub focused_again: bool,
    pub keys_ours: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnBlur {
    Stays,
    TakesKeysBack,
    Leaves,
}

pub fn on_blur(blur: Blur) -> OnBlur {
    if !blur.visible || blur.lingering || !blur.hides || blur.focused_again {
        OnBlur::Stays
    } else if blur.keys_ours {
        OnBlur::TakesKeysBack
    } else {
        OnBlur::Leaves
    }
}

pub fn vanish(ui: &Panel, why: Gone) {
    hidden(ui, why);
    ui.set_sheet_open(false);
    ui.set_shown(0.0);
    let weak = ui.as_weak();
    CURTAIN.with(|timer| {
        timer.stop();
        if OUT.is_zero() {
            let _ = ui.hide();
            return;
        }
        timer.start(slint::TimerMode::SingleShot, OUT, move || {
            if let Some(ui) = weak.upgrade() {
                let _ = ui.hide();
            }
        });
    });
}

pub fn lingering_for(double_click: Duration) -> Duration {
    double_click.min(LINGERS_AT_MOST)
}

pub fn linger(ui: &Panel, timer: &slint::Timer) {
    let lasts = lingering_for(crate::here::double_click());
    ui.set_linger(i64::try_from(lasts.as_millis()).unwrap_or(0));
    ui.set_lingering(true);
    clicks_activate(ui, false);
    let weak = ui.as_weak();
    timer.start(slint::TimerMode::SingleShot, lasts, move || {
        if let Some(ui) = weak.upgrade() {
            hidden(&ui, Gone::Lingered);
            let _ = ui.hide();
            settle(&ui);
        }
    });
}

pub fn stop_lingering(ui: &Panel, timer: &slint::Timer) {
    timer.stop();
    settle(ui);
}

fn settle(ui: &Panel) {
    if ui.get_lingering() {
        ui.set_lingering(false);
        clicks_activate(ui, true);
    }
}

fn clicks_activate(ui: &Panel, activate: bool) {
    if let Some(handle) = crate::app::handle_of(ui.window()) {
        crate::here::clicks_activate(handle, activate);
    }
}

pub fn leave_when_left(
    panel: &Panel,
    hides: impl Fn() -> bool + 'static,
    focus: impl Fn(bool) + 'static,
) {
    use i_slint_backend_winit::winit::event::WindowEvent;
    use i_slint_backend_winit::{EventResult, WinitWindowAccessor};
    let weak = panel.as_weak();
    let hides = Rc::new(hides);
    panel.window().on_winit_window_event(move |_, event| {
        if let WindowEvent::Focused(focused) = event {
            focus(*focused);
        }
        if let WindowEvent::KeyboardInput { event, .. } = event
            && let Some(ui) = weak.upgrade()
        {
            ui.set_digit(crate::digits::struck(event));
        }
        if let WindowEvent::Focused(true) | WindowEvent::Moved(_) | WindowEvent::Resized(_) = event
        {
            let later = weak.clone();
            slint::Timer::single_shot(Duration::ZERO, move || {
                if let Some(ui) = later.upgrade() {
                    ui.invoke_settled();
                }
            });
        }
        if let WindowEvent::ScaleFactorChanged { .. } = event {
            let later = weak.clone();
            slint::Timer::single_shot(Duration::ZERO, move || {
                if let Some(ui) = later.upgrade() {
                    zoom(&ui);
                }
            });
        }
        if let WindowEvent::Focused(false) = event {
            let later = weak.clone();
            let hides = hides.clone();
            slint::Timer::single_shot(Duration::ZERO, move || {
                if let Some(ui) = later.upgrade() {
                    left_behind(&ui, hides());
                }
            });
        }
        EventResult::Propagate
    });
}

fn left_behind(ui: &Panel, hides: bool) {
    use i_slint_backend_winit::WinitWindowAccessor;
    let handle = crate::app::handle_of(ui.window());
    let blur = Blur {
        visible: ui.window().is_visible(),
        lingering: ui.get_lingering(),
        hides,
        focused_again: ui
            .window()
            .with_winit_window(|window| window.has_focus())
            .unwrap_or(false),
        keys_ours: handle.is_some_and(crate::here::keys_with_another_of_ours),
    };
    match on_blur(blur) {
        OnBlur::Stays => {}
        OnBlur::TakesKeysBack => {
            crate::note::note("the keys went to another window of ours, the panel takes them back");
            crate::app::forward(ui);
        }
        OnBlur::Leaves => vanish(ui, Gone::FocusLeft),
    }
}

pub fn watch_leaving(ui: &Panel, leaving: &Rc<slint::Timer>, hides: bool) {
    leaving.stop();
    if !hides {
        return;
    }
    let weak = ui.as_weak();
    let timer = Rc::downgrade(leaving);
    let mut was_ours = false;
    leaving.start(slint::TimerMode::Repeated, LOOKS, move || {
        let (Some(ui), Some(timer)) = (weak.upgrade(), timer.upgrade()) else {
            return;
        };
        if !ui.window().is_visible() {
            timer.stop();
            return;
        }
        match crate::here::ours_up_front() {
            Some(true) => {
                was_ours = true;
                return;
            }
            None => return,
            Some(false) => {}
        }
        if was_ours {
            timer.stop();
            vanish(&ui, Gone::FrontLeft);
        }
    });
}

#[cfg(test)]
#[path = "showing_test.rs"]
mod tests;
