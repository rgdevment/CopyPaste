use slint::SharedString;
use slint::fontique_012::fontique::{Blob, FontInfoOverride, FontWidth};
use std::cell::OnceCell;
use std::path::Path;
use std::sync::Arc;

const FAMILY: &str = "CoPanda System Text";
const OPTICAL: [u8; 4] = *b"opsz";
const WIDTH: [u8; 4] = *b"wdth";
const SET_ASIDE: [u8; 4] = *b"WDTH";
const AXIS: usize = 20;

thread_local! {
    static WORN: OnceCell<bool> = const { OnceCell::new() };
}

pub fn worn(family: &str) -> SharedString {
    let system = cp_config::look::MAC.text;
    let cut = cfg!(target_os = "macos")
        && family == system.family
        && WORN.with(|worn| {
            *worn.get_or_init(|| {
                register(&Path::new(cp_config::look::MAC_DIR).join(system.file)).is_some()
            })
        });
    if cut { FAMILY.into() } else { family.into() }
}

fn register(file: &Path) -> Option<()> {
    let cut = std::fs::read(file).ok().and_then(for_text);
    let Some(cut) = cut else {
        crate::note::note("the system font keeps its own cut: it was not the one expected");
        return None;
    };
    let named = FontInfoOverride {
        family_name: Some(FAMILY),
        width: Some(FontWidth::ULTRA_EXPANDED),
        ..Default::default()
    };
    let added = slint::fontique_012::shared_collection()
        .register_fonts(Blob::new(Arc::new(cut)), Some(named));
    (!added.is_empty()).then_some(())
}

// the text engine asks a font for its width and never for its optical size, so the latter goes by the former's name
fn for_text(mut font: Vec<u8>) -> Option<Vec<u8>> {
    let axes = axes_of(&font)?;
    let named = |font: &[u8], tag: [u8; 4]| {
        axes.iter()
            .copied()
            .find(|at| tag_at(font, *at) == Some(tag))
    };
    let optical = named(&font, OPTICAL)?;
    if long(&font, optical + 4)? >= long(&font, optical + 8)? {
        return None;
    }
    if let Some(width) = named(&font, WIDTH) {
        put(&mut font, width, SET_ASIDE)?;
    }
    put(&mut font, optical, WIDTH)?;
    for (at, said) in [(4, 100), (8, 200), (12, 300)] {
        put(&mut font, optical + at, i32::to_be_bytes(said << 16))?;
    }
    Some(font)
}

fn axes_of(font: &[u8]) -> Option<Vec<usize>> {
    let tables = usize::from(short(font, 4)?);
    let entry = (0..tables)
        .map(|at| 12 + at * 16)
        .find(|entry| tag_at(font, *entry) == Some(*b"fvar"))?;
    let table = usize::try_from(long(font, entry + 8)?).ok()?;
    let first = table + usize::from(short(font, table + 4)?);
    let (count, size) = (short(font, table + 8)?, short(font, table + 10)?);
    (usize::from(size) == AXIS).then(|| {
        (0..usize::from(count))
            .map(|at| first + at * AXIS)
            .collect()
    })
}

fn bytes<const N: usize>(font: &[u8], at: usize) -> Option<[u8; N]> {
    font.get(at..at.checked_add(N)?)?.try_into().ok()
}

fn tag_at(font: &[u8], at: usize) -> Option<[u8; 4]> {
    bytes(font, at)
}

fn short(font: &[u8], at: usize) -> Option<u16> {
    bytes(font, at).map(u16::from_be_bytes)
}

fn long(font: &[u8], at: usize) -> Option<i32> {
    bytes(font, at).map(i32::from_be_bytes)
}

fn put(font: &mut [u8], at: usize, said: [u8; 4]) -> Option<()> {
    font.get_mut(at..at + 4)?.copy_from_slice(&said);
    Some(())
}

#[cfg(test)]
#[path = "cut_test.rs"]
mod tests;
