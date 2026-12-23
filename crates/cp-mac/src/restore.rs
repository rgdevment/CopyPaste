use cp_core::item::{Item, Payload, SYNTHETIC_IMAGE, SYNTHETIC_JPEG, SYNTHETIC_TEXT};
use cp_mac_sys::pasteboard::Pasteboard;

fn type_of(id: &str) -> &str {
    match id {
        SYNTHETIC_TEXT => PLAIN_TEXT,
        SYNTHETIC_IMAGE => PNG,
        SYNTHETIC_JPEG => JPEG,
        other => other,
    }
}

fn writable_of(item: &Item) -> Vec<(&str, &[u8])> {
    item.formats
        .iter()
        .filter_map(|format| match &format.payload {
            Payload::Inline(bytes) | Payload::Blob(bytes) => {
                Some((type_of(&format.id), bytes.as_slice()))
            }
            _ => None,
        })
        .collect()
}

type Entry<'a> = (&'a str, &'a [u8]);

fn one_item_per_file<'a>(writable: &[Entry<'a>]) -> Option<Vec<Vec<Entry<'a>>>> {
    let joined = writable.iter().find(|(uti, _)| *uti == FILE_URL)?.1;
    let urls: Vec<&[u8]> = joined
        .split(|byte| *byte == b'\n')
        .map(|url| {
            let from = url
                .iter()
                .take_while(|byte| byte.is_ascii_whitespace())
                .count();
            let kept = url.len()
                - url
                    .iter()
                    .rev()
                    .take_while(|byte| byte.is_ascii_whitespace())
                    .count();
            &url[from..kept]
        })
        .filter(|url| !url.is_empty())
        .collect();
    if urls.len() < 2 {
        return None;
    }
    let others: Vec<(&str, &[u8])> = writable
        .iter()
        .filter(|(uti, _)| *uti != FILE_URL)
        .copied()
        .collect();
    Some(
        urls.into_iter()
            .enumerate()
            .map(|(at, url)| {
                let mut entries = vec![(FILE_URL, url)];
                if at == 0 {
                    entries.extend(others.iter().copied());
                }
                entries
            })
            .collect(),
    )
}

pub fn to_pasteboard(pb: &Pasteboard, item: &Item) -> Restored {
    to_pasteboard_offering(pb, item, None, false)
}

pub fn to_pasteboard_offering(
    pb: &Pasteboard,
    item: &Item,
    text: Option<&str>,
    private: bool,
) -> Restored {
    let writable = writable_of(item);

    if writable.is_empty() {
        return Restored::NothingToWrite;
    }

    let writable = concealed_if(private, offering(writable, text));
    let (wanted, refused) = match one_item_per_file(&writable) {
        Some(per_file) => (
            per_file.iter().map(Vec::len).sum(),
            pb.write_items_data(&per_file),
        ),
        None => (writable.len(), Some(pb.write_all(&writable))),
    };
    restored_of(wanted, refused)
}

fn restored_of(wanted: usize, refused: Option<usize>) -> Restored {
    let Some(refused) = refused else {
        return Restored::Failed;
    };
    let formats = wanted.saturating_sub(refused);
    if formats == 0 {
        return Restored::Failed;
    }
    Restored::Written { formats, wanted }
}

fn offering<'a>(mut writable: Vec<Entry<'a>>, text: Option<&'a str>) -> Vec<Entry<'a>> {
    if let Some(text) = text.filter(|text| !text.is_empty()) {
        writable.retain(|(uti, _)| *uti != PLAIN_TEXT);
        writable.push((PLAIN_TEXT, text.as_bytes()));
    }
    writable
}

fn concealed_if(private: bool, mut writable: Vec<Entry<'_>>) -> Vec<Entry<'_>> {
    if private {
        writable.push((CONCEALED, b""));
    }
    writable
}

const CONCEALED: &str = "org.nspasteboard.ConcealedType";
const PLAIN_TEXT: &str = "public.utf8-plain-text";
const PNG: &str = "public.png";
const JPEG: &str = "public.jpeg";
const FILE_URL: &str = "public.file-url";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Restored {
    Written { formats: usize, wanted: usize },
    NothingToWrite,
    Failed,
}

#[cfg(test)]
#[path = "restore_test.rs"]
mod tests;
