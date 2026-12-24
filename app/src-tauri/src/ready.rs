use std::time::Duration;
use tauri::{
    AppHandle, LogicalPosition, Manager, PhysicalPosition, PhysicalRect, PhysicalSize, Runtime,
    WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

pub const LABEL: &str = "ready";

const WIDE: f64 = 360.0;
const FOURTH_KEY: f64 = 84.0;
const TALL: f64 = 184.0;
const PRIVATE_LINE: f64 = 34.0;
const MARGIN: f64 = 12.0;
const LOOKS_AGAIN: Duration = Duration::from_secs(3);

// the page closes itself first; this is for a page that never ran
pub fn at_most(private: bool) -> Duration {
    Duration::from_secs(if private { 40 } else { 30 })
}

pub fn over(
    pointer: PhysicalPosition<f64>,
    at: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
) -> bool {
    let inside = |here: f64, start: i32, long: u32| {
        here >= f64::from(start) && here < f64::from(start) + f64::from(long)
    };
    inside(pointer.x, at.x, size.width) && inside(pointer.y, at.y, size.height)
}

fn held<R: Runtime>(window: &WebviewWindow<R>) -> bool {
    match (
        window.cursor_position(),
        window.outer_position(),
        window.outer_size(),
    ) {
        (Ok(pointer), Ok(at), Ok(size)) => over(pointer, at, size),
        _ => false,
    }
}

pub fn tall(private: bool) -> f64 {
    if private { TALL + PRIVATE_LINE } else { TALL }
}

pub fn wide(shortcut: &str, glyphs: bool) -> f64 {
    if !glyphs && shortcut.split('+').count() > 3 {
        WIDE + FOURTH_KEY
    } else {
        WIDE
    }
}

pub fn corner(
    area: PhysicalRect<i32, u32>,
    scale: f64,
    top: bool,
    (wide, tall): (f64, f64),
) -> LogicalPosition<f64> {
    let left = f64::from(area.position.x) / scale;
    let up = f64::from(area.position.y) / scale;
    let x = left + f64::from(area.size.width) / scale - wide - MARGIN;
    let y = if top {
        up + MARGIN
    } else {
        up + f64::from(area.size.height) / scale - tall - MARGIN
    };
    LogicalPosition::new(x, y)
}

pub fn open<R: Runtime>(app: &AppHandle<R>) {
    if app.get_webview_window(LABEL).is_some() {
        return;
    }
    let Ok(Some(screen)) = app.primary_monitor() else {
        return;
    };
    let mac = cfg!(target_os = "macos");
    let kept = crate::settings::settings().ok();
    let private = crate::tray::private_on(kept.as_ref());
    let size = (
        wide(kept.as_ref().map_or("", |one| &one.shortcut), mac),
        tall(private),
    );
    let at = corner(*screen.work_area(), screen.scale_factor(), mac, size);
    let built = crate::looks::dressed(WebviewWindowBuilder::new(
        app,
        LABEL,
        WebviewUrl::App("index.html#ready".into()),
    ))
    .title("CoPanda")
    .inner_size(size.0, size.1)
    .position(at.x, at.y)
    .resizable(false)
    .maximizable(false)
    .minimizable(false)
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .focused(false)
    .accept_first_mouse(true)
    .build();
    match built {
        Ok(window) => {
            std::thread::spawn(move || {
                std::thread::sleep(at_most(private));
                while held(&window) {
                    std::thread::sleep(LOOKS_AGAIN);
                }
                let _ = window.close();
            });
        }
        Err(why) => crate::note::note(&format!("the ready card would not open: {why}")),
    }
}

pub fn close<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.close();
    }
}

#[tauri::command(async)]
pub fn glance(since: i64) -> Result<cp_store::Glance, String> {
    let Some(store) = crate::settings::history_if_any()? else {
        return Ok(cp_store::Glance::default());
    };
    store.glance(since).map_err(|why| why.to_string())
}

#[tauri::command]
pub async fn show_panel(app: AppHandle) {
    close(&app);
    crate::panel::show(&app);
}

#[cfg(test)]
#[path = "ready_test.rs"]
mod tests;
