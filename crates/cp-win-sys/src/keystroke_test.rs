use super::*;
use windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_SCANCODE;

fn key_codes(batch: &[INPUT]) -> Vec<u16> {
    batch
        .iter()
        .map(|one| unsafe { one.Anonymous.ki.wVk }.0)
        .collect()
}

fn key_ups(batch: &[INPUT]) -> Vec<bool> {
    batch
        .iter()
        .map(|one| unsafe { one.Anonymous.ki.dwFlags }.contains(KEYEVENTF_KEYUP))
        .collect()
}

#[test]
fn the_batch_releases_before_it_presses() {
    let batch = paste_batch_with(false);
    assert_eq!(batch.len(), 8);
    let ups = key_ups(&batch);
    assert_eq!(ups[..4], [true; 4], "los cuatro modificadores se sueltan");
    assert_eq!(ups[4..], [false, false, true, true]);

    let batch = paste_batch_with(true);
    assert_eq!(batch.len(), 11);
    let ups = key_ups(&batch);
    assert_eq!(
        ups[2..7],
        [true; 5],
        "Alt y los cuatro modificadores se sueltan"
    );
    assert_eq!(ups[7..], [false, false, true, true]);
}

#[test]
fn whatever_the_keyboard_state_the_batch_ends_with_the_paste() {
    let batch = paste_batch();
    let codes = key_codes(&batch);
    let ups = key_ups(&batch);
    let n = batch.len();
    assert_eq!(codes[n - 4..], [VK_CONTROL.0, VK_V.0, VK_V.0, VK_CONTROL.0]);
    assert_eq!(ups[n - 4..], [false, false, true, true]);
}

#[test]
fn both_windows_keys_are_released_because_there_is_no_generic_one() {
    for alt in [false, true] {
        let codes = key_codes(&paste_batch_with(alt));
        assert!(codes.contains(&VK_LWIN.0));
        assert!(codes.contains(&VK_RWIN.0));
    }
}

#[test]
fn the_windows_key_is_released_before_the_v_is_pressed() {
    for alt in [false, true] {
        let codes = key_codes(&paste_batch_with(alt));
        let win = codes
            .iter()
            .position(|code| *code == VK_LWIN.0)
            .expect("win");
        let v = codes.iter().position(|code| *code == VK_V.0).expect("v");
        assert!(
            win < v,
            "con la tecla Windows pisada, la V abre el historial del sistema"
        );
    }
}

#[test]
fn every_event_carries_a_scan_code() {
    for alt in [false, true] {
        for one in paste_batch_with(alt) {
            let ki = unsafe { one.Anonymous.ki };
            if ki.wVk == VK_UNASSIGNED {
                continue;
            }
            assert_ne!(
                ki.wScan, 0,
                "hay destinos que leen el scancode y no el virtual"
            );
        }
    }
}

#[test]
fn every_event_is_marked_as_ours() {
    for alt in [false, true] {
        for one in paste_batch_with(alt) {
            assert_eq!(unsafe { one.Anonymous.ki.dwExtraInfo }, OURS);
        }
    }
}

#[test]
fn the_control_that_presses_is_not_the_one_that_releases() {
    for alt in [false, true] {
        let batch = paste_batch_with(alt);

        let control: Vec<bool> = batch
            .iter()
            .filter(|one| unsafe { one.Anonymous.ki.wVk } == VK_CONTROL)
            .map(|one| unsafe { one.Anonymous.ki.dwFlags }.contains(KEYEVENTF_KEYUP))
            .collect();
        assert_eq!(
            control,
            [true, false, true],
            "suelta, presiona y vuelve a soltar"
        );
    }
}

#[test]
fn the_batch_is_not_sent_in_pieces() {
    assert_eq!(
        paste_batch_with(false).len(),
        8,
        "partirlo deja que otro inyector se intercale"
    );
    assert_eq!(
        paste_batch_with(true).len(),
        11,
        "partirlo deja que otro inyector se intercale"
    );
}

#[test]
fn nothing_is_flagged_as_a_bare_scan_code() {
    for alt in [false, true] {
        for one in paste_batch_with(alt) {
            let flags = unsafe { one.Anonymous.ki.dwFlags };
            assert!(
                !flags.contains(KEYEVENTF_SCANCODE),
                "el codigo virtual es el que respeta la distribucion"
            );
        }
    }
}

#[test]
fn with_alt_not_held_the_batch_has_no_alt_event_at_all() {
    let codes = key_codes(&paste_batch_with(false));
    assert!(
        !codes.contains(&VK_MENU.0),
        "un Alt suelto sin Alt pisado hace que Outlook muestre sus KeyTips"
    );
    assert!(!codes.contains(&VK_UNASSIGNED.0), "sin Alt no hay mascara");
}

#[test]
fn with_alt_held_the_mask_comes_first_and_alt_is_released_right_after_it() {
    let batch = paste_batch_with(true);
    let codes = key_codes(&batch);
    let ups = key_ups(&batch);
    assert_eq!(codes[..2], [0xE8, 0xE8]);
    assert_eq!(ups[..2], [false, true], "un toque de la tecla sin asignar");
    assert_eq!(codes[2], VK_MENU.0, "Alt se suelta justo tras la mascara");
    let control_press = batch
        .iter()
        .position(|one| {
            let ki = unsafe { one.Anonymous.ki };
            ki.wVk == VK_CONTROL && !ki.dwFlags.contains(KEYEVENTF_KEYUP)
        })
        .expect("control");
    let v = codes.iter().position(|code| *code == VK_V.0).expect("v");
    assert!(2 < control_press && control_press < v);
}

#[test]
fn with_alt_held_the_alt_event_is_a_release_only() {
    let batch = paste_batch_with(true);
    let alt: Vec<bool> = batch
        .iter()
        .filter(|one| unsafe { one.Anonymous.ki.wVk } == VK_MENU)
        .map(|one| unsafe { one.Anonymous.ki.dwFlags }.contains(KEYEVENTF_KEYUP))
        .collect();
    assert_eq!(alt, [true], "nunca se presiona Alt, solo se suelta");
}

#[test]
fn the_mask_is_one_tap_of_a_key_no_app_answers_to() {
    let batch = mask_batch();
    let taps: Vec<(u16, bool)> = batch
        .iter()
        .map(|one| {
            let ki = unsafe { one.Anonymous.ki };
            (ki.wVk.0, ki.dwFlags.contains(KEYEVENTF_KEYUP))
        })
        .collect();
    assert_eq!(taps, [(0xE8, false), (0xE8, true)]);
    assert!(
        batch
            .iter()
            .all(|one| unsafe { one.Anonymous.ki.dwExtraInfo } == OURS)
    );
}

#[test]
fn with_no_alt_or_windows_key_held_there_is_no_menu_to_keep_closed() {
    if [VK_MENU, VK_LWIN, VK_RWIN].into_iter().any(pressed) {
        return;
    }
    assert!(mask_menu());
}
