use crate::layout::Layout;
use crate::say::{Language, Text};
use cp_core::words::ways;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Way {
    pub key: &'static str,
    pub label: Text,
    pub recent: bool,
    pub plain: bool,
}

const KEYS: Way = Way {
    key: "keys",
    label: ways::KEYS,
    recent: false,
    plain: false,
};
const RAW: Way = Way {
    key: "raw",
    label: ways::RAW,
    recent: false,
    plain: true,
};
const GRID: Way = Way {
    key: "grid",
    label: ways::GRID,
    recent: false,
    plain: false,
};
const ROWS: Way = Way {
    key: "rows",
    label: ways::ROWS,
    recent: false,
    plain: false,
};
const COVER: Way = Way {
    key: "cover",
    label: ways::COVER,
    recent: false,
    plain: false,
};
const WAVE: Way = Way {
    key: "wave",
    label: ways::WAVE,
    recent: false,
    plain: false,
};
const TIGHT: Way = Way {
    key: "tight",
    label: ways::TIGHT,
    recent: false,
    plain: true,
};
const BY_GROUP: Way = Way {
    key: "by-group",
    label: ways::BY_GROUP,
    recent: false,
    plain: false,
};
const NEWEST: Way = Way {
    key: "newest",
    label: ways::NEWEST,
    recent: true,
    plain: false,
};

pub fn ways_of(layout: Layout) -> &'static [Way] {
    match layout {
        Layout::Everything => &[],
        Layout::Json => &[KEYS, RAW],
        Layout::Image => &[GRID, ROWS],
        Layout::Video => &[COVER, TIGHT],
        Layout::Audio => &[WAVE, TIGHT],
        Layout::Link | Layout::Folder | Layout::Papers => &[BY_GROUP, NEWEST],
    }
}

pub fn remember(
    ways: &mut std::collections::HashMap<&'static str, String>,
    layout: Layout,
    key: &str,
) {
    if ways_of(layout).iter().any(|one| one.key == key) {
        ways.insert(layout.as_str(), key.to_owned());
    }
}

pub fn recalled<'a>(
    ways: &'a std::collections::HashMap<&'static str, String>,
    layout: Layout,
) -> &'a str {
    ways.get(layout.as_str()).map_or("", String::as_str)
}

pub fn chosen(layout: Layout, key: &str) -> Way {
    let ways = ways_of(layout);
    ways.iter()
        .find(|one| one.key == key)
        .copied()
        .or_else(|| ways.first().copied())
        .unwrap_or(NEWEST)
}

pub fn label_of(way: Way, language: Language) -> &'static str {
    language.say(way.label)
}

#[cfg(test)]
#[path = "ways_test.rs"]
mod tests;
