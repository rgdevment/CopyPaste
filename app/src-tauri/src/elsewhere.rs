use std::path::{Path, PathBuf};

use tauri::Emitter;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lives {
    path: String,
    usual: bool,
    unreachable: Option<String>,
}

#[tauri::command]
pub fn where_it_lives() -> Result<Lives, String> {
    let usual = crate::settings::usual_folder().ok_or_else(crate::settings::nowhere)?;
    let dir = crate::settings::folder().ok_or_else(crate::settings::nowhere)?;
    let unreachable = cp_core::elsewhere::chosen(&usual)
        .filter(|chosen| !chosen.is_dir())
        .map(|chosen| chosen.to_string_lossy().into_owned());
    Ok(Lives {
        path: dir.to_string_lossy().into_owned(),
        usual: cp_core::elsewhere::same_folder(&dir, &usual),
        unreachable,
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Moved {
    path: String,
    files: i64,
    bytes: u64,
    stayed: i64,
}

#[tauri::command(async)]
pub fn move_data(
    app: tauri::AppHandle,
    alone: tauri::State<'_, crate::backup::Crossing>,
    to: Option<String>,
) -> Result<Moved, String> {
    let _busy = alone
        .inner()
        .claim()
        .ok_or_else(|| "the history is already being written to".to_owned())?;
    let said = moving(&app, to);
    match &said {
        Ok(moved) => crate::note::note(&format!(
            "the data moved to {}: {} files, {} left behind",
            moved.path, moved.files, moved.stayed
        )),
        Err(why) => crate::note::note(&format!("the data did not move: {why}")),
    }
    said
}

fn moving(app: &tauri::AppHandle, to: Option<String>) -> Result<Moved, String> {
    let usual = crate::settings::usual_folder().ok_or_else(crate::settings::nowhere)?;
    let from = crate::settings::folder().ok_or_else(crate::settings::nowhere)?;
    let to = to.map_or_else(|| usual.clone(), PathBuf::from);
    if !to.is_absolute() {
        return Err("the folder has to be a full path".to_owned());
    }
    if cp_core::elsewhere::same_folder(&from, &to) {
        return Err("the data already lives there".to_owned());
    }
    crate::panel::quit(app);
    let landed = carried(&usual, &from, &to);
    if let Err(why) = crate::panel::relight(app) {
        crate::note::note(&format!(
            "the panel did not come back after the move: {why}"
        ));
    }
    let moved = landed?;
    let _ = app.emit("moved", ());
    Ok(moved)
}

fn carried(usual: &Path, from: &Path, to: &Path) -> Result<Moved, String> {
    let existed = to.exists();
    let copied = cp_store::carry::copy_over(from, to, usual).map_err(|why| why.to_string())?;
    if let Err(why) = cp_core::elsewhere::choose(usual, to) {
        cp_store::carry::undo(to, &copied, existed);
        return Err(format!("the new folder could not be remembered: {why}"));
    }
    Ok(Moved {
        path: to.to_string_lossy().into_owned(),
        files: copied.files,
        bytes: copied.bytes,
        stayed: cp_store::carry::clear_out(from, &copied),
    })
}

#[cfg(test)]
#[path = "elsewhere_test.rs"]
mod tests;
