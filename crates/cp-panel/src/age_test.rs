use super::*;
use crate::tongues::{en, es, zh, zh_hant};

#[test]
fn chinese_ages_and_dates_use_local_units_and_order() {
    let language = zh();
    assert_eq!(span_in(language, 30_000), "不足 1 分钟");
    assert_eq!(span_in(language, 2 * HOUR), "2 小时");
    assert_eq!(age_in(language, 2 * MINUTE, 0), "2 分钟前");
    assert_eq!(when_said(When::Today, language), "今天");
    assert_eq!(date_of(0, 0, 0, 0, language), "1月1日");
    assert_eq!(date_of(366 * DAY, 0, 0, 0, language), "1970年1月1日");
}

#[test]
fn the_age_reads_the_way_the_card_shows_it() {
    let now = 10 * DAY;
    assert_eq!(age_text(now, now - 5_000), "ahora");
    assert_eq!(age_text(now, now - 9 * MINUTE), "9 min");
    assert_eq!(age_text(now, now - 3 * HOUR), "3 h");
    assert_eq!(age_text(now, now - 30 * HOUR), "ayer");
    assert_eq!(age_text(now, now - 3 * DAY), "3 d");
    assert_eq!(age_text(now, now - 9 * DAY), "1 sem");
    assert_eq!(age_text(now, now - 100 * DAY), "3 mes");
    assert_eq!(age_text(now, now - 800 * DAY), "2 a");
}

#[test]
fn each_unit_starts_exactly_at_its_threshold() {
    let now = 1_000 * DAY;
    assert_eq!(age_text(now, now - MINUTE + 1), "ahora");
    assert_eq!(age_text(now, now - MINUTE), "1 min");
    assert_eq!(age_text(now, now - HOUR + 1), "59 min");
    assert_eq!(age_text(now, now - HOUR), "1 h");
    assert_eq!(age_text(now, now - DAY + 1), "23 h");
    assert_eq!(age_text(now, now - DAY), "ayer");
    assert_eq!(age_text(now, now - 2 * DAY + 1), "ayer");
    assert_eq!(age_text(now, now - 2 * DAY), "2 d");
    assert_eq!(age_text(now, now - 7 * DAY + 1), "6 d");
    assert_eq!(age_text(now, now - 7 * DAY), "1 sem");
    assert_eq!(age_text(now, now - 30 * DAY + 1), "4 sem");
    assert_eq!(age_text(now, now - 30 * DAY), "1 mes");
    assert_eq!(age_text(now, now - 365 * DAY + 1), "12 mes");
    assert_eq!(age_text(now, now - 365 * DAY), "1 a");
}

#[test]
fn a_clock_that_runs_behind_the_item_is_still_now() {
    assert_eq!(age_text(100, 5_000), "ahora");
}

#[test]
fn the_same_ages_read_in_english_when_english_is_the_tongue() {
    let now = 10 * DAY;
    assert_eq!(age_in(en(), now, now - 5_000), "now");
    assert_eq!(age_in(en(), now, now - 9 * MINUTE), "9 min");
    assert_eq!(age_in(en(), now, now - 30 * HOUR), "yesterday");
    assert_eq!(age_in(en(), now, now - 9 * DAY), "1 w");
    assert_eq!(age_in(en(), now, now - 100 * DAY), "3 mo");
    assert_eq!(age_in(en(), now, now - 800 * DAY), "2 y");
}

#[test]
fn a_span_of_one_counts_in_the_singular() {
    assert_eq!(super::span_in(es(), 86_400_000), "1 día");
    assert_eq!(super::span_in(es(), 30 * 86_400_000), "1 mes");
    assert_eq!(super::span_in(es(), 365 * 86_400_000), "1 año");
    assert_eq!(super::span_in(en(), 86_400_000), "1 day");
    assert_eq!(super::span_in(en(), 30 * 86_400_000), "1 month");
}

#[test]
fn a_span_of_more_than_one_counts_in_the_plural() {
    assert_eq!(super::span_in(es(), 3 * 86_400_000), "3 días");
    assert_eq!(super::span_in(es(), 60 * 86_400_000), "2 meses");
    assert_eq!(super::span_in(en(), 730 * 86_400_000), "2 years");
}

#[test]
fn a_span_shorter_than_a_minute_says_so_without_a_number_that_reads_as_zero() {
    assert_eq!(super::span_in(es(), 0), "< 1 min");
    assert_eq!(super::span_in(es(), -5_000), "< 1 min");
}

#[test]
fn the_short_spans_read_the_same_in_both_tongues() {
    assert_eq!(super::span_in(es(), 5 * 60_000), "5 min");
    assert_eq!(super::span_in(en(), 5 * 60_000), "5 min");
    assert_eq!(super::span_in(es(), 3 * 3_600_000), "3 h");
}

const NOON_UTC: i64 = 1_791_201_600_000;
const SANTIAGO: i64 = -3 * 3_600;

#[test]
fn the_calendar_day_is_counted_where_the_person_lives() {
    assert_eq!(civil_of(0), (1970, 0, 1));
    assert_eq!(civil_of(20_731), (2026, 9, 5));
    assert_eq!(civil_of(11_016), (2000, 1, 29));
    assert_eq!(day_of(1_791_167_400_000, 0), 20_731);
    assert_eq!(
        day_of(1_791_167_400_000, SANTIAGO),
        20_730,
        "02:30 in UTC is still the evening before in Santiago"
    );
}

#[test]
fn what_was_copied_falls_into_now_today_yesterday_or_before() {
    assert_eq!(when_of(NOON_UTC, 1_791_201_300_000, 0, 0), When::Now);
    assert_eq!(when_of(NOON_UTC, 1_791_167_400_000, 0, 0), When::Today);
    assert_eq!(when_of(NOON_UTC, 1_791_155_400_000, 0, 0), When::Yesterday);
    assert_eq!(when_of(NOON_UTC, 1_788_426_000_000, 0, 0), When::Before);
    assert_eq!(
        when_of(NOON_UTC, 1_791_167_400_000, SANTIAGO, SANTIAGO),
        When::Yesterday,
        "the same instant is yesterday for someone three hours behind"
    );
    assert_eq!(
        when_of(NOON_UTC, NOON_UTC + 60_000, 0, 0),
        When::Now,
        "a clock a little ahead does not open a second group above Now"
    );
}

#[test]
fn inside_a_group_the_age_is_a_clock_or_a_date() {
    assert_eq!(
        age_in_group(NOON_UTC, 1_791_201_300_000, 0, 0, es(), &Hours::TwentyFour),
        "5 min"
    );
    assert_eq!(
        age_in_group(NOON_UTC, 1_791_167_400_000, 0, 0, es(), &Hours::TwentyFour),
        "02:30"
    );
    assert_eq!(
        age_in_group(NOON_UTC, 1_791_155_400_000, 0, 0, en(), &Hours::TwentyFour),
        "23:10"
    );
    assert_eq!(
        age_in_group(NOON_UTC, 1_788_426_000_000, 0, 0, es(), &Hours::TwentyFour),
        "3 sep"
    );
    assert_eq!(
        age_in_group(NOON_UTC, 1_788_426_000_000, 0, 0, en(), &Hours::TwentyFour),
        "3 Sep"
    );
    assert_eq!(
        age_in_group(NOON_UTC, 1_767_222_000_000, 0, 0, es(), &Hours::TwentyFour),
        "31 dic 2025"
    );
    assert_eq!(
        clock_of(1_791_167_400_000, SANTIAGO, &Hours::TwentyFour),
        "23:30"
    );
}

#[test]
fn every_group_has_a_name_in_both_languages() {
    for when in [When::Now, When::Today, When::Yesterday, When::Before] {
        assert!(!when_said(when, es()).is_empty());
        assert_ne!(when_said(when, es()), when_said(when, en()));
    }
}

#[test]
fn an_item_from_before_a_clock_change_keeps_the_hour_it_was_copied_at() {
    let summer = 3_600 * -3;
    let winter = 3_600 * -4;
    assert_eq!(
        age_in_group(
            NOON_UTC,
            1_791_167_400_000,
            summer,
            winter,
            es(),
            &Hours::TwentyFour
        ),
        "22:30",
        "the item's own offset sets its clock, not the one in force now"
    );
}

#[test]
fn chinese_spans_and_ages_cover_every_unit() {
    let zh = zh();
    assert_eq!(span_in(zh, 5 * MINUTE), "5 分钟");
    assert_eq!(span_in(zh, 3 * DAY), "3 天");
    assert_eq!(span_in(zh, 60 * DAY), "2 个月");
    assert_eq!(span_in(zh, 800 * DAY), "2 年");
    assert_eq!(age_in(zh, 30_000, 0), "刚刚");
    assert_eq!(age_in(zh, 5 * HOUR, 0), "5 小时前");
    assert_eq!(age_in(zh, DAY + HOUR, 0), "昨天");
    assert_eq!(age_in(zh, 3 * DAY, 0), "3 天前");
    assert_eq!(age_in(zh, 14 * DAY, 0), "2 周前");
    assert_eq!(age_in(zh, 90 * DAY, 0), "3 个月前");
    assert_eq!(age_in(zh, 800 * DAY, 0), "2 年前");
    assert_eq!(when_said(When::Now, zh), "刚刚");
    assert_eq!(when_said(When::Yesterday, zh), "昨天");
    assert_eq!(when_said(When::Before, zh), "更早");
}

#[test]
fn chinese_units_change_exactly_at_their_limits() {
    let zh = zh();
    assert_eq!(span_in(zh, MINUTE - 1), "不足 1 分钟");
    assert_eq!(span_in(zh, MINUTE), "1 分钟");
    assert_eq!(span_in(zh, HOUR), "1 小时");
    assert_eq!(span_in(zh, DAY), "1 天");
    assert_eq!(span_in(zh, 30 * DAY), "1 个月");
    assert_eq!(span_in(zh, 365 * DAY), "1 年");
    assert_eq!(age_in(zh, MINUTE, 0), "1 分钟前");
    assert_eq!(age_in(zh, HOUR, 0), "1 小时前");
    assert_eq!(age_in(zh, DAY, 0), "昨天");
    assert_eq!(age_in(zh, 2 * DAY, 0), "2 天前");
    assert_eq!(age_in(zh, 7 * DAY, 0), "1 周前");
    assert_eq!(age_in(zh, 30 * DAY, 0), "1 个月前");
    assert_eq!(age_in(zh, 365 * DAY, 0), "1 年前");
}

#[test]
fn traditional_chinese_ages_and_dates_use_local_units_and_order() {
    let language = zh_hant();
    assert_eq!(span_in(language, 30_000), "不足 1 分鐘");
    assert_eq!(span_in(language, 2 * HOUR), "2 小時");
    assert_eq!(age_in(language, 2 * MINUTE, 0), "2 分鐘前");
    assert_eq!(when_said(When::Today, language), "今天");
    assert_eq!(date_of(0, 0, 0, 0, language), "1月1日");
    assert_eq!(date_of(366 * DAY, 0, 0, 0, language), "1970年1月1日");
}

#[test]
fn traditional_chinese_spans_and_ages_cover_every_unit() {
    let zh = zh_hant();
    assert_eq!(span_in(zh, 5 * MINUTE), "5 分鐘");
    assert_eq!(span_in(zh, 3 * DAY), "3 天");
    assert_eq!(span_in(zh, 60 * DAY), "2 個月");
    assert_eq!(span_in(zh, 800 * DAY), "2 年");
    assert_eq!(age_in(zh, 30_000, 0), "剛剛");
    assert_eq!(age_in(zh, 5 * HOUR, 0), "5 小時前");
    assert_eq!(age_in(zh, DAY + HOUR, 0), "昨天");
    assert_eq!(age_in(zh, 3 * DAY, 0), "3 天前");
    assert_eq!(age_in(zh, 14 * DAY, 0), "2 週前");
    assert_eq!(age_in(zh, 90 * DAY, 0), "3 個月前");
    assert_eq!(age_in(zh, 800 * DAY, 0), "2 年前");
    assert_eq!(when_said(When::Now, zh), "剛剛");
    assert_eq!(when_said(When::Yesterday, zh), "昨天");
    assert_eq!(when_said(When::Before, zh), "更早");
}

#[test]
fn traditional_chinese_units_change_exactly_at_their_limits() {
    let zh = zh_hant();
    assert_eq!(span_in(zh, MINUTE - 1), "不足 1 分鐘");
    assert_eq!(span_in(zh, MINUTE), "1 分鐘");
    assert_eq!(span_in(zh, HOUR), "1 小時");
    assert_eq!(span_in(zh, DAY), "1 天");
    assert_eq!(span_in(zh, 30 * DAY), "1 個月");
    assert_eq!(span_in(zh, 365 * DAY), "1 年");
    assert_eq!(age_in(zh, MINUTE, 0), "1 分鐘前");
    assert_eq!(age_in(zh, HOUR, 0), "1 小時前");
    assert_eq!(age_in(zh, DAY, 0), "昨天");
    assert_eq!(age_in(zh, 2 * DAY, 0), "2 天前");
    assert_eq!(age_in(zh, 7 * DAY, 0), "1 週前");
    assert_eq!(age_in(zh, 30 * DAY, 0), "1 個月前");
    assert_eq!(age_in(zh, 365 * DAY, 0), "1 年前");
}

const DAY_START: i64 = NOON_UTC - 12 * HOUR;

fn at_clock(hour: i64, minute: i64) -> i64 {
    DAY_START + hour * HOUR + minute * MINUTE
}

fn twelve() -> Hours {
    Hours::Twelve {
        am: "AM".to_owned(),
        pm: "PM".to_owned(),
        mark_first: false,
    }
}

#[test]
fn midnight_reads_as_twelve_in_the_morning_on_a_twelve_hour_clock() {
    assert_eq!(clock_of(at_clock(0, 0), 0, &twelve()), "12:00 AM");
    assert_eq!(clock_of(at_clock(0, 45), 0, &twelve()), "12:45 AM");
}

#[test]
fn noon_reads_as_twelve_in_the_afternoon_on_a_twelve_hour_clock() {
    assert_eq!(clock_of(at_clock(12, 0), 0, &twelve()), "12:00 PM");
    assert_eq!(clock_of(at_clock(12, 15), 0, &twelve()), "12:15 PM");
}

#[test]
fn the_last_minute_of_the_day_reads_in_the_evening() {
    assert_eq!(clock_of(at_clock(23, 30), 0, &twelve()), "11:30 PM");
    assert_eq!(clock_of(at_clock(23, 59), 0, &twelve()), "11:59 PM");
}

#[test]
fn a_twelve_hour_clock_has_no_leading_zero_on_the_hour() {
    assert_eq!(clock_of(at_clock(9, 5), 0, &twelve()), "9:05 AM");
    assert_eq!(clock_of(at_clock(1, 0), 0, &twelve()), "1:00 AM");
    assert_eq!(clock_of(at_clock(13, 7), 0, &twelve()), "1:07 PM");
}

#[test]
fn a_twelve_hour_clock_says_the_marks_its_system_uses() {
    let spanish = Hours::Twelve {
        am: "a. m.".to_owned(),
        pm: "p. m.".to_owned(),
        mark_first: false,
    };
    assert_eq!(clock_of(at_clock(9, 5), 0, &spanish), "9:05 a. m.");
    assert_eq!(clock_of(at_clock(15, 30), 0, &spanish), "3:30 p. m.");
}

#[test]
fn a_mark_that_comes_first_is_written_before_the_hour() {
    let chinese = Hours::Twelve {
        am: "上午".to_owned(),
        pm: "下午".to_owned(),
        mark_first: true,
    };
    assert_eq!(clock_of(at_clock(15, 30), 0, &chinese), "下午 3:30");
    assert_eq!(clock_of(at_clock(0, 5), 0, &chinese), "上午 12:05");
}

#[test]
fn the_offset_moves_the_hour_before_a_twelve_hour_clock_names_it() {
    assert_eq!(clock_of(at_clock(2, 30), SANTIAGO, &twelve()), "11:30 PM");
    assert_eq!(clock_of(at_clock(2, 30), 3_600, &twelve()), "3:30 AM");
    assert_eq!(clock_of(at_clock(11, 30), 3_600, &twelve()), "12:30 PM");
}

#[test]
fn a_twenty_four_hour_clock_keeps_its_two_digit_hour() {
    assert_eq!(clock_of(at_clock(2, 30), 0, &Hours::TwentyFour), "02:30");
    assert_eq!(clock_of(at_clock(0, 0), 0, &Hours::TwentyFour), "00:00");
    assert_eq!(clock_of(at_clock(15, 30), 0, &Hours::TwentyFour), "15:30");
}

#[test]
fn today_and_yesterday_follow_the_twelve_hour_clock_in_their_group() {
    assert_eq!(
        age_in_group(NOON_UTC, at_clock(2, 30), 0, 0, es(), &twelve()),
        "2:30 AM"
    );
    assert_eq!(
        age_in_group(NOON_UTC, at_clock(0, 10) - DAY, 0, 0, en(), &twelve()),
        "12:10 AM"
    );
    assert_eq!(
        age_in_group(NOON_UTC, at_clock(23, 10) - DAY, 0, 0, en(), &twelve()),
        "11:10 PM"
    );
}

#[test]
fn a_few_minutes_ago_and_a_date_do_not_depend_on_the_hours() {
    assert_eq!(
        age_in_group(NOON_UTC, NOON_UTC - 5 * MINUTE, 0, 0, es(), &twelve()),
        "5 min"
    );
    assert_eq!(
        age_in_group(NOON_UTC, 1_788_426_000_000, 0, 0, en(), &twelve()),
        "3 Sep"
    );
    assert_eq!(
        age_in_group(NOON_UTC, 1_788_426_000_000, 0, 0, es(), &twelve()),
        "3 sep"
    );
}

#[test]
fn ten_minutes_ago_is_no_longer_just_now() {
    assert_eq!(when_of(NOON_UTC, NOON_UTC - JUST_NOW + 1, 0, 0), When::Now);
    assert_ne!(when_of(NOON_UTC, NOON_UTC - JUST_NOW, 0, 0), When::Now);
}

#[test]
fn the_calendar_keeps_counting_right_across_the_centuries() {
    assert_eq!(civil_of(47_540), (2100, 1, 28));
    assert_eq!(civil_of(47_541), (2100, 2, 1));
    assert_eq!(civil_of(84_065), (2200, 2, 1));
    assert_eq!(civil_of(120_894), (2300, 11, 31));
    assert_eq!(civil_of(157_053), (2399, 11, 31));
    assert_eq!(civil_of(157_113), (2400, 1, 29));
}
