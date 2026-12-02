use crate::FormRow;
use crate::say::Language;
use cp_core::words::panel;

pub const EMPTY: &str = "empty";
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

pub fn rows(language: Language, loose: i64, pinned: i64) -> Vec<FormRow> {
    vec![
        FormRow {
            key: KEEP.into(),
            label: language.say(panel::EMPTY_CANCEL).into(),
            preview: Default::default(),
        },
        FormRow {
            key: EMPTY.into(),
            label: language.say(panel::EMPTY_CONFIRM).into(),
            preview: reach(language, loose, pinned).into(),
        },
    ]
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
