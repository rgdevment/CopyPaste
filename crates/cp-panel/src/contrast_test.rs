use super::*;
use std::cell::Cell;
use std::rc::Rc;

fn dressed(high_contrast: bool, theme: cp_config::Theme) -> (Panel, Kept) {
    thread_local! {
        static READY: Cell<bool> = const { Cell::new(false) };
    }
    if !READY.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let config = cp_config::Config {
        high_contrast,
        theme,
        ..cp_config::Config::default()
    };
    let kept = crate::kept::resolve(Some(&config), &cp_config::look::choices_here());
    let panel = Panel::new().expect("the panel builds");
    crate::dress::dress(panel.global::<crate::Theme>(), kept.clone());
    panel.global::<crate::Theme>().set_light(kept.light(true));
    (panel, kept)
}

fn turn(panel: &Panel, worn: &Kept, was: bool, contrast: bool, light: bool) {
    follow(panel, worn, was, System { contrast, light }, |ui, kept| {
        let theme = ui.global::<crate::Theme>();
        theme.set_light(kept.light(light));
        theme.set_contrast(kept.look.contrast);
    });
}

fn worn(panel: &Panel) -> (bool, bool) {
    let theme = panel.global::<crate::Theme>();
    (theme.get_contrast(), theme.get_light())
}

#[test]
fn an_open_panel_takes_a_dark_contrast_theme_and_gives_it_back() {
    let (panel, kept) = dressed(false, cp_config::Theme::System);
    assert_eq!(worn(&panel), (false, true));
    turn(&panel, &kept, false, true, false);
    assert_eq!(worn(&panel), (true, false));
    turn(&panel, &kept, true, false, true);
    assert_eq!(worn(&panel), (false, true));
}

#[test]
fn a_window_colour_that_arrives_after_the_contrast_is_taken_too() {
    let (panel, kept) = dressed(false, cp_config::Theme::System);
    turn(&panel, &kept, false, true, true);
    assert_eq!(worn(&panel), (true, true));
    turn(&panel, &kept, true, true, false);
    assert_eq!(worn(&panel), (true, false));
}

#[test]
fn a_panel_with_its_own_contrast_still_takes_the_dark_and_gives_it_back() {
    let (panel, kept) = dressed(true, cp_config::Theme::System);
    turn(&panel, &kept, false, true, false);
    assert_eq!(worn(&panel), (true, false));
    turn(&panel, &kept, true, false, true);
    assert_eq!(worn(&panel), (true, true));
}

#[test]
fn light_chosen_by_someone_stays_under_a_dark_contrast_theme() {
    let (panel, kept) = dressed(false, cp_config::Theme::Light);
    turn(&panel, &kept, false, true, false);
    assert_eq!(worn(&panel), (true, true));
}

#[test]
fn without_a_contrast_theme_an_open_panel_leaves_the_light_alone() {
    let (panel, kept) = dressed(false, cp_config::Theme::System);
    turn(&panel, &kept, false, false, false);
    assert_eq!(worn(&panel), (false, true));
}

#[test]
fn the_watch_looks_while_the_panel_is_open_and_rests_once_it_hides() {
    let (panel, kept) = dressed(false, cp_config::Theme::System);
    let system = crate::here::system_wants_contrast();
    let asked = Rc::new(Cell::new(0));
    let counted = asked.clone();
    panel.global::<crate::Theme>().set_contrast(!system);
    panel.show().expect("shown");
    watch(&panel, kept, move |_, _| counted.set(counted.get() + 1));
    i_slint_backend_testing::mock_elapsed_time(LOOKS);
    assert_eq!(asked.get(), 1);
    panel.hide().expect("hidden");
    i_slint_backend_testing::mock_elapsed_time(LOOKS);
    assert!(!WATCH.with(slint::Timer::running));
    assert_eq!(asked.get(), 1);
}
