use super::*;
use crate::tagging::Picked;

impl App {
    pub(super) fn wire_tagging(&self, panel: &Panel) {
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_ask_tags(move |id| {
            if let Some(ui) = ui.upgrade() {
                ask_tags(&ui, &state, i64::from(id), 0);
            }
        });
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_tagged(move |id, said| {
            if let Some(ui) = ui.upgrade() {
                tagged(&ui, &state, i64::from(id), said.as_str());
            }
        });
    }
}

pub(super) fn ask_tags(ui: &Panel, state: &Rc<RefCell<State>>, id: i64, current: i32) {
    let store = state.borrow().store.clone();
    let mine = match store.tags_of(id) {
        Ok(mine) => mine,
        Err(why) => {
            note(&format!("the tags of {id} could not be read: {why}"));
            return;
        }
    };
    let known: Vec<String> = match store.known_tags() {
        Ok(known) => known.into_iter().map(|one| one.tag).collect(),
        Err(why) => {
            note(&format!("the tags kept could not be read: {why}"));
            Vec::new()
        }
    };
    let language = crate::say::current();
    let rows = crate::tagging::rows(&mine, &known, language);
    let last = i32::try_from(rows.len()).unwrap_or(i32::MAX) - 1;
    state.borrow_mut().asking = Asking::Tagging(id);
    ui.set_hovered(-1);
    let at = ui.get_current();
    if let Some(card) = (at >= 0)
        .then(|| ui.get_cards().row_data(at as usize))
        .flatten()
        .filter(|card| i64::from(card.id) == id)
    {
        ui.set_sheet_subject(slint::format!("{} · {}", card.title, card.source));
        ui.set_sheet_kind(card.kind.clone());
    }
    open_sheet(ui, crate::tagging::title(language), rows);
    ui.set_sheet_tags(true);
    ui.set_sheet_current(current.clamp(0, last.max(0)));
    arm_sheet(state, ui);
}

pub(super) fn tag_chosen(ui: &Panel, state: &Rc<RefCell<State>>, id: i64, key: &str) {
    let Some(picked) = crate::tagging::picked(key) else {
        return;
    };
    let store = state.borrow().store.clone();
    let done = match &picked {
        Picked::New => {
            ui.set_expanded(false);
            ui.set_tagging(i32::try_from(id).unwrap_or(-1));
            return;
        }
        Picked::Drop(tag) => store.drop_tag(id, tag, now_ms()),
        Picked::Add(tag) => store.add_tag(id, tag, now_ms()),
    };
    if let Err(why) = done {
        note(&format!("the tags of {id} could not change: {why}"));
        complain(ui, crate::tagging::failed(crate::say::current()));
        return;
    }
    retag(ui, state, id);
    ask_tags(ui, state, id, 0);
    let (Picked::Drop(tag) | Picked::Add(tag)) = picked else {
        return;
    };
    let shown = crate::view::tag_chip(&tag);
    let rows = ui.get_sheet_rows();
    if let Some(at) = (0..rows.row_count())
        .find(|at| rows.row_data(*at).is_some_and(|row| row.label == shown))
        .and_then(|at| i32::try_from(at).ok())
    {
        ui.set_sheet_current(at);
    }
}

pub(super) fn tagged(ui: &Panel, state: &Rc<RefCell<State>>, id: i64, said: &str) {
    ui.set_tagging(-1);
    let store = state.borrow().store.clone();
    let mut refused = None;
    let mut failed = false;
    for tag in cp_store::tags_in(said) {
        if crate::view::tag_refused(&tag) {
            refused.get_or_insert(tag);
            continue;
        }
        match store.add_tag(id, &tag, now_ms()) {
            Ok(true) => {}
            Ok(false) => failed = true,
            Err(why) => {
                note(&format!("{id} could not be tagged: {why}"));
                failed = true;
            }
        }
    }
    retag(ui, state, id);
    let language = crate::say::current();
    if let Some(tag) = refused {
        complain(ui, &crate::tagging::taken(language, &tag));
    } else if failed {
        complain(ui, crate::tagging::failed(language));
    }
}

fn retag(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) {
    crate::model::renew_in(&ui.get_cards(), id);
    recount(state);
}

pub(super) fn recount(state: &Rc<RefCell<State>>) {
    let state = state.borrow();
    let full = filter_of(&state);
    let keys = keys_of(&full);
    ask_counts(
        &state,
        base_filter_of(&state),
        full,
        tagless_filter_of(&state),
        keys,
    );
}

pub(super) fn known_now(state: &State) -> Vec<String> {
    state
        .known
        .lock()
        .map(|known| known.clone())
        .unwrap_or_default()
}

pub(super) fn tagless_filter_of(state: &State) -> Filter {
    let mut filter = filter_of(state);
    filter.tags.clear();
    filter
}

pub(super) fn tags_of(state: &State) -> Vec<Chip> {
    state
        .tags
        .iter()
        .filter_map(|tag| match Kind::from_name(tag) {
            Some(kind) => Some((tag, label_of(Some(kind)).to_owned())),
            None => chip_tag(tag).map(|_| (tag, tag.clone())),
        })
        .map(|(tag, label)| Chip {
            key: tag.as_str().into(),
            label: label.into(),
            count: Default::default(),
            selected: true,
            has_ways: false,
        })
        .collect()
}

pub(super) fn keys_of(filter: &Filter) -> Vec<String> {
    filter
        .kinds
        .iter()
        .map(|kind| kind.as_str().to_owned())
        .chain(filter.tags.iter().map(|tag| tag_chip(tag)))
        .collect()
}
