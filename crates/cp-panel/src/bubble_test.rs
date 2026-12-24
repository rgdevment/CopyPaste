use super::*;

#[test]
fn a_long_text_is_worth_a_bubble_and_a_short_one_is_not() {
    let long = "word ".repeat(40);
    assert!(worth(Some(Kind::Text), &long, 2));
    assert!(!worth(Some(Kind::Text), "short", 2));
}

#[test]
fn only_text_like_kinds_are_worth_a_bubble() {
    let long = "word ".repeat(100);
    for kind in [None, Some(Kind::Text), Some(Kind::Code), Some(Kind::Json)] {
        assert!(worth(kind, &long, 2), "{kind:?}");
    }
    for kind in [
        Kind::Link,
        Kind::Email,
        Kind::Phone,
        Kind::Color,
        Kind::Ip,
        Kind::Uuid,
        Kind::Image,
        Kind::File,
        Kind::Folder,
        Kind::Audio,
        Kind::Video,
        Kind::Token,
    ] {
        assert!(!worth(Some(kind), &long, 2), "{kind:?}");
    }
}

#[test]
fn more_lines_than_shown_are_worth_a_bubble() {
    assert!(worth(Some(Kind::Text), "a\nb\nc", 2));
    assert!(!worth(Some(Kind::Text), "a\nb", 2));
    assert!(
        !worth(Some(Kind::Text), "a\nb\n\n  ", 2),
        "trailing blanks do not count"
    );
}

#[test]
fn more_characters_than_fit_the_shut_lines_are_worth_a_bubble() {
    let fits = "x".repeat(SHUT_CHARS_PER_LINE * 2);
    assert!(!worth(Some(Kind::Text), &fits, 2));
    assert!(worth(Some(Kind::Text), &format!("{fits}x"), 2));
    assert!(
        worth(Some(Kind::Text), &format!("{fits}x"), 0),
        "zero lines count as one"
    );
    assert!(!worth(Some(Kind::Text), "", 1));
    assert!(!worth(Some(Kind::Text), "   ", 1));
}

#[test]
fn lines_are_counted_without_the_blank_edges_and_never_below_one() {
    assert_eq!(lines_in("a\nb\nc\n\n"), 3);
    assert_eq!(lines_in(""), 1);
}

#[test]
fn a_short_text_is_trimmed_only_of_its_blank_edges() {
    assert_eq!(trimmed("  hi there \n"), "hi there");
}

#[test]
fn a_long_text_is_capped_at_the_most_with_an_ellipsis() {
    let said = "a".repeat(MOST_CHARS + 500);
    let cut = trimmed(&said);
    assert_eq!(cut.chars().count(), MOST_CHARS + 1);
    assert!(cut.ends_with('…'));
    let exact = "a".repeat(MOST_CHARS);
    assert_eq!(trimmed(&exact), exact);
}

#[test]
fn trimming_multibyte_text_never_cuts_inside_a_character() {
    for unit in ["é", "日本", "😀"] {
        let said = unit.repeat(MOST_CHARS + 10);
        let cut = trimmed(&said);
        assert!(cut.ends_with('…'), "{unit}");
        assert_eq!(cut.chars().count(), MOST_CHARS + 1, "{unit}");
    }
}

#[test]
fn the_head_counts_the_lines_in_the_chosen_tongue() {
    assert_eq!(
        head_of(crate::tongues::en(), "a\nb\nc"),
        "Full text · 3 lines"
    );
    assert_eq!(head_of(crate::tongues::en(), "a"), "Full text · 1 line");
}

fn screen() -> Area {
    Area {
        left: 0.0,
        top: 0.0,
        right: 1920.0,
        bottom: 1080.0,
    }
}

fn panel_at(left: f64, right: f64) -> Area {
    Area {
        left,
        top: 100.0,
        right,
        bottom: 700.0,
    }
}

#[test]
fn the_bubble_goes_right_of_the_panel_when_there_is_room() {
    let spot = place(panel_at(100.0, 580.0), 300.0, (340.0, 200.0), screen(), 1.0);
    assert!(spot.tail_left);
    assert_eq!(spot.x, 580.0 + GAP);
}

#[test]
fn the_bubble_goes_left_of_the_panel_when_the_right_has_no_room() {
    let spot = place(
        panel_at(1400.0, 1880.0),
        300.0,
        (340.0, 200.0),
        screen(),
        1.0,
    );
    assert!(!spot.tail_left);
    assert_eq!(spot.x, 1400.0 - GAP - 340.0);
}

#[test]
fn the_bubble_stays_inside_the_screen_and_its_tail_inside_its_height() {
    for (left, right) in [(0.0, 480.0), (1440.0, 1920.0), (700.0, 1180.0)] {
        for middle in [-500.0, 0.0, 300.0, 1070.0, 5000.0] {
            for unit in [1.0, 1.5, 2.0] {
                let size = (340.0 * unit, 260.0 * unit);
                let spot = place(panel_at(left, right), middle, size, screen(), unit);
                let label = format!("{left} {middle} {unit}: {spot:?}");
                assert!(spot.x >= 0.0 && spot.x + size.0 <= 1920.0, "{label}");
                assert!(spot.y >= 0.0 && spot.y + size.1 <= 1080.0, "{label}");
                assert!(spot.tail_y >= 0.0 && spot.tail_y <= size.1, "{label}");
            }
        }
    }
}

#[test]
fn the_tail_points_at_the_chosen_card() {
    let spot = place(panel_at(100.0, 580.0), 400.0, (340.0, 200.0), screen(), 1.0);
    assert_eq!(spot.y + spot.tail_y, 400.0);
}

#[test]
fn pointing_at_another_row_than_the_marked_one_is_elsewhere() {
    assert_eq!(pointed(1, 0, None), Pointed::Elsewhere);
    assert_eq!(pointed(1, 0, Some(0)), Pointed::Elsewhere);
    assert_eq!(pointed(1, 0, Some(1)), Pointed::Elsewhere);
}

#[test]
fn arriving_on_the_marked_row_is_back() {
    assert_eq!(pointed(2, 2, None), Pointed::Back);
    assert_eq!(pointed(2, 2, Some(1)), Pointed::Back);
}

#[test]
fn moving_within_the_marked_row_is_still() {
    assert_eq!(pointed(2, 2, Some(2)), Pointed::Still);
}

#[test]
fn a_hovered_mark_is_left_behind_while_the_pointer_is_not_on_it() {
    assert!(left_behind(None, 3, 3));
    assert!(left_behind(Some(2), 3, 3));
    assert!(!left_behind(Some(3), 3, 3));
    assert!(!left_behind(None, 3, 2), "the mark is not the hovered row");
    assert!(!left_behind(None, 0, -1), "keyboard selection");
}

#[test]
fn a_panel_on_a_doubled_screen_is_measured_in_the_steps_of_the_screen() {
    let panel = stepped((1_840.0, 200.0), (960.0, 1_240.0), 2.0);
    assert_eq!((panel.left, panel.top), (920.0, 100.0));
    assert_eq!((panel.right, panel.bottom), (1_400.0, 720.0));
    let room = Area {
        left: 0.0,
        top: 25.0,
        right: 1_440.0,
        bottom: 820.0,
    };
    let spot = place(panel, 300.0, (340.0, 200.0), room, 1.0);
    assert!(!spot.tail_left, "the right has forty steps left: {spot:?}");
    assert_eq!(spot.x, 920.0 - GAP - 340.0);
}

#[test]
fn a_panel_on_a_plain_screen_keeps_its_pixels() {
    let panel = stepped((-1_000.0, 30.0), (480.0, 620.0), 1.0);
    assert_eq!((panel.left, panel.right), (-1_000.0, -520.0));
    assert_eq!((panel.top, panel.bottom), (30.0, 650.0));
}

const WIDE_SCREEN: Area = Area {
    left: 0.0,
    top: 0.0,
    right: 1920.0,
    bottom: 1080.0,
};

fn panel_between(left: f64, right: f64) -> Area {
    Area {
        left,
        top: 100.0,
        right,
        bottom: 720.0,
    }
}

#[test]
fn on_a_doubled_screen_the_gap_and_the_tail_room_double_too() {
    let spot = place(
        panel_between(100.0, 580.0),
        400.0,
        (300.0, 200.0),
        WIDE_SCREEN,
        2.0,
    );
    assert!(spot.tail_left);
    assert_eq!(spot.x, 580.0 + 16.0);
    assert_eq!(spot.y, 400.0 - 48.0);
    assert_eq!(spot.tail_y, 48.0);
}

#[test]
fn on_a_doubled_screen_the_bubble_keeps_a_doubled_edge_from_the_top() {
    let spot = place(
        panel_between(100.0, 580.0),
        20.0,
        (300.0, 200.0),
        WIDE_SCREEN,
        2.0,
    );
    assert_eq!(spot.y, 16.0);
    assert_eq!(spot.tail_y, 4.0);
}

#[test]
fn a_bubble_that_would_start_right_at_the_left_edge_goes_left() {
    let spot = place(
        panel_between(316.0, 1900.0),
        400.0,
        (300.0, 200.0),
        WIDE_SCREEN,
        2.0,
    );
    assert!(!spot.tail_left);
    assert_eq!(spot.x, 0.0);
}
