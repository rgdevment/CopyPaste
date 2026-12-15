use crate::here;
use crate::note::note;
use cp_core::item::Item;
use cp_core::resting::Rest;
use cp_core::shots::{Access, Arrivals};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const RETRY_EVERY: u32 = 10;
const FOLDER_EVERY: u32 = 10;

pub struct Shots {
    rest: Arc<Rest>,
    thread: std::sync::Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl Shots {
    pub fn close(&self) {
        self.rest.close();
        let Ok(mut held) = self.thread.lock() else {
            note("the screenshot watcher could not be reached to stop it");
            return;
        };
        if let Some(thread) = held.take()
            && !cp_core::closing::join_soon(thread)
        {
            note("the screenshot watcher would not stop and was left behind");
        }
    }
}

#[derive(Debug, Default)]
pub struct Recall {
    turn: std::cell::Cell<u32>,
    found: std::cell::RefCell<Option<PathBuf>>,
}

impl Recall {
    pub fn folder(&self, look: impl Fn() -> Option<PathBuf>) -> Option<PathBuf> {
        let turn = self.turn.get();
        self.turn.set(turn.wrapping_add(1));
        if turn.is_multiple_of(FOLDER_EVERY) || self.found.borrow().is_none() {
            self.found.replace(look());
        }
        self.found.borrow().clone()
    }
}

pub struct Sight<'a> {
    pub wanted: &'a dyn Fn() -> bool,
    pub folder: &'a dyn Fn() -> Option<PathBuf>,
    pub marked: &'a dyn Fn(&Path) -> bool,
}

#[derive(Debug, Default)]
pub struct Told {
    access: Option<Access>,
}

impl Told {
    fn heard(&mut self, access: Access) {
        if self.access.replace(access) == Some(access) {
            return;
        }
        match access {
            Access::Granted => note("screenshots are watched in the folder macOS saves them to"),
            Access::Denied => {
                note("macOS does not let CoPanda read the folder screenshots are saved to")
            }
            Access::Missing => note("the folder screenshots are saved to is not there"),
            Access::Unreadable => note("the folder screenshots are saved to could not be read"),
        }
    }

    fn waits(&self) -> bool {
        self.access.is_some_and(|access| access != Access::Granted)
    }

    fn forget(&mut self) {
        if self.access.take().is_some() {
            note("screenshots are no longer watched");
        }
    }
}

pub fn pass(
    arrivals: &mut Arrivals,
    told: &mut Told,
    sight: &Sight<'_>,
    take: &mut dyn FnMut(Item),
) {
    let folder = match (sight.wanted)() {
        true => (sight.folder)(),
        false => None,
    };
    let Some(folder) = folder else {
        arrivals.forget();
        told.forget();
        return;
    };
    let since = std::time::SystemTime::now();
    let listed = cp_core::shots::listed(&folder);
    told.heard(Access::of(&listed));
    let Ok(listed) = listed else {
        arrivals.forget();
        return;
    };
    if arrivals.watching() != Some(folder.as_path()) {
        arrivals.begin(folder, &listed, since);
        return;
    }
    for name in arrivals.pass(&listed) {
        let path = folder.join(&name);
        if !(sight.marked)(&path) {
            arrivals.not_yet(&name);
            continue;
        }
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(why) => {
                if arrivals.not_yet(&name) {
                    note(&format!("a screenshot could not be read: {why}"));
                }
                continue;
            }
        };
        match cp_core::shots::item_of(&name.to_string_lossy(), bytes) {
            Some(item) => {
                arrivals.settled(&name);
                take(item);
            }
            None => {
                if arrivals.not_yet(&name) {
                    note("a screenshot was left out, its image could not be taken");
                }
            }
        }
    }
}

fn wanted() -> bool {
    here::data_dir()
        .and_then(|dir| cp_config::read(&cp_config::at(&dir)).ok())
        .is_some_and(|kept| kept.keeps_screenshots)
}

pub fn start(mut take: impl FnMut(Item) + Send + 'static) -> Option<Shots> {
    let rest = Arc::new(Rest::new());
    let resting = rest.clone();
    let spawned = std::thread::Builder::new()
        .name(crate::note::SCREENSHOTS.to_owned())
        .spawn(move || {
            let mut arrivals = Arrivals::new();
            let mut told = Told::default();
            let recall = Recall::default();
            let folder = || recall.folder(here::screenshots_folder);
            let sight = Sight {
                wanted: &wanted,
                folder: &folder,
                marked: &here::is_screen_capture,
            };
            let mut turn: u32 = 0;
            while resting.rest(cp_core::shots::EVERY) {
                if !told.waits() || turn.is_multiple_of(RETRY_EVERY) {
                    pass(&mut arrivals, &mut told, &sight, &mut take);
                }
                turn = turn.wrapping_add(1);
            }
        });
    match spawned {
        Ok(thread) => Some(Shots {
            rest,
            thread: std::sync::Mutex::new(Some(thread)),
        }),
        Err(why) => {
            note(&format!("nobody watches for screenshots: {why}"));
            None
        }
    }
}

#[cfg(test)]
#[path = "shots_test.rs"]
mod tests;
