use crate::TagRow;
use crate::say::Language;
use cp_core::words::panel;
use cp_store::{TagCount, same_tag, tag_of};

pub const SHOWN: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub tag: String,
    pub count: i64,
    pub on: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sheet {
    pub create: Option<String>,
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pick {
    Create(String),
    Drop(String),
    Add(String),
}

pub fn sheet(mine: &[String], known: &[TagCount], typed: &str) -> Sheet {
    let wanted = tag_of(typed);
    let folded = wanted
        .as_deref()
        .map(cp_core::search::fold)
        .unwrap_or_default();
    let matching: Vec<Row> = known
        .iter()
        .filter(|one| folded.is_empty() || cp_core::search::fold(&one.tag).contains(&folded))
        .map(|one| Row {
            on: mine.iter().any(|had| same_tag(had, &one.tag)),
            tag: one.tag.clone(),
            count: one.count,
        })
        .collect();
    let room = SHOWN.saturating_sub(matching.iter().filter(|row| row.on).count());
    let mut others = 0;
    let rows = matching
        .into_iter()
        .filter(|row| {
            row.on || {
                others += 1;
                others <= room
            }
        })
        .collect();
    let create = wanted.filter(|tag| !known.iter().any(|one| same_tag(&one.tag, tag)));
    Sheet { create, rows }
}

pub fn with_listed(known: &mut Vec<TagCount>, listed: &[String]) {
    for tag in listed.iter().filter_map(|key| crate::view::chip_tag(key)) {
        if let Some(tag) = tag_of(tag)
            && !known.iter().any(|one| same_tag(&one.tag, &tag))
        {
            known.push(TagCount { tag, count: 0 });
        }
    }
}

pub fn pick(sheet: &Sheet, at: usize) -> Option<Pick> {
    let at = match (&sheet.create, at) {
        (Some(tag), 0) => return Some(Pick::Create(tag.clone())),
        (Some(_), at) => at - 1,
        (None, at) => at,
    };
    let row = sheet.rows.get(at)?;
    Some(if row.on {
        Pick::Drop(row.tag.clone())
    } else {
        Pick::Add(row.tag.clone())
    })
}

pub fn place_of(sheet: &Sheet, tag: &str) -> Option<usize> {
    let shift = usize::from(sheet.create.is_some());
    sheet
        .rows
        .iter()
        .position(|row| same_tag(&row.tag, tag))
        .map(|at| at + shift)
}

pub fn rows_of(sheet: &Sheet) -> Vec<TagRow> {
    sheet
        .rows
        .iter()
        .map(|row| TagRow {
            name: row.tag.as_str().into(),
            count: crate::view::compact(row.count).into(),
            on: row.on,
        })
        .collect()
}

pub fn create_said(language: Language, sheet: &Sheet) -> String {
    sheet
        .create
        .as_deref()
        .map(|tag| language.fill(panel::TAG_CREATE, &[("name", &crate::view::tag_chip(tag))]))
        .unwrap_or_default()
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
