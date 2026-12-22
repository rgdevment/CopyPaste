#[derive(serde::Serialize, Debug, PartialEq, Eq)]
pub struct Held {
    kind: Option<String>,
    app: Option<String>,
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
