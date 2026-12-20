use cp_core::hours::Hours;
use objc2_foundation::{NSDate, NSDateFormatter, NSLocale, NSString, NSTimeZone};

pub fn utc_offset_at(millis: i64) -> i64 {
    let date = NSDate::dateWithTimeIntervalSince1970(millis as f64 / 1_000.0);
    NSTimeZone::localTimeZone().secondsFromGMTForDate(&date) as i64
}

#[repr(C)]
#[derive(Default)]
struct Moment {
    seconds: i64,
    micros: i32,
}

unsafe extern "C" {
    fn sysctlbyname(
        name: *const std::ffi::c_char,
        old: *mut std::ffi::c_void,
        old_length: *mut usize,
        new: *mut std::ffi::c_void,
        new_length: usize,
    ) -> std::ffi::c_int;
}

pub fn booted_at() -> Option<i64> {
    let mut moment = Moment::default();
    let mut length = std::mem::size_of::<Moment>();
    let said = unsafe {
        sysctlbyname(
            c"kern.boottime".as_ptr(),
            (&raw mut moment).cast(),
            &raw mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    (said == 0 && moment.seconds > 0)
        .then(|| moment.seconds * 1_000 + i64::from(moment.micros) / 1_000)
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
