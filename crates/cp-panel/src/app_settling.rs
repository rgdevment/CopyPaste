use super::*;
use crate::handing::By;
use crate::writer::{Settled, What};
use cp_store::Seen;
use staying::Touched;

enum Shown {
    AsItWas,
    InPlace(Vec<Touched>),
    WithItsCard(Vec<i64>),
    Copied(i64, i32),
    Anew,
}

impl Shown {
    fn and(self, next: Self) -> Self {
        match (self, next) {
            (Self::AsItWas, other) | (other, Self::AsItWas) => other,
            (Self::Anew, _) | (_, Self::Anew) => Self::Anew,
            (copied @ Self::Copied(..), Self::InPlace(_) | Self::WithItsCard(_))
            | (_, copied @ Self::Copied(..)) => copied,
            (Self::InPlace(mut touched), Self::InPlace(more)) => {
                touched.extend(more);
                Self::InPlace(touched)
            }
            (one, other) => Self::WithItsCard([one.ids(), other.ids()].concat()),
        }
    }

    fn ids(&self) -> Vec<i64> {
        match self {
            Self::InPlace(touched) => touched.iter().map(|one| one.id()).collect(),
            Self::WithItsCard(ids) => ids.clone(),
            Self::AsItWas | Self::Copied(..) | Self::Anew => Vec::new(),
        }
    }
}

impl App {
    pub(super) fn wire_settling(&self, panel: &Panel) {
        let (ui, state) = (self.ui.clone(), self.state.clone());
        panel.on_writes_settled(move || {
            if let Some(ui) = ui.upgrade() {
                settle(&ui, &state);
            }
        });
    }
}

pub(super) struct Aimed {
    pub(super) store: Rc<Store>,
    engine: Option<Rc<crate::engine::Engine>>,
    writer: Rc<crate::writer::Writer>,
}

impl Aimed {
    pub(super) fn by(&self) -> By<'_> {
        By {
            engine: self.engine.as_deref(),
            writer: Some(&self.writer),
        }
    }
}

pub(super) fn aimed(state: &Rc<RefCell<State>>) -> Aimed {
    let state = state.borrow();
    Aimed {
        store: state.store.clone(),
        engine: state.engine.clone(),
        writer: state.writer.clone(),
    }
}

pub(super) fn ahead_of(state: &Rc<RefCell<State>>) -> Towards {
    here::towards(state.borrow().ahead.load(Ordering::Relaxed))
}

pub(super) fn hide_expired(state: &Rc<RefCell<State>>, now: i64) {
    let mut state = state.borrow_mut();
    crate::private::hold(state.kept.get().private_for);
    let past = crate::private::past(&state.store, now, crate::private::held(), here::still_open);
    state.expired = past.iter().map(|one| one.id).collect();
    if !past.is_empty() {
        state.writer.ask(What::Expired(past));
    }
}

pub(super) fn ask_about(
    state: &Rc<RefCell<State>>,
    id: i64,
    what: impl FnOnce(Seen) -> What,
) -> bool {
    let state = state.borrow();
    match state.store.seen_of(id) {
        Ok(Some(seen)) => state.writer.ask(what(seen)),
        Ok(None) => {
            note(&format!("{id} is no longer in the store"));
            false
        }
        Err(why) => {
            note(&format!("{id} could not be looked up: {why}"));
            false
        }
    }
}

pub(super) fn settle(ui: &Panel, state: &Rc<RefCell<State>>) {
    files::follow(ui, state);
    let writer = state.borrow().writer.clone();
    let mut shown = Shown::AsItWas;
    while let Some((what, settled)) = writer.next_settled() {
        shown = shown.and(ended(ui, state, what, settled));
    }
    show(ui, state, &shown);
}

fn ended(ui: &Panel, state: &Rc<RefCell<State>>, what: What, settled: Settled) -> Shown {
    let done = settled == Settled::Done;
    match what {
        What::Drop(unwanted) => files::dropped(ui, state, &unwanted, settled),
        What::Pin(seen, on) => {
            if done {
                return Shown::InPlace(vec![Touched::Pinned(seen, on)]);
            }
            say(ui, state, crate::excuse::cannot_pin(on));
            return Shown::WithItsCard(vec![seen.id]);
        }
        What::Remove { seen, private } => {
            if removing::removed(ui, state, seen, private, &settled) {
                return Shown::InPlace(vec![Touched::Gone(seen)]);
            }
            return Shown::WithItsCard(vec![seen.id]);
        }
        What::Name(seen, _) => {
            if !done {
                say(ui, state, crate::excuse::cannot_name());
            }
            return Shown::WithItsCard(vec![seen.id]);
        }
        What::Broken(seen) => return Shown::WithItsCard(vec![seen.id]),
        What::Tag(seen, tag) | What::Untag(seen, tag) => {
            tagging::tagged(ui, state, seen.id, &tag, done);
        }
        What::Used(seen) => {
            let copied = state.borrow_mut().copied.take_if(|(id, _)| *id == seen.id);
            if let Some((id, at)) = copied {
                return Shown::Copied(id, at);
            }
        }
        What::Empty(emptied, _) => {
            clearing::emptied_out(ui, state, emptied, &settled);
            return Shown::Anew;
        }
        What::Expired(_) => {
            if took_some(&settled) {
                crate::copies::drop_private(&crate::copies::root());
            }
        }
    }
    Shown::AsItWas
}

fn took_some(settled: &Settled) -> bool {
    matches!(settled, Settled::Cleared(gone) if *gone > 0)
}

fn show(ui: &Panel, state: &Rc<RefCell<State>>, shown: &Shown) {
    if matches!(shown, Shown::AsItWas) || !ui.window().is_visible() {
        return;
    }
    let its_own = id_at(ui, ui.get_current()).is_some_and(|id| shown.ids().contains(&id));
    if arriving::answering(ui) || (ui.get_expanded() && !its_own) {
        state.borrow_mut().behind = true;
        return;
    }
    match shown {
        Shown::Copied(id, at) if ui.get_current() == *at => following(ui, state, *id),
        Shown::Anew => list_anew(ui, state),
        Shown::InPlace(touched) => staying::in_place(ui, state, touched),
        _ => keeping_place(ui, state),
    }
}

pub(super) fn say(ui: &Panel, state: &Rc<RefCell<State>>, said: &str) {
    if ui.window().is_visible() {
        complain(ui, said);
    } else {
        state.borrow_mut().unsaid = Some(said.to_owned());
    }
}

pub(super) fn say_what_was_left(ui: &Panel, state: &Rc<RefCell<State>>) {
    let unsaid = state.borrow_mut().unsaid.take();
    if let Some(said) = unsaid {
        complain(ui, &said);
    }
}

#[cfg(test)]
#[path = "app_held_test.rs"]
mod tests;
