use crate::Result;
use crate::store::Store;
use cp_core::kind::Kind;
use rusqlite::types::ToSql;
use rusqlite::{OptionalExtension, params, params_from_iter};

pub type MetaByItem = std::collections::HashMap<i64, std::collections::HashMap<String, String>>;

pub const THUMB_SIDE: &str = "thumb-side";
pub const RETHUMB: &str = "rethumb";
pub const OCR_ROUND: &str = "ocr-round";

impl Store {
    pub fn set_group(&self, id: i64, key: &str) -> Result<()> {
        self.raw().execute(
            "UPDATE items SET group_key = ?2 WHERE id = ?1 AND deleted_at IS NULL",
            params![id, key],
        )?;
        Ok(())
    }

    pub fn set_files(&self, id: i64, count: i64) -> Result<()> {
        self.raw().execute(
            "UPDATE items SET file_count = ?2
             WHERE id = ?1 AND file_count IS NOT ?2 AND deleted_at IS NULL",
            params![id, count],
        )?;
        Ok(())
    }

    pub fn ungrouped(&self, limit: usize) -> Result<Vec<(i64, Option<Kind>, String)>> {
        let mut stmt = self.raw().prepare(
            "SELECT id, kind, SUBSTR(preview_text, 1, 400) FROM items
             WHERE group_key = '' AND deleted_at IS NULL
               AND kind IN ('link', 'folder', 'file')
             ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([i64::try_from(limit).unwrap_or(i64::MAX)], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        Ok(rows
            .collect::<rusqlite::Result<Vec<_>>>()?
            .into_iter()
            .map(|(id, kind, preview)| (id, kind.as_deref().and_then(Kind::from_name), preview))
            .collect())
    }

    pub fn missing_meta(&self, kinds: &[&str], key: &str, limit: usize) -> Result<Vec<i64>> {
        if kinds.is_empty() {
            return Ok(Vec::new());
        }
        let marks = vec!["?"; kinds.len()].join(", ");
        let sql = format!(
            "SELECT id FROM items
             WHERE deleted_at IS NULL AND kind IN ({marks})
               AND NOT EXISTS (
                   SELECT 1 FROM item_meta
                   WHERE item_id = items.id AND key = ?
               )
             ORDER BY modified_at DESC LIMIT ?"
        );
        let mut bound: Vec<Box<dyn ToSql>> = Vec::with_capacity(kinds.len() + 2);
        for kind in kinds {
            bound.push(Box::new((*kind).to_owned()));
        }
        bound.push(Box::new(key.to_owned()));
        bound.push(Box::new(i64::try_from(limit).unwrap_or(i64::MAX)));
        let mut stmt = self.raw().prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(bound.iter()), |row| row.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn set_meta(&self, id: i64, key: &str, value: &str) -> Result<()> {
        self.raw().execute(
            "INSERT INTO item_meta (item_id, key, value)
             SELECT id, ?2, ?3 FROM items WHERE id = ?1 AND deleted_at IS NULL
             ON CONFLICT(item_id, key) DO UPDATE SET value = excluded.value",
            params![id, key, value],
        )?;
        Ok(())
    }

    pub fn meta(&self, id: i64, key: &str) -> Result<Option<String>> {
        Ok(self
            .raw()
            .query_row(
                "SELECT value FROM item_meta WHERE item_id = ?1 AND key = ?2",
                params![id, key],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn all_meta(&self, id: i64) -> Result<Vec<(String, String)>> {
        let mut stmt = self
            .raw()
            .prepare("SELECT key, value FROM item_meta WHERE item_id = ?1 ORDER BY key")?;
        let rows = stmt.query_map([id], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn meta_for(&self, ids: &[i64], keys: &[&str]) -> Result<MetaByItem> {
        if ids.is_empty() || keys.is_empty() {
            return Ok(MetaByItem::new());
        }
        let marks = |how_many: usize| vec!["?"; how_many].join(", ");
        let sql = format!(
            "SELECT item_id, key, value FROM item_meta
             WHERE item_id IN ({}) AND key IN ({})",
            marks(ids.len()),
            marks(keys.len())
        );
        let mut bound: Vec<Box<dyn ToSql>> = Vec::with_capacity(ids.len() + keys.len());
        for id in ids {
            bound.push(Box::new(*id));
        }
        for key in keys {
            bound.push(Box::new((*key).to_owned()));
        }
        let mut stmt = self.raw().prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(bound.iter()), |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        let mut found = MetaByItem::new();
        for row in rows {
            let (id, key, value) = row?;
            found.entry(id).or_default().insert(key, value);
        }
        Ok(found)
    }

    pub fn enqueue(&self, id: i64, job: &str) -> Result<()> {
        self.raw().execute(
            "INSERT OR IGNORE INTO pending_work (item_id, job)
             SELECT id, ?2 FROM items WHERE id = ?1 AND deleted_at IS NULL",
            params![id, job],
        )?;
        Ok(())
    }

    pub fn land_thumb(
        &self,
        id: i64,
        content: i64,
        (path, side): (&str, u32),
        job: &str,
        at: i64,
    ) -> Result<bool> {
        let transaction = self.writing()?;
        let changed = self.raw().execute(
            "UPDATE items SET thumb_path = ?3, updated_at = ?4
             WHERE id = ?1 AND content_hash = ?2 AND deleted_at IS NULL",
            params![id, content, path, at],
        )?;
        if changed == 0 {
            return Ok(false);
        }
        self.set_meta(id, THUMB_SIDE, &side.to_string())?;
        self.work_done(id, job)?;
        transaction.commit()?;
        Ok(true)
    }

    pub fn queue_rethumbs(&self, side: u32, made_before: u32) -> Result<usize> {
        let queued = self.raw().execute(
            "INSERT OR IGNORE INTO pending_work (item_id, job)
             SELECT i.id, ?1
             FROM items i
             WHERE i.thumb_path IS NOT NULL
               AND i.deleted_at IS NULL
               AND i.kind IS NOT 'audio'
               AND COALESCE(
                     (SELECT m.value FROM item_meta m WHERE m.item_id = i.id AND m.key = ?2),
                     ?3
                   ) <> ?4
             ON CONFLICT(item_id, job) DO UPDATE
             SET attempts = 0, last_error = NULL, not_before = 0
             WHERE pending_work.attempts >= ?5",
            params![
                RETHUMB,
                THUMB_SIDE,
                made_before.to_string(),
                side.to_string(),
                Self::MAX_ATTEMPTS
            ],
        )?;
        Ok(queued)
    }

    pub fn take_pending(&self, job: &str, now: i64, limit: usize) -> Result<Vec<i64>> {
        let mut stmt = self.raw().prepare(
            "SELECT w.item_id
             FROM pending_work w
             JOIN items i ON i.id = w.item_id
             WHERE w.job = ?1 AND w.not_before <= ?2 AND i.deleted_at IS NULL
               AND w.attempts < ?4
             ORDER BY i.modified_at DESC
             LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![job, now, limit as i64, Self::MAX_ATTEMPTS], |row| {
            row.get(0)
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn work_done(&self, id: i64, job: &str) -> Result<()> {
        self.raw().execute(
            "DELETE FROM pending_work WHERE item_id = ?1 AND job = ?2",
            params![id, job],
        )?;
        Ok(())
    }

    pub const MAX_ATTEMPTS: i64 = 3;

    pub fn work_failed(&self, id: i64, job: &str, why: &str, retry_at: i64) -> Result<bool> {
        self.raw().execute(
            "UPDATE pending_work
             SET attempts = attempts + 1, last_error = ?3, not_before = ?4
             WHERE item_id = ?1 AND job = ?2",
            params![id, job, why, retry_at],
        )?;
        let attempts: i64 = self
            .raw()
            .query_row(
                "SELECT attempts FROM pending_work WHERE item_id = ?1 AND job = ?2",
                params![id, job],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or(0);
        Ok(attempts < Self::MAX_ATTEMPTS)
    }
}

#[cfg(test)]
#[path = "enrich_test.rs"]
mod tests;
