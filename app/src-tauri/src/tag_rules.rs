use cp_config::tag_rules::{Mode, TagRule};
use cp_core::matching::Matcher;
use cp_store::Store;
use std::sync::atomic::{AtomicU64, Ordering};

const NOT_COUNTED: &str = "not-counted";
const SUPERSEDED: &str = "superseded";

static ASKED: AtomicU64 = AtomicU64::new(0);

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Matches {
    pub items: i64,
    pub of: i64,
}

#[tauri::command(async)]
pub fn tag_matches(how: Mode, text: String) -> Result<Matches, &'static str> {
    let mine = ASKED.fetch_add(1, Ordering::Relaxed) + 1;
    let matcher = how.read(&text).map_err(|why| why.key())?;
    let store = crate::settings::history_if_any().map_err(uncounted)?;
    matched(store.as_ref(), &matcher, || {
        ASKED.load(Ordering::Relaxed) == mine
    })
    .map_err(uncounted)?
    .ok_or(SUPERSEDED)
}

fn uncounted(why: String) -> &'static str {
    crate::note::note(&format!("what a tag rule matches was not counted: {why}"));
    NOT_COUNTED
}

fn matched(
    store: Option<&Store>,
    matcher: &Matcher,
    still_asked: impl Fn() -> bool,
) -> Result<Option<Matches>, String> {
    let found = match store {
        Some(store) => store
            .would_match(matcher, still_asked)
            .map_err(|why| why.to_string())?,
        None => Some(cp_store::Matched::default()),
    };
    Ok(found.map(|found| Matches {
        items: found.items,
        of: found.of,
    }))
}

#[tauri::command(async)]
pub fn tag_kept(app: tauri::AppHandle, rule: TagRule) -> Result<usize, String> {
    let Some(store) = crate::settings::history_if_any()? else {
        return Ok(0);
    };
    let kept = crate::settings::settings()?;
    let tagged = tagged(&store, &kept.tag_rules, &rule, crate::runs::now_ms())?;
    if tagged > 0 {
        crate::panel::tagged(&app);
    }
    Ok(tagged)
}

#[tauri::command(async)]
pub fn tag_forgotten(tag: String) -> Result<(), String> {
    let Some(store) = crate::settings::history_if_any()? else {
        return Ok(());
    };
    store
        .forget_untagged(&tag)
        .map(drop)
        .map_err(|why| why.to_string())
}

fn tagged(store: &Store, kept: &[TagRule], rule: &TagRule, at: i64) -> Result<usize, String> {
    let rule = cp_config::tag_rules::tidied(vec![rule.clone()])
        .pop()
        .filter(|rule| kept.contains(rule))
        .ok_or("that rule was not saved")?;
    let matcher = rule.read().map_err(|why| why.key().to_owned())?;
    let rule = cp_store::TagRule {
        tag: rule.tag,
        matcher,
    };
    store.tag_kept(&rule, at).map_err(|why| why.to_string())
}

pub fn unread(rules: &[TagRule]) -> Vec<String> {
    rules
        .iter()
        .filter(|rule| rule.read().is_err())
        .map(|rule| format!("#{}", rule.tag))
        .collect()
}

#[cfg(test)]
#[path = "tag_rules_test.rs"]
mod tests;
