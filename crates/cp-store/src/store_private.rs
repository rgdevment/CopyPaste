use super::Store;
use crate::Result;
use cp_core::item::Item;

pub const PRIVATE: &str = "private";

pub const PRIVATE_FOR: i64 = 12 * 60 * 60 * 1_000;

const CLOCK_SLACK: i64 = 60 * 1_000;

impl Store {
    pub fn insert_private(
        &self,
        uuid: &str,
        item: &Item,
        preview: &str,
        created_at: i64,
    ) -> Result<i64> {
        self.inserted(uuid, item, preview, created_at, true)
    }

    pub fn is_private(&self, id: i64) -> Result<bool> {
        Ok(self.meta(id, PRIVATE)?.is_some())
    }

    pub(super) fn purge(&self, id: i64) -> Result<super::Gone> {
        let mut gone = super::Gone::default();
        gone.thumbs.extend(self.thumb_path(id)?);
        gone.and(self.release(id)?);
        self.db.execute("DELETE FROM items WHERE id = ?1", [id])?;
        Ok(gone)
    }

    pub fn expire_private(&self, now: i64) -> Result<usize> {
        let doomed = self.ids_where(
            "deleted_at IS NULL AND id IN (
                 SELECT item_id FROM item_meta
                 WHERE key = ?1
                   AND (CAST(value AS INTEGER) <= ?2 OR CAST(value AS INTEGER) > ?3)
             )",
            &[&PRIVATE, &(now - PRIVATE_FOR), &(now + CLOCK_SLACK)],
        )?;
        if doomed.is_empty() {
            return Ok(0);
        }
        let removed = self.erase_all(&doomed, now)?;
        self.checkpoint_briefly()?;
        Ok(removed)
    }
}

#[cfg(test)]
#[path = "store_private_test.rs"]
mod tests;
