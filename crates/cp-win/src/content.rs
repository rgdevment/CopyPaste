use cp_core::item::{Item, Payload, SYNTHETIC_IMAGE, SYNTHETIC_JPEG, SYNTHETIC_TEXT};
use cp_core::paste_as::Content;
use cp_win_sys::writing::text_of;
use std::borrow::Cow;

use crate::drop::{drop_of, paths_in};

pub fn content_of<'a>(item: &'a Item, ocr: Option<&'a str>) -> Content<'a> {
    let bytes = |id: &str| {
        item.format(id).and_then(|format| match &format.payload {
            Payload::Inline(bytes) | Payload::Blob(bytes) => Some(bytes.as_slice()),
            _ => None,
        })
    };
    let utf8 = |id: &str| bytes(id).and_then(|bytes| std::str::from_utf8(bytes).ok());
    let html = utf8("HTML Format");
    Content {
        kind: item.kind,
        text: bytes("CF_UNICODETEXT")
            .and_then(text_of)
            .map(Cow::Owned)
            .or_else(|| utf8(SYNTHETIC_TEXT).map(Cow::Borrowed)),
        html: html.map(Cow::Borrowed),
        rich: html.is_some() || bytes("Rich Text Format").is_some(),
        image: bytes("PNG")
            .or_else(|| bytes(SYNTHETIC_IMAGE))
            .or_else(|| bytes("JFIF"))
            .or_else(|| bytes(SYNTHETIC_JPEG)),
        paths: bytes("CF_HDROP").map(paths_in).unwrap_or_default(),
        title: None,
        ocr,
    }
}

pub fn files_in(item: &Item) -> usize {
    let bytes = |id: &str| {
        item.format(id).and_then(|format| match &format.payload {
            Payload::Inline(bytes) | Payload::Blob(bytes) => Some(bytes.as_slice()),
            _ => None,
        })
    };
    let dropped = bytes("CF_HDROP").map(paths_in).unwrap_or_default().len();
    if dropped > 0 {
        return dropped;
    }
    let Some(descriptor) = bytes(crate::virtual_files::DESCRIPTOR) else {
        return 0;
    };
    crate::virtual_files::described_in(descriptor)
        .iter()
        .filter_map(|one| {
            one.name
                .split(['\\', '/'])
                .find(|part| !part.is_empty())
                .map(str::to_lowercase)
        })
        .collect::<std::collections::BTreeSet<_>>()
        .len()
}

pub fn narrowed<S: AsRef<str>>(item: &Item, kept: &[S]) -> Item {
    let mut formats = vec![cp_core::item::Format {
        id: "CF_HDROP".into(),
        payload: Payload::Inline(drop_of(kept)),
    }];
    formats.push(cp_core::item::Format {
        id: DROP_EFFECT.into(),
        payload: Payload::Inline(crate::transfer::COPY.to_le_bytes().to_vec()),
    });
    Item {
        kind: item.kind,
        formats,
    }
}

const DROP_EFFECT: &str = "Preferred DropEffect";

#[cfg(test)]
#[path = "content_test.rs"]
mod tests;
