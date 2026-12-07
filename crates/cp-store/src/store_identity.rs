use super::{PRIVATE, Store};
use crate::Result;
use cp_core::item::Item;
use rusqlite::{OptionalExtension, params};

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

    pub fn find_kept(&self, item: &Item, private: bool) -> Result<Option<i64>> {
        if !item.is_comparable() {
            return Ok(None);
        }
        let hash = item.fingerprint() as i64;
        let among = if private { "EXISTS" } else { "NOT EXISTS" };
        Ok(self
            .db
            .query_row(
                &format!(
                    "SELECT id FROM items
                     WHERE content_hash = ?1 AND deleted_at IS NULL
                       AND {among} (
                           SELECT 1 FROM item_meta WHERE item_id = items.id AND key = ?2
                       )
                     LIMIT 1"
                ),
                params![hash, PRIVATE],
                |row| row.get(0),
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
