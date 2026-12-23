use super::Store;
use crate::Result;
use rusqlite::{Connection, OptionalExtension, params, params_from_iter};

pub const REHASH: &str = "rehash";

const PROVENANCE_PASS: &str = "provenance-left-out-of-identity";

const PLAIN_TEXT_PASS: &str = "plain-text-alone-is-identity";

const USUAL_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

pub(super) fn queue_once(db: &Connection) -> Result<usize> {
    if both_done(db) {
        return Ok(0);
    }
    db.busy_timeout(Store::INTERACTIVE_WAIT)?;
    let begun = db.execute_batch("BEGIN IMMEDIATE;");
    db.busy_timeout(USUAL_WAIT)?;
    begun?;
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

fn both_done(db: &Connection) -> bool {
    db.query_row(
        "SELECT COUNT(*) FROM store_passes WHERE name IN (?1, ?2)",
        [PROVENANCE_PASS, PLAIN_TEXT_PASS],
        |row| row.get::<_, i64>(0),
    )
    .is_ok_and(|done| done == 2)
}

fn queued_once(db: &Connection) -> Result<usize> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS store_passes (
                 name    TEXT    PRIMARY KEY,
                 done_at INTEGER NOT NULL
             );",
    )?;
    let provenance = cp_core::identity::PROVENANCE;
    let plain = cp_core::identity::PLAIN_TEXT;
    let mut queued = pass(
        db,
        PROVENANCE_PASS,
        &format!(
            "f.format IN ({}) OR lower(f.format) LIKE '%html%'",
            marks(provenance.len())
        ),
        provenance,
    )?;
    queued += pass(
        db,
        PLAIN_TEXT_PASS,
        &format!("f.format IN ({})", marks(plain.len())),
        plain,
    )?;
    Ok(queued)
}

fn marks(count: usize) -> String {
    vec!["?"; count].join(", ")
}

fn pass(db: &Connection, name: &str, formats_where: &str, names: &[&str]) -> Result<usize> {
    let done = db
        .query_row("SELECT 1 FROM store_passes WHERE name = ?1", [name], |_| {
            Ok(())
        })
        .optional()?
        .is_some();
    if done {
        return Ok(0);
    }
    let queued = db.execute(
        &format!(
            "INSERT OR IGNORE INTO pending_work (item_id, job)
                 SELECT DISTINCT f.item_id, '{REHASH}' FROM item_formats f
                 JOIN items i ON i.id = f.item_id
                 WHERE i.deleted_at IS NULL
                   AND ({formats_where})"
        ),
        params_from_iter(names.iter()),
    )?;
    db.execute(
        "INSERT OR IGNORE INTO store_passes (name, done_at) VALUES (?1, strftime('%s', 'now') * 1000)",
        [name],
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
