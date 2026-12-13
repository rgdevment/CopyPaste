use super::*;
use windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_SCANCODE;

const CTRL: u16 = VK_CONTROL.0;
const V: u16 = VK_V.0;
const MASK: u16 = VK_UNASSIGNED.0;

const PASTE: [(u16, bool); 4] = [(CTRL, false), (V, false), (V, true), (CTRL, true)];

fn none_held() -> Vec<INPUT> {
    paste_batch_with(|_| false)
}

fn all_held() -> Vec<INPUT> {
    paste_batch_with(|_| true)
}

fn only(held: VIRTUAL_KEY) -> Vec<INPUT> {
    paste_batch_with(|code| code == held)
}

fn events(batch: &[INPUT]) -> Vec<(u16, bool)> {
    batch
        .iter()
        .map(|one| {
            let ki = unsafe { one.Anonymous.ki };
            (ki.wVk.0, ki.dwFlags.contains(KEYEVENTF_KEYUP))
        })
        .collect()
}

fn position(batch: &[INPUT], event: (u16, bool)) -> usize {
    events(batch)
        .iter()
        .position(|one| *one == event)
        .expect("el evento esta en el lote")
}

fn count(batch: &[INPUT], code: u16) -> usize {
    events(batch).iter().filter(|(one, _)| *one == code).count()
}

fn expected(release_after_mask: &[VIRTUAL_KEY], mask: bool) -> Vec<(u16, bool)> {
    let mut all = Vec::new();
    if mask {
        all.extend([(MASK, false), (MASK, true)]);
    }
    all.extend(release_after_mask.iter().map(|code| (code.0, true)));
    all.extend(PASTE);
    all
}

#[test]
fn nothing_held_the_batch_is_only_the_paste() {
    assert_eq!(
        events(&none_held()),
        PASTE,
        "sin modificadores pisados no se suelta nada ni hay mascara"
    );
}

#[test]
fn only_shift_held_it_is_released_then_the_paste_without_a_mask() {
    assert_eq!(events(&only(VK_SHIFT)), expected(&[VK_SHIFT], false));
}

#[test]
fn alt_held_the_mask_comes_first_then_alt_is_released_before_the_paste() {
    assert_eq!(events(&only(VK_MENU)), expected(&[VK_MENU], true));
}

#[test]
fn left_windows_held_the_mask_comes_first_then_it_is_released() {
    assert_eq!(events(&only(VK_LWIN)), expected(&[VK_LWIN], true));
}

#[test]
fn right_windows_held_the_mask_comes_first_then_it_is_released() {
    assert_eq!(events(&only(VK_RWIN)), expected(&[VK_RWIN], true));
}

#[test]
fn alt_and_control_held_there_is_one_mask_and_both_are_released_before_the_press() {
    let batch = paste_batch_with(|code| code == VK_MENU || code == VK_CONTROL);
    assert_eq!(
        events(&batch),
        expected(&[VK_MENU, VK_CONTROL], true),
        "una sola mascara, Alt y Control sueltos, luego el pegado"
    );
    assert_eq!(count(&batch, MASK), 2, "un toque: bajada y subida");
}

#[test]
fn control_held_it_is_released_pressed_and_released() {
    let batch = only(VK_CONTROL);
    let control: Vec<bool> = events(&batch)
        .into_iter()
        .filter(|(code, _)| *code == CTRL)
        .map(|(_, up)| up)
        .collect();
    assert_eq!(
        control,
        [true, false, true],
        "suelta, presiona y vuelve a soltar"
    );
}

#[test]
fn everything_held_there_is_one_mask_then_each_modifier_released_in_order() {
    let batch = all_held();
    assert_eq!(events(&batch), expected(&MODIFIERS, true));
    assert_eq!(batch.len(), 11);
}

#[test]
fn the_batch_releases_before_it_presses() {
    let batch = all_held();
    let press = position(&batch, (CTRL, false));
    let before = events(&batch)[..press].to_vec();
    assert!(
        before.iter().all(|(code, up)| *up || *code == MASK),
        "antes de presionar Control solo hay mascara y soltados"
    );
}

#[test]
fn whatever_the_keyboard_state_the_batch_ends_with_the_paste() {
    let all = events(&paste_batch());
    assert_eq!(all[all.len() - 4..], PASTE);
}

#[test]
fn both_windows_keys_are_released_when_both_are_held() {
    let batch = paste_batch_with(|code| code == VK_LWIN || code == VK_RWIN);
    assert_eq!(events(&batch), expected(&[VK_LWIN, VK_RWIN], true));
    assert_eq!(count(&batch, MASK), 2, "una sola mascara para las dos");
}

#[test]
fn the_windows_key_is_released_before_the_v_is_pressed() {
    for held in [VK_LWIN, VK_RWIN] {
        let batch = only(held);
        assert!(
            position(&batch, (held.0, true)) < position(&batch, (V, false)),
            "con la tecla Windows pisada, la V abre el historial del sistema"
        );
    }
}

#[test]
fn a_modifier_nobody_holds_gets_no_event_at_all() {
    for held in MODIFIERS {
        let batch = only(held);
        for other in MODIFIERS {
            if other != held && other != VK_CONTROL {
                assert_eq!(
                    count(&batch, other.0),
                    0,
                    "soltar una tecla no pisada hace que Outlook muestre sus KeyTips"
                );
            }
        }
    }
}

#[test]
fn only_control_and_v_are_ever_pressed_besides_the_mask() {
    for batch in [
        none_held(),
        all_held(),
        only(VK_MENU),
        only(VK_SHIFT),
        only(VK_LWIN),
        only(VK_CONTROL),
    ] {
        for (code, up) in events(&batch) {
            assert!(
                up || [CTRL, V, MASK].contains(&code),
                "se presiono una tecla ajena al pegado: {code:#x}"
            );
        }
    }
}

#[test]
fn alt_is_never_pressed_only_released() {
    let batch = only(VK_MENU);
    assert_eq!(count(&batch, VK_MENU.0), 1);
    assert_eq!(
        position(&batch, (VK_MENU.0, true)),
        2,
        "nunca se presiona Alt, solo se suelta tras la mascara"
    );
}

#[test]
fn every_non_mask_event_carries_a_scan_code() {
    for batch in [all_held(), none_held(), only(VK_MENU)] {
        for one in batch {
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
fn the_mask_events_carry_the_scan_code_windows_maps_for_its_key() {
    let mapped = unsafe { MapVirtualKeyW(u32::from(MASK), MAP_VIRTUAL_KEY_TYPE(0)) } as u16;
    for one in mask_batch() {
        assert_eq!(unsafe { one.Anonymous.ki.wScan }, mapped);
    }
}

#[test]
fn every_event_is_marked_as_ours() {
    for batch in [all_held(), none_held(), only(VK_MENU)] {
        for one in batch {
            assert_eq!(unsafe { one.Anonymous.ki.dwExtraInfo }, OURS);
        }
    }
}

#[test]
fn the_batch_is_not_sent_in_pieces() {
    assert_eq!(
        none_held().len(),
        4,
        "partirlo deja que otro inyector se intercale"
    );
    assert_eq!(
        all_held().len(),
        11,
        "partirlo deja que otro inyector se intercale"
    );
}

#[test]
fn nothing_is_flagged_as_a_bare_scan_code() {
    for batch in [all_held(), none_held()] {
        for one in batch {
            let flags = unsafe { one.Anonymous.ki.dwFlags };
            assert!(
                !flags.contains(KEYEVENTF_SCANCODE),
                "el codigo virtual es el que respeta la distribucion"
            );
        }
    }
}

#[test]
fn the_mask_is_one_tap_of_a_key_no_app_answers_to() {
    let batch = mask_batch();
    assert_eq!(events(&batch), [(MASK, false), (MASK, true)]);
    assert!(
        batch
            .iter()
            .all(|one| unsafe { one.Anonymous.ki.dwExtraInfo } == OURS)
    );
}

#[test]
fn with_no_alt_or_windows_key_held_there_is_no_menu_to_keep_closed() {
    if MENU_OPENERS.into_iter().any(pressed) {
        return;
    }
    assert!(mask_menu());
}
