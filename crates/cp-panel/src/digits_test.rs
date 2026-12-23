use super::*;

#[test]
fn only_the_row_of_numbers_counts_as_a_digit() {
    let of = |code| digit_of(PhysicalKey::Code(code));
    assert_eq!(of(KeyCode::Digit1), 1);
    assert_eq!(of(KeyCode::Digit9), 9);
    assert_eq!(of(KeyCode::Digit0), 0);
    assert_eq!(of(KeyCode::KeyE), 0);
}
