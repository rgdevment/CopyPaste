use cp_config::rules::KeepRule;

#[derive(serde::Serialize, Debug, PartialEq, Eq)]
pub struct Held {
    kind: Option<String>,
    app: Option<String>,
    items: i64,
    bytes: i64,
}

#[derive(serde::Serialize, Debug, PartialEq, Eq)]
pub struct Taking {
    items: i64,
    bytes: i64,
}

#[tauri::command(async)]
pub fn held() -> Result<Vec<Held>, String> {
    let Some(store) = crate::settings::history_if_any()? else {
        return Ok(Vec::new());
    };
    let held = store.held().map_err(|why| why.to_string())?;
    Ok(held
        .into_iter()
        .map(|one| Held {
            kind: one.kind,
            app: one.app,
            items: one.items,
            bytes: one.bytes,
        })
        .collect())
}

#[tauri::command(async)]
pub fn would_take(rules: Vec<KeepRule>) -> Result<Taking, String> {
    let Some(store) = crate::settings::history_if_any()? else {
        return Ok(Taking { items: 0, bytes: 0 });
    };
    let kept = crate::settings::settings()?;
    taking(&store, &kept, rules, crate::runs::now_ms())
}

fn taking(
    store: &cp_store::Store,
    kept: &cp_config::Config,
    rules: Vec<KeepRule>,
    now: i64,
) -> Result<Taking, String> {
    let mut skipped = kept.skipped_kinds.clone();
    let understood = cp_config::rules::tidied(rules, &mut skipped)
        .iter()
        .filter_map(KeepRule::understood)
        .collect();
    let policy = cp_store::Policy {
        bytes_at_most: None,
        ..crate::settings::policy_of(kept, understood)
    };
    let would = store
        .would_sweep(&policy, Vec::new(), now)
        .map_err(|why| why.to_string())?;
    Ok(Taking {
        items: would.items,
        bytes: would.bytes,
    })
}

#[cfg(test)]
#[path = "rules_test.rs"]
mod tests;
