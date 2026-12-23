use super::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{KLF_NOTELLSHELL, LoadKeyboardLayoutW, VK_F1};
use windows::core::HSTRING;

fn units(said: &str) -> Vec<u16> {
    let mut units: Vec<u16> = said.encode_utf16().collect();
    units.resize(8, 0);
    units
}

#[test]
fn a_character_is_what_the_combination_types() {
    assert_eq!(written(1, &units("@")), Some("@".to_owned()));
}

#[test]
fn a_dead_key_types_its_accent() {
    assert_eq!(written(-1, &units("ˇ")), Some("ˇ".to_owned()));
}

#[test]
fn nothing_a_control_code_or_a_plain_space_costs_nobody_a_character() {
    assert_eq!(written(0, &units("@")), None);
    assert_eq!(written(1, &units("\u{16}")), None);
    assert_eq!(written(1, &units(" ")), None);
}

#[test]
fn a_count_beyond_the_buffer_reads_only_what_there_is() {
    assert_eq!(written(20, &[u16::from(b'a')]), Some("a".to_owned()));
}

#[test]
fn a_function_key_types_nothing_on_any_keyboard_here() {
    assert!(!installed().is_empty());
    assert_eq!(typed(VK_F1.0 as u8, false), None);
    assert_eq!(typed(VK_F1.0 as u8, true), None);
}

#[test]
#[ignore = "adds keyboards to the session, so it runs in a virtual machine"]
fn each_keyboard_says_what_it_types() {
    let cases = [
        ("0000040E", b'V', false, Some("@")),
        ("0000041A", b'V', false, Some("@")),
        ("00000405", b'V', false, Some("@")),
        ("0000041B", b'V', false, Some("@")),
        ("0000040E", b'V', true, None),
        ("0000041A", b'V', true, None),
        ("00000405", b'V', true, None),
        ("0000041B", b'V', true, None),
        ("00000405", b'2', false, Some("ˇ")),
        ("00020409", b'P', false, Some("ö")),
        ("00020409", b'P', true, Some("Ö")),
        ("00020409", b'V', false, None),
        ("0000040A", b'V', false, None),
        ("0000040A", b'P', false, None),
        ("0000040A", b'B', false, None),
        ("0000040A", b'E', false, Some("€")),
        ("00000409", b'V', false, None),
        ("00000409", b'P', false, None),
    ];
    for (name, key, shift, expected) in cases {
        let layout = unsafe { LoadKeyboardLayoutW(&HSTRING::from(name), KLF_NOTELLSHELL) }
            .expect("a keyboard Windows ships with");
        assert_eq!(
            typed_on(layout, key, shift).as_deref(),
            expected,
            "{name} {} shift={shift}",
            char::from(key)
        );
    }
}
