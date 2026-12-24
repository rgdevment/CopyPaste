mod age;
mod app;
mod aside;
mod balloon;
mod big;
mod bubble;
mod contrast;
mod copies;
mod cut;
mod digits;
mod dragging;
mod dress;
mod dressing;
mod emptying;
mod engine;
mod excuse;
mod face;
mod folder;
mod forming;
mod granting;
mod group;
mod handing;
mod here;
mod ideographs;
mod insisting;
mod kept;
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
mod landing;
mod layout;
mod link;
mod measure;
mod media;
mod model;
mod narrowing;
mod newer;
mod note;
mod opening;
mod orders;
mod paired;
mod papers;
mod pictures;
mod placing;
mod private;
mod quick;
mod rail;
mod reaching;
mod reader;
mod removing;
mod rounds;
mod ruled;
mod say;
mod shape;
mod shots;
mod showing;
mod sizing;
mod spread;
mod tagging;
mod tags;
mod token;
mod view;
mod wave;
mod ways;
mod widening;
mod writer;

slint::include_modules!();

use cp_core::trouble::Trouble;
use i_slint_backend_winit::winit::window::WindowAttributes;
use std::path::PathBuf;

// a bubble born with a title bar on macOS would have it taken off later, when that can end the panel
fn born(attributes: WindowAttributes, quiet: bool) -> WindowAttributes {
    if !quiet {
        return attributes;
    }
    let attributes = attributes.with_active(false);
    if cfg!(target_os = "macos") {
        attributes.with_decorations(false)
    } else {
        attributes
    }
}

fn stand_aside() -> Result<(), slint::PlatformError> {
    let builder = i_slint_backend_winit::Backend::builder()
        .with_renderer_name("skia-software")
        .with_window_attributes_hook(|attributes| born(attributes, balloon::quiet_now()));
    #[cfg(target_os = "macos")]
    let builder = {
        use i_slint_backend_winit::winit::platform::macos::{
            ActivationPolicy, EventLoopBuilderExtMacOS,
        };
        let mut quiet = i_slint_backend_winit::winit::event_loop::EventLoop::with_user_event();
        quiet
            .with_default_menu(false)
            .with_activation_policy(ActivationPolicy::Accessory)
            .with_activate_ignoring_other_apps(false);
        builder
            .with_default_menu_bar(false)
            .with_event_loop_builder(quiet)
    };
    slint::platform::set_platform(Box::new(builder.build()?))
        .map_err(|why| slint::PlatformError::Other(why.to_string()))
}

fn fall(why: &str) {
    note::note(why);
    std::process::abort();
}

fn main() {
    note::catch_panics();
    note::end_on_panic(fall);
    let mut options = match Options::from_args() {
        Ok(options) => options,
        Err(why) => {
            note::trouble(why.trouble, &why.said);
            std::process::exit(why.code);
        }
    };
    note::note("starting over");
    copies::sweep(&copies::root(), std::time::SystemTime::now());
    if std::io::IsTerminal::is_terminal(&std::io::stderr()) {
        eprintln!(
            "anything worth noting is written to {}",
            note::where_to().display()
        );
    }
    if std::env::var_os("SLINT_BACKEND").is_none()
        && let Err(why) = stand_aside()
    {
        note::note(&format!("the panel kept the default window system: {why}"));
    }
    let asked = std::time::Instant::now();
    let store = match insisting::opened(&options.db, insisting::INSISTS_FOR) {
        Ok(opened) => {
            if let Some(kept) = opened.set_aside {
                note::trouble(
                    Trouble::HistoryReplaced,
                    &format!(
                        "the history was damaged and a new one was started; the old file was kept as {}",
                        kept.display()
                    ),
                );
            }
            opened.store
        }
        Err(why) => {
            note::trouble(
                Trouble::HistoryUnopened,
                &format!("the history could not be opened: {why}"),
            );
            std::process::exit(1);
        }
    };
    options.late = asked.elapsed() >= orders::GOES_STALE_AFTER;
    let (panel, app) = match app::App::start(store, options.clone()) {
        Ok(started) => started,
        Err(why) => {
            note::trouble(
                Trouble::Undrawn,
                &format!("the panel could not be drawn: {why}"),
            );
            std::process::exit(1);
        }
    };
    if let Err(why) = app.run(&panel) {
        note::note(&format!("the panel closed with an error: {why}"));
        eprintln!("the panel closed with an error: {why}");
        std::process::exit(1);
    }
    note::note("the event loop is done");
    app.close();
    note::note("the panel closed cleanly");
}

#[derive(Debug, Clone)]
pub struct Options {
    pub db: PathBuf,
    pub measure: bool,
    pub serve: bool,
    pub signals: Option<PathBuf>,
    pub backdrop: String,
    pub late: bool,
}

impl Options {
    fn from_args() -> Result<Self, Unstarted> {
        let mut db = None;
        let mut measure = false;
        let mut serve = false;
        let mut backdrop = "none".to_owned();
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--db" => db = args.next().map(PathBuf::from),
                "--measure" => measure = true,
                "--serve" => serve = true,
                "--backdrop" => backdrop = args.next().unwrap_or_default(),
                other => eprintln!("argument ignored: {other}"),
            }
        }
        let db = match db {
            Some(db) => db,
            None if measure => seeded(),
            None => history_in(here::lives())?,
        };
        Ok(Self {
            db,
            measure,
            serve,
            signals: std::env::var_os("CP_PANEL_SIGNALS").map(PathBuf::from),
            backdrop,
            late: false,
        })
    }
}

fn seeded() -> PathBuf {
    std::env::temp_dir().join("cp-seed").join("history.db")
}

#[derive(Debug, PartialEq, Eq)]
struct Unstarted {
    trouble: Trouble,
    code: i32,
    said: String,
}

fn history_in(found: Option<cp_core::elsewhere::Lives>) -> Result<PathBuf, Unstarted> {
    match found {
        Some(cp_core::elsewhere::Lives::Unreachable(_)) => Err(Unstarted {
            trouble: Trouble::Unreachable,
            code: cp_core::elsewhere::ENDS_WHILE_AWAY,
            said: "the folder the history lives in cannot be reached".to_owned(),
        }),
        Some(cp_core::elsewhere::Lives::Usual(dir) | cp_core::elsewhere::Lives::Chosen(dir)) => {
            Ok(dir.join(cp_core::elsewhere::HISTORY))
        }
        None => Err(Unstarted {
            trouble: Trouble::Unstarted,
            code: 1,
            said: "the folder the history lives in was not found".to_owned(),
        }),
    }
}

#[cfg(test)]
#[path = "heading_test.rs"]
mod heading;

#[cfg(test)]
#[path = "composing_test.rs"]
mod composing;

#[cfg(test)]
#[path = "painted_test.rs"]
mod painted;

#[cfg(test)]
#[path = "odd_test.rs"]
mod odd;

#[cfg(test)]
#[path = "tongues_test.rs"]
mod tongues;

#[cfg(test)]
#[path = "main_test.rs"]
mod tests;

#[cfg(test)]
#[path = "wheel_test.rs"]
mod wheel;
