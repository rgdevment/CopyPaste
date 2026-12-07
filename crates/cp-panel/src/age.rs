use crate::say::{Language, Text};
use cp_core::hours::Hours;
use cp_core::words::dates;

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

pub fn span_in(language: Language, span: i64) -> String {
    let span = span.max(0);
    if span < MINUTE {
        return language.say(dates::SPAN_UNDER_MINUTE).to_owned();
    }
    if span < HOUR {
        return language.fill(dates::SPAN_MINUTES, &[("count", &(span / MINUTE))]);
    }
    if span < DAY {
        return language.fill(dates::SPAN_HOURS, &[("count", &(span / HOUR))]);
    }
    if span < 30 * DAY {
        return language.count(dates::SPAN_DAYS, span / DAY, &[]);
    }
    if span < 365 * DAY {
        return language.count(dates::SPAN_MONTHS, span / (30 * DAY), &[]);
    }
    language.count(dates::SPAN_YEARS, span / (365 * DAY), &[])
}

pub fn age_text(now: i64, at: i64) -> String {
    age_in(crate::say::current(), now, at)
}

fn age_in(language: Language, now: i64, at: i64) -> String {
    let gone = now - at;
    let unit = |text, size: i64| language.fill(text, &[("count", &(gone / size))]);
    if gone < MINUTE {
        return language.say(dates::AGE_NOW).into();
    }
    if gone < HOUR {
        return unit(dates::AGE_MINUTES, MINUTE);
    }
    if gone < DAY {
        return unit(dates::AGE_HOURS, HOUR);
    }
    if gone < 2 * DAY {
        return language.say(dates::AGE_YESTERDAY).into();
    }
    if gone < 7 * DAY {
        return unit(dates::AGE_DAYS, DAY);
    }
    if gone < 30 * DAY {
        return unit(dates::AGE_WEEKS, 7 * DAY);
    }
    if gone < 365 * DAY {
        return unit(dates::AGE_MONTHS, 30 * DAY);
    }
    unit(dates::AGE_YEARS, 365 * DAY)
}

const JUST_NOW: i64 = 10 * MINUTE;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    Now,
    Today,
    Yesterday,
    Before,
}

pub fn day_of(at: i64, offset: i64) -> i64 {
    (at + offset * 1_000).div_euclid(DAY)
}

pub fn when_of(now: i64, at: i64, now_offset: i64, at_offset: i64) -> When {
    if now - at < JUST_NOW {
        return When::Now;
    }
    match day_of(now, now_offset) - day_of(at, at_offset) {
        i64::MIN..=0 => When::Today,
        1 => When::Yesterday,
        _ => When::Before,
    }
}

pub fn when_said(when: When, language: Language) -> &'static str {
    language.say(match when {
        When::Now => dates::WHEN_NOW,
        When::Today => dates::WHEN_TODAY,
        When::Yesterday => dates::WHEN_YESTERDAY,
        When::Before => dates::WHEN_BEFORE,
    })
}

pub fn clock_of(at: i64, offset: i64, hours: &Hours) -> String {
    let minutes = (at + offset * 1_000).div_euclid(MINUTE).rem_euclid(24 * 60);
    let (hour, minute) = (minutes / 60, minutes % 60);
    match hours {
        Hours::TwentyFour => format!("{hour:02}:{minute:02}"),
        Hours::Twelve { am, pm, mark_first } => {
            let mark = if hour < 12 { am } else { pm };
            let shown = match hour % 12 {
                0 => 12,
                rest => rest,
            };
            if *mark_first {
                format!("{mark} {shown}:{minute:02}")
            } else {
                format!("{shown}:{minute:02} {mark}")
            }
        }
    }
}

const MONTHS: [Text; 12] = [
    dates::MONTH1,
    dates::MONTH2,
    dates::MONTH3,
    dates::MONTH4,
    dates::MONTH5,
    dates::MONTH6,
    dates::MONTH7,
    dates::MONTH8,
    dates::MONTH9,
    dates::MONTH10,
    dates::MONTH11,
    dates::MONTH12,
];

pub fn civil_of(day: i64) -> (i64, usize, i64) {
    let shifted = day + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * of_year + 2) / 153;
    let day_of_month = of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, usize::try_from(month - 1).unwrap_or(0), day_of_month)
}

pub fn date_of(now: i64, at: i64, now_offset: i64, at_offset: i64, language: Language) -> String {
    let (year, month, day) = civil_of(day_of(at, at_offset));
    let (this_year, _, _) = civil_of(day_of(now, now_offset));
    let named = language.say(MONTHS[month]);
    if year == this_year {
        language.fill(dates::THIS_YEAR, &[("day", &day), ("month", &named)])
    } else {
        language.fill(
            dates::OTHER_YEAR,
            &[("day", &day), ("month", &named), ("year", &year)],
        )
    }
}

pub fn age_in_group(
    now: i64,
    at: i64,
    now_offset: i64,
    at_offset: i64,
    language: Language,
    hours: &Hours,
) -> String {
    match when_of(now, at, now_offset, at_offset) {
        When::Now => age_in(language, now, at),
        When::Today | When::Yesterday => clock_of(at, at_offset, hours),
        When::Before => date_of(now, at, now_offset, at_offset, language),
    }
}

#[cfg(test)]
#[path = "age_test.rs"]
mod tests;
