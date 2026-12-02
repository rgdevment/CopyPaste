use cp_core::language::Language;
use std::sync::Mutex;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};

pub struct Said<R: Runtime>(Mutex<Vec<MenuItem<R>>>);

#[derive(Default)]
pub struct Shown(Mutex<Option<cp_core::trouble::Trouble>>);

pub fn language_for(locale: Option<&str>) -> Language {
    let asked = locale
        .map(str::to_owned)
        .or_else(sys_locale::get_locale)
        .unwrap_or_default();
    Language::for_locale(&asked)
}

fn worded(language: Language) -> [&'static str; 4] {
    match language {
        Language::TraditionalChinese => ["顯示面板", "設定…", "重新啟動面板", "結束 CoPanda"],
        Language::Chinese => ["显示面板", "设置…", "重启面板", "退出 CoPanda"],
        Language::Spanish => [
            "Mostrar el panel",
            "Ajustes…",
            "Reiniciar el panel",
            "Salir de CoPanda",
        ],
        Language::English => [
            "Show the panel",
            "Settings…",
            "Restart the panel",
            "Quit CoPanda",
        ],
    }
}

#[cfg(target_os = "macos")]
const BAR: &[u8] = include_bytes!("../icons/tray/macos@2x.png");
#[cfg(not(target_os = "macos"))]
const BAR: &[u8] = include_bytes!("../icons/tray/windows-32.png");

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

    let tray = TrayIconBuilder::with_id("copypaste")
        .icon(Image::from_bytes(BAR).ok()?)
        .tooltip("CoPanda")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "panel" => crate::panel::show(app),
            "settings" => surface(app),
            "restart" => revive(app),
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
    let _ = tray.set_icon_as_template(true);
    #[cfg(not(target_os = "macos"))]
    let _ = &tray;

    app.manage(Said(Mutex::new(vec![panel, settings, restart, quit])));
    app.manage(Shown::default());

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
        language.pick("Cerrar ventana", "Close Window", "关闭窗口", "關閉視窗"),
        true,
        Some("CmdOrCtrl+W"),
    )?;
    let quits = MenuItem::with_id(
        app,
        QUITS,
        language.pick("Cerrar", "Close", "关闭", "關閉"),
        true,
        Some("CmdOrCtrl+Q"),
    )?;
    let ours = Submenu::with_items(
        app,
        "CoPanda",
        true,
        &[
            &PredefinedMenuItem::hide(
                app,
                Some(language.pick(
                    "Ocultar CoPanda",
                    "Hide CoPanda",
                    "隐藏 CoPanda",
                    "隱藏 CoPanda",
                )),
            )?,
            &PredefinedMenuItem::minimize(
                app,
                Some(language.pick("Minimizar", "Minimise", "最小化", "最小化")),
            )?,
            &PredefinedMenuItem::separator(app)?,
            &closes,
            &quits,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        language.pick("Editar", "Edit", "编辑", "編輯"),
        true,
        &[
            &PredefinedMenuItem::undo(
                app,
                Some(language.pick("Deshacer", "Undo", "撤销", "撤銷")),
            )?,
            &PredefinedMenuItem::redo(app, Some(language.pick("Rehacer", "Redo", "重做", "重做")))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, Some(language.pick("Cortar", "Cut", "剪切", "剪切")))?,
            &PredefinedMenuItem::copy(app, Some(language.pick("Copiar", "Copy", "复制", "複製")))?,
            &PredefinedMenuItem::paste(app, Some(language.pick("Pegar", "Paste", "粘贴", "貼上")))?,
            &PredefinedMenuItem::select_all(
                app,
                Some(language.pick("Seleccionar todo", "Select All", "全选", "全選")),
            )?,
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
    let said = trouble.map_or_else(
        || "CoPanda".to_owned(),
        |what| format!("CoPanda: {}", what.worded_in(language)),
    );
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
