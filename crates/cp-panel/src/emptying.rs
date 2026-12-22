use crate::FormRow;
use crate::say::Language;
pub use cp_core::emptying::{EMPTY, HOUR, MONTH, Span, WEEK, ordered, span_of};
use cp_core::words::panel;

pub const KEEP: &str = "keep";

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

pub fn sure_title(language: Language) -> &'static str {
    language.say(panel::EMPTY_SURE_TITLE)
}

pub fn reaches(loose: &Loose, key: &str) -> Option<i64> {
    match key {
        HOUR => Some(loose.hour),
        WEEK => Some(loose.week),
        MONTH => Some(loose.month),
        EMPTY => Some(loose.all),
        _ => None,
    }
}

pub fn sure_rows(language: Language, loose: &Loose, key: &str) -> Vec<FormRow> {
    let chosen = rows(language, loose)
        .into_iter()
        .find(|row| row.key.as_str() == key && key != KEEP);
    let mut sure = vec![FormRow {
        key: KEEP.into(),
        label: language.say(panel::EMPTY_CANCEL).into(),
        preview: Default::default(),
    }];
    if let Some(chosen) = chosen {
        sure.push(FormRow {
            key: chosen.key,
            label: language.say(panel::EMPTY_DO).into(),
            preview: format!("{} · {}", chosen.label, chosen.preview).into(),
        });
    }
    sure
}

pub enum Sure {
    Ask(Vec<FormRow>),
    Say(String),
    Skip,
}

pub fn sure_of(language: Language, loose: &Loose, key: &str) -> Sure {
    match reaches(loose, key) {
        None => Sure::Skip,
        Some(0) if key == EMPTY => Sure::Say(done(language, loose.pinned)),
        Some(0) => Sure::Say(cleared(language, 0)),
        Some(_) => Sure::Ask(sure_rows(language, loose, key)),
    }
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
