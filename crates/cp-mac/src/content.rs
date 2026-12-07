use cp_core::item::{Item, Payload, SYNTHETIC_IMAGE, SYNTHETIC_TEXT};
use cp_core::paste_as::Content;
use std::borrow::Cow;

pub fn content_of<'a>(item: &'a Item, ocr: Option<&'a str>) -> Content<'a> {
    let bytes = |id: &str| {
        item.format(id).and_then(|format| match &format.payload {
            Payload::Inline(bytes) | Payload::Blob(bytes) => Some(bytes.as_slice()),
            _ => None,
        })
    };
    let text = |id: &str| bytes(id).and_then(|bytes| std::str::from_utf8(bytes).ok());
    let html = text("public.html");
    Content {
        kind: item.kind,
        text: text("public.utf8-plain-text")
            .or_else(|| text(SYNTHETIC_TEXT))
            .map(Cow::Borrowed),
        html: html.map(Cow::Borrowed),
        rich: html.is_some()
            || bytes("public.rtf").is_some()
            || bytes("com.apple.flat-rtfd").is_some(),
        image: bytes("public.png")
            .or_else(|| bytes("public.tiff"))
            .or_else(|| bytes(SYNTHETIC_IMAGE)),
        paths: text("public.file-url")
            .map(|urls| {
                urls.lines()
                    .filter(|line| !line.trim().is_empty())
                    .map(cp_mac_sys::files::path_of)
                    .collect()
            })
            .unwrap_or_default(),
        title: text("public.url-name").map(Cow::Borrowed),
        ocr,
    }
}

pub fn files_in(item: &Item) -> usize {
    content_of(item, None).paths.len()
}

pub fn narrowed<S: AsRef<str>>(item: &Item, kept: &[S]) -> Item {
    let urls = item
        .format(FILE_URL)
        .and_then(|format| match &format.payload {
            Payload::Inline(bytes) | Payload::Blob(bytes) => std::str::from_utf8(bytes).ok(),
            _ => None,
        })
        .unwrap_or_default();
    let chosen: Vec<&str> = urls
        .lines()
        .filter(|url| {
            !url.trim().is_empty()
                && kept
                    .iter()
                    .any(|one| one.as_ref() == cp_mac_sys::files::path_of(url))
        })
        .collect();
    Item {
        kind: item.kind,
        formats: vec![cp_core::item::Format {
            id: FILE_URL.into(),
            payload: Payload::Inline(
                chosen
                    .join(
                        "
",
                    )
                    .into_bytes(),
            ),
        }],
    }
}

const FILE_URL: &str = "public.file-url";

#[cfg(test)]
#[path = "content_test.rs"]
mod tests;
