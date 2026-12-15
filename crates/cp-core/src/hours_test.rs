use super::*;

fn twelve(am: &str, pm: &str, mark_first: bool) -> Hours {
    Hours::Twelve {
        am: am.into(),
        pm: pm.into(),
        mark_first,
    }
}

#[test]
fn a_windows_picture_with_a_small_h_is_twelve_hours() {
    assert_eq!(
        Hours::of_picture("h:mm tt", "AM", "PM"),
        twelve("AM", "PM", false)
    );
    assert_eq!(
        Hours::of_picture("hh:mm tt", "a. m.", "p. m."),
        twelve("a. m.", "p. m.", false)
    );
}

#[test]
fn a_picture_with_a_capital_h_is_twenty_four_hours() {
    assert_eq!(Hours::of_picture("HH:mm", "AM", "PM"), Hours::TwentyFour);
    assert_eq!(Hours::of_picture("H:mm", "", ""), Hours::TwentyFour);
    assert_eq!(Hours::of_picture("HH", "AM", "PM"), Hours::TwentyFour);
}

#[test]
fn a_mark_before_the_hour_is_said_first() {
    assert_eq!(
        Hours::of_picture("tt h:mm", "上午", "下午"),
        twelve("上午", "下午", true)
    );
    assert_eq!(
        Hours::of_picture("a h", "上午", "下午"),
        twelve("上午", "下午", true)
    );
}

#[test]
fn an_apple_template_with_a_small_h_or_k_is_twelve_hours() {
    assert_eq!(
        Hours::of_picture("h a", "AM", "PM"),
        twelve("AM", "PM", false)
    );
    assert_eq!(
        Hours::of_picture("aK:mm", "午前", "午後"),
        twelve("午前", "午後", true)
    );
    assert_eq!(Hours::of_picture("k:mm", "AM", "PM"), Hours::TwentyFour);
}

#[test]
fn letters_inside_quotes_are_text_not_the_hour() {
    assert_eq!(Hours::of_picture("HH'h'mm", "AM", "PM"), Hours::TwentyFour);
    assert_eq!(
        Hours::of_picture("'Heure' h:mm tt", "AM", "PM"),
        twelve("AM", "PM", false)
    );
    assert_eq!(
        Hours::of_picture("h 'o''clock' a", "AM", "PM"),
        twelve("AM", "PM", false)
    );
}

#[test]
fn empty_marks_fall_back_to_am_and_pm() {
    assert_eq!(
        Hours::of_picture("h:mm tt", "", "  "),
        twelve("AM", "PM", false)
    );
    assert_eq!(
        Hours::of_picture("h:mm tt", " am ", "pm"),
        twelve("am", "pm", false)
    );
}

#[test]
fn a_picture_without_an_hour_keeps_twenty_four_hours() {
    assert_eq!(Hours::of_picture("", "AM", "PM"), Hours::TwentyFour);
    assert_eq!(Hours::of_picture("mm:ss", "AM", "PM"), Hours::TwentyFour);
    assert_eq!(Hours::default(), Hours::TwentyFour);
}

#[test]
fn the_first_hour_letter_decides_the_clock() {
    assert_eq!(Hours::of_picture("H:mm h", "AM", "PM"), Hours::TwentyFour);
    assert_eq!(
        Hours::of_picture("h:mm H", "AM", "PM"),
        twelve("AM", "PM", false)
    );
}

#[test]
fn the_first_mark_decides_whether_it_is_said_first() {
    assert_eq!(
        Hours::of_picture("a h a", "AM", "PM"),
        twelve("AM", "PM", true)
    );
    assert_eq!(
        Hours::of_picture("mm h", "AM", "PM"),
        twelve("AM", "PM", false),
        "a letter that is no mark says nothing about where the mark goes"
    );
}
