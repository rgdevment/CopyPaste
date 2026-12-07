use super::{PRIVATE, Store};
use crate::Result;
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

    pub fn knows_name(&self, uuid: &str) -> Result<bool> {
        Ok(self
            .db
            .query_row("SELECT 1 FROM items WHERE uuid = ?1", [uuid], |_| Ok(()))
            .optional()?
            .is_some())
    }
}
