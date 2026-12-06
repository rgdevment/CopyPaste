use icu_locale::{LanguageIdentifier, LocaleExpander};
use icu_plurals::{PluralCategory, PluralRules};
use std::fmt::Display;

#[allow(clippy::all)]
#[rustfmt::skip]
mod table {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

pub use table::words;

#[path = "../words/fold.rs"]
mod fold;
pub use fold::folded;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Language(u8);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Text(usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Count(usize);

pub type Vars<'a> = [(&'a str, &'a dyn Display)];

const OTHER: usize = 5;

impl Default for Language {
    fn default() -> Self {
        Self::EN
    }
}

impl std::fmt::Debug for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

impl Language {
    pub const EN: Language = Language(table::REFERENCE);
    pub const ALL: &'static [Language] = &table::ALL;

    pub fn code(self) -> &'static str {
        table::CODES[usize::from(self.0)]
    }

    pub fn name(self) -> &'static str {
        table::NAMES[usize::from(self.0)]
    }

    pub fn index(self) -> u8 {
        self.0
    }

    pub fn from_index(index: u8) -> Option<Language> {
        (usize::from(index) < table::LANGUAGES).then_some(Language(index))
    }

    pub fn for_locale(locale: &str) -> Self {
        let Some(asked) = expanded(&locale.replace('_', "-")) else {
            return Self::EN;
        };
        let mut best: Option<(u8, Language)> = None;
        for one in Self::ALL.iter().copied() {
            let Some(here) = expanded(one.code()) else {
                continue;
            };
            if here.language != asked.language || here.script != asked.script {
                continue;
            }
            let regional = one
                .code()
                .parse::<LanguageIdentifier>()
                .is_ok_and(|id| id.region.is_some());
            let score = match (regional, here.region == asked.region) {
                (true, true) => 3,
                (false, _) => 2,
                (true, false) => 1,
            };
            if best.is_none_or(|(kept, _)| score > kept) {
                best = Some((score, one));
            }
        }
        best.map_or(Self::EN, |(_, one)| one)
    }

    pub fn say(self, text: Text) -> &'static str {
        table::TEXTS[usize::from(self.0)][text.0]
    }

    pub fn fill(self, text: Text, vars: &Vars<'_>) -> String {
        filled(self.say(text), vars)
    }

    pub fn count(self, count: Count, n: i64, vars: &Vars<'_>) -> String {
        let form = self.form_of(count, n);
        if vars.iter().any(|(name, _)| *name == "count") {
            return filled(form, vars);
        }
        let mut with = vars.to_vec();
        with.push(("count", &n));
        filled(form, &with)
    }

    fn form_of(self, count: Count, n: i64) -> &'static str {
        for at in table::CHAINS[usize::from(self.0)] {
            let forms = &table::COUNTS[usize::from(*at)][count.0];
            if n == 0
                && let Some(zero) = forms[0]
            {
                return zero;
            }
            if let Some(found) = forms[category_of(*at, n)].or(forms[OTHER]) {
                return found;
            }
        }
        ""
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KindMatch {
    Named(&'static str),
    Several,
    Nothing,
}

pub fn kind_named(word: &str) -> Option<&'static str> {
    match kind_matching(word) {
        KindMatch::Named(kind) => Some(kind),
        KindMatch::Several | KindMatch::Nothing => None,
    }
}

pub fn kind_matching(word: &str) -> KindMatch {
    if word.is_empty() {
        return KindMatch::Nothing;
    }
    let plural = [word.strip_suffix('s'), word.strip_suffix("es")];
    let exact = std::iter::once(Some(word))
        .chain(plural)
        .flatten()
        .filter(|one| !one.is_empty())
        .find_map(exact_kind);
    if let Some(kind) = exact {
        return KindMatch::Named(kind);
    }
    let from = table::SEARCH.partition_point(|(one, _)| *one < word);
    let mut kinds = table::SEARCH[from..]
        .iter()
        .take_while(|(one, _)| one.starts_with(word))
        .map(|(_, kind)| *kind);
    match kinds.next() {
        None => KindMatch::Nothing,
        Some(first) if kinds.all(|other| other == first) => KindMatch::Named(first),
        Some(_) => KindMatch::Several,
    }
}

fn exact_kind(word: &str) -> Option<&'static str> {
    table::SEARCH
        .binary_search_by(|(one, _)| (*one).cmp(word))
        .ok()
        .map(|at| table::SEARCH[at].1)
}

fn expanded(code: &str) -> Option<LanguageIdentifier> {
    let mut id = code.parse::<LanguageIdentifier>().ok()?;
    LocaleExpander::new_extended().maximize(&mut id);
    Some(id)
}

thread_local! {
    static RULES: Vec<Option<PluralRules>> = table::CODES
        .iter()
        .map(|code| {
            code.parse::<LanguageIdentifier>()
                .ok()
                .and_then(|id| PluralRules::try_new_cardinal((&id).into()).ok())
        })
        .collect();
}

fn category_of(at: u8, n: i64) -> usize {
    let category = RULES.with(|rules| {
        rules
            .get(usize::from(at))
            .and_then(Option::as_ref)
            .map_or(PluralCategory::Other, |one| one.category_for(n))
    });
    match category {
        PluralCategory::Zero => 0,
        PluralCategory::One => 1,
        PluralCategory::Two => 2,
        PluralCategory::Few => 3,
        PluralCategory::Many => 4,
        PluralCategory::Other => OTHER,
    }
}

fn filled(template: &str, vars: &Vars<'_>) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find("{{") {
        out.push_str(&rest[..open]);
        let after = &rest[open + 2..];
        let Some(close) = after.find("}}") else {
            out.push_str(&rest[open..]);
            return out;
        };
        let name = &after[..close];
        match vars.iter().find(|(one, _)| *one == name) {
            Some((_, value)) => out.push_str(&value.to_string()),
            None => out.push_str(&rest[open..open + 2 + close + 2]),
        }
        rest = &after[close + 2..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
#[path = "language_test.rs"]
mod tests;
