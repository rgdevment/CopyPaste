use super::{Gone, PRIVATE, Store};
use crate::{Error, Result};
use cp_core::item::Item;
use rusqlite::{OptionalExtension, params};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    pub id: i64,
    pub private: bool,
}

impl Store {
    pub fn find_by_hash(&self, item: &Item) -> Result<Option<i64>> {
        if !item.is_comparable() {
            return Ok(None);
        }
        let hash = item.fingerprint() as i64;
        Ok(self
            .db
            .query_row(
                "SELECT id FROM items WHERE content_hash = ?1 AND deleted_at IS NULL LIMIT 1",
                [hash],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn find_kept(&self, item: &Item) -> Result<Option<Found>> {
        if !item.is_comparable() {
            return Ok(None);
        }
        let hash = item.fingerprint() as i64;
        Ok(self
            .db
            .query_row(
                "SELECT id, EXISTS (
                     SELECT 1 FROM item_meta WHERE item_id = items.id AND key = ?2
                 ) AS private
                 FROM items
                 WHERE content_hash = ?1 AND deleted_at IS NULL
                 ORDER BY private ASC, id DESC
                 LIMIT 1",
                params![hash, PRIVATE],
                |row| {
                    Ok(Found {
                        id: row.get(0)?,
                        private: row.get(1)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn restyle(&self, id: i64, item: &Item, at: i64) -> Result<()> {
        if self.blobs.is_none()
            && let Some((format, size)) = item.oversized_format()
        {
            return Err(Error::NeedsBlobStore { format, size });
        }
        let rows = self.rows_of(item)?;
        let previous = Gone {
            thumbs: Vec::new(),
            digests: self.blobs_of(id)?,
        };
        let transaction = self.db.unchecked_transaction()?;
        let changed = self.db.execute(
            "UPDATE items SET content_hash = ?2, updated_at = ?3
             WHERE id = ?1 AND deleted_at IS NULL",
            params![id, item.fingerprint() as i64, at],
        )?;
        if changed == 0 {
            return Err(Error::NoSuchItem { id });
        }
        self.db
            .execute("DELETE FROM item_formats WHERE item_id = ?1", [id])?;
        self.write_rows(id, &rows)?;
        transaction.commit()?;
        self.forget(&previous)?;
        Ok(())
    }

    pub fn knows_name(&self, uuid: &str) -> Result<bool> {
        Ok(self
            .db
            .query_row("SELECT 1 FROM items WHERE uuid = ?1", [uuid], |_| Ok(()))
            .optional()?
            .is_some())
    }
}
