use crate::say::Language;
use slint::fontique_012::fontique::{Collection, FallbackKey, FamilyId, Script};
use std::sync::atomic::{AtomicU8, Ordering};

const HAN: Script = Script::from_bytes(*b"Hani");

static STEERED: AtomicU8 = AtomicU8::new(u8::MAX);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    Simplified,
    Traditional,
    Japanese,
    Korean,
}

const READINGS: [Reading; 4] = [
    Reading::Simplified,
    Reading::Traditional,
    Reading::Japanese,
    Reading::Korean,
];

#[cfg(target_os = "windows")]
fn families_for(reading: Reading) -> &'static [&'static str] {
    match reading {
        Reading::Simplified => &["Microsoft YaHei UI", "Microsoft YaHei"],
        Reading::Traditional => &["Microsoft JhengHei UI", "Microsoft JhengHei"],
        Reading::Japanese => &["Yu Gothic UI", "Meiryo UI", "Yu Gothic", "Meiryo"],
        Reading::Korean => &["Malgun Gothic"],
    }
}

#[cfg(target_os = "macos")]
fn families_for(reading: Reading) -> &'static [&'static str] {
    match reading {
        Reading::Simplified => &["PingFang SC", "Heiti SC", "Hiragino Sans GB"],
        Reading::Traditional => &["PingFang TC", "Heiti TC"],
        Reading::Japanese => &["Hiragino Sans", "Hiragino Kaku Gothic ProN"],
        Reading::Korean => &["Apple SD Gothic Neo"],
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn families_for(_reading: Reading) -> &'static [&'static str] {
    &[]
}

pub fn reading_of(locale: &str) -> Option<Reading> {
    let lowered = locale.to_ascii_lowercase().replace('_', "-");
    let mut parts = lowered.split('-');
    let language = parts.next()?;
    let rest: Vec<&str> = parts.collect();
    match language {
        "ja" => Some(Reading::Japanese),
        "ko" => Some(Reading::Korean),
        "zh" | "yue" if rest.contains(&"hans") => Some(Reading::Simplified),
        "yue" => Some(Reading::Traditional),
        "zh" if rest
            .iter()
            .any(|part| matches!(*part, "hant" | "tw" | "hk" | "mo")) =>
        {
            Some(Reading::Traditional)
        }
        "zh" => Some(Reading::Simplified),
        _ => None,
    }
}

pub fn first_reading<'a>(locales: impl IntoIterator<Item = &'a str>) -> Reading {
    locales
        .into_iter()
        .find_map(reading_of)
        .unwrap_or(Reading::Simplified)
}

pub fn readings_from(first: Reading) -> impl Iterator<Item = Reading> {
    std::iter::once(first).chain(READINGS.into_iter().filter(move |other| *other != first))
}

pub fn chain(collection: &mut Collection, first: Reading) -> Vec<FamilyId> {
    let mut chain: Vec<FamilyId> = readings_from(first)
        .flat_map(|reading| families_for(reading).iter())
        .filter_map(|name| collection.family_id(name))
        .collect();
    let system: Vec<FamilyId> = collection
        .fallback_families(FallbackKey::new(HAN, None))
        .collect();
    for family in system {
        if !chain.contains(&family) {
            chain.push(family);
        }
    }
    chain
}

// a reader who picked a Chinese script in Settings sees its shapes, whatever the system speaks
pub fn reading_for<'a>(language: Language, locales: impl IntoIterator<Item = &'a str>) -> Reading {
    match language {
        Language::Chinese => Reading::Simplified,
        Language::TraditionalChinese => Reading::Traditional,
        Language::Spanish | Language::English => first_reading(locales),
    }
}

pub fn steer(language: Language) {
    let locales = sys_locale::get_locales().collect::<Vec<_>>();
    let first = reading_for(language, locales.iter().map(String::as_str));
    if STEERED.swap(first as u8, Ordering::Relaxed) == first as u8 {
        return;
    }
    let mut collection = slint::fontique_012::shared_collection();
    let families = chain(&mut collection, first);
    let names = families
        .iter()
        .filter_map(|family| collection.family_name(*family).map(str::to_owned))
        .collect::<Vec<_>>()
        .join(", ");
    collection.set_fallbacks(FallbackKey::new(HAN, None), families.into_iter());
    crate::note::note(&format!("ideographs fall back to {names}"));
}

#[cfg(test)]
#[path = "ideographs_test.rs"]
mod tests;
