use super::{Policy, Store, Usage};
use crate::Result;
use cp_core::emptying::Span;
use cp_core::kind::Kind;
use rusqlite::Connection;
use rusqlite::types::ToSql;
use std::collections::{HashMap, HashSet};

const LOOSE_OF_KIND: &str = "kind = ?1 AND pinned = 0 AND deleted_at IS NULL";

pub(super) fn loose_within(span: Span) -> (String, Option<Box<dyn ToSql>>) {
    match span {
        Span::All => (super::LOOSE.to_owned(), None),
        Span::Since(cutoff) => (super::loose_since(), Some(Box::new(cutoff))),
        Span::Kind(kind) => (LOOSE_OF_KIND.to_owned(), Some(Box::new(kind.as_str()))),
    }
}

impl Store {
    pub fn clear_kind(&self, kind: Kind, at: i64) -> Result<usize> {
        let removed = self.erase_where(LOOSE_OF_KIND, &[&kind.as_str()], at)?;
        self.checkpoint_briefly()?;
        Ok(removed)
    }

    pub fn would_clear(&self, span: Span) -> Result<Usage> {
        let _still = self.db.unchecked_transaction()?;
        let doomed = self.loose_in(span)?.iter().map(|one| one.id).collect();
        self.weighed(doomed)
    }

    pub fn would_sweep(&self, policy: &Policy, private: Vec<i64>, now: i64) -> Result<Usage> {
        let _still = self.db.unchecked_transaction()?;
        let weights = Weights::of(&self.db)?;
        Ok(self.going(&weights, policy, private, now)?.usage())
    }

    pub fn would_sweep_beyond(
        &self,
        proposed: (&Policy, Vec<i64>),
        kept: (&Policy, Vec<i64>),
        now: i64,
    ) -> Result<(Usage, i64)> {
        let _still = self.db.unchecked_transaction()?;
        let weights = Weights::of(&self.db)?;
        let going = self.going(&weights, proposed.0, proposed.1, now)?;
        let anyway = self.going(&weights, kept.0, kept.1, now)?;
        let extra = going.gone.difference(&anyway.gone).count();
        Ok((going.usage(), counted(extra)))
    }

    pub(super) fn over_the_room(&self, limit: i64) -> Result<Vec<i64>> {
        self.make_room(&mut Leaving::from(&Weights::of(&self.db)?), limit)
    }

    fn going<'a>(
        &self,
        weights: &'a Weights,
        policy: &Policy,
        private: Vec<i64>,
        now: i64,
    ) -> Result<Leaving<'a>> {
        let mut leaving = Leaving::from(weights);
        for id in private
            .into_iter()
            .chain(self.past_their_rule(policy, now)?)
        {
            leaving.let_go(id);
        }
        if let Some(limit) = policy.bytes_at_most {
            self.make_room(&mut leaving, limit)?;
        }
        Ok(leaving)
    }

    fn make_room(&self, leaving: &mut Leaving<'_>, limit: i64) -> Result<Vec<i64>> {
        let mut doomed = Vec::new();
        if leaving.left <= limit {
            return Ok(doomed);
        }
        let oldest_first = format!(
            "{} ORDER BY MAX(modified_at, COALESCE(last_used_at, 0)), id",
            super::LOOSE
        );
        for id in self.ids_where(&oldest_first, &[])? {
            if leaving.left <= limit {
                break;
            }
            if leaving.let_go(id) {
                doomed.push(id);
            }
        }
        Ok(doomed)
    }

    fn weighed(&self, doomed: Vec<i64>) -> Result<Usage> {
        if doomed.is_empty() {
            return Ok(Usage { items: 0, bytes: 0 });
        }
        let weights = Weights::of(&self.db)?;
        let mut leaving = Leaving::from(&weights);
        for id in doomed {
            leaving.let_go(id);
        }
        Ok(leaving.usage())
    }
}

fn counted(items: usize) -> i64 {
    i64::try_from(items).unwrap_or(i64::MAX)
}

#[derive(Default)]
struct Weights {
    total: i64,
    inline: HashMap<i64, i64>,
    held: HashMap<i64, Vec<usize>>,
    blobs: Vec<Blob>,
}

struct Blob {
    owners: usize,
    bytes: i64,
}

impl Weights {
    fn of(db: &Connection) -> Result<Self> {
        let mut weights = Self::default();
        let mut known: HashMap<String, usize> = HashMap::new();
        let mut stmt = db.prepare(
            "SELECT item_id, inline_data IS NOT NULL, COALESCE(size_bytes, 0), digest
             FROM item_formats WHERE inline_data IS NOT NULL OR digest IS NOT NULL",
        )?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let (id, bytes): (i64, i64) = (row.get(0)?, row.get(2)?);
            if row.get(1)? {
                weights.total += bytes;
                *weights.inline.entry(id).or_default() += bytes;
            }
            if let Some(digest) = row.get::<_, Option<String>>(3)? {
                let at = *known.entry(digest).or_insert_with(|| {
                    weights.total += bytes;
                    weights.blobs.push(Blob { owners: 0, bytes });
                    weights.blobs.len() - 1
                });
                weights.blobs[at].owners += 1;
                weights.held.entry(id).or_default().push(at);
            }
        }
        Ok(weights)
    }
}

struct Leaving<'a> {
    weights: &'a Weights,
    owners: Vec<usize>,
    gone: HashSet<i64>,
    left: i64,
}

impl<'a> From<&'a Weights> for Leaving<'a> {
    fn from(weights: &'a Weights) -> Self {
        Self {
            weights,
            owners: weights.blobs.iter().map(|blob| blob.owners).collect(),
            gone: HashSet::new(),
            left: weights.total,
        }
    }
}

impl Leaving<'_> {
    fn let_go(&mut self, id: i64) -> bool {
        if !self.gone.insert(id) {
            return false;
        }
        self.left -= self.weights.inline.get(&id).copied().unwrap_or_default();
        for at in self.weights.held.get(&id).into_iter().flatten() {
            self.owners[*at] -= 1;
            if self.owners[*at] == 0 {
                self.left -= self.weights.blobs[*at].bytes;
            }
        }
        true
    }

    fn usage(&self) -> Usage {
        Usage {
            items: counted(self.gone.len()),
            bytes: self.weights.total - self.left,
        }
    }
}

#[cfg(test)]
#[path = "store_weighing_test.rs"]
mod tests;
