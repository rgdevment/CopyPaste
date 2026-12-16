use crate::FormRow;
use crate::say::Language;
use cp_core::words::panel;

pub const KEEP: &str = crate::emptying::KEEP;
pub const REMOVE: &str = "remove";

pub fn title(language: Language) -> &'static str {
    language.say(panel::REMOVE_SURE_TITLE)
}

pub fn rows(language: Language) -> Vec<FormRow> {
    vec![
        FormRow {
            key: KEEP.into(),
            label: language.say(panel::EMPTY_CANCEL).into(),
            preview: Default::default(),
        },
        FormRow {
            key: REMOVE.into(),
            label: language.say(panel::EMPTY_DO).into(),
            preview: language.say(panel::EMPTY_WARNING).into(),
        },
    ]
}

#[cfg(test)]
#[path = "removing_test.rs"]
mod tests;
