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
fn the_boot_was_in_the_past_and_after_the_first_mac_with_this_call() {
    let booted = booted_at().expect("booted");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("now")
        .as_millis() as i64;
    assert!(booted < now, "{booted} {now}");
    assert!(booted > 978_307_200_000, "after 2001: {booted}");
}
