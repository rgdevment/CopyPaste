use cp_core::search::fold;
use jieba_rs::Jieba;
use rust_stemmers::{Algorithm, Stemmer};

fn starts_unit(c: char) -> bool {
    matches!(c as u32,
        0x3400..=0x4DBF
        | 0x4E00..=0x9FFF
        | 0xF900..=0xFAFF
        | 0x20000..=0x2FFFF
        | 0x3041..=0x3096
        | 0x30A1..=0x30FA
        | 0x30FC
        | 0x31F0..=0x31FF
        | 0x1100..=0x115F
        | 0x3131..=0x318E
        | 0xAC00..=0xD7A3)
}

fn continues_unit(c: char) -> bool {
    matches!(c as u32, 0x3099..=0x309A | 0x1160..=0x11FF | 0xD7B0..=0xD7FF)
}

pub fn has_cjk(s: &str) -> bool {
    s.chars().any(starts_unit)
}

fn is_han(c: char) -> bool {
    matches!(c as u32, 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x2FFFF)
}

pub enum Piece {
    Unit(String),
    Other(String),
}

pub fn pieces(folded: &str) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    for c in folded.chars() {
        if starts_unit(c) {
            out.push(Piece::Unit(c.to_string()));
        } else if continues_unit(c) {
            match out.last_mut() {
                Some(Piece::Unit(unit)) => unit.push(c),
                _ => out.push(Piece::Unit(c.to_string())),
            }
        } else {
            match out.last_mut() {
                Some(Piece::Other(text)) => text.push(c),
                _ => out.push(Piece::Other(c.to_string())),
            }
        }
    }
    out
}

pub fn units(folded: &str) -> String {
    let mut out = String::with_capacity(folded.len() * 2);
    for piece in pieces(folded) {
        match piece {
            Piece::Unit(unit) => {
                out.push(' ');
                out.push_str(&unit);
                out.push(' ');
            }
            Piece::Other(text) => out.push_str(&text),
        }
    }
    out
}

pub fn bigrams(folded: &str) -> (String, String) {
    let mut text = String::with_capacity(folded.len() * 3);
    let mut single = String::new();
    let mut run: Vec<String> = Vec::new();
    let flush = |run: &mut Vec<String>, text: &mut String| {
        if run.len() == 1 {
            text.push(' ');
            text.push_str(&run[0]);
            text.push(' ');
        } else {
            for pair in run.windows(2) {
                text.push(' ');
                text.push_str(&pair[0]);
                text.push_str(&pair[1]);
            }
            text.push(' ');
        }
        run.clear();
    };
    for piece in pieces(folded) {
        match piece {
            Piece::Unit(unit) => {
                single.push_str(&unit);
                single.push(' ');
                run.push(unit);
            }
            Piece::Other(other) => {
                if !run.is_empty() {
                    flush(&mut run, &mut text);
                }
                text.push_str(&other);
            }
        }
    }
    if !run.is_empty() {
        flush(&mut run, &mut text);
    }
    (text, single)
}

pub fn segmented(jieba: &Jieba, folded: &str) -> String {
    let mut out = String::with_capacity(folded.len() * 2);
    let mut han = String::new();
    let flush = |han: &mut String, out: &mut String| {
        if han.is_empty() {
            return;
        }
        for word in jieba.cut_for_search(han, true) {
            out.push(' ');
            out.push_str(word.word);
        }
        out.push(' ');
        han.clear();
    };
    for c in folded.chars() {
        if is_han(c) {
            han.push(c);
        } else {
            flush(&mut han, &mut out);
            out.push(c);
        }
    }
    flush(&mut han, &mut out);
    out
}

pub struct Stems {
    en: Stemmer,
    es: Stemmer,
}

impl Stems {
    pub fn new() -> Self {
        Stems {
            en: Stemmer::create(Algorithm::English),
            es: Stemmer::create(Algorithm::Spanish),
        }
    }

    pub fn of_forms(&self, forms: &[&str]) -> Vec<String> {
        let mut out = Vec::new();
        for form in forms {
            if form.chars().count() < 3 || has_cjk(form) || !form.chars().all(char::is_alphabetic) {
                continue;
            }
            for stem in [self.en.stem(form), self.es.stem(form)] {
                let stem = fold(&stem);
                if !out.contains(&stem) {
                    out.push(stem);
                }
            }
        }
        out
    }

    pub fn of_text(&self, text: &str) -> String {
        let lower = text.to_lowercase();
        let mut seen = std::collections::BTreeSet::new();
        for word in crate::corpus::words_of(&lower) {
            seen.extend(self.of_forms(&[word, &fold(word)]));
        }
        seen.into_iter().collect::<Vec<_>>().join(" ")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unsure {
    Neither,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stemming {
    Off,
    Both,
    Detect(Unsure),
}

pub fn told(text: &str) -> Option<bool> {
    use cp_core::stem::{Language, languages_of};
    match languages_of(text).as_slice() {
        [Language::English] => Some(true),
        [Language::Spanish] => Some(false),
        _ => None,
    }
}

impl Stems {
    pub fn of_forms_in(&self, forms: &[&str], english: bool) -> Vec<String> {
        let stemmer = if english { &self.en } else { &self.es };
        let mut out = Vec::new();
        for form in forms {
            if form.chars().count() < 3 || has_cjk(form) || !form.chars().all(char::is_alphabetic) {
                continue;
            }
            let stem = fold(&stemmer.stem(form));
            if !out.contains(&stem) {
                out.push(stem);
            }
        }
        out
    }

    pub fn of_text_in(&self, text: &str, english: bool) -> String {
        let lower = text.to_lowercase();
        let mut seen = std::collections::BTreeSet::new();
        for word in crate::corpus::words_of(&lower) {
            seen.extend(self.of_forms_in(&[word, &fold(word)], english));
        }
        seen.into_iter().collect::<Vec<_>>().join(" ")
    }
}
