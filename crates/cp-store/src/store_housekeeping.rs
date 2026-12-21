use super::{Gone, Store};
use crate::Result;

impl Store {
    pub fn open_beside(path: &std::path::Path, blobs: &std::path::Path) -> Result<Self> {
        let mut store = Self::open(path)?;
        store.blobs = Some(crate::Blobs::at(blobs)?);
        Ok(store)
    }

    pub fn sweep(&self, policy: &Policy, now: i64) -> Result<Swept> {
        let mut swept = self.enforce(policy, now)?;
        swept.orphans = self.collect_orphans()?;
        swept.truncated = self.checkpoint()?;
        self.vacuum_step(VACUUM_PAGES)?;
        Ok(swept)
    }

    pub fn sweep_thumbs(&self, dir: &std::path::Path) -> Result<usize> {
        let kept = self.referenced_thumbs()?;
        let mut removed = 0;
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Ok(0);
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !entry.file_type().is_ok_and(|kind| kind.is_file()) {
                continue;
            }
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if kept.contains(name) || crate::blobs::is_fresh(&path) {
                continue;
            }
            crate::blobs::remove_at(&path)?;
            removed += 1;
        }
        Ok(removed)
    }

    fn referenced_thumbs(&self) -> Result<std::collections::HashSet<String>> {
        let mut stmt = self.db.prepare(
            "SELECT thumb_path FROM items WHERE thumb_path IS NOT NULL AND deleted_at IS NULL",
        )?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        let mut kept = std::collections::HashSet::new();
        for said in rows {
            let said = said?;
            if let Some(name) = std::path::Path::new(&said)
                .file_name()
                .and_then(|name| name.to_str())
            {
                kept.insert(name.to_owned());
            }
        }
        Ok(kept)
    }

    fn collect_orphans(&self) -> Result<usize> {
        let Some(blobs) = &self.blobs else {
            return Ok(0);
        };
        let referenced = self.referenced_blobs()?;
        blobs.sweep(&|digest| referenced.contains(digest))
    }

    fn enforce(&self, policy: &Policy, now: i64) -> Result<Swept> {
        let mut swept = Swept::default();
        if let Some(grace) = policy.broken_for {
            swept.broken = self.purge_broken_before(now - grace)?;
        }
        if !policy.rules.is_empty() {
            swept.expired = self.expire_by_rules(policy, now)?;
        } else if let Some(age) = policy.keep_for {
            swept.expired = self.expire(now - age, now)?;
        }
        if let Some(keep) = policy.keep_at_most {
            swept.over_count = self.erase_where(
                &format!(
                    "pinned = 0 AND deleted_at IS NULL ORDER BY MAX(modified_at, COALESCE(last_used_at, 0)), id
                     LIMIT MAX({} - ?1, 0)",
                    super::LIVE
                ),
                &[&keep],
                now,
            )?;
        }
        if let Some(limit) = policy.bytes_at_most {
            swept.over_bytes = self.evict_until_under(limit, now)?;
        }
        Ok(swept)
    }

    fn expire_by_rules(&self, policy: &Policy, now: i64) -> Result<usize> {
        if self.past_their_rule(policy, now)?.is_empty() {
            return Ok(0);
        }
        let transaction = self.writing()?;
        let doomed = self.past_their_rule(policy, now)?;
        let gone = self.erase_each(&doomed, now)?;
        transaction.commit()?;
        self.forget(&gone)?;
        Ok(doomed.len())
    }

    pub fn held(&self) -> Result<Vec<Held>> {
        let mut stmt = self.db.prepare(&format!(
            "SELECT items.kind, NULLIF(items.app_source, ''), COUNT(*), COALESCE(SUM({ITEM_BYTES}), 0)
             FROM items WHERE items.deleted_at IS NULL AND items.broken_since IS NULL
             GROUP BY items.kind, items.search_app"
        ))?;
        let rows = stmt.query_map([], |row| {
            Ok(Held {
                kind: row.get(0)?,
                app: row.get(1)?,
                items: row.get(2)?,
                bytes: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn would_expire(&self, policy: &Policy, now: i64) -> Result<Held> {
        let doomed = self.past_their_rule(policy, now)?;
        let mut held = Held::default();
        let mut stmt = self.db.prepare(&format!(
            "SELECT {ITEM_BYTES} FROM items WHERE items.id = ?1"
        ))?;
        for id in doomed {
            held.items += 1;
            held.bytes += stmt.query_row([id], |row| row.get::<_, i64>(0))?;
        }
        Ok(held)
    }

    fn past_their_rule(&self, policy: &Policy, now: i64) -> Result<Vec<i64>> {
        let mut stmt = self.db.prepare(
            "SELECT id, NULLIF(app_source, ''), kind, MAX(modified_at, COALESCE(last_used_at, 0))
             FROM items WHERE pinned = 0 AND deleted_at IS NULL",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })?;
        let mut doomed = Vec::new();
        for row in rows {
            let (id, app, kind, touched) = row?;
            let kind = kind.as_deref().and_then(cp_core::kind::Kind::from_name);
            if policy.lets_go(app.as_deref(), kind, touched, now) {
                doomed.push(id);
            }
        }
        Ok(doomed)
    }

    fn evict_until_under(&self, limit: i64, at: i64) -> Result<usize> {
        let mut evicted = 0;
        let mut left = usize::MAX;
        loop {
            let usage = self.usage()?.bytes;
            if usage <= limit {
                return Ok(evicted);
            }
            let candidates = self.eviction_candidates()?;
            if candidates.len() >= left {
                return Ok(evicted);
            }
            left = candidates.len();
            let mut freed = 0;
            let mut gone = Gone::default();
            let transaction = self.db.unchecked_transaction()?;
            for (id, bytes) in candidates {
                gone.and(self.erase(id, at)?);
                evicted += 1;
                freed += bytes;
                if freed >= usage - limit {
                    break;
                }
            }
            transaction.commit()?;
            self.forget(&gone)?;
        }
    }

    fn eviction_candidates(&self) -> Result<Vec<(i64, i64)>> {
        let mut stmt = self.db.prepare(
            "SELECT items.id, COALESCE(SUM(COALESCE(LENGTH(f.inline_data), f.size_bytes, 0)), 0)
             FROM items LEFT JOIN item_formats f
               ON f.item_id = items.id AND (f.inline_data IS NOT NULL OR f.digest IS NOT NULL)
             WHERE items.pinned = 0 AND items.deleted_at IS NULL
             GROUP BY items.id
             ORDER BY MAX(items.modified_at, COALESCE(items.last_used_at, 0)), items.id",
        )?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn referenced_blobs(&self) -> Result<std::collections::HashSet<String>> {
        let mut stmt = self
            .db
            .prepare("SELECT DISTINCT digest FROM item_formats WHERE digest IS NOT NULL")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Policy {
    pub keep_for: Option<i64>,
    pub keep_at_most: Option<i64>,
    pub bytes_at_most: Option<i64>,
    pub broken_for: Option<i64>,
    pub rules: Vec<cp_core::keeping::Rule>,
    pub booted_at: Option<i64>,
}

const ITEM_BYTES: &str =
    "(SELECT COALESCE(SUM(COALESCE(LENGTH(f.inline_data), f.size_bytes, 0)), 0)
     FROM item_formats f WHERE f.item_id = items.id
       AND (f.inline_data IS NOT NULL OR f.digest IS NOT NULL))";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Held {
    pub kind: Option<String>,
    pub app: Option<String>,
    pub items: i64,
    pub bytes: i64,
}

pub const A_DAY: i64 = 24 * 60 * 60 * 1_000;

const VACUUM_PAGES: u32 = 256;

const _: () = assert!(VACUUM_PAGES > 0);

impl Policy {
    pub fn keeping(days: Option<u16>, quota_mb: Option<u32>) -> Self {
        Self {
            keep_for: days
                .filter(|days| *days > 0)
                .map(|days| i64::from(days) * A_DAY),
            keep_at_most: None,
            bytes_at_most: quota_mb
                .filter(|mb| *mb > 0)
                .map(|mb| i64::from(mb) * 1024 * 1024),
            broken_for: None,
            rules: Vec::new(),
            booted_at: None,
        }
    }

    #[must_use]
    pub fn lets_go(
        &self,
        app: Option<&str>,
        kind: Option<cp_core::kind::Kind>,
        touched: i64,
        now: i64,
    ) -> bool {
        let lasts = cp_core::keeping::keeping(&self.rules, app, kind);
        cp_core::keeping::cutoff(lasts, now, self.keep_for, self.booted_at)
            .is_some_and(|cut| touched < cut)
    }

    #[must_use]
    pub fn ruled_by(self, rules: Vec<cp_core::keeping::Rule>, booted_at: Option<i64>) -> Self {
        Self {
            rules,
            booted_at,
            ..self
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Swept {
    pub broken: usize,
    pub expired: usize,
    pub over_count: usize,
    pub over_bytes: usize,
    pub orphans: usize,
    pub truncated: bool,
}
