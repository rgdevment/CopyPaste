use super::*;
use crate::Spot;
use crate::narrowing::{Left, Settled, Unwanted};
use crate::spread::Spread;
use std::path::{Path, PathBuf};

impl App {
    pub(super) fn wire_files(&self, panel: &Panel) {
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_spread_check(move || {
            if let Some(ui) = ui.upgrade() {
                follow(&ui, &state);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_spot_marked(move |at| {
            if let Some(ui) = ui.upgrade() {
                mark(&ui, &state, at);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_spot_open(move |at| {
            if let Some(ui) = ui.upgrade() {
                open_one(&ui, &state, at);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_spot_copy(move |at| {
            if let Some(ui) = ui.upgrade() {
                copy_one(&ui, &state, at);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_spot_drop(move |at| {
            if let Some(ui) = ui.upgrade() {
                drop_one(&ui, &state, at);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_spots_settled(move || {
            if let Some(ui) = ui.upgrade() {
                settle(&ui, &state);
            }
        });
    }
}

pub(super) fn picked_now(state: &Rc<RefCell<State>>, id: i64) -> Option<Vec<String>> {
    crate::spread::picked_for(state.borrow().spread.as_ref(), id)
}

pub(super) fn forms_now(state: &Rc<RefCell<State>>, id: i64) -> Vec<FormRow> {
    let picked = picked_now(state, id);
    crate::handing::forms_of_picked(&state.borrow().store, id, picked.as_deref())
}

pub(super) fn follow(ui: &Panel, state: &Rc<RefCell<State>>) {
    let at = ui.get_current();
    let open = ui.get_opened() || ui.get_expanded();
    let wanted = usize::try_from(at)
        .ok()
        .and_then(|at| ui.get_cards().row_data(at))
        .filter(|card| open && !card.files_show.is_empty())
        .map(|card| i64::from(card.id));
    if wanted.is_some() && wanted == Some(i64::from(ui.get_spread())) {
        return;
    }
    match wanted {
        Some(id) => unfold(ui, state, id),
        None => fold(ui, state),
    }
}

pub(super) fn fold(ui: &Panel, state: &Rc<RefCell<State>>) {
    let mut held = state.borrow_mut();
    held.spread = None;
    held.spreading.fetch_add(1, Ordering::SeqCst);
    drop(held);
    if ui.get_spread() != -1 {
        ui.set_spread(-1);
        ui.set_spots(ModelRc::default());
        ui.set_spot_at(0);
    }
}

fn unfold(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) {
    let store = state.borrow().store.clone();
    let paths = match store.item(id) {
        Ok(Some(item)) => here::content_of(&item, None).paths,
        Ok(None) => Vec::new(),
        Err(why) => {
            note(&format!(
                "{id} could not be read to spread its files: {why}"
            ));
            Vec::new()
        }
    };
    let spread = Spread::of(id, paths);
    let spots: Vec<Spot> = spread
        .as_ref()
        .map(|spread| spread.paths.iter().map(|path| spot_of(path)).collect())
        .unwrap_or_default();
    let count = spots.len();
    let turn = {
        let mut held = state.borrow_mut();
        held.spread = spread.clone();
        held.spreading.fetch_add(1, Ordering::SeqCst) + 1
    };
    ui.set_spots(ModelRc::from(Rc::new(slint::VecModel::from(spots))));
    ui.set_spot_at(0);
    ui.set_spread(i32::try_from(id).unwrap_or(-1));
    ui.set_spread_paste(crate::spread::paste_said(crate::say::current(), 0, count).into());
    if let (Some(spread), Some(dir)) = (spread, here::thumbs_dir()) {
        let (spreading, side) = {
            let held = state.borrow();
            (held.spreading.clone(), held.kept.get().thumbs.side())
        };
        draw(ui.as_weak(), (spreading, turn), spread.paths, dir, side);
    }
}

fn spot_of(path: &str) -> Spot {
    Spot {
        name: crate::spread::name_of(path).into(),
        kind: crate::spread::kind_of(path, false).as_str().into(),
        ..Spot::default()
    }
}

fn mark(ui: &Panel, state: &Rc<RefCell<State>>, at: i32) {
    let Ok(index) = usize::try_from(at) else {
        return;
    };
    let mut held = state.borrow_mut();
    let Some(spread) = held.spread.as_mut() else {
        return;
    };
    let Some(marked) = spread.toggle(index) else {
        return;
    };
    let (picked, count) = (spread.marked_count(), spread.paths.len());
    drop(held);
    let spots = ui.get_spots();
    if let Some(mut spot) = spots.row_data(index) {
        spot.marked = marked;
        spots.set_row_data(index, spot);
    }
    ui.set_spot_at(at);
    ui.set_spread_paste(crate::spread::paste_said(crate::say::current(), picked, count).into());
}

fn path_at(state: &Rc<RefCell<State>>, at: i32) -> Option<(i64, String)> {
    let held = state.borrow();
    let spread = held.spread.as_ref()?;
    let path = spread.paths.get(usize::try_from(at).ok()?)?;
    Some((spread.id, path.clone()))
}

fn open_one(ui: &Panel, state: &Rc<RefCell<State>>, at: i32) {
    let Some((id, path)) = path_at(state, at) else {
        return;
    };
    match crate::reaching::opened(PathBuf::from(&path), true) {
        Reached::Opened | Reached::Working => {
            ui.set_sheet_open(false);
            step_aside(ui, state, Leaving::Away);
        }
        Reached::Missing | Reached::Refused | Reached::NoLink => {
            note(&format!("one of the files of {id} could not be opened"));
            complain(ui, crate::excuse::cannot_open());
        }
    }
}

fn copy_one(ui: &Panel, state: &Rc<RefCell<State>>, at: i32) {
    let Some((id, path)) = path_at(state, at) else {
        return;
    };
    let (store, engine) = {
        let held = state.borrow();
        (held.store.clone(), held.engine.clone())
    };
    let one = [path];
    if crate::handing::hand_over_picked(
        &store,
        engine.as_deref(),
        id,
        Towards::Elsewhere,
        Some(&one),
    ) {
        complain(ui, crate::say::say(panel::COPIED));
    } else {
        complain(ui, busy());
    }
}

fn drop_one(ui: &Panel, state: &Rc<RefCell<State>>, at: i32) {
    let Some((id, path)) = path_at(state, at) else {
        return;
    };
    let unwanted = Unwanted { id, path };
    if state.borrow().narrowing.waits_for(&unwanted) {
        return;
    }
    let asked = state.borrow_mut().narrowing.ask(unwanted);
    if asked {
        unmark(ui, state);
    } else {
        complain(ui, crate::say::say(panel::SPOT_DROP_FAILED));
    }
}

fn unmark(ui: &Panel, state: &Rc<RefCell<State>>) {
    let marked = {
        let held = state.borrow();
        held.spread.as_ref().map(Spread::places_marked)
    };
    let chosen = ui.get_spot_at();
    for at in marked.unwrap_or_default() {
        mark(ui, state, at);
    }
    ui.set_spot_at(chosen);
}

pub(super) fn settle(ui: &Panel, state: &Rc<RefCell<State>>) {
    follow(ui, state);
    loop {
        let next = state.borrow_mut().narrowing.next_settled();
        let Some((Unwanted { id, .. }, settled)) = next else {
            return;
        };
        let spread_here = i64::from(ui.get_spread()) == id;
        match settled {
            Settled::Left(left) => regrouped(ui, state, id, left, spread_here),
            Settled::Gone if !spread_here => {}
            Settled::Gone | Settled::Failed => {
                complain(ui, crate::say::say(panel::SPOT_DROP_FAILED));
            }
        }
    }
}

fn regrouped(ui: &Panel, state: &Rc<RefCell<State>>, id: i64, left: Left, spread_here: bool) {
    let still_a_group = left.files > 1;
    let (rows, engine) = {
        let held = state.borrow();
        (held.rows.clone(), held.engine.clone())
    };
    if left.first_gone
        && let Some(engine) = engine
    {
        engine.wake();
    }
    if spread_here && !still_a_group {
        ui.set_opened(false);
        ui.set_expanded(false);
        if let Some(rows) = &rows {
            rows.open_at(None);
        }
    }
    if let Some(rows) = rows {
        rows.regrouped(id, left.files, left.preview);
    }
    if spread_here {
        spread_again(ui, state);
    }
    forms::renew(ui, state, id);
}

fn spread_again(ui: &Panel, state: &Rc<RefCell<State>>) {
    let was = state.borrow().spread.clone();
    let chosen = usize::try_from(ui.get_spot_at()).unwrap_or(0);
    ui.set_spread(-1);
    follow(ui, state);
    let now = state.borrow().spread.clone();
    let (Some(was), Some(now)) = (was, now) else {
        return;
    };
    for at in now.places_marked_in(&was) {
        mark(ui, state, at);
    }
    ui.set_spot_at(now.place_from(&was, chosen));
}

fn draw(
    ui: slint::Weak<Panel>,
    (spreading, turn): (Arc<AtomicU64>, u64),
    paths: Vec<String>,
    dir: PathBuf,
    side: u32,
) {
    let spawned = std::thread::Builder::new()
        .name("spots".into())
        .spawn(move || {
            for (at, path) in paths.into_iter().enumerate() {
                if spreading.load(Ordering::SeqCst) != turn {
                    return;
                }
                let drawn = drawn_for(Path::new(&path), &dir, side);
                let still = spreading.clone();
                let posted = ui.upgrade_in_event_loop(move |ui| {
                    if still.load(Ordering::SeqCst) == turn {
                        shown(&ui, at, drawn);
                    }
                });
                if posted.is_err() {
                    return;
                }
            }
        });
    if let Err(why) = spawned {
        note(&format!("the files of a group go without pictures: {why}"));
    }
}

struct Drawn {
    folder: bool,
    thumb: Option<crate::pictures::Pixels>,
}

fn drawn_for(path: &Path, dir: &Path, side: u32) -> Drawn {
    let Ok(meta) = std::fs::metadata(path) else {
        return Drawn {
            folder: false,
            thumb: None,
        };
    };
    if meta.is_dir() {
        return Drawn {
            folder: true,
            thumb: None,
        };
    }
    Drawn {
        folder: false,
        thumb: thumb_for(path, &meta, dir, side)
            .and_then(|landed| crate::pictures::read(&landed.to_string_lossy())),
    }
}

fn thumb_for(path: &Path, meta: &std::fs::Metadata, dir: &Path, side: u32) -> Option<PathBuf> {
    let said = path.to_string_lossy();
    let modified = meta
        .modified()
        .ok()
        .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_secs());
    let landed = dir.join(crate::spread::thumb_name(&said, meta.len(), modified, side));
    if landed.is_file() {
        return Some(landed);
    }
    let png = picture_of(path, meta.len(), side)?;
    std::fs::create_dir_all(dir).ok()?;
    std::fs::write(&landed, png).ok()?;
    let _ = cp_store::restrict(&landed, 0o600);
    Some(landed)
}

fn picture_of(path: &Path, length: u64, side: u32) -> Option<Vec<u8>> {
    if here::THUMBNAILS_FILES
        && let Some(png) = here::thumb_of_file(path, i32::try_from(side).unwrap_or(i32::MAX))
    {
        return Some(png);
    }
    let kind = crate::spread::kind_of(&path.to_string_lossy(), false);
    if !crate::spread::decodable(kind) || length > crate::spread::BIGGEST_DECODED {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    cp_core::thumbnail::of_image(&bytes, side)
}

fn shown(ui: &Panel, at: usize, drawn: Drawn) {
    let spots = ui.get_spots();
    let Some(mut spot) = spots.row_data(at) else {
        return;
    };
    if drawn.folder {
        spot.kind = cp_core::kind::Kind::Folder.as_str().into();
    }
    if let Some(pixels) = drawn.thumb {
        spot.thumb = slint::Image::from_rgba8(pixels);
        spot.has_thumb = true;
    }
    spots.set_row_data(at, spot);
}

#[cfg(test)]
#[path = "app_files_test.rs"]
mod tests;

#[cfg(test)]
#[path = "app_files_keys_test.rs"]
mod keys_tests;

#[cfg(test)]
#[path = "app_files_held_test.rs"]
mod held_tests;
