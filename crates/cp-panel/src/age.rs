use crate::say::Language;

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

pub fn span_in(language: impl Into<Language> + Copy, span: i64) -> String {
    let language = language.into();
    let say = |es: &'static str, en: &'static str, zh: &'static str, zh_hant: &'static str| {
        crate::say::pick_in(language, es, en, zh, zh_hant)
    };
    let span = span.max(0);
    if language == Language::TraditionalChinese {
        return match span {
            value if value < MINUTE => "不足 1 分鐘".to_owned(),
            value if value < HOUR => format!("{} 分鐘", value / MINUTE),
            value if value < DAY => format!("{} 小時", value / HOUR),
            value if value < 30 * DAY => format!("{} 天", value / DAY),
            value if value < 365 * DAY => format!("{} 個月", value / (30 * DAY)),
            value => format!("{} 年", value / (365 * DAY)),
        };
    }
    if language == Language::Chinese {
        return match span {
            value if value < MINUTE => "不足 1 分钟".to_owned(),
            value if value < HOUR => format!("{} 分钟", value / MINUTE),
            value if value < DAY => format!("{} 小时", value / HOUR),
            value if value < 30 * DAY => format!("{} 天", value / DAY),
            value if value < 365 * DAY => format!("{} 个月", value / (30 * DAY)),
            value => format!("{} 年", value / (365 * DAY)),
        };
    }
    if span < MINUTE {
        return "< 1 min".to_owned();
    }
    if span < HOUR {
        return format!("{} min", span / MINUTE);
    }
    if span < DAY {
        return format!("{} h", span / HOUR);
    }
    if span < 30 * DAY {
        return counted(
            span / DAY,
            say("día", "day", "天", "天"),
            say("días", "days", "天", "天"),
        );
    }
    if span < 365 * DAY {
        return counted(
            span / (30 * DAY),
            say("mes", "month", "个月", "個月"),
            say("meses", "months", "个月", "個月"),
        );
    }
    counted(
        span / (365 * DAY),
        say("año", "year", "年", "年"),
        say("años", "years", "年", "年"),
    )
}

fn counted(how_many: i64, one: &str, many: &str) -> String {
    format!("{how_many} {}", if how_many == 1 { one } else { many })
}

pub fn age_text(now: i64, at: i64) -> String {
    age_in(crate::say::current(), now, at)
}

fn age_in(language: impl Into<Language> + Copy, now: i64, at: i64) -> String {
    let language = language.into();
    let say = |es: &'static str, en: &'static str, zh: &'static str, zh_hant: &'static str| {
        crate::say::pick_in(language, es, en, zh, zh_hant)
    };
    let gone = now - at;
    if language == Language::TraditionalChinese {
        return match gone {
            value if value < MINUTE => "剛剛".to_owned(),
            value if value < HOUR => format!("{} 分鐘前", value / MINUTE),
            value if value < DAY => format!("{} 小時前", value / HOUR),
            value if value < 2 * DAY => "昨天".to_owned(),
            value if value < 7 * DAY => format!("{} 天前", value / DAY),
            value if value < 30 * DAY => format!("{} 周前", value / (7 * DAY)),
            value if value < 365 * DAY => format!("{} 個月前", value / (30 * DAY)),
            value => format!("{} 年前", value / (365 * DAY)),
        };
    }
    if language == Language::Chinese {
        return match gone {
            value if value < MINUTE => "刚刚".to_owned(),
            value if value < HOUR => format!("{} 分钟前", value / MINUTE),
            value if value < DAY => format!("{} 小时前", value / HOUR),
            value if value < 2 * DAY => "昨天".to_owned(),
            value if value < 7 * DAY => format!("{} 天前", value / DAY),
            value if value < 30 * DAY => format!("{} 周前", value / (7 * DAY)),
            value if value < 365 * DAY => format!("{} 个月前", value / (30 * DAY)),
            value => format!("{} 年前", value / (365 * DAY)),
        };
    }
    if gone < MINUTE {
        return say("ahora", "now", "刚刚", "剛剛").into();
    }
    if gone < HOUR {
        return format!("{} min", gone / MINUTE);
    }
    if gone < DAY {
        return format!("{} h", gone / HOUR);
    }
    if gone < 2 * DAY {
        return say("ayer", "yesterday", "昨天", "昨天").into();
    }
    if gone < 7 * DAY {
        return format!("{} {}", gone / DAY, say("d", "d", "天前", "天前"));
    }
    if gone < 30 * DAY {
        return format!("{} {}", gone / (7 * DAY), say("sem", "w", "周前", "周前"));
    }
    if gone < 365 * DAY {
        return format!(
            "{} {}",
            gone / (30 * DAY),
            say("mes", "mo", "个月前", "個月前")
        );
    }
    format!("{} {}", gone / (365 * DAY), say("a", "y", "年前", "年前"))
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

pub fn when_said(when: When, language: impl Into<Language> + Copy) -> &'static str {
    let language = language.into();
    let say = |es: &'static str, en: &'static str, zh: &'static str, zh_hant: &'static str| {
        crate::say::pick_in(language, es, en, zh, zh_hant)
    };
    match when {
        When::Now => say("Ahora", "Now", "刚刚", "剛剛"),
        When::Today => say("Hoy", "Today", "今天", "今天"),
        When::Yesterday => say("Ayer", "Yesterday", "昨天", "昨天"),
        When::Before => say("Antes", "Earlier", "更早", "更早"),
    }
}

pub fn clock_of(at: i64, offset: i64) -> String {
    let minutes = (at + offset * 1_000).div_euclid(MINUTE).rem_euclid(24 * 60);
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

const MONTHS_ES: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];
const MONTHS_EN: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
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

pub fn date_of(
    now: i64,
    at: i64,
    now_offset: i64,
    at_offset: i64,
    language: impl Into<Language> + Copy,
) -> String {
    let language = language.into();
    let (year, month, day) = civil_of(day_of(at, at_offset));
    let (this_year, _, _) = civil_of(day_of(now, now_offset));
    if language == Language::TraditionalChinese {
        let month = month + 1;
        return if year == this_year {
            format!("{month}月{day}日")
        } else {
            format!("{year}年{month}月{day}日")
        };
    }
    if language == Language::Chinese {
        let month = month + 1;
        return if year == this_year {
            format!("{month}月{day}日")
        } else {
            format!("{year}年{month}月{day}日")
        };
    }
    let named = if language == Language::English {
        MONTHS_EN[month]
    } else {
        MONTHS_ES[month]
    };
    if year == this_year {
        format!("{day} {named}")
    } else {
        format!("{day} {named} {year}")
    }
}

pub fn age_in_group(
    now: i64,
    at: i64,
    now_offset: i64,
    at_offset: i64,
    language: impl Into<Language> + Copy,
) -> String {
    let language = language.into();
    match when_of(now, at, now_offset, at_offset) {
        When::Now => age_in(language, now, at),
        When::Today | When::Yesterday => clock_of(at, at_offset),
        When::Before => date_of(now, at, now_offset, at_offset, language),
    }
}

#[cfg(test)]
#[path = "age_test.rs"]
mod tests;
