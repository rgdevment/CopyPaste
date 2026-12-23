use crate::Panel;
use crate::app::{dress, forward, handle_of};
use crate::aside::aimed_at;
use crate::here;
use crate::note::note;
use crate::showing::{SLOW, appear, place, ready, vanish, zoom};
use cp_core::emptying::{numbered, without_number};
use slint::ComponentHandle;
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::{Duration, Instant};

const ORDER_UP_TO: u64 = 64;
pub const GOES_STALE_AFTER: Duration = Duration::from_secs(2);
const WAS_QUEUED_WITHIN: Duration = Duration::from_millis(250);

fn stale(order: &str, late: bool, heard: Duration) -> bool {
    late && heard < WAS_QUEUED_WITHIN && matches!(order, "plain" | "forms")
}

pub fn listen(
    ui: slint::Weak<Panel>,
    ahead: Arc<AtomicIsize>,
    backdrop: String,
    late: bool,
    shelf: crate::kept::Shelf,
) {
    std::thread::spawn(move || {
        use std::io::{BufRead, Read};
        let began = Instant::now();
        let host = here::host();
        let input = std::io::stdin();
        let mut reader = std::io::BufReader::new(input.lock());
        let mut said = String::new();
        loop {
            said.clear();
            match (&mut reader).take(ORDER_UP_TO).read_line(&mut said) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
            match said.trim() {
                order if stale(order, late, began.elapsed()) => {
                    note(
                        "a paste asked for before the history opened was left out, its moment had passed",
                    );
                }
                "show" => {
                    let asked = Instant::now();
                    let (in_front, aim) = (here::ahead_now(host), ahead.clone());
                    let kept = shelf.renew();
                    crate::say::adopt(kept.language);
                    let dressed = backdrop.clone();
                    let _ = ui.upgrade_in_event_loop(move |panel| {
                        let before = aim.load(Ordering::Relaxed);
                        let showing = panel.window().is_visible() || here::activated();
                        aim.store(aimed_at(in_front, before, showing), Ordering::Relaxed);
                        ready(&panel);
                        place(&panel);
                        if panel.show().is_err() {
                            return;
                        }
                        zoom(&panel);
                        place(&panel);
                        dress(&panel, &dressed, kept.light(here::system_is_light()));
                        forward(&panel);
                        appear(&panel);
                        panel.invoke_focus_search();
                        let took = asked.elapsed();
                        if took > SLOW {
                            note(&format!("the panel took {took:?} to show"));
                        }
                    });
                    crate::copies::sweep(&crate::copies::root(), std::time::SystemTime::now());
                }
                "plain" | "forms" => {
                    let in_front = here::ahead_now(host);
                    let kept = shelf.renew();
                    crate::say::adopt(kept.language);
                    let (aim, plain) = (ahead.clone(), said.trim() == "plain");
                    let _ = ui.upgrade_in_event_loop(move |panel| {
                        let showing = panel.window().is_visible() || here::activated();
                        let before = aim.load(Ordering::Relaxed);
                        aim.store(aimed_at(in_front, before, showing), Ordering::Relaxed);
                        if showing {
                            vanish(&panel, crate::showing::Gone::ForAnotherPaste);
                        }
                        if plain {
                            panel.invoke_plain_asked();
                        } else {
                            panel.invoke_forms_asked();
                        }
                    });
                }
                order if key_of(order).is_some() => {
                    let key = key_of(order).unwrap_or_default();
                    shelf.renew();
                    let _ = ui.upgrade_in_event_loop(move |panel| panel.invoke_emptied(key.into()));
                }
                "sweep" => {
                    shelf.renew();
                    let _ = ui.upgrade_in_event_loop(|panel| panel.invoke_sweep_asked());
                }
                "tagged" => {
                    shelf.renew();
                    let _ = ui.upgrade_in_event_loop(|panel| {
                        if panel.window().is_visible() {
                            panel.invoke_arrived(false);
                        }
                    });
                }
                "hide" => {
                    ahead.store(0, Ordering::Relaxed);
                    let _ = ui.upgrade_in_event_loop(|panel| {
                        vanish(&panel, crate::showing::Gone::Asked);
                    });
                }
                "quit" => break,
                _ => note("an order arrived that means nothing here"),
            }
        }
        let _ = ui.upgrade_in_event_loop(|panel| {
            panel.invoke_quitting();
            if let Some(handle) = handle_of(panel.window()) {
                here::ground(handle);
            }
            let _ = slint::quit_event_loop();
        });
    });
}

fn key_of(order: &str) -> Option<String> {
    let (order, number) = without_number(order);
    let key = crate::emptying::ordered(order)?;
    Some(number.map_or_else(|| key.to_owned(), |number| numbered(key, number)))
}

pub fn watch_signals(ui: slint::Weak<Panel>, dir: std::path::PathBuf, shelf: crate::kept::Shelf) {
    crate::balloon::tell_its_moves();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(40));
            for (name, show) in [("show", true), ("hide", false)] {
                let flag = dir.join(name);
                if flag.exists() {
                    let _ = std::fs::remove_file(&flag);
                    if show {
                        crate::say::adopt(shelf.renew().language);
                    }
                    let _ = ui.upgrade_in_event_loop(move |ui| {
                        if show {
                            ready(&ui);
                            let _ = ui.show();
                            zoom(&ui);
                            appear(&ui);
                            ui.invoke_focus_search();
                        } else {
                            vanish(&ui, crate::showing::Gone::Asked);
                        }
                    });
                }
            }
            let keys = dir.join("keys");
            if keys.exists() {
                let _ = std::fs::remove_file(&keys);
                crate::balloon::grant_keys();
            }
            for name in ["down", "scroll"] {
                let flag = dir.join(name);
                if flag.exists() {
                    let _ = std::fs::remove_file(&flag);
                    let down = name == "down";
                    let _ = ui.upgrade_in_event_loop(move |ui| nudged(&ui, down));
                }
            }
        }
    });
}

fn nudged(ui: &Panel, down: bool) {
    use slint::platform::{Key, WindowEvent};
    let window = ui.window();
    if down {
        let text: slint::SharedString = Key::DownArrow.into();
        window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        window.dispatch_event(WindowEvent::KeyReleased { text });
    } else {
        let size = window.size().to_logical(window.scale_factor());
        let position = slint::LogicalPosition::new(size.width / 2.0, size.height / 2.0);
        window.dispatch_event(WindowEvent::PointerMoved { position });
        window.dispatch_event(WindowEvent::PointerScrolled {
            position,
            delta_x: 0.0,
            delta_y: -60.0,
        });
    }
}

#[cfg(test)]
#[path = "orders_test.rs"]
mod tests;
