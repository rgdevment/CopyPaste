use crate::say::Language;
use std::time::Duration;

pub const ENTRIES: &str = "entries";
pub const KEYS: [&str; 1] = [ENTRIES];

pub const PATIENCE: Duration = Duration::from_secs(3);
pub const UP_TO: usize = 5_000;

const _: () = assert!(PATIENCE.as_secs() >= 1);
const _: () = assert!(UP_TO >= 100);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parts {
    pub name: String,
    pub parent: String,
}

pub fn parts_of(preview: &str) -> Option<Parts> {
    let first = preview.lines().next()?.trim_end();
    let trimmed = first.trim_end_matches(['\\', '/']);
    if trimmed.is_empty() {
        return None;
    }
    let cut = trimmed.rfind(['\\', '/']);
    let (parent, name) = match cut {
        Some(at) => (&trimmed[..=at], &trimmed[at + 1..]),
        None => ("", trimmed),
    };
    (!name.is_empty()).then(|| Parts {
        name: name.to_owned(),
        parent: parent.to_owned(),
    })
}

pub fn unit_of(preview: &str) -> String {
    let first = preview.lines().next().unwrap_or("").trim();
    if let Some(rest) = first.strip_prefix(r"\\") {
        let host = rest.split(['\\', '/']).next().unwrap_or("");
        return if host.is_empty() {
            String::new()
        } else {
            format!(r"\\{host}")
        };
    }
    if let Some((drive, _)) = first.split_once(':')
        && drive.len() == 1
        && drive.chars().all(char::is_alphabetic)
    {
        return drive.to_uppercase() + ":";
    }
    if first.starts_with('/') {
        return "/".to_owned();
    }
    String::new()
}

pub fn counted_in(path: &std::path::Path) -> Option<usize> {
    let reading = std::fs::read_dir(path).ok()?;
    let mut seen = 0;
    for one in reading {
        if one.is_err() {
            continue;
        }
        seen += 1;
        if seen >= UP_TO {
            break;
        }
    }
    Some(seen)
}

pub fn said_in(
    meta: Option<&std::collections::HashMap<String, String>>,
    language: impl Into<Language> + Copy,
) -> String {
    let language = language.into();
    let say = |es: &'static str, en: &'static str, zh: &'static str, zh_hant: &'static str| {
        crate::say::pick_in(language, es, en, zh, zh_hant)
    };
    let Some(seen) = meta
        .and_then(|one| one.get(ENTRIES))
        .and_then(|one| one.parse::<usize>().ok())
    else {
        return String::new();
    };
    let what = if seen == 1 {
        say("elemento", "entry", "项", "項")
    } else {
        say("elementos", "entries", "项", "項")
    };
    if seen >= UP_TO {
        return if language == Language::TraditionalChinese {
            format!("超過 {seen} {what}")
        } else if language == Language::Chinese {
            format!("超过 {seen} {what}")
        } else if language == Language::English {
            format!("more than {seen} {what}")
        } else {
            format!("más de {seen} {what}")
        };
    }
    format!("{seen} {what}")
}

#[cfg(test)]
#[path = "folder_test.rs"]
mod tests;
