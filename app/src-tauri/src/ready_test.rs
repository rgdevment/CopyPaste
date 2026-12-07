use super::{corner, tall};
use tauri::{LogicalPosition, PhysicalPosition, PhysicalRect, PhysicalSize};

fn screen(x: i32, y: i32, width: u32, height: u32) -> PhysicalRect<i32, u32> {
    PhysicalRect {
        position: PhysicalPosition::new(x, y),
        size: PhysicalSize::new(width, height),
    }
}

#[test]
fn on_windows_it_sits_over_the_tray() {
    let at = corner(screen(0, 0, 1920, 1032), 1.0, false, tall(false));
    assert_eq!(at, LogicalPosition::new(1548.0, 836.0));
}

#[test]
fn on_a_mac_it_hangs_under_the_menu_bar() {
    let at = corner(screen(0, 25, 1440, 875), 1.0, true, tall(false));
    assert_eq!(at, LogicalPosition::new(1068.0, 37.0));
}

#[test]
fn a_taskbar_on_top_still_leaves_it_inside_the_free_space() {
    let at = corner(screen(0, 48, 1920, 1032), 1.0, false, tall(false));
    assert_eq!(at.y + tall(false) + 12.0, 48.0 + 1032.0);
}

#[test]
fn a_scaled_screen_keeps_the_same_logical_corner() {
    let at = corner(screen(0, 0, 3840, 2064), 2.0, false, tall(false));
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
    let plain = corner(area, 1.0, false, tall(false));
    let private = corner(area, 1.0, false, tall(true));
    assert!(private.y < plain.y);
    assert_eq!(private.y + tall(true) + 12.0, 1032.0);
    assert_eq!(private.x, plain.x);
}

#[test]
fn under_a_menu_bar_the_taller_card_keeps_its_top() {
    let area = screen(0, 25, 1440, 875);
    assert_eq!(
        corner(area, 1.0, true, tall(true)),
        corner(area, 1.0, true, tall(false))
    );
}
