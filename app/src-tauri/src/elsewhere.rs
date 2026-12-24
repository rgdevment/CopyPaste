use std::path::{Path, PathBuf};

use cp_core::elsewhere::Lives as Found;
use tauri::{AppHandle, Emitter, Runtime};

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lives {
    path: String,
    usual: bool,
    unreachable: Option<String>,
}

pub fn away() -> bool {
    matches!(crate::settings::lives(), Some(Found::Unreachable(_)))
}

pub fn found<R: Runtime>(app: &AppHandle<R>) {
    take_up_kept(app);
    let _ = app.emit("found", ());
}

fn take_up_kept<R: Runtime>(app: &AppHandle<R>) {
    if let Ok(kept) = crate::settings::settings() {
        crate::keys::rebind(app, &kept);
        crate::tray::reword(app, crate::tray::language_for(kept.locale.as_deref()));
    }
}

#[tauri::command]
pub fn where_it_lives() -> Result<Lives, String> {
    let usual = crate::settings::usual_folder().ok_or_else(crate::settings::nowhere)?;
    let found = crate::settings::lives().ok_or_else(crate::settings::nowhere)?;
    Ok(described(&usual, &found))
}

fn described(usual: &Path, found: &Found) -> Lives {
    match found {
        Found::Usual(dir) | Found::Chosen(dir) => Lives {
            path: dir.to_string_lossy().into_owned(),
            usual: cp_core::elsewhere::same_folder(dir, usual),
            unreachable: None,
        },
        Found::Unreachable(dir) => Lives {
            path: dir.to_string_lossy().into_owned(),
            usual: false,
            unreachable: Some(dir.to_string_lossy().into_owned()),
        },
    }
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Moved {
    path: String,
    files: i64,
    bytes: u64,
    stayed: i64,
    adopted: bool,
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
        Ok(moved) if moved.adopted => {
            crate::note::note("the data now lives in a folder that already held a history");
        }
        Ok(moved) => crate::note::note(&format!(
            "the data moved: {} files, {} left behind",
            moved.files, moved.stayed
        )),
        Err(why) => crate::note::note(&format!("the data did not move: {why}")),
    }
    said
}

fn moving(app: &tauri::AppHandle, to: Option<String>) -> Result<Moved, String> {
    let usual = crate::settings::usual_folder().ok_or_else(crate::settings::nowhere)?;
    let found = crate::settings::lives().ok_or_else(crate::settings::nowhere)?;
    let to = to.map_or_else(|| usual.clone(), PathBuf::from);
    if !to.is_absolute() {
        return Err("the folder has to be a full path".to_owned());
    }
    if !cp_core::elsewhere::same_folder(&to, &usual) && kept_inside_the_package(&to) {
        return Err(
            "a copy from the Microsoft Store cannot keep its data under AppData: Windows would \
             put it inside the app's own storage and remove it with the app, so choose a \
             folder somewhere else"
                .to_owned(),
        );
    }
    let from = found.reachable();
    if from.is_some_and(|from| cp_core::elsewhere::same_folder(from, &to)) {
        return Err("the data already lives there".to_owned());
    }
    let aside = crate::panel::aside(app);
    let landed = carried(&usual, &crate::settings::pointer_places(), from, &to);
    drop(aside);
    let moved = landed?;
    #[cfg(windows)]
    crate::home::refence();
    take_up_kept(app);
    let _ = app.emit("moved", ());
    Ok(moved)
}

#[cfg(windows)]
fn kept_inside_the_package(to: &Path) -> bool {
    if !matches!(crate::update::route(), crate::update::Route::Store) {
        return false;
    }
    let roots: Vec<PathBuf> = ["LOCALAPPDATA", "APPDATA"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .collect();
    under_any(to, &roots)
}

#[cfg(not(windows))]
fn kept_inside_the_package(_to: &Path) -> bool {
    false
}

#[cfg(any(windows, test))]
fn under_any(to: &Path, roots: &[PathBuf]) -> bool {
    let to = folded(to);
    roots.iter().any(|root| {
        let root = folded(root);
        to == root || to.starts_with(&format!("{root}\\")) || to.starts_with(&format!("{root}/"))
    })
}

#[cfg(any(windows, test))]
fn folded(path: &Path) -> String {
    path.to_string_lossy()
        .trim_end_matches(['\\', '/'])
        .to_lowercase()
}

fn carried(
    usual: &Path,
    also: &[PathBuf],
    from: Option<&Path>,
    to: &Path,
) -> Result<Moved, String> {
    let back = cp_core::elsewhere::same_folder(to, usual);
    let Some(from) = from else {
        return adopted(usual, also, to, back);
    };
    if cp_core::elsewhere::holds_history(to) {
        if back {
            return Err(
                "the usual folder still holds an older history, so the one in use is not \
                 carried over it; move that older history out of the usual folder first"
                    .to_owned(),
            );
        }
        return adopted(usual, also, to, false);
    }
    let existed = to.exists();
    let copied = cp_store::carry::copy_over(from, to, usual).map_err(|why| why.to_string())?;
    if let Err(why) = chosen_with_its_settings(usual, also, from, to) {
        cp_store::carry::undo(to, &copied, existed);
        return Err(format!("the new folder could not be remembered: {why}"));
    }
    Ok(Moved {
        path: to.to_string_lossy().into_owned(),
        files: copied.files,
        bytes: copied.bytes,
        stayed: cp_store::carry::clear_out(from, &copied),
        adopted: false,
    })
}

fn chosen_with_its_settings(
    usual: &Path,
    also: &[PathBuf],
    from: &Path,
    to: &Path,
) -> std::io::Result<()> {
    let kept = || std::fs::read(cp_config::at(from)).ok();
    loop {
        let copied = kept();
        if let Some(copied) = &copied {
            std::fs::write(cp_config::at(to), copied)?;
        }
        // the new drive is written before this, so a slow one never holds back a save
        let _saving = crate::settings::saving();
        if kept() == copied {
            return cp_core::elsewhere::choose(usual, also, to);
        }
    }
}

fn adopted(usual: &Path, also: &[PathBuf], to: &Path, back: bool) -> Result<Moved, String> {
    let holds = cp_core::elsewhere::holds_history(to);
    let welcome = back
        || (holds && cp_store::carry::holds_only_ours(to))
        || (!holds && cp_store::carry::is_free(to, usual));
    if !welcome {
        return Err(cp_store::Error::FolderInUse {
            path: to.to_string_lossy().into_owned(),
        }
        .to_string());
    }
    std::fs::create_dir_all(to).map_err(|why| why.to_string())?;
    cp_core::elsewhere::choose(usual, also, to)
        .map_err(|why| format!("the new folder could not be remembered: {why}"))?;
    Ok(Moved {
        path: to.to_string_lossy().into_owned(),
        files: 0,
        bytes: 0,
        stayed: 0,
        adopted: holds,
    })
}

#[cfg(test)]
#[path = "elsewhere_test.rs"]
mod tests;
