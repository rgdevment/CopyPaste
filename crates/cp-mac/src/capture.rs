use crate::formats::CATALOG;
pub use cp_core::capture::Captured;
use cp_core::capture::{
    Finished, LINGERING, Late, Offer, STEADY, Steadied, Unreadable, confirmed, insisting_afresh,
    marked_late, once_written, steadied,
};
use cp_core::formats::{Family, Refusal, Take};
use cp_core::item::{Format, Item, Payload};
use cp_core::kind::{self, Kind};
use cp_core::reading;
use cp_mac_sys::pasteboard::{self, Access, Pasteboard};

pub const PATIENCE: std::time::Duration = std::time::Duration::from_millis(400);

static KEPT_AT: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(i64::MIN);

const _: () = assert!(PATIENCE.as_millis() < 60_000);
const _: () = assert!(STEADY.pause.as_millis() * STEADY.rounds as u128 * 2 < PATIENCE.as_millis());

pub fn capture_within(patience: std::time::Duration) -> Captured {
    reading::anything_within(patience, || capture(&Pasteboard::general_from_any_thread()))
        .unwrap_or(Captured::TooSlow)
}

pub fn capture_insisting(patience: std::time::Duration, retry: cp_core::watch::Retry) -> Captured {
    insisting_afresh(
        retry,
        patience,
        cp_core::capture::LATE,
        pasteboard::change_count_from_any_thread,
        || reading::begin(|| capture(&Pasteboard::general_from_any_thread())),
    )
}

pub fn capture_once_written(
    patience: std::time::Duration,
    retry: cp_core::watch::Retry,
    mid_write: cp_core::watch::Retry,
) -> Finished {
    let began = std::time::Instant::now();
    once_written(
        mid_write,
        pasteboard::change_count_from_any_thread,
        |captured| unfinished(captured, unreadable),
        || capture_insisting(patience, retry),
        std::thread::sleep,
        || began.elapsed(),
    )
}

pub fn unfinished(captured: &Captured, unreadable: fn() -> Option<Unreadable>) -> bool {
    match captured {
        Captured::Nothing => unreadable().is_none(),
        Captured::Kept(item) => item
            .formats
            .iter()
            .any(|one| matches!(one.payload, Payload::Absent)),
        _ => false,
    }
}

pub fn unreadable() -> Option<Unreadable> {
    unreadable_under(pasteboard::access_from_any_thread())
}

pub fn unreadable_under(access: Option<Access>) -> Option<Unreadable> {
    match access? {
        Access::AlwaysDeny => Some(Unreadable::Denied),
        Access::Ask => Some(Unreadable::Asks),
        Access::Default | Access::AlwaysAllow => None,
    }
}

pub fn capture(pb: &Pasteboard) -> Captured {
    let look = || offer(pb);
    let offer = match steadied(STEADY, look, marked, std::thread::sleep) {
        Steadied::Offer(offer) => offer,
        Steadied::Refused(refusal) => return Captured::Refused(refusal),
        Steadied::Moving => return Captured::Busy,
    };
    let read = read_offer(pb, &offer);
    let captured = confirmed(read, &offer, look, marked);
    if matches!(captured, Captured::Kept(_) | Captured::Private(..)) {
        KEPT_AT.store(offer.count, std::sync::atomic::Ordering::SeqCst);
    }
    captured
}

pub fn kept_at() -> Option<i64> {
    let at = KEPT_AT.load(std::sync::atomic::Ordering::SeqCst);
    (at != i64::MIN).then_some(at)
}

pub fn marked_late_since(kept_at: i64, stop: impl Fn() -> bool) -> Late {
    let pb = Pasteboard::general_from_any_thread();
    let began = std::time::Instant::now();
    marked_late(
        LINGERING,
        kept_at,
        || offer(&pb),
        marked,
        std::thread::sleep,
        || began.elapsed(),
        stop,
    )
}

fn offer(pb: &Pasteboard) -> Offer {
    Offer {
        count: pb.change_count(),
        types: pb.types(),
    }
}

pub fn marked(types: &[String]) -> Option<Refusal> {
    let ids: Vec<&str> = types.iter().map(String::as_str).collect();
    CATALOG.refusal(&ids)
}

fn read_offer(pb: &Pasteboard, offer: &Offer) -> Captured {
    let ids: Vec<&str> = offer.types.iter().map(String::as_str).collect();
    if ids.is_empty() {
        return Captured::Nothing;
    }
    if let Some(refusal) = CATALOG.refusal(&ids) {
        return Captured::Refused(refusal);
    }

    let family = CATALOG.classify(&ids);
    let started = offer.count;
    let mut formats: Vec<Format> = Vec::new();

    for id in &ids {
        if pb.change_count() != started {
            return Captured::Superseded;
        }
        let canonical = CATALOG.canonical(id);
        if formats.iter().any(|kept| kept.id == canonical) {
            continue;
        }
        let payload = if !reads(family, canonical, &ids) {
            Payload::Announced { size: None }
        } else if canonical == "public.file-url" {
            match gather_file_urls(pb) {
                Some(bytes) => Payload::stored(bytes),
                None => Payload::Absent,
            }
        } else {
            match pb.data(canonical) {
                Some(bytes) if bytes.is_empty() && is_image(canonical) => Payload::Absent,
                Some(bytes) => Payload::stored(bytes),
                None => Payload::Absent,
            }
        };
        formats.push(Format {
            id: canonical.to_string(),
            payload,
        });
    }

    let kind = refine(family, &formats);
    Captured::Kept(Item { kind, formats })
}

pub fn reads(family: Option<Family>, canonical: &str, offered: &[&str]) -> bool {
    CATALOG.decide_in(family, canonical) == Take::Payload
        && !CATALOG.costlier_twin(canonical, offered)
}

fn gather_file_urls(pb: &Pasteboard) -> Option<Vec<u8>> {
    let mut each = pb.data_per_item("public.file-url");
    if each.is_empty() {
        each.push(pb.data("public.file-url")?);
    }
    let resolved: Vec<String> = each
        .into_iter()
        .filter_map(|bytes| String::from_utf8(bytes).ok())
        .map(|url| pasteboard::resolved_file_url(&url).unwrap_or(url))
        .collect();
    (!resolved.is_empty()).then(|| resolved.join("\n").into_bytes())
}

fn is_image(id: &str) -> bool {
    CATALOG.images_by_preference.contains(&id)
}

fn has_bytes(one: &Format) -> bool {
    one.payload.size().is_some_and(|bytes| bytes > 0)
}

fn refine(family: Option<Family>, formats: &[Format]) -> Option<Kind> {
    let image_delivered = formats
        .iter()
        .any(|one| is_image(&one.id) && has_bytes(one));
    let text_delivered = formats
        .iter()
        .any(|one| one.id == "public.utf8-plain-text" && has_bytes(one));
    let family = match family? {
        Family::Image if !image_delivered && text_delivered => Family::Text,
        other => other,
    };
    match family {
        Family::Image => Some(Kind::Image),
        Family::Text => {
            let text = formats
                .iter()
                .find(|one| one.id == "public.utf8-plain-text")
                .and_then(|one| match &one.payload {
                    Payload::Inline(bytes) | Payload::Blob(bytes) => {
                        std::str::from_utf8(bytes).ok()
                    }
                    _ => None,
                });
            Some(text.map_or(Kind::Text, kind::classify_text))
        }
        Family::Files => {
            let first = formats
                .iter()
                .find(|one| one.id == "public.file-url")
                .and_then(|one| match &one.payload {
                    Payload::Inline(bytes) | Payload::Blob(bytes) => {
                        std::str::from_utf8(bytes).ok()
                    }
                    _ => None,
                });
            Some(match first.and_then(|urls| urls.lines().next()) {
                Some(url) => {
                    let path = url.trim_end_matches('/');
                    let name = path.rsplit('/').next().unwrap_or(path);
                    kind::classify_file(name, url.ends_with('/'))
                }
                None => Kind::File,
            })
        }
    }
}

#[cfg(test)]
#[path = "capture_test.rs"]
mod tests;
