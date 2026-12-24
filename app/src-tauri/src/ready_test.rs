use super::{at_most, corner, over, tall, wide};
use tauri::{LogicalPosition, PhysicalPosition, PhysicalRect, PhysicalSize};

fn screen(x: i32, y: i32, width: u32, height: u32) -> PhysicalRect<i32, u32> {
    PhysicalRect {
        position: PhysicalPosition::new(x, y),
        size: PhysicalSize::new(width, height),
    }
}

fn size(private: bool) -> (f64, f64) {
    (wide(cp_config::SHORTCUT, false), tall(private))
}

#[test]
fn on_windows_it_sits_over_the_tray() {
    let at = corner(screen(0, 0, 1920, 1032), 1.0, false, size(false));
    assert_eq!(at, LogicalPosition::new(1548.0, 836.0));
}

#[test]
fn on_a_mac_it_hangs_under_the_menu_bar() {
    let at = corner(screen(0, 25, 1440, 875), 1.0, true, size(false));
    assert_eq!(at, LogicalPosition::new(1068.0, 37.0));
}

#[test]
fn a_taskbar_on_top_still_leaves_it_inside_the_free_space() {
    let at = corner(screen(0, 48, 1920, 1032), 1.0, false, size(false));
    assert_eq!(at.y + tall(false) + 12.0, 48.0 + 1032.0);
}

#[test]
fn a_scaled_screen_keeps_the_same_logical_corner() {
    let at = corner(screen(0, 0, 3840, 2064), 2.0, false, size(false));
    assert_eq!(at, LogicalPosition::new(1548.0, 836.0));
}

#[test]
fn the_card_is_taller_when_private_windows_are_kept() {
    assert!(tall(true) > tall(false));
    assert_eq!(tall(false), 184.0);
}

#[test]
fn a_taller_card_sits_higher_so_it_still_ends_above_the_taskbar() {
    let area = screen(0, 0, 1920, 1032);
    let plain = corner(area, 1.0, false, size(false));
    let private = corner(area, 1.0, false, size(true));
    assert!(private.y < plain.y);
    assert_eq!(private.y + tall(true) + 12.0, 1032.0);
    assert_eq!(private.x, plain.x);
}

#[test]
fn under_a_menu_bar_the_taller_card_keeps_its_top() {
    let area = screen(0, 25, 1440, 875);
    assert_eq!(
        corner(area, 1.0, true, size(true)),
        corner(area, 1.0, true, size(false))
    );
}

#[test]
fn a_shortcut_of_four_keys_widens_the_card_and_it_still_ends_at_the_margin() {
    let four = wide("Ctrl+Alt+Shift+V", false);
    assert!(four > wide("Ctrl+Alt+V", false));
    assert_eq!(wide("Ctrl+Alt+V", false), 360.0);
    let at = corner(screen(0, 0, 1920, 1032), 1.0, false, (four, tall(false)));
    assert_eq!(at.x + four + 12.0, 1920.0);
}

#[test]
fn the_glyphs_of_a_mac_fit_the_usual_card() {
    assert_eq!(wide("Ctrl+Alt+Shift+V", true), 360.0);
}

#[test]
fn the_app_closes_the_card_only_after_its_page_had_time_to_do_it() {
    let page = include_str!("../../src/ui/Ready.tsx");
    let lasts = |name: &str| -> u128 {
        page.lines()
            .find_map(|line| line.strip_prefix(&format!("export const {name} = ")))
            .and_then(|said| said.trim_end_matches(';').parse().ok())
            .expect("the page says how long it lasts")
    };
    assert!(at_most(false).as_millis() > lasts("LASTS_MS"));
    assert!(at_most(true).as_millis() > lasts("LASTS_PRIVATE_MS"));
}

#[test]
fn only_a_pointer_over_the_card_holds_it() {
    let at = PhysicalPosition::new(1068, 42);
    let size = PhysicalSize::new(360, 184);
    let held = |x: f64, y: f64| over(PhysicalPosition::new(x, y), at, size);
    assert!(held(1068.0, 42.0));
    assert!(held(1427.9, 225.9));
    assert!(!held(1067.9, 100.0));
    assert!(!held(1428.0, 100.0));
    assert!(!held(1200.0, 226.0));
}
