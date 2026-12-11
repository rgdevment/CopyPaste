use std::borrow::Cow;

const VOLATILE: &[&[u8]] = &[b"docs-internal-guid-"];

const RENDERINGS: &[&str] = &[
    "public.rtf",
    "com.apple.flat-rtfd",
    "com.apple.webarchive",
    "com.adobe.pdf",
    "text/rtf",
    "application/pdf",
    "rich text format",
];

pub const PROVENANCE: &[&str] = &[
    "CanIncludeInClipboardHistory",
    "CanUploadToCloudClipboard",
    "Chromium internal source URL",
    "Chromium internal source RFH token",
];

pub fn is_provenance(id: &str) -> bool {
    PROVENANCE.iter().any(|one| one.eq_ignore_ascii_case(id))
}

pub fn bears_identity(id: &str) -> bool {
    !RENDERINGS.contains(&id.to_ascii_lowercase().as_str())
}

pub const PLAIN_TEXT: &[&str] = &[
    "CF_UNICODETEXT",
    "CF_TEXT",
    "CF_OEMTEXT",
    "public.utf8-plain-text",
    crate::item::SYNTHETIC_TEXT,
];

const WIDE_TEXT: &str = "CF_UNICODETEXT";

pub fn named_by_its_text(kind: Option<crate::kind::Kind>) -> bool {
    use crate::kind::Kind;
    !matches!(
        kind,
        Some(Kind::Image | Kind::File | Kind::Folder | Kind::Audio | Kind::Video)
    )
}

pub fn is_plain_text(id: &str) -> bool {
    PLAIN_TEXT.contains(&id)
}

const TERMINATED: &[&str] = &[WIDE_TEXT, "CF_TEXT", "CF_OEMTEXT"];

pub fn until_terminator<'a>(id: &str, bytes: &'a [u8]) -> &'a [u8] {
    if !TERMINATED.contains(&id) {
        return bytes;
    }
    let end = if id == WIDE_TEXT {
        bytes
            .as_chunks::<2>()
            .0
            .iter()
            .position(|unit| *unit == [0, 0])
            .map(|at| at * 2)
    } else {
        bytes.iter().position(|byte| *byte == 0)
    };
    &bytes[..end.unwrap_or(bytes.len())]
}

pub fn is_markup(id: &str) -> bool {
    id.to_ascii_lowercase().contains("html")
}

const SOURCE_URL: &[u8] = b"SourceURL:";

const OFFSETS: &[&[u8]] = &[
    b"StartHTML:",
    b"EndHTML:",
    b"StartFragment:",
    b"EndFragment:",
    b"StartSelection:",
    b"EndSelection:",
];

pub fn without_source_url(bytes: &[u8]) -> Option<Vec<u8>> {
    if !bytes.starts_with(b"Version:") {
        return None;
    }
    let header_ends = bytes.iter().position(|byte| *byte == b'<')?;
    let header = &bytes[..header_ends];
    let start = line_starting(header, SOURCE_URL)?;
    let end = header[start..]
        .iter()
        .position(|byte| *byte == b'\n')
        .map_or(header_ends, |at| start + at + 1);
    let gone = end - start;
    let mut out = Vec::with_capacity(bytes.len() - gone);
    out.extend_from_slice(&bytes[..start]);
    out.extend_from_slice(&bytes[end..]);
    for name in OFFSETS {
        moved_back(&mut out, name, start, gone);
    }
    Some(out)
}

fn line_starting(header: &[u8], name: &[u8]) -> Option<usize> {
    let mut at = 0;
    while at < header.len() {
        if header[at..].starts_with(name) {
            return Some(at);
        }
        at += header[at..].iter().position(|byte| *byte == b'\n')? + 1;
    }
    None
}

fn moved_back(out: &mut [u8], name: &[u8], after: usize, gone: usize) {
    let Some(head) = out.iter().position(|byte| *byte == b'<') else {
        return;
    };
    let Some(line) = line_starting(&out[..head], name) else {
        return;
    };
    let digits_at = line + name.len();
    let width = out[digits_at..head]
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    if width == 0 {
        return;
    }
    let Ok(said) = std::str::from_utf8(&out[digits_at..digits_at + width]) else {
        return;
    };
    let Ok(value) = said.parse::<usize>() else {
        return;
    };
    if value <= after {
        return;
    }
    let moved = format!("{:0width$}", value - gone);
    if moved.len() == width {
        out[digits_at..digits_at + width].copy_from_slice(moved.as_bytes());
    }
}

pub fn stable<'a>(id: &str, bytes: &'a [u8]) -> Cow<'a, [u8]> {
    if is_plain_text(id) {
        return Cow::Borrowed(until_terminator(id, bytes));
    }
    if !is_markup(id) {
        return Cow::Borrowed(bytes);
    }
    let bytes: Cow<'a, [u8]> = match without_source_url(bytes) {
        Some(plain) => Cow::Owned(plain),
        None => Cow::Borrowed(bytes),
    };
    let Some((first, marker)) = next_volatile(&bytes) else {
        return bytes;
    };
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    let mut found = Some((first, marker));
    while let Some((start, marker)) = found {
        let end = at + start + marker.len();
        out.extend_from_slice(&bytes[at..end]);
        at = end;
        while at < bytes.len() && (bytes[at].is_ascii_hexdigit() || bytes[at] == b'-') {
            at += 1;
        }
        found = next_volatile(&bytes[at..]);
    }
    out.extend_from_slice(&bytes[at..]);
    Cow::Owned(out)
}

fn next_volatile(bytes: &[u8]) -> Option<(usize, &'static [u8])> {
    VOLATILE
        .iter()
        .filter_map(|marker| find(bytes, marker).map(|at| (at, *marker)))
        .min_by_key(|(at, _)| *at)
}

fn find(bytes: &[u8], marker: &[u8]) -> Option<usize> {
    bytes
        .windows(marker.len())
        .position(|window| window == marker)
}

#[cfg(test)]
#[path = "identity_test.rs"]
mod tests;
