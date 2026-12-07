use super::*;

fn three() -> Spread {
    Spread::of(
        7,
        vec!["C:/a.png".into(), "C:/b.png".into(), "C:/c.png".into()],
    )
    .expect("three files spread")
}

#[test]
fn one_file_does_not_spread() {
    assert_eq!(Spread::of(1, vec!["a".into()]), None);
}

#[test]
fn nothing_marked_or_everything_marked_pastes_the_whole_group() {
    let mut spread = three();
    assert_eq!(spread.picked(), None);
    for at in 0..3 {
        spread.toggle(at);
    }
    assert_eq!(spread.picked(), None);
}

#[test]
fn the_marked_files_are_picked_in_their_order() {
    let mut spread = three();
    spread.toggle(2);
    spread.toggle(0);
    assert_eq!(
        spread.picked(),
        Some(vec!["C:/a.png".to_owned(), "C:/c.png".to_owned()])
    );
    assert_eq!(picked_for(Some(&spread), 7), spread.picked());
    assert_eq!(picked_for(Some(&spread), 8), None);
}

fn paths(count: usize) -> Vec<String> {
    (0..count).map(|at| format!("C:/f{at}.png")).collect()
}

#[test]
fn nothing_or_everything_marked_counts_and_a_second_toggle_unmarks() {
    let mut spread = three();
    assert_eq!(spread.marked_count(), 0);
    assert_eq!(spread.toggle(1), Some(true));
    assert_eq!(spread.marked_count(), 1);
    assert_eq!(spread.toggle(1), Some(false));
    assert_eq!(spread.marked_count(), 0);
}

#[test]
fn toggling_out_of_range_changes_nothing() {
    let mut spread = three();
    assert_eq!(spread.toggle(3), None);
    assert_eq!(spread.toggle(usize::MAX), None);
    assert_eq!(spread.marked_count(), 0);
}

#[test]
fn removing_one_file_leaves_the_others_in_order() {
    let spread = three();
    assert_eq!(
        spread.without(0),
        Some(vec!["C:/b.png".to_owned(), "C:/c.png".to_owned()])
    );
    assert_eq!(
        spread.without(1),
        Some(vec!["C:/a.png".to_owned(), "C:/c.png".to_owned()])
    );
    assert_eq!(
        spread.without(2),
        Some(vec!["C:/a.png".to_owned(), "C:/b.png".to_owned()])
    );
}

#[test]
fn removing_a_file_that_is_not_there_gives_nothing() {
    let spread = three();
    assert_eq!(spread.without(3), None);
    assert_eq!(spread.without(usize::MAX), None);
}

#[test]
fn a_group_of_two_can_lose_one_and_keeps_the_other() {
    let spread = Spread::of(1, vec!["a".into(), "b".into()]).expect("two files spread");
    assert_eq!(spread.without(0), Some(vec!["b".to_owned()]));
    assert_eq!(spread.without(1), Some(vec!["a".to_owned()]));
}

#[test]
fn names_come_from_the_last_segment_of_windows_and_posix_paths() {
    assert_eq!(name_of(r"C:\Users\me\photo.png"), "photo.png");
    assert_eq!(name_of("/Users/me/photo.png"), "photo.png");
    assert_eq!(name_of(r"C:/mixed\path/photo.png"), "photo.png");
}

#[test]
fn trailing_separators_do_not_hide_the_name() {
    assert_eq!(name_of(r"C:\Users\me\Docs\"), "Docs");
    assert_eq!(name_of("/Users/me/Docs/"), "Docs");
    assert_eq!(name_of("/Users/me/Docs//"), "Docs");
}

#[test]
fn a_bare_name_or_a_root_stays_as_it_is() {
    assert_eq!(name_of("photo.png"), "photo.png");
    assert_eq!(name_of("/"), "/");
    assert_eq!(name_of(""), "");
}

#[test]
fn the_kind_of_a_file_follows_its_extension_and_a_directory_is_a_folder() {
    assert_eq!(kind_of("C:/a/photo.png", false), Kind::Image);
    assert_eq!(kind_of(r"C:\a\PHOTO.JPG", false), Kind::Image);
    assert_eq!(kind_of("/a/clip.mp4", false), Kind::Video);
    assert_eq!(kind_of("/a/song.mp3", false), Kind::Audio);
    assert_eq!(kind_of("/a/notes.txt", false), Kind::File);
    assert_eq!(kind_of("/a/photo.png", true), Kind::Folder);
    assert_eq!(kind_of("C:/a/Docs/", true), Kind::Folder);
}

#[test]
fn only_images_are_decoded() {
    assert!(decodable(Kind::Image));
    for kind in [
        Kind::File,
        Kind::Folder,
        Kind::Video,
        Kind::Audio,
        Kind::Text,
    ] {
        assert!(!decodable(kind), "{kind:?}");
    }
}

#[test]
fn rows_round_up_by_the_columns() {
    assert_eq!(rows_of(0), 0);
    assert_eq!(rows_of(1), 1);
    assert_eq!(rows_of(4), 1);
    assert_eq!(rows_of(5), 2);
    assert_eq!(rows_of(12), 3);
    assert_eq!(rows_of(13), 4);
}

#[test]
fn the_grid_grows_by_rows_and_stops_at_the_shown_ones() {
    let one = CELL;
    let two = 2.0 * CELL + CELL_GAP;
    let three = 3.0 * CELL + 2.0 * CELL_GAP;
    assert_eq!(grid_px(1), one);
    assert_eq!(grid_px(4), one);
    assert_eq!(grid_px(5), two);
    assert_eq!(grid_px(8), two);
    assert_eq!(grid_px(12), three);
    assert_eq!(grid_px(13), three);
    assert_eq!(grid_px(50), three);
    assert_eq!(grid_px(0), one);
}

#[test]
fn the_plain_open_height_adds_the_frame_to_the_grid() {
    for count in [2, 5, 13, 50] {
        assert_eq!(plain_open_px(count), PLAIN_FRAME + grid_px(count));
    }
}

#[test]
fn pasting_says_all_when_nothing_or_everything_is_marked() {
    let es = Language::for_locale("es");
    assert_eq!(paste_said(Language::EN, 0, 5), "Paste all 5");
    assert_eq!(paste_said(Language::EN, 5, 5), "Paste all 5");
    assert_eq!(paste_said(Language::EN, 9, 5), "Paste all 5");
    assert_eq!(paste_said(es, 0, 5), "Pegar los 5");
    assert_eq!(paste_said(es, 5, 5), "Pegar los 5");
}

#[test]
fn pasting_says_how_many_of_the_group_are_marked() {
    let es = Language::for_locale("es");
    assert_eq!(paste_said(Language::EN, 2, 5), "Paste 2 of 5");
    assert_eq!(paste_said(es, 2, 5), "Pegar 2 de 5");
}

#[test]
fn the_unfold_button_says_how_many_files_it_shows() {
    let es = Language::for_locale("es");
    assert_eq!(show_said(Language::EN, 8), "Show all 8");
    assert_eq!(show_said(es, 8), "Ver los 8");
}

#[test]
fn a_thumb_name_is_a_sixteen_digit_hex_png() {
    let name = thumb_name("C:/a.png", 10, 20, 256);
    let digits = name
        .strip_prefix("spot-")
        .and_then(|rest| rest.strip_suffix(".png"))
        .expect("spot-<hex>.png");
    assert_eq!(digits.len(), 16);
    assert!(digits.chars().all(|one| one.is_ascii_hexdigit()));
    assert_eq!(digits, digits.to_lowercase());
}

#[test]
fn a_thumb_name_is_stable_and_changes_with_the_file() {
    let base = thumb_name("C:/a.png", 10, 20, 256);
    assert_eq!(base, thumb_name("C:/a.png", 10, 20, 256));
    assert_ne!(base, thumb_name("C:/a.png", 11, 20, 256));
    assert_ne!(base, thumb_name("C:/a.png", 10, 21, 256));
    assert_ne!(base, thumb_name("C:/b.png", 10, 20, 256));
}

#[test]
fn a_spread_of_many_files_starts_unmarked() {
    let spread = Spread::of(3, paths(13)).expect("spreads");
    assert_eq!(spread.id, 3);
    assert_eq!(spread.marked, vec![false; 13]);
}
