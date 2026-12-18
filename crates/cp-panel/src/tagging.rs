use crate::FormRow;
use crate::say::Language;
use cp_core::words::panel;

pub const NEW: &str = "new";
const ON: &str = "on:";
const OFF: &str = "off:";
pub const ROOM: usize = 9;
pub const WORN: &str = "✓";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Picked {
    New,
    Drop(String),
    Add(String),
}

pub fn rows(mine: &[String], known: &[String], language: Language) -> Vec<FormRow> {
    let mut rows = vec![FormRow {
        key: NEW.into(),
        label: language.say(panel::TAG_NEW).into(),
        preview: Default::default(),
    }];
    rows.extend(mine.iter().map(|tag| FormRow {
        key: format!("{ON}{tag}").into(),
        label: crate::view::tag_chip(tag).into(),
        preview: WORN.into(),
    }));
    let others = known
        .iter()
        .filter(|tag| !mine.iter().any(|one| cp_store::same_tag(one, tag)))
        .take(ROOM.saturating_sub(rows.len()))
        .map(|tag| FormRow {
            key: format!("{OFF}{tag}").into(),
            label: crate::view::tag_chip(tag).into(),
            preview: Default::default(),
        })
        .collect::<Vec<_>>();
    rows.extend(others);
    rows
}

pub fn picked(key: &str) -> Option<Picked> {
    if key == NEW {
        return Some(Picked::New);
    }
    if let Some(tag) = key.strip_prefix(ON) {
        return (!tag.is_empty()).then(|| Picked::Drop(tag.to_owned()));
    }
    key.strip_prefix(OFF)
        .filter(|tag| !tag.is_empty())
        .map(|tag| Picked::Add(tag.to_owned()))
}

pub fn title(language: Language) -> &'static str {
    language.say(panel::TAGS_TITLE)
}

pub fn taken(language: Language, tag: &str) -> String {
    language.fill(panel::TAG_TAKEN, &[("name", &tag)])
}

pub fn failed(language: Language) -> &'static str {
    language.say(panel::CANNOT_TAG)
}

#[cfg(test)]
#[path = "tagging_test.rs"]
mod tests;
