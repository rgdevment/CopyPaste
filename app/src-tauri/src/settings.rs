use crate::keys::Role;
use cp_config::Config;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

#[cfg(test)]
pub use apart::{folder, former_folder, lives, pointer_places, usual_folder};

pub const NOTICES: &str = include_str!("../../../THIRD-PARTY-BUNDLED.md");

pub const LICENCES: &str = include_str!("../../../THIRD-PARTY-LICENSES.md");

static SAVING: Mutex<()> = Mutex::new(());

// taken before asking where the settings live, or a move could change the folder under a save
pub fn saving() -> MutexGuard<'static, ()> {
    SAVING.lock().unwrap_or_else(PoisonError::into_inner)
}

#[tauri::command]
pub fn notices() -> &'static str {
    NOTICES
}

#[tauri::command]
pub fn licences() -> &'static str {
    LICENCES
}

#[cfg(not(test))]
pub fn former_folder() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        cp_win_sys::paths::legacy_dir()
    }
    #[cfg(target_os = "macos")]
    {
        cp_mac_sys::paths::legacy_dir()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        None
    }
}

#[cfg(not(test))]
pub fn folder() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        cp_win_sys::paths::data_dir()
    }
    #[cfg(target_os = "macos")]
    {
        cp_mac_sys::paths::data_dir()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        None
    }
}

#[cfg(not(test))]
pub fn lives() -> Option<cp_core::elsewhere::Lives> {
    #[cfg(windows)]
    {
        cp_win_sys::paths::lives()
    }
    #[cfg(target_os = "macos")]
    {
        cp_mac_sys::paths::lives()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        None
    }
}

#[cfg(not(test))]
pub fn pointer_places() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        cp_win_sys::paths::pointer_places()
    }
    #[cfg(target_os = "macos")]
    {
        cp_mac_sys::paths::pointer_places()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        Vec::new()
    }
}

#[cfg(not(test))]
pub fn usual_folder() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        cp_win_sys::paths::usual_dir()
    }
    #[cfg(target_os = "macos")]
    {
        cp_mac_sys::paths::usual_dir()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        None
    }
}

pub fn policy() -> cp_store::Policy {
    let Some(path) = folder()
        .map(|dir| cp_config::at(&dir))
        .filter(|at| at.exists())
    else {
        return cp_store::Policy::default();
    };
    let Ok(kept) = cp_config::read(&path) else {
        return cp_store::Policy::default();
    };
    policy_of(&kept, kept.keep_rules())
}

pub fn policy_of(kept: &Config, rules: Vec<cp_core::keeping::Rule>) -> cp_store::Policy {
    let booted_at = rules
        .iter()
        .any(|rule| rule.lasts == cp_core::keeping::Lasts::Restart)
        .then(booted_at)
        .flatten();
    cp_store::Policy::keeping(kept.keeps_days, kept.images_quota_mb).ruled_by(rules, booted_at)
}

fn booted_at() -> Option<i64> {
    #[cfg(windows)]
    {
        cp_win_sys::clock::booted_at()
    }
    #[cfg(target_os = "macos")]
    {
        cp_mac_sys::clock::booted_at()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        None
    }
}

pub fn nowhere() -> String {
    "the folder where CoPanda keeps its own was not found".to_owned()
}

pub fn history() -> Result<PathBuf, String> {
    Ok(folder().ok_or_else(nowhere)?.join("history.db"))
}

pub fn open_history() -> Result<cp_store::Store, String> {
    cp_store::Store::open(&history()?).map_err(|why| why.to_string())
}

pub fn history_if_any() -> Result<Option<cp_store::Store>, String> {
    if !history()?.exists() {
        return Ok(None);
    }
    open_history().map(Some)
}

pub fn settle() -> bool {
    use cp_core::elsewhere::Lives;
    match lives() {
        Some(Lives::Usual(dir)) => settled_in(&dir, crate::keys::out_of_the_box),
        Some(Lives::Chosen(dir)) => settled_in(&dir, Config::default),
        Some(Lives::Unreachable(_)) | None => false,
    }
}

fn settled_in(dir: &std::path::Path, out_of_the_box: impl FnOnce() -> Config) -> bool {
    let path = cp_config::at(dir);
    if path.exists() {
        if let Err(why) = cp_config::revise(&path) {
            crate::note::note(&format!("the settings kept their older defaults: {why}"));
        }
        return false;
    }
    let first = if cp_core::elsewhere::holds_history(dir) {
        Config::default()
    } else {
        out_of_the_box()
    };
    match cp_config::write(&path, &first) {
        Ok(()) => true,
        Err(why) => {
            crate::note::note(&format!("the settings could not be started off: {why}"));
            false
        }
    }
}

#[tauri::command]
pub fn settings() -> Result<Config, String> {
    let dir = folder().ok_or_else(nowhere)?;
    read_or_reset(&cp_config::at(&dir)).map_err(|why| why.to_string())
}

fn read_or_reset(path: &std::path::Path) -> Result<Config, cp_config::Error> {
    let at_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64);
    cp_config::read_or_reset(path, at_ms)
}

#[tauri::command]
pub async fn looks() -> cp_config::look::Choices {
    cp_config::look::choices_here()
}

#[tauri::command]
pub fn keep(app: tauri::AppHandle, mut config: Config) -> Result<Config, String> {
    config.update_source = config.update_source.as_deref().and_then(crate::feed::base);
    let was = settings().ok();
    let said = written(&app, config);
    if let Ok(landed) = said.as_ref() {
        if track_moved(was.as_ref(), landed) {
            crate::update::track_moved();
        }
        if keeping_moved(was.as_ref(), landed) {
            crate::panel::sweep(&app);
        }
    }
    crate::looks::wear(&app);
    if said
        .as_ref()
        .is_ok_and(|one| one.updates_itself == Some(true))
    {
        crate::staged::stage_soon(&app);
    }
    if let Ok(now) = settings() {
        let _ = tauri::Emitter::emit(&app, "kept", now);
    }
    crate::tray::show_private(&app);
    said
}

fn track_moved(was: Option<&Config>, now: &Config) -> bool {
    was.is_none_or(|was| was.candidates != now.candidates || was.update_source != now.update_source)
}

fn keeping_moved(was: Option<&Config>, now: &Config) -> bool {
    was.is_none_or(|was| {
        was.rules != now.rules
            || was.keeps_days != now.keeps_days
            || was.images_quota_mb != now.images_quota_mb
            || was.private_span() != now.private_span()
    })
}

#[cfg(windows)]
pub fn private_off<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    let turned = {
        let _saving = saving();
        turned_private_off(folder().as_deref())
    };
    match turned {
        Ok(false) => {}
        Ok(true) => {
            if let Ok(now) = settings() {
                let _ = tauri::Emitter::emit(app, "kept", now);
            }
        }
        Err(why) => crate::note::note(&format!(
            "keeping what is copied in private windows could not be turned off: {why}"
        )),
    }
}

#[cfg(any(windows, test))]
pub fn turned_private_off(dir: Option<&std::path::Path>) -> Result<bool, String> {
    let dir = dir.ok_or_else(nowhere)?;
    let path = cp_config::at(dir);
    let mut config = cp_config::read(&path).map_err(|why| why.to_string())?;
    if !config.keeps_private_windows {
        return Ok(false);
    }
    config.keeps_private_windows = false;
    cp_config::write(&path, &config).map_err(|why| why.to_string())?;
    Ok(true)
}

fn written(app: &tauri::AppHandle, config: Config) -> Result<Config, String> {
    let _saving = saving();
    let dir = folder().ok_or_else(nowhere)?;
    let path = cp_config::at(&dir);
    let was = read_or_reset(&path).ok();
    let config = Config {
        welcomed: was.as_ref().and_then(|one| one.welcomed.clone()),
        ..config
    }
    .private_turned_on(was.as_ref());
    cp_config::write(&path, &config).map_err(|why| why.to_string())?;
    let landed = cp_config::read(&path).map_err(|why| why.to_string())?;
    let moved: Vec<Role> = Role::ALL
        .into_iter()
        .filter(|role| was.as_ref().map(|one| role.of(one)) != Some(role.of(&landed)))
        .collect();
    let Err(why) = rebound(app, &moved, &landed) else {
        return Ok(landed);
    };
    crate::note::note(&format!("the new shortcut could not be taken: {why}"));
    let mut back = landed;
    let before = was.unwrap_or_else(crate::keys::unread);
    for role in &moved {
        role.set(&mut back, role.of(&before).to_owned());
    }
    if let Err(twice) = rebound(app, &moved, &back) {
        crate::note::note(&format!(
            "and the ones before it did not all come back either: {twice}"
        ));
    }
    let _ = cp_config::write(&path, &back);
    Err(why)
}

fn rebound(app: &tauri::AppHandle, moved: &[Role], config: &Config) -> Result<(), String> {
    for role in moved {
        crate::keys::release(app, *role);
    }
    let mut refused = Ok(());
    for role in moved {
        if let Err(why) = crate::keys::bind(app, *role, role.of(config)) {
            refused = refused.and(Err(why));
        }
    }
    refused
}

#[tauri::command(async)]
pub fn storage_used() -> Result<i64, String> {
    let Some(store) = history_if_any()? else {
        return Ok(0);
    };
    Ok(store.usage().map_err(|why| why.to_string())?.bytes)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Former {
    path: String,
    bytes: u64,
    items: i64,
    pictures: i64,
    pictures_gone: i64,
    pinned: i64,
    labelled: i64,
    with_styles: i64,
    beyond_keep: i64,
    came: Option<i64>,
    came_still: i64,
    came_at: Option<i64>,
    unreadable: Option<String>,
}

fn came_over() -> Option<cp_store::legacy::Came> {
    let at = history().ok()?;
    for wait in [0u64, 150, 400] {
        if wait > 0 {
            std::thread::sleep(std::time::Duration::from_millis(wait));
        }
        if let Ok(store) = cp_store::Store::open(&at)
            && let Ok(came) = store.came_from_the_former()
        {
            return Some(came);
        }
    }
    crate::note::note("the history was busy, so whether the 2.x ever crossed is unknown");
    None
}

#[tauri::command(async)]
pub fn former(at: i64) -> Result<Option<Former>, String> {
    let db = former_folder().ok_or_else(nowhere)?.join("clipboard.db");
    let weighed = match std::fs::metadata(&db) {
        Ok(weighed) => weighed,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(why) => return Err(why.to_string()),
    };
    let mut former = Former {
        path: db.to_string_lossy().into_owned(),
        bytes: weighed.len(),
        items: 0,
        pictures: 0,
        pictures_gone: 0,
        pinned: 0,
        labelled: 0,
        with_styles: 0,
        beyond_keep: 0,
        came: None,
        came_still: 0,
        came_at: None,
        unreadable: None,
    };
    if let Some(came) = came_over() {
        former.came = Some(came.count);
        former.came_still = came.still;
        former.came_at = came.when;
    }
    match cp_store::legacy::look(&db, at, &policy()) {
        Ok(looked) => {
            former.items = looked.items;
            former.pictures = looked.pictures;
            former.pictures_gone = looked.pictures_gone;
            former.pinned = looked.pinned;
            former.labelled = looked.labelled;
            former.with_styles = looked.with_styles;
            former.beyond_keep = looked.beyond_keep;
        }
        Err(why) => former.unreadable = Some(why.to_string()),
    }
    Ok(Some(former))
}

#[cfg(test)]
#[path = "settings_apart_test.rs"]
mod apart;

#[cfg(test)]
#[path = "settings_test.rs"]
mod tests;
