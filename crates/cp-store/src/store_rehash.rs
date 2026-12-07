use super::Store;
use crate::Result;
use rusqlite::{Connection, OptionalExtension, params, params_from_iter};

pub const REHASH: &str = "rehash";

const PASS: &str = "provenance-left-out-of-identity";

pub(super) fn queue_once(db: &Connection) -> Result<usize> {
    db.execute_batch("BEGIN IMMEDIATE;")?;
    let queued = queued_once(db);
    let ended = if queued.is_ok() {
        db.execute_batch("COMMIT;")
    } else {
        db.execute_batch("ROLLBACK;")
    };
    if !db.is_autocommit() {
        let _ = db.execute_batch("ROLLBACK;");
    }
    let queued = queued?;
    ended?;
    Ok(queued)
}

fn queued_once(db: &Connection) -> Result<usize> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS store_passes (
                 name    TEXT    PRIMARY KEY,
                 done_at INTEGER NOT NULL
             );",
    )?;
    let done = db
        .query_row("SELECT 1 FROM store_passes WHERE name = ?1", [PASS], |_| {
            Ok(())
        })
        .optional()?
        .is_some();
    if done {
        return Ok(0);
    }
    let names = cp_core::identity::PROVENANCE;
    let marks = vec!["?"; names.len()].join(", ");
    let queued = db.execute(
        &format!(
            "INSERT OR IGNORE INTO pending_work (item_id, job)
                 SELECT DISTINCT f.item_id, '{REHASH}' FROM item_formats f
                 JOIN items i ON i.id = f.item_id
                 WHERE i.deleted_at IS NULL
                   AND (f.format IN ({marks}) OR lower(f.format) LIKE '%html%')"
        ),
        params_from_iter(names.iter()),
    )?;
    db.execute(
        "INSERT OR IGNORE INTO store_passes (name, done_at) VALUES (?1, strftime('%s', 'now') * 1000)",
        [PASS],
    )?;
    Ok(queued)
}

impl Store {
    pub fn rehash(&self, id: i64) -> Result<bool> {
        let Some(item) = self.item(id)? else {
            return Ok(false);
        };
        if !item.is_comparable() {
            return Ok(false);
        }
        let changed = self.db.execute(
            "UPDATE items SET content_hash = ?2 WHERE id = ?1 AND content_hash <> ?2",
            params![id, item.fingerprint() as i64],
        )?;
        Ok(changed > 0)
    }
}

#[cfg(test)]
#[path = "store_rehash_test.rs"]
mod tests;
