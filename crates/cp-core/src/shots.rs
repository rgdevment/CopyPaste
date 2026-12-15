use crate::item::{Format, Item, Payload};
use crate::kind::Kind;
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub const EVERY: Duration = Duration::from_secs(1);

pub const MARK: &str = "com.apple.metadata:kMDItemIsScreenCapture";

pub const UNMARKED_PATIENCE: u8 = 10;

const PNG: &str = "public.png";
const PNG_SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
const PNG_LAST: &[u8; 4] = b"IEND";
const TIFF: &str = "public.tiff";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    AsIs(&'static str),
    ToPng,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Granted,
    Denied,
    Missing,
    Unreadable,
}

impl Access {
    pub fn of<T>(listed: &std::io::Result<T>) -> Self {
        match listed {
            Ok(_) => Access::Granted,
            Err(why) if why.kind() == std::io::ErrorKind::PermissionDenied => Access::Denied,
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => Access::Missing,
            Err(_) => Access::Unreadable,
        }
    }

    pub fn said(self) -> &'static str {
        match self {
            Access::Granted => "granted",
            Access::Denied => "denied",
            Access::Missing => "missing",
            Access::Unreadable => "unreadable",
        }
    }
}

pub fn folder_from(location: Option<&str>, home: &Path, is_dir: impl Fn(&Path) -> bool) -> PathBuf {
    let desktop = home.join("Desktop");
    let Some(said) = location.map(str::trim).filter(|said| !said.is_empty()) else {
        return desktop;
    };
    let chosen = if said == "~" {
        home.to_path_buf()
    } else if let Some(rest) = said.strip_prefix("~/") {
        home.join(rest)
    } else if said.starts_with('/') {
        PathBuf::from(said)
    } else {
        return desktop;
    };
    if is_dir(&chosen) { chosen } else { desktop }
}

pub fn shape_of(name: &str) -> Option<Shape> {
    if name.starts_with('.') {
        return None;
    }
    let (_, extension) = name.rsplit_once('.')?;
    match extension.to_ascii_lowercase().as_str() {
        "png" => Some(Shape::AsIs(PNG)),
        "tif" | "tiff" => Some(Shape::AsIs(TIFF)),
        "jpg" | "jpeg" | "gif" | "bmp" => Some(Shape::ToPng),
        _ => None,
    }
}

pub fn marked_as_capture(value: &[u8]) -> bool {
    match value {
        [] => false,
        [b'b', b'p', b'l', b'i', b's', b't', b'0', b'0', rest @ ..] => {
            !matches!(rest, [0x08, ..] | [0x10, 0x00, ..])
        }
        _ => true,
    }
}

pub fn item_of(name: &str, bytes: Vec<u8>) -> Option<Item> {
    if bytes.is_empty() {
        return None;
    }
    let (id, bytes) = match shape_of(name)? {
        Shape::AsIs(PNG) if !png_is_whole(&bytes) => return None,
        Shape::AsIs(id) => (id, bytes),
        Shape::ToPng => (PNG, as_png(&bytes)?),
    };
    Some(Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: id.to_owned(),
            payload: Payload::stored(bytes),
        }],
    })
}

fn png_is_whole(bytes: &[u8]) -> bool {
    let Some(mut rest) = bytes.strip_prefix(PNG_SIGNATURE) else {
        return false;
    };
    loop {
        let Some((head, after)) = rest.split_first_chunk::<8>() else {
            return false;
        };
        let [l0, l1, l2, l3, t0, t1, t2, t3] = *head;
        let Ok(length) = usize::try_from(u32::from_be_bytes([l0, l1, l2, l3])) else {
            return false;
        };
        let Some(after) = length.checked_add(4).and_then(|body| after.get(body..)) else {
            return false;
        };
        if [t0, t1, t2, t3] == *PNG_LAST {
            return true;
        }
        rest = after;
    }
}

fn as_png(bytes: &[u8]) -> Option<Vec<u8>> {
    let decoded = image::load_from_memory(bytes).ok()?;
    let mut out = std::io::Cursor::new(Vec::new());
    decoded.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub name: OsString,
    pub size: u64,
    pub born: Option<SystemTime>,
}

pub fn listed(folder: &Path) -> std::io::Result<Vec<Seen>> {
    let mut seen = Vec::new();
    for entry in std::fs::read_dir(folder)?.flatten() {
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_file() {
            seen.push(Seen {
                name: entry.file_name(),
                size: meta.len(),
                born: meta.created().ok(),
            });
        }
    }
    Ok(seen)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Waiting {
    size: u64,
    unmarked: u8,
}

#[derive(Debug, Default)]
pub struct Arrivals {
    folder: Option<PathBuf>,
    since: Option<SystemTime>,
    passed: HashSet<OsString>,
    waiting: HashMap<OsString, Waiting>,
}

impl Arrivals {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn watching(&self) -> Option<&Path> {
        self.folder.as_deref()
    }

    pub fn begin(&mut self, folder: PathBuf, already: &[Seen], since: SystemTime) {
        self.folder = Some(folder);
        self.since = Some(since);
        self.passed = already
            .iter()
            .filter(|one| one.name.to_str().and_then(shape_of).is_some())
            .map(|one| one.name.clone())
            .collect();
        self.waiting.clear();
    }

    pub fn forget(&mut self) {
        self.folder = None;
        self.since = None;
        self.passed.clear();
        self.waiting.clear();
    }

    pub fn pass(&mut self, listed: &[Seen]) -> Vec<OsString> {
        let present: HashSet<&OsString> = listed.iter().map(|one| &one.name).collect();
        self.passed.retain(|name| present.contains(name));
        self.waiting.retain(|name, _| present.contains(name));
        let mut ready = Vec::new();
        for one in listed {
            if self.passed.contains(&one.name) || !self.fresh(one) {
                continue;
            }
            match self.waiting.get_mut(&one.name) {
                Some(held) if held.size == one.size && one.size > 0 => {
                    ready.push(one.name.clone());
                }
                Some(held) => held.size = one.size,
                None => {
                    self.waiting.insert(
                        one.name.clone(),
                        Waiting {
                            size: one.size,
                            unmarked: 0,
                        },
                    );
                }
            }
        }
        ready.sort();
        ready
    }

    fn fresh(&self, one: &Seen) -> bool {
        let born_since = matches!(
            (one.born, self.since),
            (Some(born), Some(since)) if born >= since
        );
        born_since && one.name.to_str().and_then(shape_of).is_some()
    }

    pub fn settled(&mut self, name: &OsString) {
        self.waiting.remove(name);
        self.passed.insert(name.clone());
    }

    pub fn not_yet(&mut self, name: &OsString) -> bool {
        let Some(held) = self.waiting.get_mut(name) else {
            return true;
        };
        held.unmarked = held.unmarked.saturating_add(1);
        if held.unmarked < UNMARKED_PATIENCE {
            return false;
        }
        self.settled(name);
        true
    }
}

#[cfg(test)]
#[path = "shots_test.rs"]
mod tests;
