use crate::Result;
use crate::seek::WORD_COLUMNS;
use cp_core::search::{INSIDE_FROM, Term, holds_inside, indexed_words, reaches_inside};
use memchr::memmem::Finder;
use rusqlite::{Connection, params};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;

pub(crate) const INSIDE_MOST: usize = 256;

const CLOCK_SLACK_MS: i64 = 5 * 60_000;

const CATCH_UP_FLOOR: usize = 64 * 1024;

pub(crate) struct Vocabulary {
    known: RefCell<Option<Known>>,
    most: Cell<usize>,
}

impl Default for Vocabulary {
    fn default() -> Self {
        Self {
            known: RefCell::new(None),
            most: Cell::new(INSIDE_MOST),
        }
    }
}

struct Known {
    stamp: (i64, u64),
    seen_id: i64,
    seen_at: i64,
    loaded: usize,
    text: String,
    starts: Vec<usize>,
    added: HashSet<String>,
}

impl Vocabulary {
    pub(crate) fn fill(&self, db: &Connection, terms: &mut [Term]) -> Result<()> {
        if !terms.iter().any(reaches_inside) {
            return Ok(());
        }
        let stamp = stamp_of(db)?;
        let mut held = self.known.borrow_mut();
        let current = held.as_ref().is_some_and(|known| known.stamp == stamp);
        if !current {
            let caught = match held.take() {
                Some(mut known) => known.catch_up(db, stamp)?.then_some(known),
                None => None,
            };
            *held = Some(match caught {
                Some(known) => known,
                None => Known::load(db, stamp)?,
            });
        }
        let Some(known) = held.as_ref() else {
            return Ok(());
        };
        for term in terms.iter_mut().filter(|term| reaches_inside(term)) {
            match known.holding(&term.text, self.most.get()) {
                Some(words) => term.inside = words,
                None => term.inside_wide = true,
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn set_most(&self, most: usize) {
        self.most.set(most);
    }
}

fn stamp_of(db: &Connection) -> Result<(i64, u64)> {
    let version: i64 = db.query_row("PRAGMA data_version", [], |row| row.get(0))?;
    Ok((version, db.total_changes()))
}

fn marks_of(db: &Connection) -> Result<(i64, i64)> {
    let (id, at): (i64, i64) = db.query_row(
        "SELECT COALESCE(MAX(id), 0), COALESCE(MAX(updated_at), 0) FROM items",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok((id, at.min(now_ms())))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
        })
}

impl Known {
    fn load(db: &Connection, stamp: (i64, u64)) -> Result<Self> {
        let (seen_id, seen_at) = marks_of(db)?;
        let mut known = Self {
            stamp,
            seen_id,
            seen_at,
            loaded: 0,
            text: String::new(),
            starts: Vec::new(),
            added: HashSet::new(),
        };
        let mut stmt = db.prepare(&format!(
            "SELECT DISTINCT term FROM temp.items_words
             WHERE col IN {WORD_COLUMNS} AND length(term) > ?1"
        ))?;
        let mut rows = stmt.query([INSIDE_FROM as i64])?;
        while let Some(row) = rows.next()? {
            let term: String = row.get(0)?;
            if holds_inside(&term) {
                known.push(&term);
            }
        }
        known.loaded = known.text.len();
        Ok(known)
    }

    fn catch_up(&mut self, db: &Connection, stamp: (i64, u64)) -> Result<bool> {
        let mut stmt = db.prepare_cached(
            "SELECT id, updated_at, search_text, search_label, search_app, search_ocr
             FROM items
             WHERE (id > ?1 OR updated_at >= ?2) AND deleted_at IS NULL",
        )?;
        let mut rows = stmt.query(params![self.seen_id, self.seen_at - CLOCK_SLACK_MS])?;
        let (mut seen_id, mut seen_at) = (self.seen_id, self.seen_at);
        while let Some(row) = rows.next()? {
            seen_id = seen_id.max(row.get(0)?);
            seen_at = seen_at.max(row.get(1)?);
            for column in 2..6 {
                let indexed: String = row.get(column)?;
                for word in indexed_words(&indexed).filter(|word| holds_inside(word)) {
                    if self.added.insert(word.to_owned()) {
                        self.push(word);
                    }
                }
            }
            if self.text.len() - self.loaded > (self.loaded / 4).max(CATCH_UP_FLOOR) {
                return Ok(false);
            }
        }
        self.stamp = stamp;
        self.seen_id = seen_id;
        self.seen_at = seen_at.min(now_ms());
        Ok(true)
    }

    fn push(&mut self, word: &str) {
        self.starts.push(self.text.len());
        self.text.push_str(word);
        self.text.push('\n');
    }

    fn word(&self, n: usize) -> &str {
        let from = self.starts[n];
        let to = self.starts.get(n + 1).map_or(self.text.len(), |next| *next);
        &self.text[from..to - 1]
    }

    fn holding(&self, fragment: &str, most: usize) -> Option<Vec<String>> {
        let finder = Finder::new(fragment.as_bytes());
        let bytes = self.text.as_bytes();
        let mut found = Vec::new();
        let mut seen = HashSet::new();
        let mut from = 0;
        while let Some(off) = finder.find(&bytes[from..]) {
            let at = from + off;
            let n = self.starts.partition_point(|start| *start <= at) - 1;
            if self.starts[n] == at {
                from = at + 1;
                continue;
            }
            let word = self.word(n);
            if seen.insert(word) {
                if found.len() == most {
                    return None;
                }
                found.push(word.to_owned());
            }
            from = self.starts.get(n + 1).map_or(bytes.len(), |next| *next);
        }
        found.sort_unstable();
        Some(found)
    }
}

#[cfg(test)]
#[path = "inside_test.rs"]
mod tests;
