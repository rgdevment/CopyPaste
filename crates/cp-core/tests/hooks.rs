use std::sync::Mutex;

static HEARD: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn note(what: &str) {
    HEARD
        .lock()
        .expect("nobody poisoned it")
        .push(what.to_owned());
}

fn no_base() -> Option<usize> {
    None
}

#[test]
fn a_panic_and_the_libraries_reach_one_sink_without_what_they_carried() {
    cp_core::note::catch_panics(note, no_base);
    cp_core::note::listen(note);
    let secret = String::from("CANARY-7f3a");
    let fell = std::thread::Builder::new()
        .name("errands".into())
        .spawn(move || {
            let held = secret.as_str();
            panic!("it broke while holding {held}");
        })
        .expect("a thread")
        .join();
    assert!(fell.is_err());
    tracing::warn!(target: "winit::platform_impl::windows", "the cursor could not be made");
    log::warn!(target: "usvg::parser", "Failed to load 'CANARY-SVG'");
    log::error!(target: "tauri::manager", "a window is late");
    log::info!(target: "tauri::manager", "nothing worth a line");
    let heard = HEARD.lock().expect("nobody poisoned it").clone();
    let all = heard.join("\n");
    assert!(!all.contains("CANARY"), "{all}");
    let panics: Vec<&String> = heard
        .iter()
        .filter(|line| line.starts_with(cp_core::note::PANICKED))
        .collect();
    assert_eq!(panics.len(), 1, "{all}");
    assert!(panics[0].contains("'errands'"), "{all}");
    assert!(panics[0].contains("hooks.rs:"), "{all}");
    assert!(panics[0].contains(cp_core::note::WITHHELD), "{all}");
    if cfg!(windows) {
        assert!(panics[0].contains("frames +"), "{all}");
    }
    assert!(
        heard
            .iter()
            .any(|line| line.starts_with(cp_core::note::LIBRARY_WARNED) && line.contains("winit::")),
        "{all}"
    );
    assert!(
        heard
            .iter()
            .any(|line| line.starts_with(cp_core::note::LIBRARY_FAILED)
                && line.contains("tauri::manager")),
        "{all}"
    );
    assert!(!all.contains("nothing worth a line"), "{all}");
    assert!(!all.contains("usvg"), "{all}");
    println!("{all}");
}
