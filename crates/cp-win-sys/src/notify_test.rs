use super::*;

fn read(tip: &[u16; 128]) -> String {
    let end = tip.iter().position(|unit| *unit == 0).unwrap_or(tip.len());
    String::from_utf16(&tip[..end]).unwrap()
}

#[test]
fn a_short_tip_is_kept_whole_and_ends_in_a_nul() {
    let tip = tip_text("CoPanda: paused");
    assert_eq!(read(&tip), "CoPanda: paused");
    assert_eq!(tip[15], 0);
}

#[test]
fn a_long_tip_is_cut_to_what_the_shell_holds_with_room_for_the_nul() {
    let tip = tip_text(&"a".repeat(300));
    assert_eq!(read(&tip).len(), 127);
    assert_eq!(tip[127], 0);
}

#[test]
fn a_cut_never_leaves_half_of_a_surrogate_pair() {
    let said = format!("{}😀", "a".repeat(126));
    let tip = tip_text(&said);
    assert_eq!(read(&tip), "a".repeat(126));
}

#[test]
fn an_icon_the_shell_does_not_know_is_not_retipped() {
    assert!(!retip(
        0,
        0x0b6f_3a6e_5d2c_4b1a_9e8f_7a6b_5c4d_3e2f,
        "CoPanda"
    ));
}
