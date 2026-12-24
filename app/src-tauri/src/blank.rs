use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const TRIES: usize = 5;
const WITHIN: Duration = Duration::from_secs(300);
const FIRST_PAUSE: Duration = Duration::from_secs(2);

#[derive(Debug, Default)]
pub struct Falls(Mutex<HashMap<String, Vec<Instant>>>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    LoadAfter(Duration),
    Close,
}

impl Falls {
    pub fn fell(&self, label: &str, now: Instant) -> Next {
        let mut held = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let falls = held.entry(label.to_owned()).or_default();
        falls.retain(|one| now.saturating_duration_since(*one) < WITHIN);
        if falls.len() >= TRIES {
            falls.clear();
            return Next::Close;
        }
        let pause = FIRST_PAUSE * (1 << falls.len());
        falls.push(now);
        Next::LoadAfter(pause)
    }
}

pub fn address(label: &str) -> String {
    let page = match label {
        crate::welcome::LABEL => "#welcome",
        crate::ready::LABEL => "#ready",
        _ => "",
    };
    format!("tauri://localhost/index.html{page}")
}

// the reload Tauri does by itself is lost when WebKit ends a page that had never loaded
#[cfg(target_os = "macos")]
pub fn rescue<R: tauri::Runtime>(webview: &tauri::Webview<R>) {
    use tauri::Manager;
    let label = webview.label().to_owned();
    let next = webview
        .app_handle()
        .state::<Falls>()
        .fell(&label, Instant::now());
    let Next::LoadAfter(pause) = next else {
        crate::note::note(&format!(
            "the {label} window was closed: macOS kept ending its page after {TRIES} tries"
        ));
        if label == crate::welcome::LABEL {
            crate::welcome::put_off(webview.app_handle());
        }
        let _ = webview.window().close();
        return;
    };
    crate::note::note(&format!(
        "macOS ended the page of the {label} window, it loads again in {} s",
        pause.as_secs()
    ));
    let webview = webview.clone();
    std::thread::spawn(move || {
        std::thread::sleep(pause);
        let loaded = address(&label)
            .parse()
            .map_err(|why| format!("{why}"))
            .and_then(|url| webview.navigate(url).map_err(|why| format!("{why}")));
        if let Err(why) = loaded {
            crate::note::note(&format!("the {label} window could not load again: {why}"));
        }
    });
}

#[cfg(test)]
#[path = "blank_test.rs"]
mod tests;
