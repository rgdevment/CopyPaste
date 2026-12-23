use super::{Gone, Store};
use crate::Result;
use cp_core::emptying::Span;
use rusqlite::OptionalExtension;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Seen {
    pub id: i64,
    pub created_at: i64,
    pub modified_at: i64,
}

const SEEN: &str = "SELECT id, created_at, modified_at FROM items";

fn seen_in(row: &rusqlite::Row<'_>) -> rusqlite::Result<Seen> {
    Ok(Seen {
        id: row.get(0)?,
        created_at: row.get(1)?,
        modified_at: row.get(2)?,
    })
}

impl Store {
    pub fn seen_of(&self, id: i64) -> Result<Option<Seen>> {
        Ok(self
            .db
            .query_row(
                &format!("{SEEN} WHERE id = ?1 AND deleted_at IS NULL"),
                [id],
                seen_in,
            )
            .optional()?)
    }

    pub fn loose_in(&self, span: Span) -> Result<Vec<Seen>> {
        let (condition, bound) = super::weighing::loose_within(span);
        let mut stmt = self.db.prepare(&format!("{SEEN} WHERE {condition}"))?;
        let rows = stmt.query_map(rusqlite::params_from_iter(bound), seen_in)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn on_the_same<T>(
        &self,
        seen: Seen,
        work: impl FnOnce(&Self) -> Result<T>,
    ) -> Result<Option<T>> {
        let transaction = self.writing()?;
        let same = self
            .seen_of(seen.id)?
            .is_some_and(|now| now.created_at == seen.created_at);
        if !same {
            return Ok(None);
        }
        let done = work(self)?;
        transaction.commit()?;
        Ok(Some(done))
    }

    pub fn mark_deleted(&self, id: i64, at: i64) -> Result<()> {
        let transaction = self.writing()?;
        let gone = self.erase(id, at)?;
        transaction.commit()?;
        self.tidy_after(&gone);
        Ok(())
    }

    pub fn delete_seen(&self, seen: Seen, at: i64) -> Result<bool> {
        let transaction = self.writing()?;
        if self.seen_of(seen.id)? != Some(seen) {
            return Ok(false);
        }
        let gone = self.erase(seen.id, at)?;
        transaction.commit()?;
        self.tidy_after(&gone);
        Ok(true)
    }

    pub fn clear_seen(&self, seen: &[Seen], at: i64) -> Result<usize> {
        self.clear_those(seen, at, |_| Ok(true))
    }

    pub fn forget_seen(&self, seen: &[Seen], at: i64) -> Result<usize> {
        self.clear_those(seen, at, |id| self.is_private(id))
    }

    fn clear_those(
        &self,
        seen: &[Seen],
        at: i64,
        still: impl Fn(i64) -> Result<bool>,
    ) -> Result<usize> {
        if seen.is_empty() {
            return Ok(0);
        }
        let wanted: HashSet<&Seen> = seen.iter().collect();
        let transaction = self.writing()?;
        let mut doomed = Vec::new();
        for now in self.loose_in(Span::All)? {
            if wanted.contains(&now) && still(now.id)? {
                doomed.push(now.id);
            }
        }
        let gone = self.erase_each(&doomed, at)?;
        transaction.commit()?;
        self.tidy_after(&gone);
        Ok(doomed.len())
    }

    fn tidy_after(&self, gone: &Gone) {
        let _ = self.forget(gone);
        let _ = self.checkpoint_briefly();
    }
}

#[cfg(test)]
#[path = "store_seen_test.rs"]
mod tests;
