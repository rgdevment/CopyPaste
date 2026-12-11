use crate::search::fold;
use rust_stemmers::{Algorithm, Stemmer};
use std::collections::BTreeSet;
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Language {
    English,
    Spanish,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::English, Language::Spanish];

    fn stemmer(self) -> Stemmer {
        Stemmer::create(match self {
            Language::English => Algorithm::English,
            Language::Spanish => Algorithm::Spanish,
        })
    }
}

pub const TOLD_FROM: usize = 2048;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stems {
    pub english: String,
    pub spanish: String,
}

pub fn stems_of(texts: &[&str]) -> Stems {
    let mut english = BTreeSet::new();
    let mut spanish = BTreeSet::new();
    for text in texts {
        let text: String = text.nfc().collect();
        let text = text.as_str();
        for language in languages_of(text) {
            let stemmer = language.stemmer();
            let into = match language {
                Language::English => &mut english,
                Language::Spanish => &mut spanish,
            };
            for word in words_of(text) {
                into.extend(stems_with(&stemmer, word));
            }
        }
    }
    let joined = |set: BTreeSet<String>| set.into_iter().collect::<Vec<_>>().join(" ");
    Stems {
        english: joined(english),
        spanish: joined(spanish),
    }
}

pub fn stems_in(language: Language, word: &str) -> Vec<String> {
    stems_with(&language.stemmer(), word)
}

fn stems_with(stemmer: &Stemmer, word: &str) -> Vec<String> {
    if !stemmable(word) {
        return Vec::new();
    }
    let lower: String = word.nfc().flat_map(char::to_lowercase).collect();
    let folded = fold(&lower);
    let mut found = vec![fold(&stemmer.stem(&lower))];
    if folded != lower {
        let plain = fold(&stemmer.stem(&folded));
        if plain != found[0] {
            found.push(plain);
        }
    }
    found.retain(|stem| !stem.is_empty());
    found
}

pub fn stemmable(word: &str) -> bool {
    let word: String = word.nfc().collect();
    word.chars().count() >= 3 && word.chars().all(is_latin_letter)
}

fn is_latin_letter(c: char) -> bool {
    c.is_ascii_alphabetic() || (c.is_alphabetic() && matches!(c as u32, 0x00C0..=0x024F))
}

pub(crate) fn words_of(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
}

pub fn languages_of(text: &str) -> Vec<Language> {
    let text: String = text.nfc().collect();
    let text = text.as_str();
    let mut end = text.len().min(TOLD_FROM);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let head = &text[..end];
    if !words_of(head).any(stemmable) {
        return if words_of(text).any(stemmable) {
            Language::ALL.to_vec()
        } else {
            Vec::new()
        };
    }
    match told(head) {
        Some(language) => vec![language],
        None => Language::ALL.to_vec(),
    }
}

fn told(text: &str) -> Option<Language> {
    let (mut english, mut spanish) = (0.0f32, 0.0f32);
    for word in words_of(text) {
        if !word.chars().all(char::is_alphabetic) {
            continue;
        }
        let lower = word.to_lowercase();
        if lower.chars().any(|c| "ñáéíóúü".contains(c)) {
            spanish += 1.0;
        }
        let plain = fold(&lower);
        match (
            ENGLISH.contains(&plain.as_str()),
            SPANISH.contains(&plain.as_str()),
        ) {
            (true, false) => english += 1.0,
            (false, true) => spanish += 1.0,
            _ => {}
        }
        if plain.len() > 4 {
            if ["ing", "tion", "ly", "ed"]
                .iter()
                .any(|end| plain.ends_with(end))
            {
                english += 0.5;
            }
            if ["cion", "mente", "ando", "iendo", "dad"]
                .iter()
                .any(|end| plain.ends_with(end))
            {
                spanish += 0.5;
            }
        }
    }
    if text.contains(['¿', '¡']) {
        spanish += 1.0;
    }
    if english >= 1.0 && english > spanish * 2.0 {
        Some(Language::English)
    } else if spanish >= 1.0 && spanish > english * 2.0 {
        Some(Language::Spanish)
    } else {
        None
    }
}

const ENGLISH: &[&str] = &[
    "the", "an", "and", "or", "of", "to", "in", "on", "for", "with", "is", "are", "was", "were",
    "be", "been", "it", "this", "that", "these", "those", "i", "you", "he", "she", "we", "they",
    "my", "your", "our", "their", "me", "him", "her", "us", "them", "what", "who", "where", "when",
    "how", "why", "which", "not", "do", "does", "did", "have", "has", "had", "will", "would",
    "can", "could", "should", "at", "by", "from", "as", "if", "but", "so", "there", "here",
    "please", "thanks", "thank", "let", "know", "see", "am", "all", "just", "up", "out", "get",
    "got", "good", "more", "about", "new",
];

const SPANISH: &[&str] = &[
    "el", "la", "los", "las", "un", "una", "unos", "unas", "y", "de", "del", "al", "en", "con",
    "por", "para", "es", "son", "era", "fue", "ser", "esta", "estan", "este", "esto", "estos",
    "eso", "ese", "yo", "tu", "ella", "ellos", "mi", "mis", "su", "sus", "me", "te", "se", "le",
    "les", "lo", "nos", "que", "quien", "donde", "cuando", "como", "cual", "si", "pero", "porque",
    "hay", "muy", "mas", "ya", "tambien", "hola", "gracias", "favor", "otra", "otro", "vez", "hoy",
    "manana", "ayer", "tengo", "tiene", "voy", "va", "hace", "hice", "sin", "sobre", "entre",
    "todo", "todos", "bien", "estoy",
];

#[cfg(test)]
#[path = "stem_test.rs"]
mod tests;
