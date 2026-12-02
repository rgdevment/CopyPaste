use crate::layout::Layout;
use crate::say::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Way {
    pub key: &'static str,
    pub es: &'static str,
    pub en: &'static str,
    pub zh: &'static str,
    pub zh_hant: &'static str,
    pub recent: bool,
    pub plain: bool,
}

const KEYS: Way = Way {
    key: "keys",
    es: "Claves",
    en: "Keys",
    zh: "键值",
    zh_hant: "鍵值",
    recent: false,
    plain: false,
};
const RAW: Way = Way {
    key: "raw",
    es: "Crudo",
    en: "Raw",
    zh: "原始内容",
    zh_hant: "原始內容",
    recent: false,
    plain: true,
};
const GRID: Way = Way {
    key: "grid",
    es: "Rejilla",
    en: "Grid",
    zh: "网格",
    zh_hant: "網格",
    recent: false,
    plain: false,
};
const ROWS: Way = Way {
    key: "rows",
    es: "Lista",
    en: "List",
    zh: "列表",
    zh_hant: "列表",
    recent: false,
    plain: false,
};
const COVER: Way = Way {
    key: "cover",
    es: "Carátula",
    en: "Cover",
    zh: "封面",
    zh_hant: "封面",
    recent: false,
    plain: false,
};
const WAVE: Way = Way {
    key: "wave",
    es: "Onda",
    en: "Wave",
    zh: "波形",
    zh_hant: "波形",
    recent: false,
    plain: false,
};
const TIGHT: Way = Way {
    key: "tight",
    es: "Compacto",
    en: "Compact",
    zh: "紧凑",
    zh_hant: "緊湊",
    recent: false,
    plain: true,
};
const BY_GROUP: Way = Way {
    key: "by-group",
    es: "Por grupo",
    en: "By group",
    zh: "按组",
    zh_hant: "按組",
    recent: false,
    plain: false,
};
const NEWEST: Way = Way {
    key: "newest",
    es: "Recientes",
    en: "Newest",
    zh: "最近",
    zh_hant: "最近",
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

pub fn label_of(way: Way, language: impl Into<Language> + Copy) -> &'static str {
    let language = language.into();
    crate::say::pick_in(language, way.es, way.en, way.zh, way.zh_hant)
}

#[cfg(test)]
#[path = "ways_test.rs"]
mod tests;
