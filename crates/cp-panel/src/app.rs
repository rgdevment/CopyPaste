use crate::aside::Leaving;
use crate::emptying::span_of;
use crate::handing::{forms_of, hand_over, paste_as};
use crate::here;
use crate::landing::Towards;
use crate::model::{Metrics, Rows};
use crate::note::note;
use crate::opening::Reached;
use crate::reaching::reach_for;
use crate::showing::{NEXT_FRAME, appear, leave_when_left, linger, stop_lingering, vanish};
use crate::view::{chips_of, compact, count_text, empty_of, harvest, kind_hint, label_of, sweeten};
use crate::{Chip, FormRow, Options, Panel};
use cp_core::kind::Kind;
use cp_core::words::panel;
use cp_store::{Clock, Filter, Store};
use slint::{ComponentHandle, Model, ModelRc};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

const CHIP_STEP: f32 = 78.0;
const KEPT_IN_VIEW: usize = 2;
const SETTLES: Duration = Duration::from_millis(70);
const RESTS: Duration = Duration::from_millis(110);
const SETTLES_SHEET: Duration = Duration::from_millis(260);

#[derive(Clone)]
pub struct App {
    ui: slint::Weak<Panel>,
    state: Rc<RefCell<State>>,
}

struct State {
    store: Rc<Store>,
    engine: Option<Rc<crate::engine::Engine>>,
    dressing: Option<Rc<crate::dressing::Dressing<crate::handing::Shelves>>>,
    ahead: Arc<AtomicIsize>,
    query: String,
    tags: Vec<String>,
    pinned: bool,
    keeping: bool,
    ways: std::collections::HashMap<&'static str, String>,
    rows: Option<Rc<Rows>>,
    left: Option<i64>,
    options: Options,
    metrics: Metrics,
    asking: Asking,
    typing: slint::Timer,
    leaving: Rc<slint::Timer>,
    lingering: slint::Timer,
    pointing: slint::Timer,
    arming: slint::Timer,
    balloon: Rc<crate::balloon::Balloon>,
    last_refresh: Duration,
    kept: crate::kept::Shelf,
    generation: Arc<AtomicU64>,
    counter: mpsc::Sender<Request>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Asking {
    Forms(i64),
    Kinds,
    Ways,
    Emptying,
}

struct Request {
    generation: u64,
    base: Filter,
    full: Filter,
    keys: Vec<String>,
}

impl App {
    pub fn start(store: Store, options: Options) -> Result<(Panel, Self), slint::PlatformError> {
        let panel = Panel::new()?;
        let fonts = cp_config::look::choices_here();
        let kept = crate::kept::read(&fonts);
        crate::say::adopt(kept.language);
        crate::ideographs::steer(kept.language);
        crate::view::dress_words(&panel);
        let theme = panel.global::<crate::Theme>();
        let metrics = Metrics {
            head: theme.get_row_head(),
            tall: theme.get_row_thumb(),
            body_json: theme.get_body_json(),
            body_link: theme.get_body_link(),
            body_folder: theme.get_body_folder(),
            body_papers: theme.get_body_papers(),
            body_media: theme.get_body_media(),
            plain: theme.get_row_plain(),
            mixed: theme.get_row_mixed(),
            json: theme.get_row_json(),
            found: theme.get_row_found(),
            frame: theme.get_row_frame(),
            line: theme.get_line(),
            shut_lines: kept.look.density.shut_lines(),
            listed: kept.look.density.lists(),
            listed_row: theme.get_row_listed(),
        };
        let generation = Arc::new(AtomicU64::new(0));
        let counter = spawn_counter(options.db.clone(), panel.as_weak(), generation.clone());
        let state = Rc::new(RefCell::new(State {
            store: Rc::new(store),
            engine: None,
            dressing: None,
            ahead: Arc::new(AtomicIsize::new(0)),
            query: String::new(),
            tags: Vec::new(),
            pinned: false,
            keeping: false,
            ways: std::collections::HashMap::new(),
            rows: None,
            left: None,
            options,
            metrics,
            asking: Asking::Kinds,
            typing: slint::Timer::default(),
            leaving: Rc::new(slint::Timer::default()),
            lingering: slint::Timer::default(),
            pointing: slint::Timer::default(),
            arming: slint::Timer::default(),
            balloon: Rc::new(crate::balloon::Balloon::default()),
            last_refresh: Duration::ZERO,
            kept: crate::kept::Shelf::new(kept.clone(), fonts),
            generation,
            counter,
        }));
        let app = Self {
            ui: panel.as_weak(),
            state,
        };
        app.wire(&panel);
        app.wire_quick(&panel);
        panel.set_one_click(kept.one_click);
        dress_theme(panel.global::<crate::Theme>(), kept);
        refresh(&panel, &app.state);
        Ok((panel, app))
    }

    pub fn close(&self) {
        let dressing = self.state.borrow().dressing.clone();
        if let Some(dressing) = dressing {
            dressing.put_back();
        }
        let engine = self.state.borrow().engine.clone();
        if let Some(engine) = engine {
            engine.close();
        }
    }

    pub fn run(&self, panel: &Panel) -> Result<(), slint::PlatformError> {
        let serving = self.state.borrow().options.serve;
        let _awake = serving.then(here::keep_awake);
        if !serving {
            panel.show()?;
            crate::showing::zoom(panel);
            self.dress(panel);
            appear(panel);
            panel.invoke_focus_search();
        }
        if !self.state.borrow().options.measure {
            self.keep_watch(panel.as_weak());
        }
        if let Some(dir) = self.state.borrow().options.signals.clone() {
            crate::orders::watch_signals(panel.as_weak(), dir, self.state.borrow().kept.clone());
        }
        if serving {
            let state = self.state.borrow();
            let shelf = state.kept.clone();
            leave_when_left(panel, move || shelf.get().hides);
            crate::orders::listen(
                panel.as_weak(),
                state.ahead.clone(),
                state.options.backdrop.clone(),
                state.kept.clone(),
            );
        }
        if self.state.borrow().options.measure {
            crate::measure::run(self);
        }
        slint::run_event_loop_until_quit()
    }

    fn keep_watch(&self, ui: slint::Weak<Panel>) {
        let db = self.state.borrow().options.db.clone();
        let drawn = ui.clone();
        let latest: crate::dressing::Latest = Arc::new(std::sync::Mutex::new(None));
        let noted = latest.clone();
        let arrived = move |_, copied| {
            if let Ok(mut held) = noted.lock() {
                *held = copied;
            }
            let _ = ui.upgrade_in_event_loop(|panel| {
                if panel.window().is_visible() && !panel.get_sheet_open() {
                    panel.invoke_arrived();
                }
                panel.invoke_copied();
            });
        };
        let changed = move |id| {
            let _ = drawn.upgrade_in_event_loop(move |panel| {
                crate::model::renew_in(&panel.get_cards(), id);
            });
        };
        match crate::engine::Engine::start(&db, arrived, changed) {
            Ok(engine) => {
                let engine = Rc::new(engine);
                self.dress_terminals(&engine, latest);
                self.state.borrow_mut().engine = Some(engine);
            }
            Err(why) => crate::note::trouble(
                cp_core::trouble::Trouble::Unwatched,
                &format!("nothing watches the clipboard: {why}"),
            ),
        }
    }

    fn dress_terminals(&self, engine: &Rc<crate::engine::Engine>, latest: crate::dressing::Latest) {
        if !cfg!(target_os = "windows") {
            return;
        }
        let store = self.state.borrow().store.clone();
        let shelves = crate::handing::Shelves {
            store,
            engine: engine.clone(),
        };
        let dressing = crate::dressing::Dressing::start(shelves, latest);
        if !dressing.listening() {
            note("nobody hears which window comes forward, so terminals get no image paths");
        }
        if let Some(panel) = self.ui.upgrade() {
            let heard = dressing.clone();
            panel.on_copied(move || heard.arrived());
        }
        self.state.borrow_mut().dressing = Some(dressing);
    }

    pub fn ui(&self) -> slint::Weak<Panel> {
        self.ui.clone()
    }

    pub fn last_refresh(&self) -> Duration {
        self.state.borrow().last_refresh
    }

    pub fn search(&self, query: &str) {
        self.state.borrow_mut().query = query.to_owned();
        self.refresh();
    }

    pub fn choose_chip(&self, key: &str) {
        pick_tag(&self.state, key, false);
        self.refresh();
    }

    fn wire_chrome(&self, panel: &Panel) {
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_sheet_chosen(move |key| {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            ui.set_sheet_open(false);
            let asking = state.borrow().asking;
            match asking {
                Asking::Forms(id) => {
                    let (store, engine, towards) = aimed(&state);
                    match paste_as(&store, engine.as_deref(), id, key.as_str(), towards) {
                        Ok(()) => deliver(&ui, &state, Going::AtOnce),
                        Err(refused) => complain(&ui, refused.said()),
                    }
                }
                Asking::Kinds => {
                    pick_tag(&state, key.as_str(), false);
                    blink(&ui);
                    refresh(&ui, &state);
                }
                Asking::Ways => {
                    {
                        let mut state = state.borrow_mut();
                        let layout = crate::layout::layout_for(&filter_of(&state).kinds);
                        crate::ways::remember(&mut state.ways, layout, key.as_str());
                    }
                    refresh(&ui, &state);
                }
                Asking::Emptying => {
                    if let Some(span) = span_of(key.as_str(), now_ms()) {
                        empty_asked(&ui, &state, span);
                    }
                }
            }
        });
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_ask_empty(move || {
            if let Some(ui) = ui.upgrade() {
                ask_to_empty(&ui, &state);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_keep_toggled(move || {
            let now = !state.borrow().keeping;
            state.borrow_mut().keeping = now;
            if let Some(ui) = ui.upgrade() {
                ui.set_keeping(now);
            }
        });
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_ask_settings(move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            ui.set_sheet_open(false);
            step_aside(&ui, &state, Leaving::Away);
            crate::note::tell("settings");
        });
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_update_taken(move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            ui.set_sheet_open(false);
            step_aside(&ui, &state, Leaving::Away);
            crate::note::tell("update");
        });
        let ui = self.ui.clone();
        panel.on_update_put_away(move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            if let Some(dir) = here::data_dir()
                && let Some(version) = crate::newer::waiting_in(&dir, env!("CARGO_PKG_VERSION"))
                && let Err(why) = crate::newer::put_away_in(&dir, &version)
            {
                note(&format!("the update could not be put away: {why}"));
            }
            ui.set_update_line(Default::default());
        });
        let ui = self.ui.clone();
        panel.on_private_off(move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            crate::note::tell("private-off");
            ui.set_private_line(Default::default());
        });
        let ui = self.ui.clone();
        panel.on_nudge(move |dx, dy| {
            if let Some(ui) = ui.upgrade() {
                crate::showing::nudge(&ui, dx, dy);
            }
        });
    }

    fn wire_quick(&self, panel: &Panel) {
        let state = self.state.clone();
        let quick = crate::quick::Quick::new(
            Rc::new(move || {
                let state = state.borrow();
                crate::quick::Aim {
                    store: state.store.clone(),
                    engine: state.engine.clone(),
                    kept: state.kept.get(),
                }
            }),
            self.state.borrow().ahead.clone(),
        );
        if !quick.draw() {
            note("the paste as card is drawn on its first use instead");
        }
        let plain = quick.clone();
        panel.on_plain_asked(move || plain.plain());
        let forms = quick.clone();
        panel.on_forms_asked(move || forms.choose());
        panel.on_quitting(move || quick.ground());
    }

    fn wire(&self, panel: &Panel) {
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_search(move |query| {
            let (taken, rest) = harvest(query.as_str());
            {
                let mut state = state.borrow_mut();
                for tag in taken {
                    if !state.tags.contains(&tag) {
                        state.tags.push(tag);
                    }
                }
                state.query = rest.clone();
            }
            if let Some(ui) = ui.upgrade() {
                show_kind_hint(&ui, &rest);
                if rest != query.as_str() {
                    ui.set_query(rest.into());
                }
                let later = ui.as_weak();
                let mine = Rc::downgrade(&state);
                state
                    .borrow()
                    .typing
                    .start(slint::TimerMode::SingleShot, SETTLES, move || {
                        if let (Some(ui), Some(state)) = (later.upgrade(), mine.upgrade()) {
                            refresh(&ui, &state);
                        }
                    });
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_chip_chosen(move |key, adding| {
            pick_tag(&state, key.as_str(), adding);
            if let Some(ui) = ui.upgrade() {
                blink(&ui);
                refresh(&ui, &state);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_ask_ways_for(move |_| {
            if let Some(ui) = ui.upgrade() {
                ask_ways(&ui, &state);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_clear_filters(move || {
            {
                let mut state = state.borrow_mut();
                state.query.clear();
                state.tags.clear();
                state.pinned = false;
            }
            if let Some(ui) = ui.upgrade() {
                ui.set_query(Default::default());
                blink(&ui);
                refresh(&ui, &state);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_drop_tag(move |key| {
            {
                let mut state = state.borrow_mut();
                if key.is_empty() {
                    state.tags.pop();
                } else if let Some(at) = state.tags.iter().position(|one| one == key.as_str()) {
                    state.tags.remove(at);
                }
            }
            if let Some(ui) = ui.upgrade() {
                blink(&ui);
                refresh(&ui, &state);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_pin_filter(move || {
            {
                let mut state = state.borrow_mut();
                state.pinned = !state.pinned;
            }
            if let Some(ui) = ui.upgrade() {
                ui.set_pinned_on(state.borrow().pinned);
                blink(&ui);
                refresh(&ui, &state);
            }
        });

        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_cycle(move |delta| {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            let chips = ui.get_chips();
            let mut keys: Vec<String> = vec![String::new()];
            keys.extend(
                (0..chips.row_count())
                    .filter_map(|index| chips.row_data(index).map(|chip| chip.key.to_string())),
            );
            let here = keys
                .iter()
                .position(|key| state.borrow().tags.first() == Some(key))
                .unwrap_or(0);
            let next = (here as i32 + delta).rem_euclid(keys.len() as i32) as usize;
            ui.set_chips_scroll(-(next.saturating_sub(KEPT_IN_VIEW + 1) as f32) * CHIP_STEP);
            {
                let mut state = state.borrow_mut();
                state.tags.clear();
                if !keys[next].is_empty() {
                    state.tags.push(keys[next].clone());
                }
            }
            blink(&ui);
            refresh(&ui, &state);
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_pin(move |id, on| {
            let now = now_ms();
            if let Err(why) = state.borrow().store.set_pinned(i64::from(id), on, now) {
                note(&format!("{id} could not be pinned: {why}"));
            }
            if let Some(ui) = ui.upgrade() {
                keeping_place(&ui, &state);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_remove(move |id| {
            if let Err(why) = state.borrow().store.mark_deleted(i64::from(id), now_ms()) {
                note(&format!("{id} could not be deleted: {why}"));
            }
            if let Some(ui) = ui.upgrade() {
                keeping_place(&ui, &state);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_paste(move |id| {
            if let Some(ui) = ui.upgrade() {
                paste_card(&ui, &state, id, Going::AtOnce);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_paste_clicked(move |id, plain| {
            if let Some(ui) = ui.upgrade() {
                if plain {
                    paste_card_as(&ui, &state, id, "plain", Going::Lingering);
                } else {
                    paste_card(&ui, &state, id, Going::Lingering);
                }
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_copy(move |id| {
            let (store, engine) = {
                let state = state.borrow();
                (state.store.clone(), state.engine.clone())
            };
            let handed = hand_over(&store, engine.as_deref(), i64::from(id), Towards::Elsewhere);
            if let Some(ui) = ui.upgrade() {
                if handed {
                    following(&ui, &state, i64::from(id));
                    complain(&ui, crate::say::say(panel::COPIED));
                } else {
                    complain(&ui, busy());
                }
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_moved(move |index| {
            if index < 0 {
                return;
            }
            let Some(ui) = ui.upgrade() else {
                return;
            };
            let state = state.borrow();
            let Some(rows) = state.rows.as_ref() else {
                return;
            };
            rows.open_at(ui.get_opened().then_some(index as usize));
            let Some(scroll) =
                rows.reveal_of(index as usize, ui.get_scroll_y(), ui.get_viewport_height())
            else {
                return;
            };
            ui.set_scroll_y(scroll);
        });
        let ui = self.ui.clone();
        panel.on_heading_at(move |scroll| {
            ui.upgrade()
                .and_then(|ui| crate::model::heading_in(&ui.get_cards(), scroll))
                .map(|heading| heading.said.into())
                .unwrap_or_default()
        });
        let ui = self.ui.clone();
        panel.on_heading_push(move |scroll| {
            ui.upgrade()
                .and_then(|ui| crate::model::heading_in(&ui.get_cards(), scroll))
                .map_or(0.0, |heading| heading.push)
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_ask_forms(move |id| {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            let rows = forms_of(&state.borrow().store, i64::from(id));
            if rows.is_empty() {
                return;
            }
            state.borrow_mut().asking = Asking::Forms(i64::from(id));
            let at = ui.get_current();
            if at >= 0
                && let Some(rows) = state.borrow().rows.as_ref()
            {
                rows.open_at(ui.get_opened().then_some(at as usize));
            }
            ui.set_hovered(-1);
            if let Some(card) = (at >= 0)
                .then(|| ui.get_cards().row_data(at as usize))
                .flatten()
            {
                ui.set_sheet_subject(slint::format!("{} · {}", card.title, card.source));
                ui.set_sheet_kind(card.kind.clone());
            }
            open_sheet(&ui, crate::say::say(panel::PASTE_AS_TITLE), rows);
            arm_sheet(&state, &ui);
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_ask_kinds(move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            let chips = ui.get_chips();
            let rows: Vec<FormRow> = (0..chips.row_count())
                .filter_map(|at| chips.row_data(at))
                .map(|chip| FormRow {
                    key: chip.key.clone(),
                    label: chip.label.clone(),
                    preview: chip.count.clone(),
                })
                .collect();
            if rows.is_empty() {
                return;
            }
            state.borrow_mut().asking = Asking::Kinds;
            ui.set_sheet_anchor(0.0);
            ui.set_sheet_span(0.0);
            ui.set_sheet_subject(Default::default());
            open_sheet(&ui, crate::say::say(panel::FILTER_BY_KIND), rows);
            arm_sheet(&state, &ui);
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_stirred(move |index| {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            if index < 0 {
                state.borrow().pointing.stop();
                ui.set_hovered(-1);
                return;
            }
            let later = ui.as_weak();
            state
                .borrow()
                .pointing
                .start(slint::TimerMode::SingleShot, RESTS, move || {
                    if let Some(ui) = later.upgrade() {
                        ui.set_hovered(index);
                    }
                });
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_reopened(move || {
            if let Some(ui) = ui.upgrade() {
                keeping_place(&ui, &state);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_fresh_start(move || {
            let kept_left = state.borrow_mut().left.take();
            let left = kept_left.or_else(|| ui.upgrade().and_then(|ui| left_at(&ui)));
            {
                let mut state = state.borrow_mut();
                state.query.clear();
                state.tags.clear();
                state.pinned = false;
            }
            if let Some(ui) = ui.upgrade() {
                ui.set_query(Default::default());
                ui.set_sheet_open(false);
                ui.set_chips_scroll(0.0);
                stop_lingering(&ui, &state.borrow().lingering);
                let kept = state.borrow().kept.get();
                {
                    let metrics = &mut state.borrow_mut().metrics;
                    metrics.shut_lines = kept.look.density.shut_lines();
                    metrics.listed = kept.look.density.lists();
                }
                ui.set_one_click(kept.one_click);
                let where_left = kept.where_left;
                crate::newer::show_strips(&ui, kept.private);
                dress_theme(ui.global::<crate::Theme>(), kept);
                refresh(&ui, &state);
                back_to_the_newest(&ui, &state);
                if where_left && let Some(id) = left {
                    back_to(&ui, &state, id);
                }
                watch_leaving(&ui, &state);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_emptied(move |key| {
            if let (Some(ui), Some(span)) = (ui.upgrade(), span_of(key.as_str(), now_ms())) {
                empty_out(&ui, &state, span);
            }
        });
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_arrived(move || {
            if let Some(ui) = ui.upgrade() {
                keeping_place(&ui, &state);
            }
        });
        self.wire_chrome(panel);
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_paste_as(move |id, key| {
            if let Some(ui) = ui.upgrade() {
                paste_card_as(&ui, &state, id, key.as_str(), Going::AtOnce);
            }
        });
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_dismiss(move || {
            if let Some(ui) = ui.upgrade() {
                step_aside(&ui, &state, Leaving::Back);
            }
        });
        self.wire_opening(panel);
        self.wire_dragging(panel);
        self.wire_naming(panel);
    }

    fn wire_opening(&self, panel: &Panel) {
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_open_asked(move |id| {
            let store = state.borrow().store.clone();
            let said = reach_for(&store, i64::from(id));
            let Some(ui) = ui.upgrade() else {
                return;
            };
            match said {
                Reached::Opened | Reached::Working => {
                    if said == Reached::Working {
                        note(&format!("{id} is being opened, slowly"));
                    }
                    ui.set_sheet_open(false);
                    step_aside(&ui, &state, Leaving::Away);
                }
                Reached::NoLink => complain(&ui, crate::excuse::cannot_open_link()),
                Reached::Missing => {
                    let now = now_ms();
                    if let Err(why) = state.borrow().store.mark_broken(i64::from(id), now) {
                        note(&format!("{id} could not be marked as gone: {why}"));
                    }
                    keeping_place(&ui, &state);
                    complain(&ui, crate::excuse::cannot_open());
                }
                Reached::Refused => complain(&ui, crate::excuse::cannot_open()),
            }
        });
        self.wire_widening(panel);
    }

    fn wire_dragging(&self, panel: &Panel) {
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_dragged(move |id| {
            let Some(ui) = ui.upgrade() else {
                return;
            };
            let store = state.borrow().store.clone();
            let Ok(Some(item)) = store.item(i64::from(id)) else {
                note(&format!("{id} could not be looked up to drag it"));
                return;
            };
            let label = store.label_of(i64::from(id)).unwrap_or_default();
            let content = here::content_of(&item, None);
            let files = crate::dragging::files_for(
                item.kind,
                &content.paths,
                content.image,
                label.as_deref(),
                std::time::SystemTime::now(),
            );
            if files.is_empty() {
                note(&format!("{id} has no file another application could take"));
                return;
            }
            let Some(handle) = handle_of(ui.window()) else {
                note(&format!(
                    "{id} cannot be dragged: the panel has no native window"
                ));
                return;
            };
            let carried: Vec<&std::path::Path> = files.iter().map(|one| one.as_path()).collect();
            let went = here::drag_out(handle, &carried);
            if went != here::Dragged::Started {
                note(&format!("{id} was not dragged: {went:?}"));
            }
        });
    }

    fn wire_naming(&self, panel: &Panel) {
        let ui = self.ui.clone();
        let state = self.state.clone();
        panel.on_named(move |id, said| {
            let name = crate::view::name_worth_keeping(&said);
            let kept = state
                .borrow()
                .store
                .set_label(i64::from(id), name.as_deref(), now_ms());
            let landed = match &kept {
                Ok(landed) => *landed,
                Err(why) => {
                    note(&format!("{id} could not be named: {why}"));
                    false
                }
            };
            if kept.is_ok() && !landed {
                note(&format!("{id} was named but it is no longer in the store"));
            }
            if let Some(ui) = ui.upgrade() {
                ui.set_naming(-1);
                if !landed {
                    complain(&ui, crate::excuse::cannot_name());
                }
                keeping_place(&ui, &state);
            }
        });
    }

    fn refresh(&self) {
        if let Some(panel) = self.ui.upgrade() {
            refresh(&panel, &self.state);
        }
    }

    fn dress(&self, panel: &Panel) {
        let state = self.state.borrow();
        dress(
            panel,
            &state.options.backdrop,
            state.kept.get().light(here::system_is_light()),
        );
    }
}

pub fn handle_of(window: &slint::Window) -> Option<raw_window_handle::RawWindowHandle> {
    use raw_window_handle::HasWindowHandle;
    let handle = window.window_handle();
    HasWindowHandle::window_handle(&handle)
        .ok()
        .map(|raw| raw.as_raw())
}

pub fn dress(panel: &Panel, wanted: &str, light: bool) {
    if let Some(handle) = handle_of(panel.window()) {
        here::dress(handle, wanted, light);
    }
}

fn back_to_the_newest(ui: &Panel, state: &Rc<RefCell<State>>) {
    if let Some(rows) = state.borrow().rows.as_ref() {
        rows.open_at(None);
    }
    state.borrow().pointing.stop();
    ui.set_hovered(-1);
    ui.set_opened(false);
    ui.set_expanded(false);
    ui.set_current(if ui.get_cards().row_count() > 0 {
        0
    } else {
        -1
    });
    ui.invoke_to_the_top();
}

pub fn list_from_the_top(ui: &Panel) {
    let gliding = ui.get_gliding();
    ui.set_gliding(false);
    ui.set_scroll_y(0.0);
    ui.set_gliding(gliding);
}

fn id_at(ui: &Panel, at: i32) -> Option<i64> {
    let at = usize::try_from(at).ok()?;
    ui.get_cards().row_data(at).map(|card| i64::from(card.id))
}

fn left_at(ui: &Panel) -> Option<i64> {
    let chosen = ui.get_current();
    let grid = ui.get_layout() == "image" && ui.get_way() != "rows";
    if grid || ui.get_scroll_y() >= 0.0 {
        return id_at(ui, chosen);
    }
    let (first, last) = (ui.get_first_seen(), ui.get_last_seen());
    id_at(
        ui,
        if chosen < first && last >= first {
            last
        } else {
            chosen
        },
    )
}

fn back_to(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) {
    let found = state
        .borrow()
        .rows
        .as_ref()
        .and_then(|rows| rows.reach(id))
        .and_then(|at| i32::try_from(at).ok());
    if let Some(at) = found {
        ui.set_current(at);
        ui.invoke_bring_row(at);
    }
}

fn following(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) {
    refresh(ui, state);
    let Some(at) = state
        .borrow()
        .rows
        .as_ref()
        .and_then(|rows| rows.index_of(id))
        .and_then(|at| i32::try_from(at).ok())
    else {
        return;
    };
    ui.set_current(at);
    ui.invoke_moved(at);
}

fn keeping_place(ui: &Panel, state: &Rc<RefCell<State>>) {
    let was = ui.get_current();
    let chosen = id_at(ui, was);
    if !ui.window().is_visible() {
        let mut state = state.borrow_mut();
        state.left = state.left.or_else(|| left_at(ui));
    }
    refresh(ui, state);
    let found = chosen
        .and_then(|id| state.borrow().rows.as_ref().and_then(|rows| rows.reach(id)))
        .and_then(|at| i32::try_from(at).ok());
    let rows = state.borrow().rows.as_ref().map_or(0, |rows| rows.loaded());
    if rows == 0 || was <= 0 {
        return;
    }
    let back = found.unwrap_or_else(|| was.min(rows as i32 - 1));
    ui.set_current(back);
    ui.invoke_moved(back);
}

fn refresh(ui: &Panel, state: &Rc<RefCell<State>>) {
    let started = Instant::now();
    ui.set_sheet_open(false);
    let now = now_ms();
    let (store, filter, base, metrics) = {
        let state = state.borrow();
        (
            state.store.clone(),
            filter_of(&state),
            base_filter_of(&state),
            state.metrics,
        )
    };
    if let Err(why) = store.expire_private(now) {
        note(&format!(
            "what was copied in a private window could not be let go: {why}"
        ));
    }
    let keys = keys_of(&filter);
    let full = filter.clone();
    let layout = crate::layout::layout_for(&filter.kinds);
    let way = crate::ways::recalled(&state.borrow().ways, layout).to_owned();
    let here = crate::ways::chosen(layout, &way);
    ui.set_way(here.key.into());
    let flattened =
        filter.order != cp_store::Order::ByGroup && here.key == cp_store::Order::ByGroup.as_str();
    ui.set_way_said(if crate::ways::ways_of(layout).is_empty() || flattened {
        Default::default()
    } else {
        crate::ways::label_of(here, crate::say::current()).into()
    });
    ui.set_layout(layout.as_str().into());
    let mut kinds = filter.kinds.clone();
    kinds.dedup();
    ui.set_one_kind(kinds.len() == 1);
    ui.set_plain_way(here.plain);
    ui.set_shut(crate::model::shut_height_for(&filter, &metrics, here.plain));
    let rows = Rows::open(
        store,
        filter,
        now,
        metrics,
        here.plain,
        Some(crate::model::by_the_quarter(here::utc_offset_at).telling(here::clock_hours())),
    );
    ui.set_opened(false);
    ui.set_expanded(false);
    {
        let state = state.borrow();
        show_kind_hint(ui, &state.query);
        ui.set_filtered(!state.query.trim().is_empty() || !state.tags.is_empty() || state.pinned);
        ui.set_tags(ModelRc::from(Rc::new(slint::VecModel::from(tags_of(
            &state,
        )))));
    }
    if rows.loaded() == 0 {
        let (title, hint) = {
            let state = state.borrow();
            empty_of(&state.query, state.pinned, !state.tags.is_empty())
        };
        ui.set_empty_title(title.into());
        ui.set_empty_hint(hint.into());
    }
    ui.set_current(if rows.loaded() > 0 { 0 } else { -1 });
    list_from_the_top(ui);
    ui.set_cards(ModelRc::from(rows.clone()));
    ui.set_grid_lines(ModelRc::from(crate::paired::Paired::over(rows.clone())));
    let mut state = state.borrow_mut();
    state.rows = Some(rows);
    state.last_refresh = started.elapsed();
    let generation = state.generation.fetch_add(1, Ordering::SeqCst) + 1;
    let _ = state.counter.send(Request {
        generation,
        base,
        full,
        keys,
    });
    if state.options.measure {
        eprintln!(
            "refresh «{}»: list {:.1} ms",
            state.query,
            state.last_refresh.as_secs_f64() * 1000.0
        );
    }
}

fn spawn_counter(
    db: std::path::PathBuf,
    ui: slint::Weak<Panel>,
    generation: Arc<AtomicU64>,
) -> mpsc::Sender<Request> {
    let (tx, rx) = mpsc::channel::<Request>();
    let spawned = std::thread::Builder::new()
        .name(crate::note::COUNTER.to_owned())
        .spawn(move || {
            let store = match Store::open(&db) {
                Ok(store) => store,
                Err(why) => {
                    note(&format!("the counter could not open the store: {why}"));
                    return;
                }
            };
            while let Ok(mut request) = rx.recv() {
                while let Ok(newer) = rx.try_recv() {
                    request = newer;
                }
                if request.generation != generation.load(Ordering::SeqCst) {
                    continue;
                }
                let pinned = store
                    .count_matching(&Filter {
                        pinned_only: true,
                        ..request.base.clone()
                    })
                    .unwrap_or(0);
                let facets = store.facets(&request.base).unwrap_or_default();
                let shown = store.count_matching(&request.full).unwrap_or(0);
                let emptiable = store.loose_and_pinned().is_ok_and(|(loose, _)| loose > 0);
                if request.generation != generation.load(Ordering::SeqCst) {
                    continue;
                }
                let chips = chips_of(&facets, &request.keys);
                let footer = count_text(shown);
                let anchored = compact(pinned);
                let only_anchored = request.full.pinned_only;
                let mine = request.generation;
                let clock = generation.clone();
                let _ = ui.upgrade_in_event_loop(move |panel| {
                    if mine != clock.load(Ordering::SeqCst) {
                        return;
                    }
                    panel.set_chips(ModelRc::from(Rc::new(slint::VecModel::from(chips))));
                    panel.set_total(i32::try_from(shown).unwrap_or(i32::MAX));
                    if !panel.get_complaining() {
                        panel.set_count_text(footer.into());
                    }
                    panel.set_can_empty(emptiable);
                    panel.set_pinned_count(anchored.into());
                    panel.set_pinned_on(only_anchored);
                });
            }
        });
    if let Err(why) = spawned {
        note(&format!("nobody counts what the history holds: {why}"));
    }
    tx
}

fn show_kind_hint(ui: &Panel, query: &str) {
    let hint = kind_hint(query);
    ui.set_kind_hint(hint.said.into());
    ui.set_kind_ready(hint.ready);
}

fn written_filter(state: &State) -> Filter {
    let now = now_ms();
    let clock = Clock {
        now,
        day_start: now - now.rem_euclid(cp_store::query::DAY),
    };
    let mut written = cp_store::parse(&sweeten(&state.query), &clock);
    if written.broken == cp_store::Broken::Hidden {
        written.broken = cp_store::Broken::Shown;
    }
    written
}

fn base_filter_of(state: &State) -> Filter {
    let mut filter = written_filter(state);
    filter.kinds.clear();
    filter
}

fn filter_of(state: &State) -> Filter {
    let mut filter = written_filter(state);
    for tag in &state.tags {
        if let Some(kind) = Kind::from_name(tag) {
            filter.kinds.push(kind);
        }
    }
    if state.pinned {
        filter.pinned_only = true;
    }
    let layout = crate::layout::layout_for(&filter.kinds);
    let recent = crate::ways::chosen(layout, crate::ways::recalled(&state.ways, layout)).recent;
    if crate::model::grouped_now(layout.groups(), recent, &filter) {
        filter.order = cp_store::Order::ByGroup;
    }
    filter
}

fn ask_ways(ui: &Panel, state: &Rc<RefCell<State>>) {
    let (keeping, way) = {
        let state = state.borrow();
        (
            state.keeping,
            crate::ways::recalled(
                &state.ways,
                crate::layout::layout_for(&filter_of(&state).kinds),
            )
            .to_owned(),
        )
    };
    if keeping {
        return;
    }
    let layout = crate::layout::layout_for(&filter_of(&state.borrow()).kinds);
    let ways = crate::ways::ways_of(layout);
    if ways.is_empty() {
        return;
    }
    let language = crate::say::current();
    let here = crate::ways::chosen(layout, &way);
    let rows: Vec<FormRow> = ways
        .iter()
        .map(|one| FormRow {
            key: one.key.into(),
            label: crate::ways::label_of(*one, language).into(),
            preview: if one.key == here.key {
                crate::say::say(panel::WAY_NOW).into()
            } else {
                Default::default()
            },
        })
        .collect();
    state.borrow_mut().asking = Asking::Ways;
    ui.set_sheet_anchor(0.0);
    ui.set_sheet_span(0.0);
    ui.set_sheet_subject(Default::default());
    open_sheet(ui, crate::say::say(panel::HOW_TO_SHOW), rows);
    ui.set_sheet_narrow(true);
    arm_sheet(state, ui);
}

fn pick_tag(state: &Rc<RefCell<State>>, key: &str, adding: bool) {
    let adding = adding || state.borrow().keeping;
    let next = crate::tags::after(&state.borrow().tags, key, adding);
    state.borrow_mut().tags = next;
}

fn tags_of(state: &State) -> Vec<Chip> {
    state
        .tags
        .iter()
        .filter_map(|tag| Kind::from_name(tag).map(|kind| (tag, kind)))
        .map(|(tag, kind)| Chip {
            key: tag.as_str().into(),
            label: label_of(Some(kind)).into(),
            count: Default::default(),
            selected: true,
            has_ways: false,
        })
        .collect()
}

fn keys_of(filter: &Filter) -> Vec<String> {
    filter
        .kinds
        .iter()
        .map(|kind| kind.as_str().to_owned())
        .collect()
}

type Aimed = (Rc<Store>, Option<Rc<crate::engine::Engine>>, Towards);

fn aimed(state: &Rc<RefCell<State>>) -> Aimed {
    let state = state.borrow();
    let towards = here::towards(state.ahead.load(Ordering::Relaxed));
    (state.store.clone(), state.engine.clone(), towards)
}

fn open_sheet(ui: &Panel, title: &str, rows: Vec<FormRow>) {
    ui.set_sheet_narrow(false);
    ui.set_sheet_empties(false);
    ui.set_sheet_at(ui.get_scroll_y());
    ui.set_sheet_armed(false);
    ui.set_sheet_title(title.into());
    ui.set_sheet_rows(ModelRc::from(Rc::new(slint::VecModel::from(rows))));
    ui.set_sheet_current(0);
    ui.set_sheet_open(true);
}

fn ask_to_empty(ui: &Panel, state: &Rc<RefCell<State>>) {
    let language = crate::say::current();
    let Ok(loose) = crate::emptying::loose_of(&state.borrow().store, now_ms()) else {
        complain(ui, crate::emptying::failed(language));
        return;
    };
    if loose.all == 0 {
        ui.set_can_empty(false);
        complain(ui, &crate::emptying::done(language, loose.pinned));
        return;
    }
    state.borrow_mut().asking = Asking::Emptying;
    ui.set_sheet_anchor(0.0);
    ui.set_sheet_span(0.0);
    ui.set_sheet_subject(crate::emptying::warning(language).into());
    ui.set_sheet_kind(Default::default());
    open_sheet(
        ui,
        crate::emptying::title(language),
        crate::emptying::rows(language, &loose),
    );
    ui.set_sheet_empties(true);
    arm_sheet(state, ui);
}

fn empty_asked(ui: &Panel, state: &Rc<RefCell<State>>, span: crate::emptying::Span) {
    let language = crate::say::current();
    let Some(gone) = empty_out(ui, state, span) else {
        complain(ui, crate::emptying::failed(language));
        return;
    };
    if let crate::emptying::Span::Since(_) = span {
        complain(ui, &crate::emptying::cleared(language, gone));
        return;
    }
    let pinned = state
        .borrow()
        .store
        .loose_and_pinned()
        .map_or(0, |(_, pinned)| pinned);
    complain(ui, &crate::emptying::done(language, pinned));
}

fn empty_out(ui: &Panel, state: &Rc<RefCell<State>>, span: crate::emptying::Span) -> Option<i64> {
    let store = state.borrow().store.clone();
    let now = now_ms();
    let cleared = match span {
        crate::emptying::Span::All => store.clear_all_unpinned(now),
        crate::emptying::Span::Since(cutoff) => store.clear_since(cutoff, now),
    };
    let emptied = match cleared {
        Ok(gone) => {
            note(&format!("{gone} unpinned items were emptied out"));
            crate::note::tell(&format!("emptied {gone}"));
            Some(i64::try_from(gone).unwrap_or(i64::MAX))
        }
        Err(why) => {
            crate::note::trouble(
                cp_core::trouble::Trouble::Unemptied,
                &format!("the history could not be emptied: {why}"),
            );
            None
        }
    };
    refresh(ui, state);
    emptied
}

fn arm_sheet(state: &Rc<RefCell<State>>, ui: &Panel) {
    let later = ui.as_weak();
    state
        .borrow()
        .arming
        .start(slint::TimerMode::SingleShot, SETTLES_SHEET, move || {
            if let Some(ui) = later.upgrade() {
                ui.set_sheet_at(ui.get_scroll_y());
                ui.set_sheet_armed(true);
            }
        });
}

pub fn busy() -> &'static str {
    if crate::here::read_stuck() {
        return crate::say::say(panel::BUSY_STUCK);
    }
    crate::say::say(panel::BUSY)
}
fn complain(ui: &Panel, said: &str) {
    ui.set_count_text(said.into());
    ui.set_complaining(true);
    let weak = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(2_200), move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_complaining(false);
            ui.invoke_reopened();
        }
    });
}

fn blink(ui: &Panel) {
    ui.set_fade(0.35);
    let weak = ui.as_weak();
    slint::Timer::single_shot(NEXT_FRAME, move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_fade(1.0);
        }
    });
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Going {
    AtOnce,
    Lingering,
}

fn paste_card(ui: &Panel, state: &Rc<RefCell<State>>, id: i32, going: Going) {
    let (store, engine, towards) = aimed(state);
    if hand_over(&store, engine.as_deref(), i64::from(id), towards) {
        deliver(ui, state, going);
    } else {
        complain(ui, busy());
    }
}

fn paste_card_as(ui: &Panel, state: &Rc<RefCell<State>>, id: i32, key: &str, going: Going) {
    let (store, engine, towards) = aimed(state);
    let done = paste_as(&store, engine.as_deref(), i64::from(id), key, towards);
    ui.set_sheet_open(false);
    match done {
        Ok(()) => deliver(ui, state, going),
        Err(refused) => complain(ui, refused.said()),
    }
}

fn deliver(ui: &Panel, state: &Rc<RefCell<State>>, going: Going) {
    let balloon = state.borrow().balloon.clone();
    balloon.put_away();
    let ahead = state.borrow().ahead.swap(0, Ordering::Relaxed);
    let (weak, later, state, mine) = (ui.as_weak(), ui.as_weak(), state.clone(), state.clone());
    let hide = move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_sheet_open(false);
            if going == Going::Lingering {
                let held = mine.borrow();
                held.leaving.stop();
                linger(&ui, &held.lingering);
            } else {
                let _ = ui.hide();
            }
        }
    };
    let paste = move || {
        here::paste_into(ahead, hide, move |sent| {
            let Some(ui) = later.upgrade() else {
                return;
            };
            match sent {
                here::Sent::Nobody => {
                    note("no window was left to paste into, it stays on the clipboard");
                    vanish(&ui);
                }
                here::Sent::Done => {}
                here::Sent::Degraded(why) => {
                    let _ = state.borrow().ahead.compare_exchange(
                        0,
                        ahead,
                        Ordering::Relaxed,
                        Ordering::Relaxed,
                    );
                    let said = crate::excuse::why_not(why, crate::say::current());
                    note(&format!(
                        "it stays on the clipboard, unpasted: {why:?}: {said}"
                    ));
                    stop_lingering(&ui, &state.borrow().lingering);
                    if ui.show().is_ok() {
                        forward(&ui);
                        appear(&ui);
                        watch_leaving(&ui, &state);
                        complain(&ui, said);
                    }
                }
            }
        })
    };
    slint::Timer::single_shot(Duration::ZERO, paste);
}

fn step_aside(ui: &Panel, state: &Rc<RefCell<State>>, leaving: Leaving) {
    let balloon = state.borrow().balloon.clone();
    balloon.put_away();
    let back = crate::aside::handed_back(&state.borrow().ahead, leaving, here::activated);
    let _ = ui.hide();
    if let Some(ahead) = back {
        here::hand_back(ahead);
    }
}

pub fn forward(panel: &Panel) {
    if let Some(handle) = handle_of(panel.window()) {
        here::forward(handle);
    }
}

pub fn dress_theme(theme: crate::Theme<'_>, kept: crate::kept::Kept) {
    let (light, look) = (kept.light(here::system_is_light()), kept.look);
    theme.set_light(light);
    let swatch = look.accent.swatch(light);
    theme.set_accent(opaque(swatch.accent));
    theme.set_accent_dim(opaque(swatch.dim));
    theme.set_focus(opaque(swatch.dim));
    theme.set_selected(opaque(swatch.selected));
    theme.set_selected_edge(opaque(swatch.edge));
    theme.set_grip(opaque(swatch.edge));
    theme.set_font(look.font.as_str().into());
    theme.set_mono_font(look.mono.as_str().into());
    theme.set_zoom(look.size.zoom());
    theme.set_contrast(look.contrast);
    theme.set_listing(look.density.lists());
    let (width, height) = look.panel_size.wanted();
    theme.set_wanted_width(width);
    theme.set_wanted_height(height.unwrap_or(0.0));
}

fn opaque(rgb: u32) -> slint::Color {
    slint::Color::from_argb_encoded(0xFF00_0000 | rgb)
}

fn watch_leaving(ui: &Panel, state: &Rc<RefCell<State>>) {
    let held = state.borrow();
    crate::showing::watch_leaving(ui, &held.leaving, held.kept.get().hides);
}

#[path = "app_widening.rs"]
mod widening;

#[cfg(test)]
#[path = "app_test.rs"]
mod tests;
