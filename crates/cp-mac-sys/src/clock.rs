use cp_core::hours::Hours;
use objc2_foundation::{NSDate, NSDateFormatter, NSLocale, NSString, NSTimeZone};

pub fn utc_offset_at(millis: i64) -> i64 {
    let date = NSDate::dateWithTimeIntervalSince1970(millis as f64 / 1_000.0);
    NSTimeZone::localTimeZone().secondsFromGMTForDate(&date) as i64
}

pub fn hours() -> Hours {
    let locale = NSLocale::autoupdatingCurrentLocale();
    let picture = NSDateFormatter::dateFormatFromTemplate_options_locale(
        &NSString::from_str("j"),
        0,
        Some(&locale),
    )
    .map(|picture| picture.to_string())
    .unwrap_or_default();
    let formatter = NSDateFormatter::new();
    formatter.setLocale(Some(&locale));
    Hours::of_picture(
        &picture,
        &formatter.AMSymbol().to_string(),
        &formatter.PMSymbol().to_string(),
    )
}

#[cfg(test)]
#[path = "clock_test.rs"]
mod tests;
