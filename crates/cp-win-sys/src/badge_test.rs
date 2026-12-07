use super::*;

const SHIPPED: &[u8] = include_bytes!("../../../app/src-tauri/icons/small.ico");

fn ico_of(sides: &[u32]) -> Vec<u8> {
    let mut head = vec![0, 0, 1, 0];
    head.extend_from_slice(&u16::try_from(sides.len()).unwrap().to_le_bytes());
    let mut body = Vec::new();
    let start = 6 + 16 * sides.len();
    for side in sides {
        let data = side.to_le_bytes();
        let edge = u8::try_from(side % 256).unwrap();
        head.extend_from_slice(&[edge, edge, 0, 0, 1, 0, 32, 0]);
        head.extend_from_slice(&u32::try_from(data.len()).unwrap().to_le_bytes());
        head.extend_from_slice(&u32::try_from(start + body.len()).unwrap().to_le_bytes());
        body.extend_from_slice(&data);
    }
    head.extend(body);
    head
}

#[test]
fn the_shipped_icon_has_a_frame_for_every_taskbar_and_tray_scale() {
    let carried: Vec<u32> = frames(SHIPPED).iter().map(|(side, _)| *side).collect();
    for dpi in [96, 120, 144, 192] {
        let (small, big) = sides(dpi);
        assert!(
            carried.contains(&small),
            "no {small} px frame for {dpi} dpi: {carried:?}"
        );
        assert!(
            carried.contains(&big),
            "no {big} px frame for {dpi} dpi: {carried:?}"
        );
    }
}

#[test]
fn every_shipped_frame_is_a_png() {
    for (side, bytes) in frames(SHIPPED) {
        assert!(
            bytes.starts_with(b"\x89PNG"),
            "the {side} px frame is not a png"
        );
    }
}

#[test]
fn the_exact_side_wins_then_the_next_larger_then_the_largest() {
    let ico = ico_of(&[16, 24, 32, 256]);
    assert_eq!(pick(&ico, 24).map(|(side, _)| side), Some(24));
    assert_eq!(pick(&ico, 20).map(|(side, _)| side), Some(24));
    assert_eq!(pick(&ico, 40).map(|(side, _)| side), Some(256));
    assert_eq!(pick(&ico, 300).map(|(side, _)| side), Some(256));
    assert_eq!(
        pick(&ico, 32).map(|(_, bytes)| bytes),
        Some(&32u32.to_le_bytes()[..])
    );
}

#[test]
fn a_file_that_is_not_an_icon_has_no_frames() {
    assert!(frames(b"").is_empty());
    assert!(frames(b"\x89PNG\r\n\x1a\n").is_empty());
    assert!(pick(&[0, 0, 2, 0, 1, 0], 16).is_none());
}

#[test]
fn a_frame_that_points_past_the_end_is_skipped() {
    let mut ico = ico_of(&[16, 32]);
    let cut = ico.len() - 2;
    ico.truncate(cut);
    let kept: Vec<u32> = frames(&ico).iter().map(|(side, _)| *side).collect();
    assert_eq!(kept, vec![16]);
}

#[test]
fn the_taskbar_side_is_half_again_the_small_icon() {
    assert_eq!(sides(96), (16, 24));
    assert_eq!(sides(120), (20, 30));
    assert_eq!(sides(144), (24, 36));
    assert_eq!(sides(192), (32, 48));
}

#[test]
fn a_window_that_does_not_exist_is_not_crashed_on() {
    let _ = wear(0, SHIPPED);
    let _ = wear(0x7fff_ffff, SHIPPED);
}

#[test]
fn every_shipped_frame_is_square_and_as_wide_as_its_directory_entry() {
    for (side, bytes) in frames(SHIPPED) {
        let header = bytes.get(16..24).expect("a png header");
        let width = u32::from_be_bytes([header[0], header[1], header[2], header[3]]);
        let height = u32::from_be_bytes([header[4], header[5], header[6], header[7]]);
        assert_eq!((width, height), (side, side), "the {side} px frame lies");
    }
}

#[test]
fn an_icon_directory_with_no_entries_has_no_frames() {
    let empty = [0, 0, 1, 0, 0, 0];
    assert!(frames(&empty).is_empty());
    assert!(pick(&empty, 16).is_none());
}

#[test]
fn the_same_side_is_made_into_an_icon_only_once() {
    let first = icon_of(SHIPPED, 24).expect("an icon");
    assert_ne!(first, 0);
    assert_eq!(icon_of(SHIPPED, 24), Some(first));
}

#[test]
fn a_side_larger_than_every_frame_is_left_to_the_window_s_own_icon() {
    let largest = frames(SHIPPED)
        .iter()
        .map(|(side, _)| *side)
        .max()
        .expect("frames");
    assert_eq!(icon_of(SHIPPED, largest + 6), None);
}
