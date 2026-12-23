use crate::note::note;
use cp_config::PrivateFor;
use cp_store::{Seen, Store};
use std::cell::Cell;

thread_local! {
    static HELD: Cell<PrivateFor> = const { Cell::new(PrivateFor::TwelveHours) };
}

pub fn hold(span: PrivateFor) {
    HELD.with(|held| held.set(span));
}

pub fn held() -> PrivateFor {
    HELD.with(Cell::get)
}

pub fn chosen(config: Option<&cp_config::Config>) -> PrivateFor {
    config.map_or(PrivateFor::TwelveHours, cp_config::Config::private_span)
}

pub fn span_now() -> PrivateFor {
    let config = crate::here::data_dir().and_then(|dir| cp_config::read(&cp_config::at(&dir)).ok());
    chosen(config.as_ref())
}

pub fn closed(store: &Store, still_open: impl Fn(&str) -> bool) -> Vec<i64> {
    match store.private_left(still_open) {
        Ok(left) => left,
        Err(why) => {
            note(&format!(
                "the windows private copies came from could not be looked at: {why}"
            ));
            Vec::new()
        }
    }
}

pub fn past(
    store: &Store,
    now: i64,
    span: PrivateFor,
    still_open: impl Fn(&str) -> bool,
) -> Vec<Seen> {
    let mut past = if span == PrivateFor::UntilClosed {
        closed(store, still_open)
    } else {
        Vec::new()
    };
    match store.past_private(now, span.lasts_ms()) {
        Ok(ids) => past.extend(ids),
        Err(why) => note(&format!(
            "which private copies are past their time could not be read: {why}"
        )),
    }
    past.sort_unstable();
    past.dedup();
    past.into_iter()
        .filter_map(|id| store.seen_of(id).ok().flatten())
        .collect()
}

pub fn forget(
    store: &Store,
    now: i64,
    span: PrivateFor,
    still_open: impl Fn(&str) -> bool,
) -> usize {
    let past = past(store, now, span, still_open);
    store.forget_seen(&past, now).unwrap_or_else(|why| {
        note(&format!(
            "what was copied in a private window could not be let go: {why}"
        ));
        0
    })
}

#[cfg(test)]
#[path = "private_test.rs"]
mod tests;
