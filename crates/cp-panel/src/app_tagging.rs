use super::*;
use crate::tagging::Pick;

impl App {
    pub(super) fn wire_tagging(&self, panel: &Panel) {
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_ask_tags(move |id| {
            if let Some(ui) = ui.upgrade() {
                ask_tags(&ui, &state, i64::from(id));
            }
        });
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_tags_typed(move |said| {
            if let (Some(ui), Some(id)) = (ui.upgrade(), tagging_now(&state)) {
                show_tags(&ui, &state, id, said.as_str());
            }
        });
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_tags_picked(move |at| {
            if let (Some(ui), Some(id)) = (ui.upgrade(), tagging_now(&state)) {
                tag_picked(&ui, &state, id, usize::try_from(at).unwrap_or(0));
            }
        });
    }
}

fn tagging_now(state: &Rc<RefCell<State>>) -> Option<i64> {
    match state.borrow().asking {
        Asking::Tagging(id) => Some(id),
        _ => None,
    }
}

pub(super) fn ask_tags(ui: &Panel, state: &Rc<RefCell<State>>, id: i64) {
    ui.set_sheet_open(false);
    state.borrow_mut().asking = Asking::Tagging(id);
    ui.set_hovered(-1);
    ui.set_expanded(false);
    let found = state
        .borrow()
        .rows
        .as_ref()
        .and_then(|rows| rows.index_of(id))
        .and_then(|at| ui.get_cards().row_data(at));
    let card = found.unwrap_or_default();
    ui.set_tags_subject(slint::format!("{} · {}", card.title, card.source));
    ui.set_tags_kind(card.kind.clone());
    ui.set_tags_made(card.title.clone());
    ui.set_tags_text(Default::default());
    ui.set_tags_current(0);
    show_tags(ui, state, id, "");
    ui.set_tags_open(true);
}

fn sheet_of(state: &Rc<RefCell<State>>, id: i64, typed: &str) -> crate::tagging::Sheet {
    let store = state.borrow().store.clone();
    let mine = store.tags_of(id).unwrap_or_else(|why| {
        note(&format!("the tags of {id} could not be read: {why}"));
        Vec::new()
    });
    let mut known = store.known_tags().unwrap_or_else(|why| {
        note(&format!("the tags kept could not be read: {why}"));
        Vec::new()
    });
    crate::tagging::with_own(&mut known, &state.borrow().kept.get().chips.own);
    crate::tagging::sheet(&mine, &known, typed)
}

fn show_tags(ui: &Panel, state: &Rc<RefCell<State>>, id: i64, typed: &str) {
    let sheet = sheet_of(state, id, typed);
    let language = crate::say::current();
    ui.set_tags_create(crate::tagging::create_said(language, &sheet).into());
    let rows = crate::tagging::rows_of(&sheet);
    ui.set_tags_rows(ModelRc::from(Rc::new(slint::VecModel::from(rows))));
}

fn tag_picked(ui: &Panel, state: &Rc<RefCell<State>>, id: i64, at: usize) {
    let typed = ui.get_tags_text().to_string();
    let sheet = sheet_of(state, id, &typed);
    let Some(pick) = crate::tagging::pick(&sheet, at) else {
        return;
    };
    let language = crate::say::current();
    let asked = match pick {
        Pick::Create(tag) if crate::view::tag_refused(&tag) => {
            complain(ui, &crate::tagging::taken(language, &tag));
            return;
        }
        Pick::Create(tag) | Pick::Add(tag) => ask_about(state, id, |seen| What::Tag(seen, tag)),
        Pick::Drop(tag) => ask_about(state, id, |seen| What::Untag(seen, tag)),
    };
    if asked {
        ui.set_tags_current(i32::try_from(at).unwrap_or(0));
    } else {
        complain(ui, crate::tagging::failed(language));
    }
}

pub(super) fn tagged(ui: &Panel, state: &Rc<RefCell<State>>, id: i64, tag: &str, done: bool) {
    if !done {
        settling::say(ui, state, crate::tagging::failed(crate::say::current()));
    }
    retag(ui, state, id);
    if !ui.get_tags_open() || tagging_now(state) != Some(id) {
        return;
    }
    let chosen = chosen_tag(ui).unwrap_or_else(|| tag.to_owned());
    if done && cp_store::same_tag(tag, ui.get_tags_text().as_str()) {
        ui.set_tags_text(Default::default());
    }
    let typed = ui.get_tags_text().to_string();
    let shown = sheet_of(state, id, &typed);
    show_tags(ui, state, id, &typed);
    let at = crate::tagging::place_of(&shown, &chosen).unwrap_or(0);
    ui.set_tags_current(i32::try_from(at).unwrap_or(0));
}

fn chosen_tag(ui: &Panel) -> Option<String> {
    let creates = usize::from(!ui.get_tags_create().is_empty());
    let at = usize::try_from(ui.get_tags_current()).ok()?;
    let row = ui.get_tags_rows().row_data(at.checked_sub(creates)?)?;
    Some(row.name.to_string())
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
            own: chip_tag(tag).is_some(),
            first_own: false,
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
