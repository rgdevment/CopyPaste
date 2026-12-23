use i_slint_backend_winit::winit::event::KeyEvent;
use i_slint_backend_winit::winit::keyboard::{KeyCode, PhysicalKey};

pub fn struck(event: &KeyEvent) -> i32 {
    if event.state.is_pressed() {
        digit_of(event.physical_key)
    } else {
        0
    }
}

fn digit_of(key: PhysicalKey) -> i32 {
    match key {
        PhysicalKey::Code(KeyCode::Digit1) => 1,
        PhysicalKey::Code(KeyCode::Digit2) => 2,
        PhysicalKey::Code(KeyCode::Digit3) => 3,
        PhysicalKey::Code(KeyCode::Digit4) => 4,
        PhysicalKey::Code(KeyCode::Digit5) => 5,
        PhysicalKey::Code(KeyCode::Digit6) => 6,
        PhysicalKey::Code(KeyCode::Digit7) => 7,
        PhysicalKey::Code(KeyCode::Digit8) => 8,
        PhysicalKey::Code(KeyCode::Digit9) => 9,
        _ => 0,
    }
}

#[cfg(test)]
#[path = "digits_test.rs"]
mod tests;
