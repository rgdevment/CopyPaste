use crate::FormRow;
use crate::forming::{self, Glimpse, Shown};
use crate::here;
use crate::landing::{Landing, Towards};
use crate::note::note;
use crate::view::{AS_IS, as_is_label, form_of, label_of_form, shorthand_of};
use cp_core::kind::Kind;
use cp_core::paste_as::{Content, Rendered};
use cp_store::Store;

pub const PLAIN: &str = "plain";

#[derive(Clone, Copy, Default)]
pub struct By<'a> {
    pub engine: Option<&'a crate::engine::Engine>,
    pub writer: Option<&'a crate::writer::Writer>,
}

impl By<'_> {
    fn used(self, store: &Store, id: i64) {
        if let (Some(writer), Ok(Some(seen))) = (self.writer, store.seen_of(id)) {
            writer.ask(crate::writer::What::Used(seen));
        }
    }
}

fn is_gone(store: &Store, id: i64) -> bool {
    !matches!(store.seen_of(id), Ok(Some(_)))
}

fn landing_for(store: &Store, item: &cp_core::item::Item, id: i64, towards: Towards) -> Landing {
    let private = crate::reaching::is_private(store, id) || is_gone(store, id);
    if towards == Towards::Elsewhere {
        return Landing {
            private,
            ..Landing::anywhere()
        };
    }
    let label = (towards == Towards::Browser)
        .then(|| store.label_of(id).ok().flatten())
        .flatten();
    let content = here::content_of(item, None);
    let files = crate::dragging::files_for(
        item.kind,
        &content.paths,
        content.image,
        label.as_deref(),
        &crate::copies::dragged(private),
        std::time::SystemTime::now(),
    );
    Landing {
        towards,
        files,
        only_over: None,
        private,
    }
}

pub fn hand_over(store: &Store, by: By<'_>, id: i64, towards: Towards) -> bool {
    hand_over_picked(store, by, id, towards, None)
}

pub fn narrowed_to(item: cp_core::item::Item, picked: Option<&[String]>) -> cp_core::item::Item {
    match picked {
        Some(kept) if !kept.is_empty() => here::narrowed(&item, kept),
        _ => item,
    }
}

pub fn hand_over_picked(
    store: &Store,
    by: By<'_>,
    id: i64,
    towards: Towards,
    picked: Option<&[String]>,
) -> bool {
    let item = match store.item(id) {
        Ok(Some(item)) => narrowed_to(item, picked),
        Ok(None) => {
            note(&format!("pasting {id}: it is no longer in the store"));
            return false;
        }
        Err(why) => {
            note(&format!("pasting {id}: {why}"));
            return false;
        }
    };
    let landing = landing_for(store, &item, id, towards);
    let written = short_of(id, written_over(&item, &landing, by.engine));
    if written {
        by.used(store, id);
    } else {
        note(&format!(
            "pasting {id}: the write never reached the clipboard"
        ));
    }
    written
}

fn written_over(
    item: &cp_core::item::Item,
    landing: &Landing,
    engine: Option<&crate::engine::Engine>,
) -> here::Landed {
    let landed = here::to_clipboard(
        item,
        landing,
        || starting(engine),
        || mark(engine),
        || abandoned(engine),
    );
    if landed != here::Landed::Nothing {
        crate::copies::handed(here::clipboard_now(), item, landing);
    }
    landed
}

fn worn_over(
    store: &Store,
    engine: &crate::engine::Engine,
    id: i64,
    towards: Towards,
    over: i64,
) -> Option<i64> {
    let item = store.item(id).ok().flatten()?;
    if !here::rebuilds_whole(&item) {
        note(&format!(
            "{id} carries more than its picture, so a terminal gets no path for it"
        ));
        return None;
    }
    let landing = Landing {
        only_over: Some(over),
        ..landing_for(store, &item, id, towards)
    };
    if towards == Towards::Terminal && !matches!(landing.offer(), crate::landing::Offer::Text(_)) {
        note(&format!(
            "{id} has no file a terminal could take, so it gets no path"
        ));
        return None;
    }
    let landed = written_over(&item, &landing, Some(engine));
    if landed == here::Landed::Nothing {
        return None;
    }
    here::worn_sequence()
}

pub struct Shelves {
    pub store: std::rc::Rc<Store>,
    pub engine: std::rc::Rc<crate::engine::Engine>,
}

impl crate::dressing::Closet for Shelves {
    fn place(&self, id: i64, towards: Towards, over: i64) -> Option<i64> {
        worn_over(&self.store, &self.engine, id, towards, over)
    }

    fn sequence(&self) -> Option<i64> {
        here::sequence()
    }

    fn front(&self) -> isize {
        here::front()
    }

    fn terminal(&self, window: isize) -> bool {
        here::towards(window) == Towards::Terminal
    }
}

const SHOWN: usize = 22;
const QUICK_ROW_MS: f64 = 2.0;

pub fn glimpse_of(text: &str) -> String {
    let (kept, more) = cp_core::paste_as::folded(text, SHOWN);
    if more {
        format!("{}…", kept.trim_end())
    } else {
        kept
    }
}

fn glimpse(rendered: Option<Rendered>) -> String {
    match rendered {
        Some(Rendered::Text(text)) => glimpse_of(&text),
        Some(Rendered::Jpeg(bytes)) => format!("{} KB", bytes.len() / 1024),
        None => String::new(),
    }
}

fn as_is(content: &Content) -> Shown {
    Shown {
        form: None,
        glimpse: Glimpse::Ready(glimpse_of(content.text.as_deref().unwrap_or_default())),
    }
}

pub fn made(content: &Content) -> Vec<Shown> {
    std::iter::once(as_is(content))
        .chain(
            cp_core::paste_as::forms_and_previews(content)
                .into_iter()
                .map(|(form, rendered)| Shown {
                    form: Some(form),
                    glimpse: Glimpse::Ready(glimpse(rendered)),
                }),
        )
        .collect()
}

pub fn hasty(content: &Content) -> Vec<Shown> {
    std::iter::once(as_is(content))
        .chain(
            cp_core::paste_as::likely_forms(content)
                .into_iter()
                .map(|form| Shown {
                    form: Some(form),
                    glimpse: if forming::paced(cp_core::paste_as::preview_ms(form, content))
                        <= QUICK_ROW_MS
                    {
                        Glimpse::Ready(glimpse(cp_core::paste_as::preview(form, content)))
                    } else {
                        Glimpse::Later {
                            ms: forming::paced(cp_core::paste_as::render_ms(form, content)),
                        }
                    },
                }),
        )
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Opening,
    Answered,
}

pub fn shown_for(
    store: &Store,
    id: i64,
    picked: Option<&[String]>,
    menu: Menu,
) -> Option<(Option<Kind>, Vec<Shown>)> {
    shown_if(store, id, picked, menu, forming::ask_now)
}

pub fn shown_if(
    store: &Store,
    id: i64,
    picked: Option<&[String]>,
    menu: Menu,
    taken: impl FnOnce(i64) -> bool,
) -> Option<(Option<Kind>, Vec<Shown>)> {
    let whole = picked.is_none_or(<[String]>::is_empty);
    if whole {
        let Some(stamp) = store.content_stamp(id).ok().flatten() else {
            forming::forget(id);
            return None;
        };
        if let Some(kept) = forming::kept(id, stamp) {
            return Some((kept.kind, kept.shown));
        }
    }
    let item = narrowed_to(store.item(id).ok().flatten()?, picked);
    let ocr = store.ocr_text(id).ok().flatten();
    let content = here::content_of(&item, ocr.as_deref());
    let likely = cp_core::paste_as::likely_forms(&content);
    let menu_ms = cp_core::paste_as::previews_ms(&content, &likely)
        + forming::read_ms(forming::item_bytes(&item));
    let promised = whole
        && menu == Menu::Opening
        && forming::worth_keeping(menu_ms)
        && !store.is_private(id).unwrap_or(true)
        && taken(id);
    if promised {
        Some((item.kind, hasty(&content)))
    } else {
        Some((item.kind, made(&content)))
    }
}

pub fn promise(ms: f64) -> String {
    let language = crate::say::current();
    if ms < 1_000.0 {
        return language
            .say(cp_core::words::panel::FORM_LATER_SOON)
            .to_owned();
    }
    language.fill(
        cp_core::words::panel::FORM_LATER,
        &[("seconds", &seconds_of(ms))],
    )
}

pub fn seconds_of(ms: f64) -> String {
    ((ms / 1_000.0).round().max(1.0) as u64).to_string()
}

pub fn rows_of(kind: Option<Kind>, shown: &[Shown]) -> Vec<FormRow> {
    shown
        .iter()
        .map(|one| {
            let said = match &one.glimpse {
                Glimpse::Ready(text) => text.clone(),
                Glimpse::Later { ms } => promise(*ms),
            };
            match (one.form, shorthand_of_ready(one)) {
                (None, _) => FormRow {
                    key: AS_IS.into(),
                    label: as_is_label(kind).into(),
                    preview: said.into(),
                },
                (Some(form), Some(short)) => FormRow {
                    key: form.as_str().into(),
                    label: said.into(),
                    preview: short.into(),
                },
                (Some(form), None) => FormRow {
                    key: form.as_str().into(),
                    label: label_of_form(form).into(),
                    preview: said.into(),
                },
            }
        })
        .collect()
}

fn shorthand_of_ready(one: &Shown) -> Option<&'static str> {
    match (one.form, &one.glimpse) {
        (Some(form), Glimpse::Ready(_)) => shorthand_of(form),
        _ => None,
    }
}

pub fn forms_of(store: &Store, id: i64) -> Vec<FormRow> {
    forms_of_picked(store, id, None)
}

pub fn forms_of_picked(store: &Store, id: i64, picked: Option<&[String]>) -> Vec<FormRow> {
    forms_for(store, id, picked, Menu::Opening)
}

pub fn forms_answered(store: &Store, id: i64, picked: Option<&[String]>) -> Vec<FormRow> {
    forms_for(store, id, picked, Menu::Answered)
}

fn forms_for(store: &Store, id: i64, picked: Option<&[String]>, menu: Menu) -> Vec<FormRow> {
    shown_for(store, id, picked, menu)
        .map(|(kind, shown)| rows_of(kind, &shown))
        .unwrap_or_default()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    Textless,
    Unmade,
    Failed,
}

impl Refused {
    pub fn said(self) -> &'static str {
        match self {
            Refused::Textless => crate::say::say(cp_core::words::panel::TEXTLESS),
            Refused::Unmade => crate::say::say(cp_core::words::panel::UNMADE),
            Refused::Failed => crate::app::busy(),
        }
    }
}

pub fn paste_as(
    store: &Store,
    by: By<'_>,
    id: i64,
    key: &str,
    towards: Towards,
) -> Result<(), Refused> {
    paste_as_picked(store, by, (id, key), towards, None)
}

pub fn paste_as_picked(
    store: &Store,
    by: By<'_>,
    (id, key): (i64, &str),
    towards: Towards,
    picked: Option<&[String]>,
) -> Result<(), Refused> {
    if key == AS_IS {
        return written_or_not(hand_over_picked(store, by, id, towards, picked));
    }
    let Ok(Some(item)) = store.item(id) else {
        return Err(Refused::Failed);
    };
    let item = narrowed_to(item, picked);
    let ocr = store.ocr_text(id).ok().flatten();
    let content = here::content_of(&item, ocr.as_deref());
    let form = if key == PLAIN {
        cp_core::paste_as::plainest(&content)
    } else {
        form_of(key)
    };
    let Some(form) = form else {
        note(&format!(
            "pasting {id} as {key}: there is no such form for it"
        ));
        return Err(if key == PLAIN {
            Refused::Textless
        } else {
            Refused::Unmade
        });
    };
    paste_made(
        store,
        by,
        (id, key),
        cp_core::paste_as::render(form, &content),
    )
}

pub enum Asked {
    Done(Result<(), Refused>),
    Aside(forming::Ticket),
}

pub struct Awaited {
    pub guessed: Box<dyn Fn(f64)>,
    pub landed: Box<dyn FnOnce(forming::Formed)>,
}

pub fn paste_as_soon(
    store: &Store,
    by: By<'_>,
    (id, key): (i64, &str),
    towards: Towards,
    picked: Option<&[String]>,
    awaited: Awaited,
) -> Asked {
    let now = || Asked::Done(paste_as_picked(store, by, (id, key), towards, picked));
    let Some(form) = (key != AS_IS && key != PLAIN)
        .then(|| form_of(key))
        .flatten()
    else {
        return now();
    };
    let Some(stamp) = store.content_stamp(id).ok().flatten() else {
        return now();
    };
    let Ok(Some(item)) = store.item(id) else {
        return now();
    };
    let item = narrowed_to(item, picked);
    let ocr = store.ocr_text(id).ok().flatten();
    if forming::item_bytes(&item) < forming::MADE_ASIDE_FROM {
        let content = here::content_of(&item, ocr.as_deref());
        return Asked::Done(paste_made(
            store,
            by,
            (id, key),
            cp_core::paste_as::render(form, &content),
        ));
    }
    let what = forming::What::of(id, form, stamp, picked);
    match forming::make_aside(what, item, ocr, awaited.guessed, awaited.landed) {
        Some(ticket) => Asked::Aside(ticket),
        None => now(),
    }
}

pub fn paste_formed(
    store: &Store,
    by: By<'_>,
    key: &str,
    formed: forming::Formed,
) -> Result<(), Refused> {
    let id = formed.id();
    let Some(made) = formed.while_it_holds(store.content_stamp(id).ok().flatten()) else {
        note(&format!(
            "pasting {id} as {key}: the clip changed while its form was made, so it is not pasted"
        ));
        return Err(Refused::Unmade);
    };
    paste_made(store, by, (id, key), made)
}

pub fn paste_made(
    store: &Store,
    by: By<'_>,
    (id, key): (i64, &str),
    rendered: Option<Rendered>,
) -> Result<(), Refused> {
    let Some(rendered) = rendered else {
        note(&format!(
            "pasting {id} as {key}: the form gave nothing back"
        ));
        return Err(Refused::Unmade);
    };
    let (made, landing) = made_to_land(store, id, rendered);
    let written = short_of(id, written_over(&made, &landing, by.engine));
    if written {
        by.used(store, id);
    }
    written_or_not(written)
}

fn made_to_land(store: &Store, id: i64, rendered: Rendered) -> (cp_core::item::Item, Landing) {
    let made = rendered.into_item();
    let landing = landing_for(store, &made, id, Towards::Elsewhere);
    (made, landing)
}

fn written_or_not(written: bool) -> Result<(), Refused> {
    if written {
        Ok(())
    } else {
        Err(Refused::Failed)
    }
}

pub fn newest(store: &Store, back: usize, without: Vec<i64>) -> Option<(cp_store::Listed, bool)> {
    let filter = cp_store::Filter {
        without,
        ..cp_store::Filter::default()
    };
    match store.list(&filter, back + 2, None) {
        Ok(page) => {
            let older = page.rows.len() > back + 1;
            page.rows.into_iter().nth(back).map(|row| (row, older))
        }
        Err(why) => {
            note(&format!(
                "the newest in the history could not be read: {why}"
            ));
            None
        }
    }
}

fn short_of(id: i64, landed: here::Landed) -> bool {
    if let here::Landed::Short { placed, wanted } = landed {
        note(&format!(
            "pasting {id}: only {placed} of {wanted} formats fitted on the clipboard"
        ));
    }
    landed != here::Landed::Nothing
}

fn starting(engine: Option<&crate::engine::Engine>) {
    let Some(engine) = engine else {
        return;
    };
    if !engine.writing() {
        note("the start of the clipboard write could not be marked as ours");
    }
}

fn abandoned(engine: Option<&crate::engine::Engine>) {
    if let Some(engine) = engine
        && !engine.abandoned()
    {
        note("a write given up could not be handed back to the watcher");
    }
}

fn mark(engine: Option<&crate::engine::Engine>) {
    let Some(engine) = engine else {
        return;
    };
    if !engine.ours() {
        note("the clipboard write could not be marked as ours");
    }
}

#[cfg(all(test, target_os = "windows"))]
#[path = "handing_chain_test.rs"]
mod chain_tests;

#[cfg(test)]
#[path = "handing_test.rs"]
mod tests;
