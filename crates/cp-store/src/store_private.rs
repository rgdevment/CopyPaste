use super::Store;
use crate::Result;
use cp_core::item::Item;
use rusqlite::params;

pub const PRIVATE: &str = "private";

pub const PRIVATE_WINDOW: &str = "private-window";

pub const PRIVATE_FOR: i64 = 12 * 60 * 60 * 1_000;

const CLOCK_SLACK: i64 = 60 * 1_000;

const PAST_PRIVATE: &str = "deleted_at IS NULL AND id IN (
     SELECT item_id FROM item_meta
     WHERE key = ?1
       AND (CAST(value AS INTEGER) <= ?2 OR CAST(value AS INTEGER) > ?3)
 )";

fn private_bounds(now: i64, lasts: Option<i64>) -> (Option<i64>, i64) {
    (lasts.map(|lasts| now - lasts), now + CLOCK_SLACK)
}

impl Store {
    pub fn insert_private(
        &self,
        uuid: &str,
        item: &Item,
        preview: &str,
        created_at: i64,
        window: Option<&str>,
    ) -> Result<i64> {
        self.inserted(uuid, item, preview, created_at, Some(window))
    }

    pub(super) fn mark_private(&self, id: i64, at: i64, window: Option<&str>) -> Result<()> {
        self.db.execute(
            "INSERT INTO item_meta (item_id, key, value) VALUES (?1, ?2, ?3)",
            params![id, PRIVATE, at.to_string()],
        )?;
        if let Some(window) = window {
            self.db.execute(
                "INSERT INTO item_meta (item_id, key, value) VALUES (?1, ?2, ?3)",
                params![id, PRIVATE_WINDOW, window],
            )?;
        }
        Ok(())
    }

    pub fn is_private(&self, id: i64) -> Result<bool> {
        Ok(self.meta(id, PRIVATE)?.is_some())
    }

    pub fn make_regular(&self, id: i64) -> Result<bool> {
        let changed = self.db.execute(
            "DELETE FROM item_meta WHERE item_id = ?1 AND key IN (?2, ?3)",
            params![id, PRIVATE, PRIVATE_WINDOW],
        )?;
        Ok(changed > 0)
    }

    pub(super) fn purge(&self, id: i64) -> Result<super::Gone> {
        let mut gone = super::Gone::default();
        gone.thumbs.extend(self.thumb_path(id)?);
        gone.and(self.release(id)?);
        self.db.execute("DELETE FROM items WHERE id = ?1", [id])?;
        Ok(gone)
    }

    pub fn expire_private(&self, now: i64, lasts: Option<i64>) -> Result<usize> {
        let (since, until) = private_bounds(now, lasts);
        let removed = self.erase_where(PAST_PRIVATE, &[&PRIVATE, &since, &until], now)?;
        if removed > 0 {
            self.checkpoint_briefly()?;
        }
        Ok(removed)
    }

    pub fn past_private(&self, now: i64, lasts: Option<i64>) -> Result<Vec<i64>> {
        let (since, until) = private_bounds(now, lasts);
        self.ids_where(PAST_PRIVATE, &[&PRIVATE, &since, &until])
    }

    pub fn private_left(&self, still_open: impl Fn(&str) -> bool) -> Result<Vec<i64>> {
        Ok(self
            .private_windows()?
            .into_iter()
            .filter(|(_, window)| !still_open(window))
            .map(|(id, _)| id)
            .collect())
    }

    pub fn private_windows(&self) -> Result<Vec<(i64, String)>> {
        let mut stmt = self.db.prepare(
            "SELECT m.item_id, m.value FROM item_meta m
             JOIN items i ON i.id = m.item_id
             WHERE m.key = ?1 AND i.deleted_at IS NULL
               AND EXISTS (SELECT 1 FROM item_meta p WHERE p.item_id = m.item_id AND p.key = ?2)",
        )?;
        let rows = stmt.query_map(params![PRIVATE_WINDOW, PRIVATE], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn forget_private(&self, ids: &[i64], now: i64) -> Result<usize> {
        if ids.is_empty() {
            return Ok(0);
        }
        let listed = format!(
            "[{}]",
            ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
        );
        let removed = self.erase_where(
            "pinned = 0 AND deleted_at IS NULL
             AND id IN (SELECT value FROM json_each(?2))
             AND id IN (SELECT item_id FROM item_meta WHERE key = ?1)",
            &[&PRIVATE, &listed],
            now,
        )?;
        if removed > 0 {
            self.checkpoint_briefly()?;
        }
        Ok(removed)
    }
}

#[cfg(test)]
#[path = "store_private_test.rs"]
mod tests;
