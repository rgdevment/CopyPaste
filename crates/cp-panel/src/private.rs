use crate::note::note;
use cp_config::PrivateFor;
use cp_store::Store;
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
    match store.private_windows() {
        Ok(tied) => tied
            .into_iter()
            .filter(|(_, window)| !still_open(window))
            .map(|(id, _)| id)
            .collect(),
        Err(why) => {
            note(&format!(
                "the windows private copies came from could not be looked at: {why}"
            ));
            Vec::new()
        }
    }
}

pub fn forget(
    store: &Store,
    now: i64,
    span: PrivateFor,
    still_open: impl Fn(&str) -> bool,
) -> usize {
    let mut gone = 0;
    if span == PrivateFor::UntilClosed {
        let shut = closed(store, still_open);
        match store.forget_private(&shut, now) {
            Ok(count) => gone += count,
            Err(why) => note(&format!(
                "what was copied in a closed private window could not be let go: {why}"
            )),
        }
    }
    match store.expire_private(now, span.lasts_ms()) {
        Ok(count) => gone += count,
        Err(why) => note(&format!(
            "what was copied in a private window could not be let go: {why}"
        )),
    }
    gone
}

#[cfg(test)]
#[path = "private_test.rs"]
mod tests;
