use crate::Card;
use crate::narrowing::Left;
use crate::view::{body_of, card_of, was_found};
use cp_store::{Cursor, Filter, Listed, Seen, Store};
use slint::{Model, ModelNotify, ModelTracker};
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

pub const PAGE: usize = 120;
pub const REACHES_PAGES: usize = 5;
const AHEAD: usize = 40;
const PAGES_A_STEP: usize = 4;

#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    pub body_json: f32,
    pub body_link: f32,
    pub body_folder: f32,
    pub body_papers: f32,
    pub body_media: f32,
    pub head: f32,
    pub tall: f32,
    pub plain: f32,
    pub mixed: f32,
    pub json: f32,
    pub found: f32,
    pub frame: f32,
    pub line: f32,
    pub shut_lines: i32,
    pub listed: bool,
    pub listed_row: f32,
    pub cell: f32,
}

const EDGE: f32 = 8.0;

pub fn heads_group(filter: &Filter, rows: &[Listed], index: usize) -> bool {
    if filter.order != cp_store::Order::ByGroup {
        return false;
    }
    let Some(row) = rows.get(index) else {
        return false;
    };
    if !crate::group::shown(&row.group) {
        return false;
    }
    match index.checked_sub(1).and_then(|before| rows.get(before)) {
        Some(before) => before.group != row.group,
        None => true,
    }
}

pub fn searching(filter: &Filter) -> bool {
    filter
        .query
        .as_deref()
        .is_some_and(|said| !said.trim().is_empty())
        || filter.label_query.is_some()
}

pub fn grouped_now(groups: bool, recent: bool, filter: &Filter) -> bool {
    groups && !recent && !searching(filter)
}

pub fn by_time(filter: &Filter, plain_way: bool) -> bool {
    wears_cards(plain_way)
        && filter.order == cp_store::Order::Recent
        && !searching(filter)
        && !filter.pinned_only
}

pub const MIXED_KEYS: [&str; 4] = [
    crate::media::DURATION,
    crate::media::WIDTH,
    crate::media::HEIGHT,
    crate::folder::ENTRIES,
];

pub fn meta_keys_for(filter: &Filter) -> &'static [&'static str] {
    match crate::layout::layout_for(&filter.kinds) {
        crate::layout::Layout::Video | crate::layout::Layout::Audio => &crate::media::KEYS,
        crate::layout::Layout::Folder => &crate::folder::KEYS,
        crate::layout::Layout::Everything | crate::layout::Layout::Image => &MIXED_KEYS,
        _ => &[],
    }
}

pub fn with_private(keys: &[&'static str]) -> Vec<&'static str> {
    keys.iter()
        .copied()
        .chain([cp_store::PRIVATE, cp_store::PRIVATE_WINDOW])
        .collect()
}

pub fn gathered(
    store: &Store,
    ids: &[i64],
    keys: &[&str],
) -> cp_store::Result<cp_store::MetaByItem> {
    let mut found = store.meta_for(ids, keys)?;
    for (id, tags) in store.tags_for(ids)? {
        found.entry(id).or_default().extend(tags);
    }
    Ok(found)
}

pub fn shut_height_for(filter: &Filter, metrics: &Metrics, plain_way: bool) -> f32 {
    if metrics.listed {
        return metrics.listed_row;
    }
    if plain_way {
        return metrics.plain;
    }
    match crate::layout::layout_for(&filter.kinds) {
        crate::layout::Layout::Json => metrics.json,
        crate::layout::Layout::Everything => metrics.mixed,
        _ => metrics.plain,
    }
}

pub fn spread_px(row: &Listed) -> Option<f32> {
    crate::view::files_in(row)
        .map(|count| crate::spread::plain_open_px(usize::try_from(count).unwrap_or(usize::MAX)))
}

pub fn wears_cards(plain_way: bool) -> bool {
    !plain_way
}

pub fn reveal(top: f32, span: f32, scroll: f32, viewport: f32) -> f32 {
    if viewport <= 0.0 {
        return scroll;
    }
    let seen = -scroll;
    if top < seen {
        (EDGE - top).min(0.0)
    } else if top + span > seen + viewport {
        viewport - top - span - EDGE
    } else {
        scroll
    }
}

#[derive(Clone)]
pub struct Clock {
    offset_at: Rc<dyn Fn(i64) -> i64>,
    hours: cp_core::hours::Hours,
}

impl Clock {
    pub fn offset(&self, millis: i64) -> i64 {
        (self.offset_at)(millis)
    }

    pub fn hours(&self) -> &cp_core::hours::Hours {
        &self.hours
    }

    pub fn telling(self, hours: cp_core::hours::Hours) -> Self {
        Self { hours, ..self }
    }
}

const QUARTER: i64 = 15 * 60 * 1000;

pub fn by_the_quarter(clock: fn(i64) -> i64) -> Clock {
    let seen = std::cell::RefCell::new(std::collections::HashMap::new());
    Clock {
        offset_at: Rc::new(move |millis: i64| {
            *seen
                .borrow_mut()
                .entry(millis.div_euclid(QUARTER))
                .or_insert_with(|| clock(millis))
        }),
        hours: cp_core::hours::Hours::default(),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Heading {
    pub said: String,
    pub push: f32,
}

pub fn heading_in(cards: &slint::ModelRc<Card>, scroll: f32) -> Option<Heading> {
    cards
        .as_any()
        .downcast_ref::<Rows>()
        .and_then(|rows| rows.heading_at(scroll))
}

pub fn renew_in(cards: &slint::ModelRc<Card>, id: i64) -> bool {
    cards
        .as_any()
        .downcast_ref::<Rows>()
        .is_some_and(|rows| rows.renew(id))
}

pub struct Rows {
    store: Rc<Store>,
    filter: Filter,
    now: i64,
    metrics: Metrics,
    plain_way: bool,
    clock: Option<Clock>,
    rows: RefCell<Vec<Listed>>,
    meta: RefCell<cp_store::MetaByItem>,
    cards: RefCell<Vec<Option<Card>>>,
    tops: RefCell<Vec<f32>>,
    open: Cell<Option<usize>>,
    thumbless: RefCell<std::collections::HashSet<usize>>,
    next: RefCell<Option<Cursor>>,
    exhausted: Cell<bool>,
    loading: Cell<bool>,
    notify: ModelNotify,
    weak: RefCell<Weak<Rows>>,
    shelf: u64,
    shown: RefCell<Shown>,
}

#[derive(Default)]
struct Shown {
    held: crate::pictures::Held,
    pictures: std::collections::HashMap<i64, slint::Image>,
    epochs: std::collections::HashMap<i64, u64>,
    asked: std::collections::HashSet<i64>,
    broken: std::collections::HashSet<i64>,
}

impl Drop for Rows {
    fn drop(&mut self) {
        crate::pictures::unshelve(self.shelf);
    }
}

impl Rows {
    pub fn open(
        store: Rc<Store>,
        filter: Filter,
        now: i64,
        metrics: Metrics,
        plain_way: bool,
        clock: Option<Clock>,
    ) -> Rc<Self> {
        let rows = Rc::new(Self {
            store,
            filter,
            now,
            metrics,
            plain_way,
            clock,
            rows: RefCell::new(Vec::new()),
            meta: RefCell::new(cp_store::MetaByItem::new()),
            cards: RefCell::new(Vec::new()),
            tops: RefCell::new(vec![0.0]),
            open: Cell::new(None),
            thumbless: RefCell::new(std::collections::HashSet::new()),
            next: RefCell::new(None),
            exhausted: Cell::new(false),
            loading: Cell::new(false),
            notify: ModelNotify::default(),
            weak: RefCell::new(Weak::new()),
            shelf: crate::pictures::next_shelf(),
            shown: RefCell::new(Shown::default()),
        });
        *rows.weak.borrow_mut() = Rc::downgrade(&rows);
        crate::pictures::shelve(rows.shelf, Rc::downgrade(&rows));
        rows.load_page();
        rows
    }

    fn time_offset(&self) -> Option<&Clock> {
        self.clock
            .as_ref()
            .filter(|_| by_time(&self.filter, self.plain_way))
    }

    fn when(&self, row: &Listed, clock: &Clock) -> crate::age::When {
        let touched = crate::view::touched_of(row);
        crate::age::when_of(
            self.now,
            touched,
            clock.offset(self.now),
            clock.offset(touched),
        )
    }

    fn heads(&self, rows: &[Listed], index: usize) -> bool {
        let Some(clock) = self.time_offset() else {
            return heads_group(&self.filter, rows, index);
        };
        let Some(row) = rows.get(index) else {
            return false;
        };
        match index.checked_sub(1).and_then(|before| rows.get(before)) {
            Some(before) => self.when(before, clock) != self.when(row, clock),
            None => true,
        }
    }

    pub fn heading_at(&self, scroll: f32) -> Option<Heading> {
        if scroll <= 0.0 || self.filter.order != cp_store::Order::ByGroup {
            return None;
        }
        let rows = self.rows.borrow();
        let tops = self.tops.borrow();
        let below = tops.partition_point(|top| *top <= scroll);
        let at = below.checked_sub(1).filter(|at| *at < rows.len())?;
        if !crate::group::shown(&rows[at].group) {
            return None;
        }
        let head = (0..=at).rev().find(|index| self.heads(&rows, *index))?;
        let next = (at + 1..rows.len())
            .take_while(|index| {
                tops.get(*index)
                    .is_some_and(|top| *top < scroll + self.metrics.head)
            })
            .find(|index| self.heads(&rows, *index));
        let push = next
            .and_then(|index| tops.get(index))
            .map_or(0.0, |top| (top - scroll - self.metrics.head).min(0.0));
        Some(Heading {
            said: rows[head].group.clone(),
            push,
        })
    }

    pub fn reveal_of(&self, index: usize, scroll: f32, viewport: f32) -> Option<f32> {
        let (top, span) = self.span_of(index)?;
        let shown = reveal(top, span, scroll, viewport);
        let heads = self.heads(&self.rows.borrow(), index);
        if shown == scroll || top >= -scroll || heads || self.heading_at(-shown).is_none() {
            return Some(shown);
        }
        Some((EDGE + self.metrics.head - top).min(0.0))
    }

    pub fn loaded(&self) -> usize {
        self.rows.borrow().len()
    }

    pub fn index_of(&self, id: i64) -> Option<usize> {
        self.rows.borrow().iter().position(|row| row.id == id)
    }

    pub fn reach(&self, id: i64) -> Option<usize> {
        loop {
            if let Some(found) = self.index_of(id) {
                return Some(found);
            }
            if self.loaded() >= PAGE * REACHES_PAGES || self.load_page() == 0 {
                return None;
            }
        }
    }

    pub fn regrouped(&self, id: i64, left: Left) -> bool {
        let Some(index) = self.index_of(id) else {
            return false;
        };
        if let Some(row) = self.rows.borrow_mut().get_mut(index) {
            row.files = Some(left.files);
            row.preview = left.preview;
            row.kind = left.kind;
        }
        self.renew(id)
    }

    pub fn only_pinned(&self) -> bool {
        self.filter.pinned_only
    }

    pub fn pinned(&self, seen: Seen, on: bool) -> bool {
        let Some(index) = self.index_seen(seen) else {
            return false;
        };
        if let Some(row) = self.rows.borrow_mut().get_mut(index) {
            row.pinned = on;
        }
        self.renew(seen.id)
    }

    fn index_seen(&self, seen: Seen) -> Option<usize> {
        let rows = self.rows.borrow();
        rows.iter()
            .position(|row| row.id == seen.id && row.created_at == seen.created_at)
    }

    pub fn forget(&self, seen: Seen) -> Option<usize> {
        let index = self.index_seen(seen)?;
        self.open_at(self.open.get().filter(|open| *open != index));
        let (_, span) = self.span_of(index)?;
        self.rows.borrow_mut().remove(index);
        self.cards.borrow_mut().remove(index);
        self.meta.borrow_mut().remove(&seen.id);
        self.forget_picture(seen.id);
        {
            let mut tops = self.tops.borrow_mut();
            tops.remove(index + 1);
            for top in tops.iter_mut().skip(index + 1) {
                *top -= span;
            }
        }
        let moved_up = |at: usize| if at > index { at - 1 } else { at };
        self.open.set(self.open.get().map(moved_up));
        let thumbless = self.thumbless.take();
        self.thumbless.replace(
            thumbless
                .into_iter()
                .filter(|at| *at != index)
                .map(moved_up)
                .collect(),
        );
        self.let_go_of(index);
        self.settle_height(index);
        self.notify.row_removed(index, 1);
        for at in index..self.loaded() {
            self.notify.row_changed(at);
        }
        Some(index)
    }

    fn settle_height(&self, index: usize) {
        let height = if self.open.get() == Some(index) {
            self.open_of(index)
        } else {
            self.base_of(index)
        };
        self.resize(index, height);
    }

    pub fn renew(&self, id: i64) -> bool {
        let Some(index) = self.index_of(id) else {
            return false;
        };
        let thumb = match self.store.thumb_path(id) {
            Ok(thumb) => thumb,
            Err(why) => {
                crate::note::note(&format!("{id} could not be read again: {why}"));
                return false;
            }
        };
        let keys = with_private(meta_keys_for(&self.filter));
        match gathered(&self.store, &[id], &keys) {
            Ok(found) => {
                let mut meta = self.meta.borrow_mut();
                meta.remove(&id);
                meta.extend(found);
            }
            Err(why) => crate::note::note(&format!("{id} kept its old measures: {why}")),
        }
        if let Some(row) = self.rows.borrow_mut().get_mut(index) {
            row.thumb_path = thumb;
        }
        self.forget_picture(id);
        self.thumbless.borrow_mut().remove(&index);
        if let Some(slot) = self.cards.borrow_mut().get_mut(index) {
            *slot = None;
        }
        self.settle_height(index);
        self.notify.row_changed(index);
        true
    }

    pub fn open_at(&self, index: Option<usize>) {
        if self.open.get() == index {
            return;
        }
        if let Some(was) = self.open.get() {
            let back = self.base_of(was);
            self.resize(was, back);
        }
        self.open.set(index);
        if let Some(now) = index
            && !self.tall_at(now)
        {
            let open = self.open_of(now);
            self.resize(now, open);
        }
    }

    fn open_of(&self, index: usize) -> f32 {
        let rows = self.rows.borrow();
        let Some(row) = rows.get(index) else {
            return self.metrics.plain;
        };
        let head = if self.heads(&rows, index) {
            self.metrics.head
        } else {
            0.0
        };
        let thumb = row.thumb_path.is_some() && !self.thumbless.borrow().contains(&index);
        if wears_cards(self.plain_way) {
            return self.mixed_open(row, thumb) + head;
        }
        self.open_of_row(row) + head
    }

    fn mixed_open(&self, row: &Listed, thumb: bool) -> f32 {
        use cp_core::kind::Kind;
        let room = match row.kind {
            Some(Kind::Folder) => self.metrics.body_folder,
            Some(Kind::File) => self.metrics.body_papers,
            Some(Kind::Video | Kind::Audio) => self.metrics.body_media,
            _ => 0.0,
        };
        crate::view::mixed_open_px(row, thumb, self.now, room, self.metrics.shut_lines)
    }

    fn open_of_row(&self, row: &Listed) -> f32 {
        if wears_cards(self.plain_way) {
            return self.mixed_open(row, false);
        }
        if let Some(spread) = spread_px(row) {
            return spread;
        }
        if row.thumb_path.is_some() {
            return self.metrics.tall;
        }
        let lines = crate::view::open_lines_of(row, &body_of(row), self.now);
        let own = if wears_cards(self.plain_way) {
            self.body_room(row)
        } else {
            0.0
        };
        self.metrics.frame + lines as f32 * self.metrics.line + own
    }

    fn body_room(&self, row: &Listed) -> f32 {
        use cp_core::kind::Kind;
        let tall = match row.kind {
            Some(Kind::Json) => self.metrics.body_json,
            Some(Kind::Link) => self.metrics.body_link,
            Some(Kind::Folder) => self.metrics.body_folder,
            Some(Kind::File) => self.metrics.body_papers,
            Some(Kind::Video | Kind::Audio) => self.metrics.body_media,
            _ => 0.0,
        };
        if tall > 0.0 { tall + EDGE } else { 0.0 }
    }

    fn tall_at(&self, index: usize) -> bool {
        !wears_cards(self.plain_way)
            && !self.thumbless.borrow().contains(&index)
            && self
                .rows
                .borrow()
                .get(index)
                .is_some_and(|row| row.thumb_path.is_some() && spread_px(row).is_none())
    }

    fn base_of(&self, index: usize) -> f32 {
        let rows = self.rows.borrow();
        rows.get(index)
            .map_or(self.metrics.plain, |row| self.height_at(index, row))
    }

    pub fn row_at(&self, y: f32) -> Option<usize> {
        let below = self.tops.borrow().partition_point(|top| *top <= y);
        below.checked_sub(1).filter(|at| *at < self.loaded())
    }

    fn count_of(&self, total: i32) -> usize {
        let loaded = self.loaded();
        if self.exhausted.get() {
            loaded
        } else {
            usize::try_from(total).unwrap_or(0).max(loaded + 1)
        }
    }

    fn lines_tall(&self, cells: usize) -> f32 {
        crate::paired::lines_for(cells) as f32 * self.metrics.cell
    }

    pub fn standing(
        &self,
        grid: bool,
        first: usize,
        above: f32,
        visible: f32,
        total: i32,
    ) -> crate::rail::Standing {
        let count = self.count_of(total);
        if grid {
            return crate::rail::even_standing(self.lines_tall(count), visible, -above);
        }
        let tops = self.tops.borrow();
        let top = tops.get(first).copied().unwrap_or(0.0) - above;
        crate::rail::standing(&tops, count, visible, top)
    }

    pub fn aim(&self, grid: bool, share: f32, visible: f32, total: i32) -> crate::Aim {
        let count = self.count_of(total);
        let wanted = crate::rail::rows_wanted(count, share, AHEAD);
        for _ in 0..PAGES_A_STEP {
            if self.loaded() >= wanted || self.load_page() == 0 {
                break;
            }
        }
        let whole = self.loaded() >= wanted || self.exhausted.get();
        if grid {
            let loaded = (self.lines_tall(self.loaded()) - visible).max(0.0);
            let reach = (self.lines_tall(count) - visible).max(0.0);
            return crate::Aim {
                row: 0,
                into: 0.0,
                top: (reach * share).min(loaded),
                whole,
            };
        }
        let tops = self.tops.borrow();
        let top = crate::rail::top_for(&tops, count, visible, share);
        let row = tops.partition_point(|one| *one <= top).saturating_sub(1);
        crate::Aim {
            row: i32::try_from(row).unwrap_or(0),
            into: top - tops[row],
            top,
            whole,
        }
    }

    pub fn load_some(&self) -> bool {
        (0..PAGES_A_STEP).any(|_| self.exhausted.get() || self.load_page() == 0)
            || self.exhausted.get()
    }

    pub fn page_from(&self, from: usize, grid: bool, tall: f32, down: bool) -> usize {
        let last = self.loaded().saturating_sub(1);
        if grid {
            let step = 2 * ((tall / self.lines_tall(1)) as usize).max(1);
            return if down {
                (from + step).min(last)
            } else {
                from.saturating_sub(step)
            };
        }
        let tops = self.tops.borrow();
        let Some(&top) = tops.get(from) else {
            return last;
        };
        if down {
            let end = tops.get(from + 1).copied().unwrap_or(top) + tall;
            let reached = tops.partition_point(|one| *one <= end).saturating_sub(2);
            reached.max(from + 1).min(last)
        } else {
            let reached = tops.partition_point(|one| *one < top - tall);
            reached.min(from.saturating_sub(1))
        }
    }

    pub fn span_of(&self, index: usize) -> Option<(f32, f32)> {
        let tops = self.tops.borrow();
        let top = *tops.get(index)?;
        let next = *tops.get(index + 1)?;
        Some((top, next - top))
    }

    fn height_at(&self, index: usize, row: &Listed) -> f32 {
        let alive = row.thumb_path.is_some() && !self.thumbless.borrow().contains(&index);
        let shut = self.shut_of(index, alive);
        let rows = self.rows.borrow();
        if self.heads(&rows, index) {
            shut + self.metrics.head
        } else {
            shut
        }
    }

    fn shut_of(&self, index: usize, has_thumb: bool) -> f32 {
        let rows = self.rows.borrow();
        let Some(row) = rows.get(index) else {
            return self.metrics.plain;
        };
        if self.metrics.listed {
            return self.metrics.listed_row;
        }
        if wears_cards(self.plain_way) {
            return crate::view::face_for(row, has_thumb, self.metrics.shut_lines).shut_px();
        }
        if has_thumb {
            return self.metrics.tall;
        }
        if was_found(row) {
            return self.metrics.found;
        }
        self.shut_height()
    }

    fn open_of_row_with(&self, index: usize, has_thumb: bool) -> f32 {
        let rows = self.rows.borrow();
        let Some(row) = rows.get(index) else {
            return self.metrics.plain;
        };
        if wears_cards(self.plain_way) {
            return self.mixed_open(row, has_thumb);
        }
        if let Some(spread) = spread_px(row) {
            return spread;
        }
        if has_thumb {
            return self.metrics.tall;
        }
        let lines = crate::view::open_lines_of(row, &body_of(row), self.now);
        let own = if wears_cards(self.plain_way) {
            self.body_room(row)
        } else {
            0.0
        };
        self.metrics.frame + lines as f32 * self.metrics.line + own
    }

    fn shut_height(&self) -> f32 {
        shut_height_for(&self.filter, &self.metrics, self.plain_way)
    }

    fn resize(&self, index: usize, height: f32) {
        let mut tops = self.tops.borrow_mut();
        let (Some(&top), Some(&next)) = (tops.get(index), tops.get(index + 1)) else {
            return;
        };
        let delta = height - (next - top);
        if delta == 0.0 {
            return;
        }
        for top in tops.iter_mut().skip(index + 1) {
            *top += delta;
        }
    }

    fn load_page(&self) -> usize {
        if self.exhausted.get() {
            return 0;
        }
        let page = match self
            .store
            .list(&self.filter, PAGE, self.next.borrow().clone())
        {
            Ok(page) => page,
            Err(why) => {
                crate::note::note(&format!("la lista no se pudo leer: {why}"));
                self.exhausted.set(true);
                return 0;
            }
        };
        let added = page.rows.len();
        if page.next.is_none() {
            self.exhausted.set(true);
        }
        *self.next.borrow_mut() = page.next;
        let start = self.rows.borrow().len();
        self.cards.borrow_mut().extend((0..added).map(|_| None));
        let keys = with_private(meta_keys_for(&self.filter));
        let ids: Vec<i64> = page.rows.iter().map(|one| one.id).collect();
        match gathered(&self.store, &ids, &keys) {
            Ok(found) => self.meta.borrow_mut().extend(found),
            Err(why) => crate::note::note(&format!("los metadatos no se pudieron leer: {why}")),
        }
        self.rows.borrow_mut().extend(page.rows);
        {
            let rows = self.rows.borrow();
            let mut tops = self.tops.borrow_mut();
            let mut at = tops.last().copied().unwrap_or(0.0);
            for index in start..rows.len() {
                at += self.height_at(index, &rows[index]);
                tops.push(at);
            }
        }
        self.notify.row_added(start, added);
        added
    }

    fn drawable(&self, id: i64, path: &str) -> bool {
        !self.shown.borrow().broken.contains(&id) && std::path::Path::new(path).exists()
    }

    fn picture_of(&self, id: i64) -> Option<slint::Image> {
        let mut shown = self.shown.borrow_mut();
        let image = shown.pictures.get(&id).cloned()?;
        shown.held.touch(id);
        Some(image)
    }

    fn ask_for(&self, id: i64, path: &str) {
        let mut shown = self.shown.borrow_mut();
        if shown.pictures.contains_key(&id) || !shown.asked.insert(id) {
            return;
        }
        let epoch = shown.epochs.get(&id).copied().unwrap_or(0);
        drop(shown);
        crate::pictures::ask(crate::pictures::Asked {
            shelf: self.shelf,
            id,
            epoch,
            path: path.to_owned(),
        });
    }

    fn look_around(&self, index: usize) {
        let near: Vec<(i64, String)> = {
            let rows = self.rows.borrow();
            let shown = self.shown.borrow();
            let from = index.saturating_sub(crate::pictures::AROUND);
            let to = (index + crate::pictures::AROUND + 1).min(rows.len());
            rows.get(from..to)
                .unwrap_or_default()
                .iter()
                .filter(|row| !shown.broken.contains(&row.id))
                .filter_map(|row| Some((row.id, row.thumb_path.clone()?)))
                .collect()
        };
        for (id, path) in near {
            self.shown.borrow_mut().held.touch(id);
            self.ask_for(id, &path);
        }
    }

    fn forget_picture(&self, id: i64) {
        let mut shown = self.shown.borrow_mut();
        *shown.epochs.entry(id).or_insert(0) += 1;
        shown.pictures.remove(&id);
        shown.held.forget(id);
        shown.asked.remove(&id);
        shown.broken.remove(&id);
    }

    pub fn not_asked(&self, id: i64, epoch: u64) {
        let mut shown = self.shown.borrow_mut();
        if shown.epochs.get(&id).copied().unwrap_or(0) == epoch {
            shown.asked.remove(&id);
        }
    }

    pub fn landed(&self, id: i64, epoch: u64, drawn: Option<crate::pictures::Pixels>) {
        {
            let mut shown = self.shown.borrow_mut();
            if shown.epochs.get(&id).copied().unwrap_or(0) != epoch {
                return;
            }
            shown.asked.remove(&id);
        }
        let Some(index) = self.index_of(id) else {
            return;
        };
        let Some(pixels) = drawn else {
            self.shown.borrow_mut().broken.insert(id);
            self.let_go_of(index);
            self.notify.row_changed(index);
            return;
        };
        let bytes = pixels.as_bytes().len();
        let image = slint::Image::from_rgba8(pixels);
        let let_go = {
            let mut shown = self.shown.borrow_mut();
            let let_go = shown.held.hold(id, bytes, crate::pictures::held_at_most());
            for gone in &let_go {
                shown.pictures.remove(gone);
            }
            shown.pictures.insert(id, image.clone());
            let_go
        };
        for gone in let_go {
            if let Some(at) = self.index_of(gone) {
                self.let_go_of(at);
            }
        }
        let drawn_now = match self.cards.borrow_mut().get_mut(index) {
            Some(Some(card)) if card.has_thumb => {
                card.thumb = image;
                true
            }
            _ => false,
        };
        if drawn_now {
            self.notify.row_changed(index);
        }
    }

    fn let_go_of(&self, index: usize) {
        if let Some(slot) = self.cards.borrow_mut().get_mut(index) {
            *slot = None;
        }
    }

    fn needs_more(&self, index: usize) -> bool {
        !self.exhausted.get() && !self.loading.get() && index + AHEAD >= self.rows.borrow().len()
    }

    fn fetch_ahead(&self) {
        self.loading.set(true);
        let weak = self.weak.borrow().clone();
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            if let Some(rows) = weak.upgrade() {
                rows.load_page();
                rows.loading.set(false);
            }
        });
    }

    fn materialize(&self, index: usize) -> Option<Card> {
        let cached = self.cards.borrow().get(index).cloned().flatten();
        if let Some(card) = cached {
            return Some(card);
        }
        let rows = self.rows.borrow();
        let row = rows.get(index)?;
        let row_wanted_a_thumb = row.thumb_path.is_some();
        let heads = self.heads(&rows, index);
        let without_thumb = if heads { self.metrics.head } else { 0.0 }
            + if self.open.get() == Some(index) {
                self.open_of_row(row)
            } else if self.metrics.listed {
                self.metrics.listed_row
            } else if wears_cards(self.plain_way) {
                crate::view::face_for(row, false, self.metrics.shut_lines).shut_px()
            } else if was_found(row) {
                self.metrics.found
            } else {
                self.shut_height()
            };
        let meta = self.meta.borrow();
        let mut card = card_of(row, self.now, meta.get(&row.id), self.metrics.shut_lines);
        drop(meta);
        let language = crate::say::current();
        if let Some(clock) = self.time_offset() {
            let touched = crate::view::touched_of(row);
            card.age = crate::age::age_in_group(
                self.now,
                touched,
                clock.offset(self.now),
                clock.offset(touched),
                language,
                clock.hours(),
            )
            .into();
            if heads {
                card.heads_group = true;
                card.group_said = crate::age::when_said(self.when(row, clock), language).into();
            }
        } else if heads {
            card.heads_group = true;
            card.group_said = row.group.clone().into();
        }
        if let Some(path) = row
            .thumb_path
            .as_deref()
            .filter(|path| self.drawable(row.id, path))
        {
            match self.picture_of(row.id) {
                Some(image) => card.thumb = image,
                None => self.ask_for(row.id, path),
            }
        } else {
            card.has_thumb = false;
            let face = crate::view::face_for(row, false, self.metrics.shut_lines);
            let opened = crate::view::opened_for(row, face);
            card.face = face.as_str().into();
            card.shut_lines = face.lines();
            card.opened = opened.text.into();
            card.open_lines = opened.lines;
            card.more_said = opened.more.into();
        }
        drop(rows);
        if !card.has_thumb {
            if row_wanted_a_thumb {
                self.thumbless.borrow_mut().insert(index);
            }
            self.resize(index, without_thumb);
        }
        card.shut_px = self.shut_of(index, card.has_thumb);
        card.open_px = self.open_of_row_with(index, card.has_thumb);
        if let Some(slot) = self.cards.borrow_mut().get_mut(index) {
            *slot = Some(card.clone());
        }
        Some(card)
    }
}

impl Model for Rows {
    type Data = Card;

    fn row_count(&self) -> usize {
        self.rows.borrow().len()
    }

    fn row_data(&self, index: usize) -> Option<Card> {
        if self.needs_more(index) {
            self.fetch_ahead();
        }
        let card = self.materialize(index);
        self.look_around(index);
        card
    }

    fn set_row_data(&self, index: usize, card: Card) {
        if let Some(slot) = self.cards.borrow_mut().get_mut(index) {
            *slot = Some(card);
        }
        self.notify.row_changed(index);
    }

    fn model_tracker(&self) -> &dyn ModelTracker {
        &self.notify
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
#[path = "model_test.rs"]
mod tests;

#[cfg(test)]
#[path = "model_images_test.rs"]
mod images_tests;

#[cfg(test)]
#[path = "model_thumbs_test.rs"]
mod thumbs_tests;

#[cfg(test)]
#[path = "model_forget_test.rs"]
mod forget_tests;
