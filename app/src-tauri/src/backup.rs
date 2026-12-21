use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::Emitter;

#[derive(Default)]
pub struct Crossing(AtomicBool);

pub struct Alone<'a>(&'a AtomicBool);

impl Crossing {
    pub fn claim(&self) -> Option<Alone<'_>> {
        self.0
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
            .then(|| Alone(&self.0))
    }

    pub fn underway(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

impl Drop for Alone<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[derive(serde::Serialize)]
pub struct Saved {
    path: String,
    items: i64,
    missing: i64,
    bytes: u64,
}

#[derive(serde::Serialize)]
pub struct Brought {
    added: i64,
    already: i64,
    refused: i64,
    #[serde(rename = "fromElsewhere")]
    from_elsewhere: bool,
}

fn told(why: &cp_store::Error) -> String {
    match why {
        cp_store::Error::Sealed => "sealed".to_owned(),
        cp_store::Error::WrongPassword => "wrong-password".to_owned(),
        cp_store::Error::Damaged => "damaged".to_owned(),
        cp_store::Error::ShortPassword { .. } => "short-password".to_owned(),
        cp_store::Error::TooMuchWork { .. } => "too-much-work".to_owned(),
        other => other.to_string(),
    }
}

pub fn sweep_unfinished() {
    let Some(dir) = crate::settings::folder() else {
        return;
    };
    std::thread::spawn(move || {
        let gone = cp_store::backup::sweep_unfinished(&dir);
        if gone > 0 {
            crate::note::note(&format!(
                "{gone} backups or restores that never finished were cleared away"
            ));
        }
    });
}

#[tauri::command(async)]
pub fn save_backup(path: String, at: i64, password: Option<String>) -> Result<Saved, String> {
    let password = password.map(cp_store::backup::password);
    let store = crate::settings::open_history()?;
    let to = PathBuf::from(&path);
    let made = match &password {
        Some(password) => cp_store::backup::write_sealed(&store, &to, at, password),
        None => cp_store::backup::write(&store, &to, at),
    }
    .map_err(|why| told(&why))?;
    crate::note::note(&format!(
        "a copy was written: {} items{}",
        made.items,
        if password.is_some() {
            ", locked with a password"
        } else {
            ""
        }
    ));
    crate::runs::backed_up(at);
    Ok(Saved {
        path,
        items: made.items,
        missing: made.missing,
        bytes: made.bytes,
    })
}

#[tauri::command(async)]
pub fn peek_backup(path: String) -> Result<Saved, String> {
    let taken = cp_store::backup::read(&PathBuf::from(&path)).map_err(|why| why.to_string())?;
    Ok(Saved {
        path,
        items: taken.items,
        missing: 0,
        bytes: taken.bytes,
    })
}

#[tauri::command(async)]
pub fn backup_sealed(path: String) -> Result<bool, String> {
    cp_store::backup::is_sealed(&PathBuf::from(&path)).map_err(|why| told(&why))
}

#[tauri::command(async)]
pub fn load_backup(
    app: tauri::AppHandle,
    alone: tauri::State<'_, Crossing>,
    path: String,
    at: i64,
    password: Option<String>,
) -> Result<Brought, String> {
    let password = password.map(cp_store::backup::password);
    let _busy = alone
        .inner()
        .claim()
        .ok_or_else(|| "the history is already being written to".to_owned())?;
    let from = PathBuf::from(&path);
    if cp_store::backup::is_sealed(&from).map_err(|why| told(&why))? {
        if password.is_none() {
            return Err(told(&cp_store::Error::Sealed));
        }
    } else {
        cp_store::backup::read(&from).map_err(|why| told(&why))?;
    }
    crate::panel::quit(&app);
    let landed = bring(&from, password.as_ref(), at);
    if let Err(why) = crate::panel::relight(&app) {
        crate::note::note(&format!(
            "the panel did not come back after the copy: {why}"
        ));
    }
    let brought = landed?;
    crate::note::note(&format!(
        "{} items came from a copy and {} were already here",
        brought.added, brought.already
    ));
    Ok(Brought {
        added: brought.added,
        already: brought.already,
        refused: brought.refused,
        from_elsewhere: brought.from_elsewhere,
    })
}

fn bring(
    from: &std::path::Path,
    password: Option<&cp_store::backup::SecretString>,
    at: i64,
) -> Result<cp_store::Brought, String> {
    let store = crate::settings::open_history()?;
    cp_store::backup::bring_with(from, password, &store, at, &|what| {
        crate::note::note(what);
    })
    .map_err(|why| told(&why))
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Crossed {
    added: i64,
    already: i64,
    refused: i64,
    without_their_picture: i64,
    swept: i64,
    crowded: i64,
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Underway {
    done: i64,
    total: i64,
}

#[tauri::command(async)]
pub fn bring_former(
    app: tauri::AppHandle,
    alone: tauri::State<'_, Crossing>,
    at: i64,
) -> Result<Crossed, String> {
    let _busy = alone
        .inner()
        .claim()
        .ok_or_else(|| "the CopyPaste 2 history is already being brought over".to_owned())?;
    let former = crate::settings::former_folder()
        .ok_or_else(crate::settings::nowhere)?
        .join("clipboard.db");
    if !former.exists() {
        return Err("there is no CopyPaste 2 history here".to_owned());
    }
    crate::panel::quit(&app);
    let landed = crossed(&app, &former, at);
    if let Err(why) = crate::panel::relight(&app) {
        crate::note::note(&format!("the panel did not come back: {why}"));
    }
    let _ = app.emit("crossed", ());
    let (brought, swept) = landed?;
    crate::note::note(&format!(
        "from CopyPaste 2: {} brought in, {} were already here, {} went by the kept time and {} for room",
        brought.added, brought.already, swept.expired, swept.over_bytes
    ));
    Ok(Crossed {
        added: brought.added,
        already: brought.already,
        refused: brought.refused,
        without_their_picture: brought.without_their_picture,
        swept: swept.expired as i64,
        crowded: swept.over_bytes as i64,
    })
}

fn crossed(
    app: &tauri::AppHandle,
    from: &std::path::Path,
    at: i64,
) -> Result<(cp_store::legacy::Brought, cp_store::Swept), String> {
    let store = crate::settings::open_history()?;
    let lifted = lift_the_limit(app)?;
    let policy = crate::settings::policy();
    let swept = |why: &str| match store.sweep(&policy, at) {
        Ok(swept) => swept,
        Err(trouble) => {
            crate::note::note(&format!(
                "what is kept could not be applied {why}: {trouble}"
            ));
            cp_store::Swept::default()
        }
    };
    swept("before");
    let had = store.count().ok();
    let telling = app.clone();
    let brought = cp_store::legacy::bring_telling(from, &store, at, &move |done, total| {
        let _ = telling.emit("crossing", Underway { done, total });
    })
    .map_err(|why| {
        if lifted && had.is_some() && store.count().ok() == had {
            put_the_limit_back(app);
        }
        why.to_string()
    })?;
    Ok((brought, swept("after")))
}

fn lift_the_limit(app: &tauri::AppHandle) -> Result<bool, String> {
    let dir = crate::settings::folder().ok_or_else(crate::settings::nowhere)?;
    match cp_config::lift_for_the_former(&cp_config::at(&dir)) {
        Ok(Some(lifted)) => {
            crate::note::note("the CopyPaste 2 history comes over with no limit on its size");
            let _ = app.emit("kept", lifted);
            Ok(true)
        }
        Ok(None) => Ok(false),
        Err(why) => {
            let said = format!("the size limit could not be lifted, so nothing was brought: {why}");
            crate::note::note(&said);
            Err(said)
        }
    }
}

fn put_the_limit_back(app: &tauri::AppHandle) {
    let Some(dir) = crate::settings::folder() else {
        return;
    };
    match cp_config::put_back_after_the_former(&cp_config::at(&dir)) {
        Ok(Some(limited)) => {
            crate::note::note("nothing came over, so the size limit is back as it was");
            let _ = app.emit("kept", limited);
        }
        Ok(None) => {}
        Err(why) => crate::note::note(&format!("the size limit could not be put back: {why}")),
    }
}

#[derive(serde::Serialize)]
pub struct Swept {
    files: i64,
    bytes: u64,
}

#[tauri::command(async)]
pub fn drop_former() -> Result<Swept, String> {
    let dir = crate::settings::former_folder().ok_or_else(crate::settings::nowhere)?;
    let swept = cp_store::legacy::drop_former(&dir).map_err(|why| why.to_string())?;
    crate::note::note(&format!(
        "CopyPaste 2 is gone from this machine: {} files",
        swept.files
    ));
    Ok(Swept {
        files: swept.files,
        bytes: swept.bytes,
    })
}

#[cfg(test)]
#[path = "backup_test.rs"]
mod tests;
