use cp_config::rules::KeepRule;
use cp_config::{Config, PrivateFor};
use cp_core::emptying::{Span, ordered, span_of};
use cp_core::keeping::Lasts;
use cp_store::Store;

#[derive(serde::Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Proposal {
    Keeps(String),
    ImagesQuotaMb(u32),
    PrivateFor(PrivateFor),
    Rules(Vec<KeepRule>),
    Span(String),
    Kind(String),
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Erasing {
    pub items: i64,
    pub bytes: i64,
    pub extra: i64,
}

#[tauri::command(async)]
pub fn would_erase(proposal: Proposal) -> Result<Erasing, String> {
    let Some(store) = crate::settings::history_if_any()? else {
        return Ok(Erasing {
            items: 0,
            bytes: 0,
            extra: 0,
        });
    };
    let kept = crate::settings::settings()?;
    weighed(&store, &kept, proposal, crate::runs::now_ms(), still_open)
}

fn weighed(
    store: &Store,
    kept: &Config,
    proposal: Proposal,
    now: i64,
    still_open: impl Fn(&str) -> bool,
) -> Result<Erasing, String> {
    let mut proposed = kept.clone();
    match proposal {
        Proposal::Keeps(said) => {
            let lasts = Lasts::read(&said)
                .filter(|lasts| !matches!(lasts, Lasts::Skip | Lasts::History))
                .ok_or("that time to keep the history is unknown")?;
            proposed = proposed.lasting(lasts);
        }
        Proposal::ImagesQuotaMb(mb) => proposed.images_quota_mb = Some(mb),
        Proposal::PrivateFor(span) => proposed.private_for = Some(span),
        Proposal::Rules(rules) => proposed.rules = rules,
        Proposal::Span(span) => {
            let span = crate::panel::empty_order(Some(&span))
                .and_then(ordered)
                .and_then(|key| span_of(key, now))
                .ok_or("that span of the history is unknown")?;
            return cleared(store, span);
        }
        Proposal::Kind(kind) => {
            let kind = cp_core::Kind::from_name(&kind).ok_or("that kind is unknown")?;
            return cleared(store, Span::Kind(kind));
        }
    }
    swept(store, kept, &proposed.sane(), now, still_open).map_err(|why| why.to_string())
}

fn cleared(store: &Store, span: Span) -> Result<Erasing, String> {
    let would = store.would_clear(span).map_err(|why| why.to_string())?;
    Ok(Erasing {
        items: would.items,
        bytes: would.bytes,
        extra: would.items,
    })
}

fn swept(
    store: &Store,
    kept: &Config,
    proposed: &Config,
    now: i64,
    still_open: impl Fn(&str) -> bool,
) -> cp_store::Result<Erasing> {
    let policy = crate::settings::policy_of;
    let private = |config: &Config| private_going(store, config.private_span(), now, &still_open);
    let (would, extra) = store.would_sweep_beyond(
        (&policy(proposed), private(proposed)?),
        (&policy(kept), private(kept)?),
        now,
    )?;
    Ok(Erasing {
        items: would.items,
        bytes: would.bytes,
        extra,
    })
}

fn private_going(
    store: &Store,
    span: PrivateFor,
    now: i64,
    still_open: impl Fn(&str) -> bool,
) -> cp_store::Result<Vec<i64>> {
    let mut going = store.past_private(now, span.lasts_ms())?;
    if span == PrivateFor::UntilClosed {
        going.extend(store.private_left(still_open)?);
    }
    Ok(going)
}

#[cfg(windows)]
fn still_open(window: &str) -> bool {
    cp_win::private::still_open(window)
}

#[cfg(not(windows))]
fn still_open(_window: &str) -> bool {
    false
}

#[cfg(test)]
#[path = "erasing_test.rs"]
mod tests;
