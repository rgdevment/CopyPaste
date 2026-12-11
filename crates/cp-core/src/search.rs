use crate::stem::{Language, stemmable, stems_in};
use unicode_normalization::UnicodeNormalization;

pub fn fold(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    fold_each(input, |c, _| out.push(c));
    out
}

pub(crate) struct Folded {
    pub chars: Vec<char>,
    pub origin: Vec<usize>,
}

pub(crate) fn fold_mapped(input: &str) -> Folded {
    let mut chars = Vec::with_capacity(input.len());
    let mut origin = Vec::with_capacity(input.len());
    fold_each(input, |c, at| {
        chars.push(c);
        origin.push(at);
    });
    Folded { chars, origin }
}

fn fold_each(input: &str, mut push: impl FnMut(char, usize)) {
    for (at, c) in input.char_indices() {
        if c.is_ascii() {
            push(c.to_ascii_lowercase(), at);
            continue;
        }
        for decomposed in std::iter::once(c).nfkd() {
            if is_combining_mark(decomposed) {
                continue;
            }
            match expand_ligature(decomposed) {
                Some(expanded) => expanded.chars().for_each(|c| push(c, at)),
                None => decomposed.to_lowercase().for_each(|c| push(c, at)),
            }
        }
    }
}

pub fn searchable(input: &str) -> String {
    segmented(&fold(input))
}

pub fn segmented(folded: &str) -> String {
    let mut out = String::with_capacity(folded.len() + folded.len() / 2);
    let mut unit = String::new();
    let mut chars = folded.chars().peekable();
    while let Some(c) = chars.next() {
        if !starts_unit(c) {
            out.push(c);
            continue;
        }
        unit.clear();
        unit.push(c);
        while let Some(&next) = chars.peek() {
            if !continues_unit(next) {
                break;
            }
            unit.push(next);
            chars.next();
        }
        if !out.is_empty() && !out.ends_with(char::is_whitespace) {
            out.push(' ');
        }
        if is_hangul(c) {
            out.extend(unit.nfd());
        } else {
            out.extend(unit.nfc());
        }
        if chars.peek().is_some_and(|next| !next.is_whitespace()) {
            out.push(' ');
        }
    }
    out
}

pub fn has_units(text: &str) -> bool {
    text.chars().any(starts_unit)
}

fn starts_unit(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x115F
        | 0x3005..=0x3007
        | 0x303B
        | 0x3041..=0x3096
        | 0x309D..=0x309F
        | 0x30A1..=0x30FA
        | 0x30FC..=0x30FF
        | 0x3131..=0x318E
        | 0x31F0..=0x31FF
        | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF
        | 0xA960..=0xA97F
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0x20000..=0x323AF)
}

fn is_hangul(c: char) -> bool {
    matches!(c as u32, 0x1100..=0x115F | 0x3131..=0x318E | 0xA960..=0xA97F | 0xAC00..=0xD7A3)
}

fn continues_unit(c: char) -> bool {
    matches!(c as u32, 0x1160..=0x11FF | 0x3099..=0x309A | 0xD7B0..=0xD7FF)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Term {
    pub text: String,
    pub whole: bool,
    pub alike: Vec<String>,
    pub stems: Vec<(Language, String)>,
    pub inside: Vec<String>,
    pub inside_wide: bool,
}

pub const INSIDE_FROM: usize = 4;

pub fn reaches_inside(term: &Term) -> bool {
    !term.whole && term.text.chars().count() >= INSIDE_FROM && plain(&term.text)
}

pub fn holds_inside(word: &str) -> bool {
    word.chars().count() > INSIDE_FROM && plain(word)
}

fn plain(word: &str) -> bool {
    !has_units(word)
        && word
            .chars()
            .all(|c| c.is_alphanumeric() && !unicode_normalization::char::is_combining_mark(c))
}

pub fn indexed_words(indexed: &str) -> impl Iterator<Item = &str> {
    indexed
        .split(|c: char| !in_index_word(c))
        .filter(|word| !word.is_empty())
}

fn in_index_word(c: char) -> bool {
    (c.is_alphanumeric() && !unicode_normalization::char::is_combining_mark(c))
        || matches!(c as u32, 0xE000..=0xF8FF | 0xF0000..=0xFFFFD | 0x100000..=0x10FFFD)
}

impl Term {
    pub fn goes_inside(&self) -> bool {
        !self.inside.is_empty() || self.inside_wide
    }

    pub fn stems_in(&self, language: Language) -> impl Iterator<Item = &str> {
        self.stems
            .iter()
            .filter(move |(their, _)| *their == language)
            .map(|(_, stem)| stem.as_str())
    }

    pub fn only_in(&self, languages: &[Language]) -> Term {
        Term {
            stems: self
                .stems
                .iter()
                .filter(|(language, _)| languages.contains(language))
                .cloned()
                .collect(),
            ..self.clone()
        }
    }
}

pub fn terms_of(query: &str) -> Vec<Term> {
    query
        .split_whitespace()
        .flat_map(|raw| {
            let folded = fold(raw);
            let words: Vec<String> = folded
                .split_whitespace()
                .filter(|word| word.chars().any(char::is_alphanumeric))
                .map(str::to_owned)
                .collect();
            let alone = words.len() == 1;
            words.into_iter().map(move |text| Term {
                stems: if alone {
                    stems_of_word(raw)
                } else {
                    Vec::new()
                },
                text,
                whole: false,
                alike: Vec::new(),
                inside: Vec::new(),
                inside_wide: false,
            })
        })
        .collect()
}

fn stems_of_word(raw: &str) -> Vec<(Language, String)> {
    let word = raw.trim_matches(|c: char| !c.is_alphanumeric());
    if !stemmable(word) {
        return Vec::new();
    }
    Language::ALL
        .into_iter()
        .flat_map(|language| {
            stems_in(language, word)
                .into_iter()
                .map(move |stem| (language, stem))
        })
        .collect()
}

pub fn holds(text: &str, terms: &[Term]) -> bool {
    let chars: Vec<char> = fold(text).chars().collect();
    let tokens = tokens_of(&chars);
    terms
        .iter()
        .all(|term| !spots_of(&chars, &tokens, term).is_empty())
}

pub const EXCERPT_CHARS: usize = 160;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub text: String,
    pub matched: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Excerpt {
    pub segments: Vec<Segment>,
}

impl Excerpt {
    pub fn plain(&self) -> String {
        self.segments.iter().map(|one| one.text.as_str()).collect()
    }
}

pub fn excerpt(text: &str, terms: &[Term], width: usize) -> Option<Excerpt> {
    let folded = fold_mapped(text);
    let tokens = tokens_of(&folded.chars);
    let mut hits: Vec<(usize, usize)> = terms
        .iter()
        .flat_map(|term| {
            let mut spots = spots_of(&folded.chars, &tokens, term);
            spots.extend(stem_spots(text, &folded, &tokens, term));
            spots
        })
        .map(|(from, to)| {
            let last = folded.origin[to - 1];
            (
                folded.origin[from],
                after_marks(text, last + char_at(text, last).len_utf8()),
            )
        })
        .collect();
    hits.sort_unstable();
    let hits = merged(hits);
    let first = *hits.first()?;

    let start = text[..first.0]
        .char_indices()
        .rev()
        .nth(width / 3)
        .map_or(0, |(at, c)| after_marks(text, at + c.len_utf8()));
    let end = text[start..]
        .char_indices()
        .nth(width.max(1))
        .map_or(text.len(), |(at, _)| after_marks(text, start + at));

    let mut segments = Vec::new();
    if start > 0 {
        segments.push(ellipsis());
    }
    let mut cursor = start;
    for (from, to) in hits {
        if from >= end {
            break;
        }
        let (from, to) = (from.max(start), to.min(end));
        segments.extend(segment(text, cursor, from, false));
        segments.extend(segment(text, from, to, true));
        cursor = to;
    }
    segments.extend(segment(text, cursor, end, false));
    if end < text.len() {
        segments.push(ellipsis());
    }
    Some(Excerpt { segments })
}

fn after_marks(text: &str, mut at: usize) -> usize {
    for c in text[at..].chars() {
        if is_combining_mark(c) || clings_to_previous(c) {
            at += c.len_utf8();
        } else {
            break;
        }
    }
    at
}

fn clings_to_previous(c: char) -> bool {
    matches!(c as u32, 0xFE0E | 0xFE0F | 0x200D | 0x1F3FB..=0x1F3FF)
}

fn char_at(text: &str, at: usize) -> char {
    text[at..]
        .chars()
        .next()
        .expect("an origin points to a character")
}

fn segment(text: &str, from: usize, to: usize, matched: bool) -> Option<Segment> {
    (from < to).then(|| Segment {
        text: text[from..to].into(),
        matched,
    })
}

fn ellipsis() -> Segment {
    Segment {
        text: "…".into(),
        matched: false,
    }
}

fn tokens_of(chars: &[char]) -> Vec<(usize, usize)> {
    let mut tokens = Vec::new();
    let mut open: Option<usize> = None;
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        if starts_unit(c) {
            if let Some(from) = open.take() {
                tokens.push((from, at));
            }
            let from = at;
            at += 1;
            while at < chars.len() && continues_unit(chars[at]) {
                at += 1;
            }
            tokens.push((from, at));
            continue;
        }
        match (c.is_alphanumeric(), open) {
            (true, None) => open = Some(at),
            (false, Some(from)) => {
                tokens.push((from, at));
                open = None;
            }
            _ => {}
        }
        at += 1;
    }
    if let Some(from) = open {
        tokens.push((from, chars.len()));
    }
    tokens
}

fn spots_of(chars: &[char], tokens: &[(usize, usize)], term: &Term) -> Vec<(usize, usize)> {
    let mut found: Vec<(usize, usize)> = std::iter::once(&term.text)
        .chain(&term.alike)
        .flat_map(|word| {
            if term.whole {
                alone_of(chars, word)
            } else {
                matches_of(chars, tokens, word)
            }
        })
        .collect();
    if reaches_inside(term) {
        found.extend(inside_of(chars, tokens, &term.text));
    }
    found
}

fn inside_of(chars: &[char], tokens: &[(usize, usize)], fragment: &str) -> Vec<(usize, usize)> {
    let wanted: Vec<char> = fragment.chars().collect();
    let mut found = Vec::new();
    for &(from, to) in tokens {
        if to - from <= wanted.len() {
            continue;
        }
        let mut at = from + 1;
        while at + wanted.len() <= to {
            if chars[at..at + wanted.len()] == wanted[..] {
                found.push((at, at + wanted.len()));
                at += wanted.len();
            } else {
                at += 1;
            }
        }
    }
    found
}

fn stem_spots(
    text: &str,
    folded: &Folded,
    tokens: &[(usize, usize)],
    term: &Term,
) -> Vec<(usize, usize)> {
    if term.whole || term.stems.is_empty() {
        return Vec::new();
    }
    let opens = |token: &[char]| {
        term.stems.iter().any(|(_, stem)| {
            let mut stem = stem.chars();
            stem.next() == Some(token[0]) && stem.next() == Some(token[1])
        })
    };
    let mut found = Vec::new();
    for &(from, to) in tokens {
        let token = &folded.chars[from..to];
        if token.len() < 3 || !opens(token) {
            continue;
        }
        let start = folded.origin[from];
        let last = folded.origin[to - 1];
        let word = &text[start..after_marks(text, last + char_at(text, last).len_utf8())];
        if !stemmable(word) {
            continue;
        }
        let hit = Language::ALL.into_iter().any(|language| {
            let wanted: Vec<&str> = term.stems_in(language).collect();
            !wanted.is_empty()
                && stems_in(language, word)
                    .iter()
                    .any(|mine| wanted.contains(&mine.as_str()))
        });
        if hit {
            found.push((from, to));
        }
    }
    found
}

fn alone_of(chars: &[char], word: &str) -> Vec<(usize, usize)> {
    let wanted: Vec<char> = word
        .trim_matches(|c: char| !c.is_alphanumeric())
        .chars()
        .collect();
    if wanted.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let start = at;
        while at < chars.len() && !chars[at].is_whitespace() {
            at += 1;
        }
        let chunk = &chars[start..at];
        if let (Some(from), Some(to)) = (
            chunk.iter().position(|c| c.is_alphanumeric()),
            chunk.iter().rposition(|c| c.is_alphanumeric()),
        ) && chunk[from..=to] == wanted[..]
        {
            found.push((start + from, start + to + 1));
        }
        at += 1;
    }
    found
}

fn matches_of(chars: &[char], tokens: &[(usize, usize)], term: &str) -> Vec<(usize, usize)> {
    let term: Vec<char> = term.chars().collect();
    let wanted: Vec<&[char]> = tokens_of(&term)
        .into_iter()
        .map(|(from, to)| &term[from..to])
        .collect();
    let Some((last, head)) = wanted.split_last() else {
        return Vec::new();
    };
    let exact_last = starts_unit(last[0]) && !is_hangul(last[0]);
    let mut found = Vec::new();
    for window in tokens.windows(wanted.len()) {
        let whole = head
            .iter()
            .zip(window)
            .all(|(part, (from, to))| chars[*from..*to] == part[..]);
        let (from, to) = window[wanted.len() - 1];
        let ends = if exact_last {
            chars[from..to] == last[..]
        } else {
            chars[from..to].starts_with(last)
        };
        if whole && ends {
            found.push((window[0].0, from + last.len()));
        }
    }
    found
}

fn merged(sorted: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (from, to) in sorted {
        match out.last_mut() {
            Some(last) if from <= last.1 => last.1 = last.1.max(to),
            _ => out.push((from, to)),
        }
    }
    out
}

fn is_combining_mark(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x20D0..=0x20FF)
}

fn expand_ligature(c: char) -> Option<&'static str> {
    match c {
        'ß' => Some("ss"),
        'æ' | 'Æ' => Some("ae"),
        'œ' | 'Œ' => Some("oe"),
        'ø' | 'Ø' => Some("o"),
        'ł' | 'Ł' => Some("l"),
        'đ' | 'Đ' => Some("d"),
        'þ' | 'Þ' => Some("th"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "search_test.rs"]
mod tests;
