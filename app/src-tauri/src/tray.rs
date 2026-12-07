use cp_core::language::Language;
use cp_core::words::tray as words;
use std::sync::Mutex;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};

pub struct Said<R: Runtime>(Mutex<Vec<MenuItem<R>>>);

#[derive(Default)]
pub struct Shown(Mutex<Option<cp_core::trouble::Trouble>>);

pub struct Private<R: Runtime> {
    menu: Menu<R>,
    item: CheckMenuItem<R>,
    gap: PredefinedMenuItem<R>,
    shown: Mutex<bool>,
}

pub const PRIVATE_AT: usize = 2;

pub fn private_on(config: Option<&cp_config::Config>) -> bool {
    cfg!(target_os = "windows") && config.is_some_and(|one| one.keeps_private_windows)
}

pub fn tip_of(
    trouble: Option<cp_core::trouble::Trouble>,
    private: bool,
    language: Language,
) -> String {
    let mut said = "CoPanda".to_owned();
    if private {
        said.push_str(" · ");
        said.push_str(language.say(words::PRIVATE_TIP));
    }
    if let Some(what) = trouble {
        said.push_str(": ");
        said.push_str(what.worded_in(language));
    }
    said
}

pub fn language_for(locale: Option<&str>) -> Language {
    let asked = locale
        .map(str::to_owned)
        .or_else(sys_locale::get_locale)
        .unwrap_or_default();
    Language::for_locale(&asked)
}

fn worded(language: Language) -> [&'static str; 4] {
    [
        words::SHOW_PANEL,
        words::SETTINGS,
        words::RESTART_PANEL,
        words::QUIT,
    ]
    .map(|one| language.say(one))
}

#[cfg(target_os = "macos")]
const BAR: &[u8] = include_bytes!("../icons/tray/macos@2x.png");

#[cfg(target_os = "macos")]
fn bar() -> Option<Image<'static>> {
    Image::from_bytes(BAR).ok()
}

#[cfg(not(target_os = "macos"))]
const BAR: &[u8] = include_bytes!("../icons/tray/windows-32.png");

#[cfg(not(target_os = "macos"))]
fn bar() -> Option<Image<'static>> {
    let (small, _) = cp_win_sys::badge::sides(cp_win_sys::badge::system_dpi());
    cp_win_sys::badge::pick(crate::looks::BADGE, small)
        .and_then(|(_, png)| Image::from_bytes(png).ok())
        .or_else(|| Image::from_bytes(BAR).ok())
}

fn leave<R: Runtime>(app: &AppHandle<R>) {
    if app
        .try_state::<crate::backup::Crossing>()
        .is_some_and(|crossing| crossing.underway())
    {
        surface(app);
        return;
    }
    app.exit(0);
}

fn revive<R: Runtime>(app: &AppHandle<R>) {
    if app
        .try_state::<crate::backup::Crossing>()
        .is_some_and(|crossing| crossing.underway())
    {
        surface(app);
        return;
    }
    crate::panel::quit(app);
    if let Err(why) = crate::panel::relight(app) {
        crate::note::note(&format!("the panel would not come back: {why}"));
    }
}

pub fn raise<R: Runtime>(app: &AppHandle<R>, language: Language) -> Option<()> {
    #[cfg(target_os = "macos")]
    {
        app.on_menu_event(|app, event| {
            if ![CLOSES, QUITS].contains(&event.id().as_ref()) {
                return;
            }
            for window in app.webview_windows().into_values() {
                if window.is_focused().unwrap_or(false) {
                    let _ = window.close();
                }
            }
        });
    }
    let [shows, asks, again, leaves] = worded(language);
    let panel = MenuItem::with_id(app, "panel", shows, true, None::<&str>).ok()?;
    let settings = MenuItem::with_id(app, "settings", asks, true, None::<&str>).ok()?;
    let restart = MenuItem::with_id(app, "restart", again, true, None::<&str>).ok()?;
    let quit = MenuItem::with_id(app, "quit", leaves, true, None::<&str>).ok()?;
    let menu = Menu::with_items(app, &[&panel, &settings, &restart, &quit]).ok()?;
    let private = CheckMenuItem::with_id(
        app,
        "private",
        language.say(words::PRIVATE_ON),
        true,
        true,
        None::<&str>,
    )
    .ok()?;
    let gap = PredefinedMenuItem::separator(app).ok()?;

    let tray = TrayIconBuilder::with_id("copypaste")
        .icon(bar()?)
        .tooltip("CoPanda")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "panel" => crate::panel::show(app),
            "settings" => surface(app),
            "restart" => revive(app),
            "private" => {
                crate::settings::private_off(app);
                show_private(app);
            }
            "quit" => leave(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::panel::show(tray.app_handle());
            }
        })
        .build(app)
        .ok()?;

    #[cfg(target_os = "macos")]
    let _ = Image::from_bytes(BAR).map(|icon| tray.set_icon_templated(Some(icon)));
    #[cfg(not(target_os = "macos"))]
    let _ = &tray;

    app.manage(Said(Mutex::new(vec![panel, settings, restart, quit])));
    app.manage(Shown::default());
    app.manage(Private {
        menu,
        item: private,
        gap,
        shown: Mutex::new(false),
    });
    show_private(app);

    Some(())
}

#[cfg(target_os = "macos")]
const CLOSES: &str = "close-window";
#[cfg(target_os = "macos")]
const QUITS: &str = "close-window-on-quit";

#[cfg(target_os = "macos")]
pub fn settle_menu<R: Runtime>(app: &AppHandle<R>, language: Language) -> tauri::Result<()> {
    use tauri::menu::{PredefinedMenuItem, Submenu};
    let closes = MenuItem::with_id(
        app,
        CLOSES,
        language.say(words::CLOSE_WINDOW),
        true,
        Some("CmdOrCtrl+W"),
    )?;
    let quits = MenuItem::with_id(
        app,
        QUITS,
        language.say(words::CLOSE),
        true,
        Some("CmdOrCtrl+Q"),
    )?;
    let ours = Submenu::with_items(
        app,
        "CoPanda",
        true,
        &[
            &PredefinedMenuItem::hide(app, Some(language.say(words::HIDE)))?,
            &PredefinedMenuItem::minimize(app, Some(language.say(words::MINIMISE)))?,
            &PredefinedMenuItem::separator(app)?,
            &closes,
            &quits,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        language.say(words::EDIT),
        true,
        &[
            &PredefinedMenuItem::undo(app, Some(language.say(words::UNDO)))?,
            &PredefinedMenuItem::redo(app, Some(language.say(words::REDO)))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, Some(language.say(words::CUT)))?,
            &PredefinedMenuItem::copy(app, Some(language.say(words::COPY)))?,
            &PredefinedMenuItem::paste(app, Some(language.say(words::PASTE)))?,
            &PredefinedMenuItem::select_all(app, Some(language.say(words::SELECT_ALL)))?,
        ],
    )?;
    app.set_menu(Menu::with_items(app, &[&ours, &edit])?)?;

    Ok(())
}

pub fn reword_tip<R: Runtime>(app: &AppHandle<R>, language: Language) {
    let shown = app
        .try_state::<Shown>()
        .and_then(|state| state.0.lock().ok().and_then(|shown| *shown));
    tell_in(app, shown, language);
}

pub fn show_private<R: Runtime>(app: &AppHandle<R>) {
    let kept = crate::settings::settings().ok();
    let on = private_on(kept.as_ref());
    if let Some(state) = app.try_state::<Private<R>>()
        && let Ok(mut shown) = state.shown.lock()
    {
        let placed = match (*shown, on) {
            (true, true) => state.item.set_checked(true),
            (false, false) => Ok(()),
            (false, true) => state
                .menu
                .insert_items(&[&state.gap, &state.item], PRIVATE_AT)
                .and_then(|()| state.item.set_checked(true)),
            (true, false) => state
                .menu
                .remove(&state.item)
                .and_then(|()| state.menu.remove(&state.gap)),
        };
        match placed {
            Ok(()) => *shown = on,
            Err(why) => crate::note::note(&format!(
                "the tray could not say whether private windows are kept: {why}"
            )),
        }
    }
    reword_tip(
        app,
        language_for(kept.and_then(|one| one.locale).as_deref()),
    );
}

pub fn tell<R: Runtime>(app: &AppHandle<R>, trouble: Option<cp_core::trouble::Trouble>) {
    let locale = crate::settings::settings().ok().and_then(|one| one.locale);
    tell_in(app, trouble, language_for(locale.as_deref()));
}

pub fn tell_in<R: Runtime>(
    app: &AppHandle<R>,
    trouble: Option<cp_core::trouble::Trouble>,
    language: Language,
) {
    if let Some(state) = app.try_state::<Shown>()
        && let Ok(mut shown) = state.0.lock()
    {
        *shown = trouble;
    }
    let private = private_on(crate::settings::settings().ok().as_ref());
    let said = tip_of(trouble, private, language);
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(tray) = handle.tray_by_id("copypaste") {
            let _ = tray.set_tooltip(Some(said));
        }
    });
}

pub fn reword<R: Runtime>(app: &AppHandle<R>, language: Language) {
    #[cfg(target_os = "macos")]
    let _ = settle_menu(app, language);
    let Some(items) = app.try_state::<Said<R>>() else {
        return;
    };
    let Ok(items) = items.0.lock() else {
        return;
    };
    for (item, said) in items.iter().zip(worded(language)) {
        let _ = item.set_text(said);
    }
    if let Some(private) = app.try_state::<Private<R>>() {
        let _ = private.item.set_text(language.say(words::PRIVATE_ON));
    }
}

pub fn surface<R: Runtime>(app: &AppHandle<R>) {
    surface_at(app, None);
}

pub fn surface_at<R: Runtime>(app: &AppHandle<R>, rail: Option<&str>) {
    crate::panel::hide(app);
    crate::ready::close(app);
    crate::welcome::unpin(app);
    if let Some(window) = app.get_webview_window("main") {
        if let Some(rail) = rail {
            let _ = app.emit("rail", rail);
        }
        let _ = window.show();
        let _ = window.unminimize();
        ahead(&window);
        return;
    }

    let page = rail.map_or(WebviewUrl::default(), |rail| {
        WebviewUrl::App(format!("index.html#{rail}").into())
    });
    let built = framed(crate::looks::dressed(
        WebviewWindowBuilder::new(app, "main", page)
            .title("CoPanda")
            .inner_size(780.0, 580.0)
            .min_inner_size(620.0, 460.0)
            .center(),
    ))
    .build();
    if let Ok(window) = built {
        crate::looks::badged(&window);
        unzoomed(&window);
        ahead(&window);
    }
}

#[cfg(target_os = "macos")]
fn unzoomed<R: Runtime>(window: &tauri::WebviewWindow<R>) {
    let _ = window.with_webview(|webview| {
        if let Some(ns_window) = std::ptr::NonNull::new(webview.ns_window()) {
            cp_mac_sys::titlebar::without_zoom(ns_window);
        }
    });
}

#[cfg(not(target_os = "macos"))]
fn unzoomed<R: Runtime>(_window: &tauri::WebviewWindow<R>) {}

#[cfg(target_os = "macos")]
fn framed<'a, R: Runtime, M: Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
) -> WebviewWindowBuilder<'a, R, M> {
    builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true)
        .maximizable(false)
        .traffic_light_position(tauri::LogicalPosition::new(14.0, 17.0))
}

#[cfg(not(target_os = "macos"))]
fn framed<'a, R: Runtime, M: Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
) -> WebviewWindowBuilder<'a, R, M> {
    builder.decorations(false)
}

fn ahead<R: Runtime>(window: &tauri::WebviewWindow<R>) {
    let was = window.is_always_on_top().unwrap_or(false);
    let _ = window.set_always_on_top(true);
    let _ = window.set_focus();
    if !was {
        let _ = window.set_always_on_top(false);
    }
}

#[cfg(test)]
#[path = "tray_test.rs"]
mod tests;
