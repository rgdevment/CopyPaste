use super::*;

#[test]
fn a_slow_double_click_lingers_no_more_than_half_a_second() {
    assert_eq!(
        lingering_for(Duration::from_millis(900)),
        Duration::from_millis(500)
    );
}

#[test]
fn a_quick_double_click_lingers_as_long_as_it_takes() {
    assert_eq!(
        lingering_for(Duration::from_millis(300)),
        Duration::from_millis(300)
    );
    assert_eq!(lingering_for(Duration::ZERO), Duration::ZERO);
}

fn once_on_a_testing_platform() {
    thread_local! {
        static READY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if !READY.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
}

fn look_with(
    size: cp_config::PanelSize,
    density: cp_config::Density,
    text: cp_config::TextSize,
    contrast: bool,
) -> cp_config::Config {
    cp_config::Config {
        panel_size: size,
        density,
        text_size: text,
        high_contrast: contrast,
        ..cp_config::Config::default()
    }
}

struct Opening {
    panel: Panel,
    shelf: crate::kept::Shelf,
    dir: tempfile::TempDir,
}

fn opening(first: &cp_config::Config) -> Opening {
    once_on_a_testing_platform();
    let dir = tempfile::tempdir().expect("dir");
    let fonts = cp_config::look::choices_here();
    let shelf = crate::kept::Shelf::new(crate::kept::resolve(None, &fonts), fonts);
    let panel = Panel::new().expect("the panel builds");
    let held = shelf.clone();
    let weak = panel.as_weak();
    panel.on_fresh_start(move || {
        let panel = weak.unwrap();
        crate::dress::dress(panel.global::<crate::Theme>(), held.get());
    });
    let opening = Opening { panel, shelf, dir };
    opening.change_to(first);
    ready(&opening.panel);
    opening
}

impl Opening {
    fn change_to(&self, look: &cp_config::Config) {
        cp_config::write(&cp_config::at(self.dir.path()), look).expect("written");
        self.shelf.renew_from(Some(self.dir.path()));
    }

    fn theme(&self) -> crate::Theme<'_> {
        self.panel.global::<crate::Theme>()
    }

    fn look(&self) -> (f32, f32, bool, bool, f32, f32, f32) {
        let theme = self.theme();
        (
            theme.get_wanted_width(),
            theme.get_wanted_height(),
            theme.get_listing(),
            theme.get_contrast(),
            theme.get_zoom(),
            theme.get_width(),
            theme.get_height(),
        )
    }
}

fn old_look() -> cp_config::Config {
    look_with(
        cp_config::PanelSize::Normal,
        cp_config::Density::Normal,
        cp_config::TextSize::Normal,
        false,
    )
}

fn new_look() -> cp_config::Config {
    look_with(
        cp_config::PanelSize::Tall,
        cp_config::Density::List,
        cp_config::TextSize::Larger,
        true,
    )
}

fn fitted_for(theme: &crate::Theme<'_>) -> Option<(f32, f32)> {
    crate::here::pointer().map(|screen| {
        crate::sizing::fitted(
            (theme.get_wanted_width(), theme.get_wanted_height()),
            theme.get_zoom(),
            crate::sizing::room_of(screen.area, screen.scale),
        )
    })
}

#[test]
fn getting_ready_holds_the_new_look_before_the_window_is_shown() {
    let opening = opening(&old_look());
    assert!(!opening.panel.window().is_visible());
    opening.change_to(&new_look());
    ready(&opening.panel);
    assert!(!opening.panel.window().is_visible());
    let theme = opening.theme();
    let (width, height) = cp_config::PanelSize::Tall.wanted();
    assert_eq!(theme.get_wanted_width(), width);
    assert_eq!(theme.get_wanted_height(), height.unwrap_or(0.0));
    assert!(theme.get_listing());
    assert!(theme.get_contrast());
    assert_eq!(theme.get_zoom(), cp_config::TextSize::Larger.zoom());
    assert_eq!(theme.get_row_listed(), 32.0);
    assert_eq!(theme.get_row_gap(), 2.0);
}

#[test]
fn getting_ready_fits_the_panel_to_the_new_look_before_the_window_is_shown() {
    let opening = opening(&old_look());
    opening.change_to(&new_look());
    ready(&opening.panel);
    let theme = opening.theme();
    if let Some((width, height)) = fitted_for(&theme) {
        assert_eq!((theme.get_width(), theme.get_height()), (width, height));
        assert_ne!(
            height,
            cp_config::PanelSize::Normal.wanted().1.unwrap_or(0.0),
            "a tall panel no longer keeps the old height"
        );
    }
}

#[test]
fn getting_ready_again_with_the_same_look_changes_nothing() {
    let opening = opening(&old_look());
    opening.change_to(&new_look());
    ready(&opening.panel);
    let once = opening.look();
    ready(&opening.panel);
    assert_eq!(opening.look(), once);
}

#[test]
fn getting_ready_applies_a_change_of_density_alone() {
    let opening = opening(&old_look());
    assert!(!opening.theme().get_listing());
    let before = opening.look();
    opening.change_to(&look_with(
        cp_config::PanelSize::Normal,
        cp_config::Density::List,
        cp_config::TextSize::Normal,
        false,
    ));
    ready(&opening.panel);
    let after = opening.look();
    assert!(opening.theme().get_listing());
    assert_eq!(opening.theme().get_row_gap(), 2.0);
    assert_eq!((after.0, after.1, after.4), (before.0, before.1, before.4));
    assert_eq!((after.5, after.6), (before.5, before.6));
}

#[test]
fn appearing_asks_whether_the_marked_card_is_worth_a_bubble() {
    once_on_a_testing_platform();
    let panel = Panel::new().expect("the panel builds");
    let asked = std::rc::Rc::new(std::cell::Cell::new(0));
    let counted = asked.clone();
    panel.on_settled(move || counted.set(counted.get() + 1));
    appear(&panel);
    assert_eq!(asked.get(), 1);
}

fn blurred() -> Blur {
    Blur {
        visible: true,
        lingering: false,
        hides: true,
        focused_again: false,
        keys_ours: false,
    }
}

#[test]
fn a_hidden_window_stays_when_it_loses_the_keys() {
    let blur = Blur {
        visible: false,
        ..blurred()
    };
    assert_eq!(on_blur(blur), OnBlur::Stays);
}

#[test]
fn a_lingering_panel_stays_when_it_loses_the_keys() {
    let blur = Blur {
        lingering: true,
        ..blurred()
    };
    assert_eq!(on_blur(blur), OnBlur::Stays);
}

#[test]
fn a_panel_that_does_not_hide_when_left_stays() {
    let blur = Blur {
        hides: false,
        ..blurred()
    };
    assert_eq!(on_blur(blur), OnBlur::Stays);
}

#[test]
fn a_panel_whose_focus_came_back_stays() {
    let blur = Blur {
        focused_again: true,
        keys_ours: true,
        ..blurred()
    };
    assert_eq!(on_blur(blur), OnBlur::Stays);
}

#[test]
fn keys_that_went_to_another_window_of_ours_are_taken_back() {
    let blur = Blur {
        keys_ours: true,
        ..blurred()
    };
    assert_eq!(on_blur(blur), OnBlur::TakesKeysBack);
}

#[test]
fn keys_that_went_to_another_app_make_the_panel_leave() {
    assert_eq!(on_blur(blurred()), OnBlur::Leaves);
}

#[test]
fn the_panel_leaves_only_when_truly_left_for_another_app() {
    for bits in 0..32u8 {
        let on = |bit: u8| bits & (1 << bit) != 0;
        let blur = Blur {
            visible: on(0),
            lingering: on(1),
            hides: on(2),
            focused_again: on(3),
            keys_ours: on(4),
        };
        let leaves =
            blur.visible && !blur.lingering && blur.hides && !blur.focused_again && !blur.keys_ours;
        assert_eq!(on_blur(blur) == OnBlur::Leaves, leaves, "{blur:?}");
    }
}

#[test]
fn every_reason_to_hide_says_something_different() {
    let all = [
        Gone::Asked,
        Gone::ForAnotherPaste,
        Gone::FocusLeft,
        Gone::FrontLeft,
        Gone::Pasting,
        Gone::Lingered,
        Gone::SteppedAside,
        Gone::NobodyToPaste,
    ];
    let said: std::collections::HashSet<_> = all.iter().map(|gone| gone.said()).collect();
    assert_eq!(said.len(), all.len());
    assert!(said.iter().all(|text| !text.trim().is_empty()));
}

fn a_panel() -> Panel {
    once_on_a_testing_platform();
    Panel::new().expect("the panel builds")
}

#[test]
fn vanishing_closes_the_sheet_and_fades_the_panel_out() {
    let panel = a_panel();
    panel.show().expect("shown");
    panel.set_sheet_open(true);
    panel.set_shown(1.0);
    vanish(&panel, Gone::Asked);
    assert!(!panel.get_sheet_open());
    assert_eq!(panel.get_shown(), 0.0);
}

#[test]
fn lingering_marks_the_panel_for_as_long_as_a_double_click_takes() {
    let panel = a_panel();
    let timer = slint::Timer::default();
    linger(&panel, &timer);
    assert!(panel.get_lingering());
    let lasts = lingering_for(crate::here::double_click());
    assert_eq!(
        panel.get_linger(),
        i64::try_from(lasts.as_millis()).expect("fits")
    );
    assert!(timer.running());
    stop_lingering(&panel, &timer);
    assert!(!panel.get_lingering());
    assert!(!timer.running());
}

#[test]
fn a_panel_that_does_not_hide_when_left_does_not_watch_the_front() {
    let panel = a_panel();
    let leaving = Rc::new(slint::Timer::default());
    watch_leaving(&panel, &leaving, false);
    assert!(!leaving.running());
    watch_leaving(&panel, &leaving, true);
    assert!(leaving.running());
}

#[test]
fn watching_the_front_stops_once_the_panel_is_hidden() {
    let panel = a_panel();
    let leaving = Rc::new(slint::Timer::default());
    watch_leaving(&panel, &leaving, true);
    i_slint_backend_testing::mock_elapsed_time(LOOKS + Duration::from_millis(10));
    assert!(!leaving.running());
}

fn drawn_size(panel: &Panel) -> slint::PhysicalSize {
    let theme = panel.global::<crate::Theme>();
    let scale = panel.window().scale_factor();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let side = |logical: f32| (logical * scale).round().max(1.0) as u32;
    slint::PhysicalSize::new(side(theme.get_width()), side(theme.get_height()))
}

#[test]
fn getting_ready_on_a_scaled_screen_sizes_the_window_in_its_pixels() {
    let opening = opening(&old_look());
    let window = opening.panel.window();
    window.dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: 2.0 });
    ready(&opening.panel);
    assert_eq!(window.scale_factor(), 2.0);
    let size = drawn_size(&opening.panel);
    assert!(size.width > 2);
    assert_eq!(window.size(), size);
}

#[test]
fn zooming_sizes_the_window_again() {
    let opening = opening(&old_look());
    let window = opening.panel.window();
    window.set_size(slint::PhysicalSize::new(3, 3));
    zoom(&opening.panel);
    assert_eq!(window.size(), drawn_size(&opening.panel));
    assert_ne!(window.size(), slint::PhysicalSize::new(3, 3));
}

#[test]
fn drawing_early_sizes_the_panel_on_windows_alone_and_leaves_it_hidden() {
    let opening = opening(&old_look());
    let window = opening.panel.window();
    let small = slint::PhysicalSize::new(3, 3);
    window.set_size(small);
    draw_early(&opening.panel);
    assert!(!window.is_visible());
    assert!(!was_open_before(Instant::now() + CAUGHT_UP_WITHIN * 2));
    let wanted = if cfg!(target_os = "windows") {
        drawn_size(&opening.panel)
    } else {
        small
    };
    assert_eq!(window.size(), wanted);
}

#[test]
fn drawing_early_leaves_a_panel_already_open_as_it_is() {
    let opening = opening(&old_look());
    let window = opening.panel.window();
    opening.panel.show().expect("shown");
    let small = slint::PhysicalSize::new(3, 3);
    window.set_size(small);
    draw_early(&opening.panel);
    assert!(window.is_visible());
    assert_eq!(window.size(), small);
}
