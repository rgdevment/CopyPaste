use super::*;

const JANUARY: i64 = 1_768_478_400_000;
const JULY: i64 = 1_784_116_800_000;

#[test]
fn the_offset_at_any_instant_is_whole_minutes_inside_the_zones_that_exist() {
    for at in [0, JANUARY, JULY] {
        let offset = utc_offset_at(at);
        assert_eq!(offset % 60, 0, "{at}");
        assert!((-12 * 3_600..=14 * 3_600).contains(&offset), "{offset}");
    }
}

#[test]
fn summer_and_winter_differ_by_at_most_the_hour_daylight_saving_moves() {
    assert!((utc_offset_at(JANUARY) - utc_offset_at(JULY)).abs() <= 3_600);
}

#[test]
fn an_instant_before_windows_could_count_has_no_offset() {
    assert_eq!(utc_offset_at(i64::MIN), 0);
}

#[test]
fn the_user_clock_is_read_as_twelve_or_twenty_four_hours() {
    match hours() {
        Hours::TwentyFour => {}
        Hours::Twelve { am, pm, .. } => {
            assert!(!am.is_empty() && !pm.is_empty());
            assert_ne!(am, pm);
        }
    }
}

#[test]
fn the_short_time_picture_of_the_user_names_an_hour() {
    let picture = user_locale_said(LOCALE_SSHORTTIME);
    assert!(picture.contains(['h', 'H']), "{picture}");
}

#[test]
fn the_boot_was_in_the_past_and_after_the_first_windows_with_this_api() {
    let booted = booted_at().expect("booted");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("now")
        .as_millis() as i64;
    assert!(booted < now, "{booted} {now}");
    assert!(booted > 1_167_609_600_000, "after 2007: {booted}");
}
