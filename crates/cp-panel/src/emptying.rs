use crate::FormRow;
use crate::say::Language;
use cp_core::words::panel;

pub const EMPTY: &str = "empty";
pub const KEEP: &str = "keep";
pub const HOUR: &str = "hour";
pub const WEEK: &str = "week";
pub const MONTH: &str = "month";

const AN_HOUR: i64 = 60 * 60 * 1000;
const A_DAY: i64 = 24 * AN_HOUR;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Span {
    Since(i64),
    All,
}

pub fn span_of(key: &str, now: i64) -> Option<Span> {
    match key {
        HOUR => Some(Span::Since(now - AN_HOUR)),
        WEEK => Some(Span::Since(now - 7 * A_DAY)),
        MONTH => Some(Span::Since(now - 30 * A_DAY)),
        EMPTY => Some(Span::All),
        _ => None,
    }
}

pub fn ordered(said: &str) -> Option<&str> {
    let rest = said.strip_prefix(EMPTY)?;
    if rest.is_empty() {
        return Some(EMPTY);
    }
    let key = rest.strip_prefix(' ')?;
    [HOUR, WEEK, MONTH, EMPTY]
        .into_iter()
        .find(|known| *known == key)
}

pub fn title(language: Language) -> &'static str {
    language.say(panel::EMPTY_TITLE)
}

pub fn warning(language: Language) -> &'static str {
    language.say(panel::EMPTY_WARNING)
}

pub fn asks(language: Language) -> &'static str {
    language.say(panel::EMPTY_ASKS)
}

pub fn failed(language: Language) -> &'static str {
    language.say(panel::EMPTY_FAILED)
}

pub struct Loose {
    pub hour: i64,
    pub week: i64,
    pub month: i64,
    pub all: i64,
    pub pinned: i64,
}

pub fn rows(language: Language, loose: &Loose) -> Vec<FormRow> {
    let since = |key: &str, label, count| FormRow {
        key: key.into(),
        label: language.say(label).into(),
        preview: reaching(language, count).into(),
    };
    vec![
        FormRow {
            key: KEEP.into(),
            label: language.say(panel::EMPTY_CANCEL).into(),
            preview: Default::default(),
        },
        since(HOUR, panel::EMPTY_HOUR, loose.hour),
        since(WEEK, panel::EMPTY_WEEK, loose.week),
        since(MONTH, panel::EMPTY_MONTH, loose.month),
        FormRow {
            key: EMPTY.into(),
            label: language.say(panel::EMPTY_ALL).into(),
            preview: reach(language, loose.all, loose.pinned).into(),
        },
    ]
}

pub fn loose_of(store: &cp_store::Store, now: i64) -> cp_store::Result<Loose> {
    let since = |key| match span_of(key, now) {
        Some(Span::Since(cutoff)) => store.loose_count_since(cutoff),
        _ => Ok(0),
    };
    let (all, pinned) = store.loose_and_pinned()?;
    Ok(Loose {
        hour: since(HOUR)?,
        week: since(WEEK)?,
        month: since(MONTH)?,
        all,
        pinned,
    })
}

pub fn reaching(language: Language, loose: i64) -> String {
    language.count(panel::EMPTY_SINCE, loose, &[])
}

pub fn cleared(language: Language, gone: i64) -> String {
    language.count(panel::EMPTY_CLEARED, gone, &[])
}

pub fn reach(language: Language, loose: i64, pinned: i64) -> String {
    language.count(panel::EMPTY_REACH, pinned, &[("loose", &loose)])
}

pub fn done(language: Language, pinned: i64) -> String {
    language.count(panel::EMPTY_DONE, pinned, &[])
}

#[cfg(test)]
#[path = "emptying_test.rs"]
mod tests;
