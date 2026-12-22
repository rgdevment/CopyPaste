use cp_core::kind::Kind;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Counted {
    pub key: String,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Seen {
    pub kinds: Vec<Counted>,
    pub tags: Vec<Counted>,
    pub unread: Vec<String>,
}

pub fn seen(
    store: Option<&cp_store::Store>,
    rules: &[cp_config::tag_rules::TagRule],
) -> Result<Seen, String> {
    let facets = match store {
        Some(store) => store
            .facets(&cp_store::Filter::default())
            .map_err(|why| why.to_string())?,
        None => Vec::new(),
    };
    let tags = match store {
        Some(store) => store.known_tags().map_err(|why| why.to_string())?,
        None => Vec::new(),
    };
    Ok(Seen {
        kinds: Kind::ALL
            .into_iter()
            .map(|kind| Counted {
                key: kind.as_str().to_owned(),
                count: facets
                    .iter()
                    .find(|one| one.kind == kind)
                    .map_or(0, |one| one.count),
            })
            .collect(),
        tags: tags
            .into_iter()
            .map(|one| Counted {
                key: format!("#{}", one.tag),
                count: one.count,
            })
            .collect(),
        unread: crate::tag_rules::unread(rules),
    })
}

pub fn named(said: &str) -> Result<String, &'static str> {
    let tag = cp_store::tag_of(said).ok_or("empty")?;
    if cp_store::tag_refused(&tag) {
        return Err("taken");
    }
    Ok(tag)
}

pub fn spelled(said: &str, known: &[cp_store::TagCount]) -> Result<String, &'static str> {
    let tag = named(said)?;
    Ok(known
        .iter()
        .find(|one| cp_store::same_tag(&one.tag, &tag))
        .map_or(tag, |one| one.tag.clone()))
}

#[tauri::command(async)]
pub fn chips_seen() -> Result<Seen, String> {
    let rules = crate::settings::settings()
        .map(|kept| kept.tag_rules)
        .unwrap_or_default();
    seen(crate::settings::history_if_any()?.as_ref(), &rules)
}

#[tauri::command(async)]
pub fn tag_named(said: String) -> Result<String, &'static str> {
    let known = crate::settings::history_if_any()
        .ok()
        .flatten()
        .and_then(|store| store.known_tags().ok())
        .unwrap_or_default();
    spelled(&said, &known)
}

#[cfg(test)]
#[path = "chips_test.rs"]
mod tests;
