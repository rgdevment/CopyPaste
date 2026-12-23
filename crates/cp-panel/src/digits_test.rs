use super::*;

#[test]
fn each_key_of_the_row_of_numbers_is_its_number() {
    let row = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    for (number, code) in (1..).zip(row) {
        assert_eq!(digit_of(PhysicalKey::Code(code)), number, "{code:?}");
    }
}

#[test]
fn zero_a_letter_and_the_number_pad_are_not_digits() {
    for code in [KeyCode::Digit0, KeyCode::KeyE, KeyCode::Numpad2] {
        assert_eq!(digit_of(PhysicalKey::Code(code)), 0, "{code:?}");
    }
}
