use crate::note::note;
use cp_config::Config;
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    #[default]
    Panel,
    Plain,
    Forms,
}

impl Role {
    pub const ALL: [Role; 3] = [Role::Panel, Role::Plain, Role::Forms];

    pub fn of(self, config: &Config) -> &str {
        match self {
            Role::Panel => &config.shortcut,
            Role::Plain => &config.plain_shortcut,
            Role::Forms => &config.forms_shortcut,
        }
    }

    pub fn set(self, config: &mut Config, said: String) {
        match self {
            Role::Panel => config.shortcut = said,
            Role::Plain => config.plain_shortcut = said,
            Role::Forms => config.forms_shortcut = said,
        }
    }

    pub fn masks_the_menu(self) -> bool {
        self == Role::Plain
    }

    fn spare(self) -> &'static [&'static str] {
        match self {
            Role::Panel => SPARE,
            Role::Plain => PLAIN_SPARE,
            Role::Forms => FORMS_SPARE,
        }
    }

    fn answer<R: Runtime>(self, app: &AppHandle<R>) {
        match self {
            Role::Panel => crate::panel::show(app),
            Role::Plain => crate::panel::paste_plain(app),
            Role::Forms => crate::panel::choose(app),
        }
    }

    fn named(self) -> &'static str {
        match self {
            Role::Panel => "the panel",
            Role::Plain => "pasting plain",
            Role::Forms => "pasting as",
        }
    }
}

#[derive(Default)]
pub struct Bound(Mutex<HashMap<Role, String>>);

#[derive(serde::Serialize)]
pub struct Keys {
    wanted: String,
    bound: bool,
    types: Option<String>,
}

pub fn unread() -> Config {
    Config {
        plain_shortcut: String::new(),
        forms_shortcut: String::new(),
        ..Config::default()
    }
}

pub fn out_of_the_box() -> Config {
    chosen_where(|one| typed(one).is_some())
}

fn chosen_where(types: impl Fn(Shortcut) -> bool) -> Config {
    let mut config = Config::default();
    let others =
        [&config.plain_shortcut, &config.forms_shortcut].map(|said| said.parse::<Shortcut>().ok());
    let free = offered(Role::Panel, "", |one| {
        !types(one) && !others.contains(&Some(one))
    });
    if let Some(said) = free.into_iter().next() {
        config.shortcut = said;
    }
    config
}

pub fn raise<R: Runtime>(app: &AppHandle<R>, config: &Config) {
    app.manage(Bound::default());
    rebind(app, config);
}

pub fn rebind<R: Runtime>(app: &AppHandle<R>, config: &Config) {
    for role in Role::ALL {
        let said = role.of(config);
        if said.is_empty() {
            release(app, role);
            continue;
        }
        match bind(app, role, said) {
            Ok(()) => note(&format!(
                "the «{said}» shortcut answers for {}",
                role.named()
            )),
            Err(why) => note(&format!("no shortcut for {}: {why}", role.named())),
        }
    }
}

pub fn release<R: Runtime>(app: &AppHandle<R>, role: Role) {
    if let Some(one) = held(app, role).and_then(|said| said.parse::<Shortcut>().ok())
        && let Err(why) = app.global_shortcut().unregister(one)
    {
        note(&format!(
            "«{one:?}» stayed registered for {}: {why}",
            role.named()
        ));
    }
    remember(app, role, None);
}

pub fn bind<R: Runtime>(app: &AppHandle<R>, role: Role, said: &str) -> Result<(), String> {
    release(app, role);
    if said.is_empty() {
        return Ok(());
    }
    let wanted: Shortcut = said
        .parse()
        .map_err(|_| format!("«{said}» is not a combination the system understands"))?;
    let handle = app.clone();
    app.global_shortcut()
        .on_shortcut(wanted, move |_app, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                if role.masks_the_menu() {
                    unmenued();
                }
                role.answer(&handle);
            }
        })
        .map_err(|why| format!("the system would not give up «{said}»: {why}"))?;
    remember(app, role, Some(said));
    Ok(())
}

fn unmenued() {
    #[cfg(windows)]
    if !cp_win_sys::keystroke::mask_menu() {
        note("the held Alt could not be kept from opening the menu of the app in front");
    }
}

fn held<R: Runtime>(app: &AppHandle<R>, role: Role) -> Option<String> {
    app.try_state::<Bound>().and_then(|state| {
        state
            .0
            .lock()
            .ok()
            .and_then(|held| held.get(&role).cloned())
    })
}

fn remember<R: Runtime>(app: &AppHandle<R>, role: Role, said: Option<&str>) {
    if let Some(state) = app.try_state::<Bound>()
        && let Ok(mut held) = state.0.lock()
    {
        match said {
            Some(said) => held.insert(role, said.to_owned()),
            None => held.remove(&role),
        };
    }
}

#[cfg(target_os = "macos")]
pub const SPARE: &[&str] = &["Ctrl+Alt+V", "Ctrl+Cmd+V", "Ctrl+Shift+V"];
#[cfg(not(target_os = "macos"))]
pub const SPARE: &[&str] = &["Ctrl+Alt+V", "Alt+Shift+V", "Ctrl+Alt+Shift+V"];

#[cfg(target_os = "macos")]
pub const PLAIN_SPARE: &[&str] = &["Ctrl+Shift+V", "Ctrl+Cmd+V", "Ctrl+Alt+B"];
#[cfg(not(target_os = "macos"))]
pub const PLAIN_SPARE: &[&str] = &["Alt+Shift+V", "Ctrl+Alt+Shift+V", "Ctrl+Alt+B"];

#[cfg(target_os = "macos")]
pub const FORMS_SPARE: &[&str] = &["Ctrl+Alt+P", "Ctrl+Cmd+P", "Ctrl+Shift+P"];
#[cfg(not(target_os = "macos"))]
pub const FORMS_SPARE: &[&str] = &["Ctrl+Alt+P", "Alt+Shift+P", "Ctrl+Alt+Shift+P"];

fn grantable<R: Runtime>(app: &AppHandle<R>, one: Shortcut) -> bool {
    let keys = app.global_shortcut();
    if keys.is_registered(one) {
        return false;
    }
    if keys.on_shortcut(one, |_app, _shortcut, _event| {}).is_err() {
        return false;
    }
    if let Err(why) = keys.unregister(one) {
        note(&format!(
            "«{one:?}» stayed registered after the probe: {why}"
        ));
    }
    true
}

fn on_altgr(one: Shortcut) -> Option<(u8, bool)> {
    let shift = one.mods.contains(Modifiers::SHIFT);
    if one.mods - Modifiers::SHIFT != Modifiers::CONTROL | Modifiers::ALT {
        return None;
    }
    let named = one.key.to_string();
    let key = match named.as_str() {
        "Space" => b' ',
        _ => named
            .strip_prefix("Key")
            .or_else(|| named.strip_prefix("Digit"))?
            .bytes()
            .next()?,
    };
    Some((key, shift))
}

fn typed(one: Shortcut) -> Option<String> {
    let (key, shift) = on_altgr(one)?;
    on_a_keyboard(key, shift)
}

#[cfg(windows)]
use cp_win_sys::altgr::typed as on_a_keyboard;

#[cfg(not(windows))]
fn on_a_keyboard(_key: u8, _shift: bool) -> Option<String> {
    None
}

fn offered(role: Role, taken: &str, fits: impl Fn(Shortcut) -> bool) -> Vec<String> {
    let held = taken.parse::<Shortcut>().ok();
    role.spare()
        .iter()
        .filter_map(|said| said.parse::<Shortcut>().ok().map(|one| (said, one)))
        .filter(|(_, one)| held != Some(*one))
        .filter(|(_, one)| fits(*one))
        .map(|(said, _)| (*said).to_owned())
        .collect()
}

#[tauri::command]
pub fn spare(app: tauri::AppHandle, taken: String, role: Option<Role>) -> Vec<String> {
    offered(role.unwrap_or_default(), &taken, |one| {
        typed(one).is_none() && grantable(&app, one)
    })
}

#[tauri::command]
pub fn keys(app: tauri::AppHandle, role: Option<Role>) -> Keys {
    let role = role.unwrap_or_default();
    let config = crate::settings::settings().unwrap_or_else(|_| unread());
    let wanted = role.of(&config).to_owned();
    let bound = held(&app, role).is_some();
    let types = wanted.parse::<Shortcut>().ok().and_then(typed);
    Keys {
        wanted,
        bound,
        types,
    }
}

#[cfg(test)]
#[path = "keys_test.rs"]
mod tests;
