use crate::inside::Vocabulary;
use crate::seek::{rank_of, teach, terms_for};
use crate::{Error, Result};
use cp_core::item::{Item, Payload};
use cp_core::kind::Kind;
use cp_core::search::{Excerpt, Term, fold, searchable};
use cp_core::stem::{Language, Stems};
use rusqlite::types::ToSql;
use rusqlite::{
    Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior, params,
    params_from_iter,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoundIn {
    Text,
    Label,
    App,
    Ocr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snippet {
    pub found_in: FoundIn,
    pub excerpt: Excerpt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub id: i64,
    pub modified_at: i64,
    pub created_at: i64,
    pub kind: Option<Kind>,
    pub preview: String,
    pub app: Option<String>,
    pub label: Option<String>,
    pub color: i64,
    pub thumb_path: Option<String>,
    pub paste_count: i64,
    pub last_used_at: Option<i64>,
    pub broken_since: Option<i64>,
    pub pinned: bool,
    pub group: String,
    pub files: Option<i64>,
    pub snippet: Option<Snippet>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursor {
    order: Order,
    rank: String,
    key: String,
    id: i64,
}

impl Cursor {
    pub fn encode(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            self.order.as_str(),
            self.rank,
            self.key,
            self.id
        )
    }

    pub fn decode(text: &str) -> Option<Cursor> {
        let (name, rest) = text.split_once(':')?;
        let order = Order::from_name(name)?;
        let (rank, rest) = rest.split_once(':')?;
        rank.parse::<f64>().ok()?;
        let (key, id) = rest.rsplit_once(':')?;
        if order != Order::ByGroup && key.parse::<i64>().is_err() {
            return None;
        }
        Some(Cursor {
            order,
            rank: rank.to_owned(),
            key: key.to_owned(),
            id: id.parse().ok()?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Page {
    pub rows: Vec<Listed>,
    pub next: Option<Cursor>,
}

pub(crate) const LIVE: &str = "((SELECT COUNT(*) FROM items)
     - (SELECT COUNT(*) FROM items WHERE deleted_at IS NOT NULL))";

pub const TOUCHED: &str = "MAX(items.modified_at, COALESCE(items.last_used_at, 0))";

pub(crate) const LOOSE: &str = "pinned = 0 AND deleted_at IS NULL";

pub(crate) fn loose_since() -> String {
    format!("{TOUCHED} >= ?1 AND items.pinned = 0 AND items.deleted_at IS NULL")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Order {
    #[default]
    Recent,
    MostPasted,
    LastUsed,
    ByGroup,
}

impl Order {
    pub const ALL: [Order; 4] = [
        Order::Recent,
        Order::MostPasted,
        Order::LastUsed,
        Order::ByGroup,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Order::Recent => "recent",
            Order::MostPasted => "most-pasted",
            Order::LastUsed => "last-used",
            Order::ByGroup => "by-group",
        }
    }

    pub fn from_name(name: &str) -> Option<Order> {
        Order::ALL.into_iter().find(|order| order.as_str() == name)
    }

    fn key(self) -> &'static str {
        match self {
            Order::Recent => TOUCHED,
            Order::MostPasted => "items.paste_count",
            Order::LastUsed => "COALESCE(items.last_used_at, -1)",
            Order::ByGroup => "items.group_key",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Broken {
    #[default]
    Hidden,
    Shown,
    Only,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter {
    pub query: Option<String>,
    pub label_query: Option<String>,
    pub tags: Vec<String>,
    pub kinds: Vec<Kind>,
    pub exclude_kinds: Vec<Kind>,
    pub apps: Vec<String>,
    pub exclude_apps: Vec<String>,
    pub colors: Vec<i64>,
    pub pinned_only: bool,
    pub since: Option<i64>,
    pub broken: Broken,
    pub order: Order,
    pub without: Vec<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facet {
    pub kind: Kind,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppCount {
    pub app: String,
    pub count: i64,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Gone {
    pub(crate) thumbs: Vec<String>,
    pub(crate) digests: Vec<String>,
}

impl Gone {
    fn and(&mut self, other: Gone) {
        self.thumbs.extend(other.thumbs);
        self.digests.extend(other.digests);
    }
}

pub struct Store {
    db: Connection,
    blobs: Option<crate::Blobs>,
    exposure: Restricted,
    vocabulary: Vocabulary,
}

impl Store {
    pub fn raw(&self) -> &Connection {
        &self.db
    }

    pub fn blobs(&self) -> Option<&crate::Blobs> {
        self.blobs.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn set_inside_most(&self, most: usize) {
        self.vocabulary.set_most(most);
    }

    pub fn in_memory() -> Result<Self> {
        let db = Connection::open_in_memory()?;
        crate::schema::create(&db)?;
        teach(&db)?;
        Ok(Self {
            db,
            blobs: None,
            exposure: Restricted::Mode(0o600),
            vocabulary: Vocabulary::default(),
        })
    }

    pub fn open(path: &std::path::Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(Error::Io)?;
            restrict(parent, 0o700)?;
        }
        let db = Connection::open(path)?;
        crate::schema::refuse_future(&db)?;
        crate::schema::create(&db)?;
        crate::schema::migrate(&db)?;
        teach(&db)?;
        let _ = rehash::queue_once(&db);
        let exposure = restrict(path, 0o600)?;
        for side in sidecars(path) {
            if side.exists() {
                restrict(&side, 0o600)?;
            }
        }
        let blobs = path
            .parent()
            .map(|parent| crate::Blobs::at(&parent.join("blobs")))
            .transpose()?;
        Ok(Self {
            db,
            blobs,
            exposure,
            vocabulary: Vocabulary::default(),
        })
    }

    pub fn join(path: &std::path::Path) -> Result<Self> {
        let db = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_URI
                | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        crate::schema::refuse_future(&db)?;
        crate::schema::joined(&db)?;
        teach(&db)?;
        let exposure = restrict(path, 0o600)?;
        let blobs = path
            .parent()
            .map(|parent| crate::Blobs::at(&parent.join("blobs")))
            .transpose()?;
        Ok(Self {
            db,
            blobs,
            exposure,
            vocabulary: Vocabulary::default(),
        })
    }

    pub fn exposure(&self) -> Restricted {
        self.exposure
    }

    pub fn checkpoint(&self) -> Result<bool> {
        let busy: i64 = self
            .db
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))?;
        Ok(busy == 0)
    }

    pub const INTERACTIVE_WAIT: std::time::Duration = std::time::Duration::from_millis(50);

    pub(crate) fn checkpoint_briefly(&self) -> Result<bool> {
        self.briefly(Self::checkpoint)
    }

    pub(crate) fn briefly<T>(&self, work: impl FnOnce(&Self) -> Result<T>) -> Result<T> {
        let usual: u32 = self
            .db
            .query_row("PRAGMA busy_timeout", [], |row| row.get(0))?;
        self.db.busy_timeout(Self::INTERACTIVE_WAIT)?;
        let done = work(self);
        self.db
            .busy_timeout(std::time::Duration::from_millis(usual.into()))?;
        done
    }

    pub fn checkpoint_passive(&self) -> Result<i64> {
        let (_, _, written): (i64, i64, i64) =
            self.db
                .query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?))
                })?;
        Ok(written)
    }

    pub fn autocheckpoint(&self) -> Result<i64> {
        Ok(self
            .db
            .query_row("PRAGMA wal_autocheckpoint", [], |row| row.get(0))?)
    }

    pub fn without_autocheckpoint(&self) -> Result<()> {
        self.db.execute_batch("PRAGMA wal_autocheckpoint = 0;")?;
        Ok(())
    }

    pub fn vacuum_step(&self, pages: u32) -> Result<()> {
        self.db
            .execute_batch(&format!("PRAGMA incremental_vacuum({pages});"))?;
        Ok(())
    }

    pub fn insert_text(&self, uuid: &str, text: &str, created_at: i64) -> Result<i64> {
        if cp_core::item::placement(text.len()) == cp_core::item::Placement::Refused {
            return Err(Error::TooBig { size: text.len() });
        }
        let hash = Item::plain(text).fingerprint() as i64;
        let kind = cp_core::kind::classify_text(text).as_str();
        let searched = searchable(text);
        let stems = stems_for(text, None, None);
        self.db.execute(
            "INSERT INTO items (uuid, kind, preview_text, created_at, modified_at, updated_at,
                                content_hash, search_text, search_stems_en, search_stems_es)
             VALUES (?1, ?6, ?2, ?3, ?3, ?3, ?4, ?5, ?7, ?8)",
            params![
                uuid,
                head_of(text),
                created_at,
                hash,
                searched,
                kind,
                stems.english,
                stems.spanish
            ],
        )?;
        Ok(self.db.last_insert_rowid())
    }

    pub fn reactivate(&self, id: i64, at: i64) -> Result<()> {
        self.db.execute(
            "UPDATE items SET modified_at = ?2, updated_at = ?2
             WHERE id = ?1 AND deleted_at IS NULL",
            params![id, at],
        )?;
        Ok(())
    }

    pub fn record_paste(&self, id: i64, at: i64) -> Result<()> {
        self.db.execute(
            "UPDATE items
             SET last_used_at = ?2, updated_at = ?2, paste_count = paste_count + 1
             WHERE id = ?1 AND deleted_at IS NULL",
            params![id, at],
        )?;
        Ok(())
    }

    pub fn set_color(&self, id: i64, color: i64, at: i64) -> Result<()> {
        self.db.execute(
            "UPDATE items SET card_color = ?2, updated_at = ?3
             WHERE id = ?1 AND deleted_at IS NULL",
            params![id, color, at],
        )?;
        Ok(())
    }

    pub fn paste_count(&self, id: i64) -> Result<i64> {
        Ok(self
            .db
            .query_row("SELECT paste_count FROM items WHERE id = ?1", [id], |row| {
                row.get(0)
            })?)
    }

    pub fn set_ocr_text(&self, id: i64, text: &str, at: i64) -> Result<()> {
        let Some(had) = self.originals(id)? else {
            return Ok(());
        };
        let stems = stems_for(&had.preview, had.label.as_deref(), Some(text));
        self.db.execute(
            "UPDATE items SET ocr_text = ?2, search_ocr = ?3, updated_at = ?4,
                              search_stems_en = ?5, search_stems_es = ?6
             WHERE id = ?1 AND deleted_at IS NULL",
            params![id, text, searchable(text), at, stems.english, stems.spanish],
        )?;
        Ok(())
    }

    pub fn ocr_text(&self, id: i64) -> Result<Option<String>> {
        Ok(self
            .db
            .query_row(
                "SELECT COALESCE(ocr_text, search_ocr) FROM items
                 WHERE id = ?1 AND deleted_at IS NULL",
                [id],
                |row| row.get::<_, String>(0),
            )
            .optional()?
            .filter(|text| !text.is_empty()))
    }

    pub fn content_stamp(&self, id: i64) -> Result<Option<(i64, i64)>> {
        Ok(self
            .db
            .query_row(
                "SELECT content_hash, length(COALESCE(ocr_text, search_ocr, '')) FROM items
                 WHERE id = ?1 AND deleted_at IS NULL",
                [id],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
            )
            .optional()?)
    }

    pub fn pending_ocr(&self, round: &str, file_lists: &[&str], limit: usize) -> Result<Vec<i64>> {
        let marks = vec!["?"; file_lists.len().max(1)].join(", ");
        let sql = format!(
            "SELECT i.id FROM items i
             WHERE i.kind = 'image' AND i.search_ocr = '' AND i.deleted_at IS NULL
               AND COALESCE(
                     (SELECT m.value FROM item_meta m WHERE m.item_id = i.id AND m.key = ?),
                     ''
                   ) <> ?
               AND NOT EXISTS (
                     SELECT 1 FROM item_formats f
                     WHERE f.item_id = i.id AND f.format IN ({marks})
                   )
             ORDER BY i.modified_at DESC
             LIMIT ?"
        );
        let mut bound: Vec<Box<dyn ToSql>> = vec![
            Box::new(crate::enrich::OCR_ROUND.to_owned()),
            Box::new(round.to_owned()),
        ];
        if file_lists.is_empty() {
            bound.push(Box::new(Option::<String>::None));
        }
        for one in file_lists {
            bound.push(Box::new((*one).to_owned()));
        }
        bound.push(Box::new(i64::try_from(limit).unwrap_or(i64::MAX)));
        let mut stmt = self.db.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(bound.iter()), |row| row.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn set_label(&self, id: i64, label: Option<&str>, at: i64) -> Result<bool> {
        let stems = match self.originals(id)? {
            Some(had) => stems_for(&had.preview, label, had.ocr.as_deref()),
            None => Stems::default(),
        };
        let rows = self.db.execute(
            "UPDATE items SET label = ?2, search_label = ?3, updated_at = ?4,
                              search_stems_en = ?5, search_stems_es = ?6
             WHERE id = ?1 AND deleted_at IS NULL",
            params![
                id,
                label,
                label.map(searchable).unwrap_or_default(),
                at,
                stems.english,
                stems.spanish
            ],
        )?;
        Ok(rows > 0)
    }

    pub fn label_of(&self, id: i64) -> Result<Option<String>> {
        let said: Option<Option<String>> = self
            .db
            .query_row(
                "SELECT label FROM items WHERE id = ?1 AND deleted_at IS NULL",
                [id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(said.flatten())
    }

    pub fn set_source(&self, id: i64, app: &str, at: i64) -> Result<()> {
        self.db.execute(
            "UPDATE items SET app_source = ?2, search_app = ?3, updated_at = ?4
             WHERE id = ?1 AND deleted_at IS NULL",
            params![id, app, fold(app), at],
        )?;
        Ok(())
    }

    fn erase(&self, id: i64, at: i64) -> Result<Gone> {
        if self.is_private(id)? {
            return self.purge(id);
        }
        let mut gone = Gone::default();
        gone.thumbs.extend(self.thumb_path(id)?);
        self.empty(id, at)?;
        gone.and(self.release(id)?);
        Ok(gone)
    }

    pub fn thumb_path(&self, id: i64) -> Result<Option<String>> {
        Ok(self
            .db
            .query_row("SELECT thumb_path FROM items WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .optional()?
            .flatten()
            .map(|said| self.at_home(said)))
    }

    fn release(&self, id: i64) -> Result<Gone> {
        let gone = Gone {
            thumbs: Vec::new(),
            digests: self.blobs_of(id)?,
        };
        self.db
            .execute("DELETE FROM item_formats WHERE item_id = ?1", [id])?;
        self.db
            .execute("DELETE FROM item_meta WHERE item_id = ?1", [id])?;
        self.db
            .execute("DELETE FROM pending_work WHERE item_id = ?1", [id])?;
        Ok(gone)
    }

    pub(crate) fn forget(&self, gone: &Gone) -> Result<()> {
        for path in &gone.thumbs {
            let _ = crate::blobs::remove_at(std::path::Path::new(path));
        }
        let Some(blobs) = &self.blobs else {
            return Ok(());
        };
        let mut failed = None;
        for digest in &gone.digests {
            if self.blob_is_referenced(digest)? {
                continue;
            }
            if let Err(why) = blobs.remove_if_settled(digest) {
                failed = Some(why);
            }
        }
        failed.map_or(Ok(()), Err)
    }

    fn ids_where(&self, condition: &str, bound: &[&dyn ToSql]) -> Result<Vec<i64>> {
        let mut stmt = self
            .db
            .prepare(&format!("SELECT id FROM items WHERE {condition}"))?;
        let rows = stmt.query_map(bound, |row| row.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub(crate) fn erase_where(
        &self,
        condition: &str,
        bound: &[&dyn ToSql],
        at: i64,
    ) -> Result<usize> {
        if self.ids_where(condition, bound)?.is_empty() {
            return Ok(0);
        }
        let transaction = self.writing()?;
        let doomed = self.ids_where(condition, bound)?;
        let gone = self.erase_each(&doomed, at)?;
        transaction.commit()?;
        self.forget(&gone)?;
        Ok(doomed.len())
    }

    pub(crate) fn writing(&self) -> Result<Transaction<'_>> {
        Ok(Transaction::new_unchecked(
            &self.db,
            TransactionBehavior::Immediate,
        )?)
    }

    fn erase_each(&self, ids: &[i64], at: i64) -> Result<Gone> {
        let mut gone = Gone::default();
        for id in ids {
            gone.and(self.erase(*id, at)?);
        }
        Ok(gone)
    }

    pub(crate) fn blobs_of(&self, id: i64) -> Result<Vec<String>> {
        let mut stmt = self
            .db
            .prepare("SELECT digest FROM item_formats WHERE item_id = ?1 AND digest IS NOT NULL")?;
        let rows = stmt.query_map([id], |row| row.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn blob_is_referenced(&self, digest: &str) -> Result<bool> {
        let count: i64 = self.db.query_row(
            "SELECT COUNT(*) FROM item_formats WHERE digest = ?1",
            [digest],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn payload_of(&self, id: i64, format: &str) -> Result<Option<Vec<u8>>> {
        let found: Option<(Option<Vec<u8>>, Option<String>)> = self
            .db
            .query_row(
                "SELECT inline_data, digest FROM item_formats
                 WHERE item_id = ?1 AND format = ?2",
                params![id, format],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        match found {
            Some((Some(bytes), _)) => Ok(Some(bytes)),
            Some((None, Some(digest))) => match &self.blobs {
                Some(blobs) => blobs.get(&digest),
                None => Ok(None),
            },
            _ => Ok(None),
        }
    }

    pub fn changed_since(&self, version: i64) -> Result<Vec<String>> {
        let mut stmt = self
            .db
            .prepare("SELECT uuid FROM items WHERE updated_at > ?1 ORDER BY updated_at")?;
        let rows = stmt.query_map([version], |row| row.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn insert_item(
        &self,
        uuid: &str,
        item: &Item,
        preview: &str,
        created_at: i64,
    ) -> Result<i64> {
        self.inserted(uuid, item, preview, created_at, None)
    }

    fn inserted(
        &self,
        uuid: &str,
        item: &Item,
        preview: &str,
        created_at: i64,
        private: Option<Option<&str>>,
    ) -> Result<i64> {
        if self.blobs.is_none()
            && let Some(oversized) = item.oversized_format()
        {
            return Err(Error::NeedsBlobStore {
                format: oversized.0,
                size: oversized.1,
            });
        }
        let hash = item.fingerprint() as i64;
        let kind = item.kind.map(|k| k.as_str());
        let rows = self.rows_of(item)?;
        let stems = stems_for(preview, None, None);
        // the first write reaches the search index, which reads: without the lock it fails at once
        let transaction = self.writing()?;
        self.db.execute(
            "INSERT INTO items (uuid, kind, preview_text, created_at, modified_at, updated_at,
                                content_hash, search_text, search_stems_en, search_stems_es)
             VALUES (?1, ?2, ?3, ?4, ?4, ?4, ?5, ?6, ?7, ?8)",
            params![
                uuid,
                kind,
                head_of(preview),
                created_at,
                hash,
                searchable(preview),
                stems.english,
                stems.spanish
            ],
        )?;
        let id = self.db.last_insert_rowid();
        self.write_rows(id, &rows)?;
        if let Some(window) = private {
            self.mark_private(id, created_at, window)?;
        }
        transaction.commit()?;
        Ok(id)
    }

    pub fn insert_full(
        &self,
        uuid: &str,
        item: &Item,
        preview: &str,
        created_at: i64,
        more: &More<'_>,
    ) -> Result<i64> {
        if self.blobs.is_none()
            && let Some(oversized) = item.oversized_format()
        {
            return Err(Error::NeedsBlobStore {
                format: oversized.0,
                size: oversized.1,
            });
        }
        let hash = item.fingerprint() as i64;
        let kind = item.kind.map(|k| k.as_str());
        let rows = self.rows_of(item)?;
        let modified = more.modified_at.unwrap_or(created_at).max(created_at);
        let touched = more.touched_at.unwrap_or(modified);
        let stems = stems_for(preview, more.label, None);
        self.all_or_nothing(|| {
            self.db.execute(
                "INSERT INTO items (uuid, kind, preview_text, created_at, modified_at, updated_at,
                                content_hash, search_text, app_source, search_app,
                                label, search_label, card_color, pinned, paste_count,
                                broken_since, last_used_at, came_at, search_stems_en,
                                search_stems_es)
             VALUES (?1, ?2, ?3, ?4, ?5, ?16, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?17,
                     ?18, ?19, ?20)",
                params![
                    uuid,
                    kind,
                    head_of(preview),
                    created_at,
                    modified,
                    hash,
                    searchable(preview),
                    more.app,
                    more.app.map(fold).unwrap_or_default(),
                    more.label,
                    more.label.map(searchable).unwrap_or_default(),
                    more.color,
                    i64::from(more.pinned),
                    more.pastes.max(0),
                    more.broken,
                    touched,
                    more.used_at,
                    more.came_at,
                    stems.english,
                    stems.spanish
                ],
            )?;
            let id = self.db.last_insert_rowid();
            self.write_rows(id, &rows)?;
            for (key, value) in more.meta {
                self.set_meta(id, key, value)?;
            }
            for job in more.jobs {
                self.enqueue(id, job)?;
            }
            Ok(id)
        })
    }

    pub fn all_or_nothing<T>(&self, work: impl FnOnce() -> Result<T>) -> Result<T> {
        // whoever opened a transaction around this one already waited
        let alone = self.db.is_autocommit();
        let transaction = alone.then(|| self.writing()).transpose()?;
        let point = Point::open(&self.db, "batch")?;
        let out = work()?;
        point.keep()?;
        if let Some(transaction) = transaction {
            transaction.commit()?;
        }
        Ok(out)
    }

    pub(crate) fn rows_of(&self, item: &Item) -> Result<Vec<FormatRow>> {
        let mut rows = Vec::with_capacity(item.formats.len());
        for format in &item.formats {
            let (inline, blob, size) = match &format.payload {
                Payload::Inline(bytes) => (Some(bytes.clone()), None, Some(bytes.len() as i64)),
                Payload::Blob(bytes) => {
                    let digest = match &self.blobs {
                        Some(blobs) => Some(blobs.put(bytes)?),
                        None => None,
                    };
                    (None, digest, Some(bytes.len() as i64))
                }
                Payload::TooBig { size } => (None, None, Some(*size as i64)),
                Payload::Announced { size } => (None, None, size.map(|s| s as i64)),
                Payload::Absent => (None, None, None),
            };
            rows.push(FormatRow {
                id: format.id.clone(),
                size,
                inline,
                blob,
            });
        }
        Ok(rows)
    }

    pub(crate) fn write_rows(&self, id: i64, rows: &[FormatRow]) -> Result<()> {
        for row in rows {
            self.db.execute(
                "INSERT INTO item_formats (item_id, format, size_bytes, inline_data, digest)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, row.id, row.size, row.inline, row.blob],
            )?;
        }
        Ok(())
    }

    pub fn update_text(&self, id: i64, text: &str, at: i64) -> Result<()> {
        let payload = Payload::stored(text.as_bytes().to_vec());
        if let Payload::TooBig { size } = payload {
            return Err(Error::TooBig { size });
        }
        let edited = Item {
            kind: Some(cp_core::kind::classify_text(text)),
            formats: vec![cp_core::item::Format {
                id: cp_core::item::SYNTHETIC_TEXT.into(),
                payload,
            }],
        };
        if self.blobs.is_none() && edited.needs_blob_store() {
            let (format, size) = edited.oversized_format().expect("it just said so");
            return Err(Error::NeedsBlobStore { format, size });
        }
        let rows = self.rows_of(&edited)?;
        let label = self.originals(id)?.and_then(|had| had.label);
        let stems = stems_for(text, label.as_deref(), None);
        let transaction = self.writing()?;
        let changed = self.db.execute(
            "UPDATE items
             SET kind = ?2, preview_text = ?3, search_text = ?4, search_ocr = '',
                 ocr_text = NULL, content_hash = ?5, thumb_path = NULL, broken_since = NULL,
                 updated_at = ?6, search_stems_en = ?7, search_stems_es = ?8
             WHERE id = ?1 AND deleted_at IS NULL",
            params![
                id,
                edited.kind.map(|kind| kind.as_str()),
                head_of(text),
                searchable(text),
                edited.fingerprint() as i64,
                at,
                stems.english,
                stems.spanish
            ],
        )?;
        if changed == 0 {
            return Err(Error::NoSuchItem { id });
        }
        let previous = Gone {
            thumbs: Vec::new(),
            digests: self.blobs_of(id)?,
        };
        self.db
            .execute("DELETE FROM item_formats WHERE item_id = ?1", [id])?;
        self.db.execute(
            &format!(
                "DELETE FROM item_meta WHERE item_id = ?1 AND key NOT IN (?2, ?3)
                 AND NOT {BY_HAND}"
            ),
            params![id, PRIVATE, PRIVATE_WINDOW],
        )?;
        self.db
            .execute("DELETE FROM pending_work WHERE item_id = ?1", [id])?;
        self.write_rows(id, &rows)?;
        transaction.commit()?;
        self.forget(&previous)?;
        self.checkpoint_briefly()?;
        Ok(())
    }

    pub fn item(&self, id: i64) -> Result<Option<Item>> {
        let mut stmt = self.db.prepare(
            "SELECT i.kind, f.format, f.size_bytes, f.inline_data, f.digest
             FROM items i LEFT JOIN item_formats f ON f.item_id = i.id
             WHERE i.id = ?1 AND i.deleted_at IS NULL ORDER BY f.format",
        )?;
        let rows = stmt.query_map([id], |row| {
            Ok((
                row.get::<_, Option<String>>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<i64>>(2)?,
                row.get::<_, Option<Vec<u8>>>(3)?,
                row.get::<_, Option<String>>(4)?,
            ))
        })?;
        let mut found = None;
        for row in rows {
            let (kind, format, size, inline, blob) = row?;
            let item = found.get_or_insert_with(|| Item {
                kind: kind.and_then(|name| Kind::from_name(&name)),
                formats: Vec::new(),
            });
            let Some(format) = format else {
                continue;
            };
            let payload = match (inline, blob, size) {
                (Some(bytes), _, _) => Payload::Inline(bytes),
                (None, Some(digest), _) => match self
                    .blobs
                    .as_ref()
                    .and_then(|blobs| blobs.get(&digest).ok().flatten())
                {
                    Some(bytes) => Payload::Blob(bytes),
                    None => Payload::Announced {
                        size: size.map(|s| s as usize),
                    },
                },
                (None, None, Some(size)) => Payload::Announced {
                    size: Some(size as usize),
                },
                (None, None, None) => Payload::Absent,
            };
            item.formats.push(cp_core::item::Format {
                id: format,
                payload,
            });
        }
        Ok(found)
    }

    pub fn formats_of(&self, id: i64) -> Result<Vec<String>> {
        let mut stmt = self
            .db
            .prepare("SELECT format FROM item_formats WHERE item_id = ?1 ORDER BY format")?;
        let rows = stmt.query_map([id], |row| row.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn mark_broken(&self, id: i64, at: i64) -> Result<()> {
        self.db.execute(
            "UPDATE items SET broken_since = ?2
             WHERE id = ?1 AND broken_since IS NULL AND deleted_at IS NULL",
            params![id, at],
        )?;
        Ok(())
    }

    pub fn purge_broken_before(&self, cutoff: i64) -> Result<usize> {
        let broken = "broken_since IS NOT NULL AND broken_since < ?1 AND pinned = 0";
        if self.ids_where(broken, &[&cutoff])?.is_empty() {
            return Ok(0);
        }
        let transaction = self.writing()?;
        let doomed = self.ids_where(broken, &[&cutoff])?;
        let mut gone = Gone::default();
        for id in &doomed {
            gone.and(self.release(*id)?);
            self.db.execute("DELETE FROM items WHERE id = ?1", [id])?;
        }
        transaction.commit()?;
        self.forget(&gone)?;
        self.checkpoint_briefly()?;
        Ok(doomed.len())
    }

    pub fn mark_present(&self, id: i64) -> Result<()> {
        self.db
            .execute("UPDATE items SET broken_since = NULL WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn set_pinned(&self, id: i64, pinned: bool, at: i64) -> Result<()> {
        let point = Point::open(&self.db, "pinning")?;
        if pinned {
            self.make_regular(id)?;
        }
        self.db.execute(
            "UPDATE items SET pinned = ?2, updated_at = ?3
             WHERE id = ?1 AND deleted_at IS NULL",
            params![id, i64::from(pinned), at],
        )?;
        point.keep()?;
        Ok(())
    }

    pub fn set_thumb(&self, id: i64, path: Option<&str>, at: i64) -> Result<()> {
        self.db.execute(
            "UPDATE items SET thumb_path = ?2, updated_at = ?3
             WHERE id = ?1 AND deleted_at IS NULL",
            params![id, path, at],
        )?;
        Ok(())
    }

    pub fn came_from_the_former(&self) -> Result<crate::legacy::Came> {
        let (count, still, when) = self.db.query_row(
            "SELECT COUNT(*), SUM(deleted_at IS NULL), MIN(came_at) FROM items
             WHERE came_at IS NOT NULL",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get::<_, Option<i64>>(1)?.unwrap_or(0),
                    row.get::<_, Option<i64>>(2)?,
                ))
            },
        )?;
        Ok(crate::legacy::Came { count, still, when })
    }

    pub fn count(&self) -> Result<i64> {
        Ok(self
            .db
            .query_row(&format!("SELECT {LIVE}"), [], |row| row.get(0))?)
    }

    pub fn count_matching(&self, filter: &Filter) -> Result<i64> {
        let Some(terms) = terms_for(&self.db, &self.vocabulary, filter)? else {
            return Ok(0);
        };
        let Some(clauses) = Clauses::of(filter, &terms, true, true) else {
            return Ok(0);
        };
        let sql = format!("SELECT COUNT(*) {}", clauses.source());
        Ok(self
            .db
            .query_row(&sql, params_from_iter(clauses.bound.iter()), |row| {
                row.get(0)
            })?)
    }

    pub fn list(&self, filter: &Filter, limit: usize, after: Option<Cursor>) -> Result<Page> {
        let Some(terms) = terms_for(&self.db, &self.vocabulary, filter)? else {
            return Ok(Page::default());
        };
        let Some(mut clauses) = Clauses::of(filter, &terms, true, true) else {
            return Ok(Page::default());
        };
        let key = filter.order.key();
        let rank = rank_of(&terms);
        if let Some(rank) = &rank {
            let ahead: Vec<Box<dyn ToSql>> = rank
                .bound
                .iter()
                .map(|expression| Box::new(expression.clone()) as Box<dyn ToSql>)
                .collect();
            clauses.bound.splice(0..0, ahead);
        }
        let grouped = filter.order == Order::ByGroup && rank.is_none();
        let resumed = after.is_some();
        if let Some(cursor) = after {
            if cursor.order != filter.order {
                return Err(Error::WrongCursor {
                    cursor: cursor.order.as_str(),
                    order: filter.order.as_str(),
                });
            }
            if rank.is_some() {
                let at: f64 = cursor.rank.parse().unwrap_or(f64::MIN);
                clauses.bound.push(Box::new(at));
                clauses.bound.push(Box::new(at));
            } else if !grouped {
                clauses
                    .conditions
                    .push(format!("({key} < ? OR ({key} = ? AND items.id < ?))"));
            }
            if grouped {
                clauses.bound.extend(grouped_bound(&cursor.key));
            } else {
                clauses.bound.push(bound_key(filter.order, &cursor.key));
                clauses.bound.push(bound_key(filter.order, &cursor.key));
            }
            clauses.bound.push(Box::new(cursor.id));
        }
        let sql = match &rank {
            Some(rank) => ranked_sql(&clauses, key, &rank.sql, resumed),
            None if grouped => grouped_sql(&clauses, resumed),
            None => page_sql(&clauses, key),
        };
        let fetch = i64::try_from(limit).map_or(i64::MAX, |limit| limit.saturating_add(1));
        clauses.bound.push(Box::new(fetch));

        let mut stmt = self.db.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(clauses.bound.iter()), |row| {
            let ocr: String = row.get(14)?;
            let whole: String = row.get(16)?;
            let mut listed = Listed {
                id: row.get(0)?,
                modified_at: row.get(1)?,
                created_at: row.get(2)?,
                kind: row
                    .get::<_, Option<String>>(3)?
                    .and_then(|name| Kind::from_name(&name)),
                preview: row.get(4)?,
                app: row.get(5)?,
                label: row.get(6)?,
                color: row.get(7)?,
                thumb_path: row
                    .get::<_, Option<String>>(8)?
                    .map(|said| self.at_home(said)),
                paste_count: row.get(9)?,
                last_used_at: row.get(10)?,
                broken_since: row.get(11)?,
                pinned: row.get::<_, i64>(12)? == 1,
                group: row.get(17)?,
                files: row.get(13)?,
                snippet: None,
            };
            let mut languages = Vec::new();
            if row.get::<_, bool>(19)? {
                languages.push(Language::English);
            }
            if row.get::<_, bool>(20)? {
                languages.push(Language::Spanish);
            }
            let told: Vec<Term> = terms.iter().map(|term| term.only_in(&languages)).collect();
            listed.snippet = snippet_of(&listed, &whole, &ocr, &told);
            let key = match filter.order {
                Order::ByGroup => row.get::<_, String>(15)?,
                Order::Recent | Order::MostPasted | Order::LastUsed => {
                    row.get::<_, i64>(15)?.to_string()
                }
            };
            Ok((listed, row.get::<_, f64>(18)?, key))
        })?;
        let mut keyed: Vec<(Listed, f64, String)> = rows.collect::<rusqlite::Result<_>>()?;
        if terms.is_empty() {
            tagged::marked(keyed.iter_mut().map(|(listed, _, _)| listed), &filter.tags);
        }
        let more = keyed.len() > limit;
        keyed.truncate(limit);
        let next = match keyed.last() {
            Some((last, rank, key)) if more => Some(Cursor {
                order: filter.order,
                rank: rank.to_string(),
                key: key.clone(),
                id: last.id,
            }),
            _ => None,
        };
        Ok(Page {
            rows: keyed.into_iter().map(|(listed, _, _)| listed).collect(),
            next,
        })
    }

    pub fn facets(&self, filter: &Filter) -> Result<Vec<Facet>> {
        let Some(terms) = terms_for(&self.db, &self.vocabulary, filter)? else {
            return Ok(Vec::new());
        };
        let Some(mut clauses) = Clauses::of(filter, &terms, false, true) else {
            return Ok(Vec::new());
        };
        clauses.conditions.push("items.kind IS NOT NULL".into());
        let sql = format!(
            "SELECT items.kind, COUNT(*) {} GROUP BY items.kind
             ORDER BY COUNT(*) DESC, items.kind",
            clauses.source()
        );
        let mut stmt = self.db.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(clauses.bound.iter()), |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        let mut facets = Vec::new();
        for row in rows {
            let (name, count) = row?;
            if let Some(kind) = Kind::from_name(&name) {
                facets.push(Facet { kind, count });
            }
        }
        Ok(facets)
    }

    pub fn distinct_apps(&self, filter: &Filter) -> Result<Vec<AppCount>> {
        let Some(terms) = terms_for(&self.db, &self.vocabulary, filter)? else {
            return Ok(Vec::new());
        };
        let Some(mut clauses) = Clauses::of(filter, &terms, true, false) else {
            return Ok(Vec::new());
        };
        clauses
            .conditions
            .push("items.app_source IS NOT NULL".into());
        let sql = format!(
            "SELECT MIN(items.app_source), COUNT(*) {} GROUP BY items.search_app
             ORDER BY COUNT(*) DESC, MIN(items.app_source)",
            clauses.source()
        );
        let mut stmt = self.db.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(clauses.bound.iter()), |row| {
            Ok(AppCount {
                app: row.get(0)?,
                count: row.get(1)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn clear_older_than(&self, cutoff: i64) -> Result<usize> {
        let removed = self.expire(cutoff, cutoff)?;
        self.checkpoint_briefly()?;
        Ok(removed)
    }

    fn expire(&self, cutoff: i64, at: i64) -> Result<usize> {
        self.erase_where(
            "MAX(modified_at, COALESCE(last_used_at, 0)) < ?1 AND pinned = 0 AND deleted_at IS NULL",
            &[&cutoff],
            at,
        )
    }

    pub fn usage(&self) -> Result<Usage> {
        let items = self.count()?;
        let inline: i64 = self.db.query_row(
            "SELECT COALESCE(SUM(size_bytes), 0) FROM item_formats WHERE inline_data IS NOT NULL",
            [],
            |row| row.get(0),
        )?;
        let blobs: i64 = self.db.query_row(
            "SELECT COALESCE(SUM(size_bytes), 0) FROM (
                 SELECT DISTINCT digest, size_bytes FROM item_formats
                 WHERE digest IS NOT NULL)",
            [],
            |row| row.get(0),
        )?;
        Ok(Usage {
            items,
            bytes: inline + blobs,
        })
    }

    pub const PAGE: usize = 100;
}

pub(crate) struct FormatRow {
    id: String,
    size: Option<i64>,
    inline: Option<Vec<u8>>,
    blob: Option<String>,
}

#[derive(Debug, Default)]
pub struct More<'a> {
    pub came_at: Option<i64>,
    pub modified_at: Option<i64>,
    pub touched_at: Option<i64>,
    pub used_at: Option<i64>,
    pub app: Option<&'a str>,
    pub label: Option<&'a str>,
    pub color: i64,
    pub pinned: bool,
    pub pastes: i64,
    pub broken: Option<i64>,
    pub meta: &'a [(String, String)],
    pub jobs: &'a [&'a str],
}

struct Point<'a> {
    db: &'a Connection,
    name: &'static str,
    open: bool,
}

impl<'a> Point<'a> {
    fn open(db: &'a Connection, name: &'static str) -> Result<Self> {
        db.execute_batch(&format!("SAVEPOINT {name}"))?;
        Ok(Self {
            db,
            name,
            open: true,
        })
    }

    fn keep(mut self) -> Result<()> {
        self.open = false;
        self.db
            .execute_batch(&format!("RELEASE {}", self.name))
            .map_err(Error::from)
    }
}

impl Drop for Point<'_> {
    fn drop(&mut self) {
        if self.open {
            let _ = self
                .db
                .execute_batch(&format!("ROLLBACK TO {0}; RELEASE {0}", self.name));
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Usage {
    pub items: i64,
    pub bytes: i64,
}

pub const PREVIEW_CHARS: usize = 2_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Restricted {
    Mode(u32),
    InheritedFromProfile,
    Unprotected,
}

fn sidecars(path: &std::path::Path) -> [std::path::PathBuf; 2] {
    ["-wal", "-shm"].map(|suffix| {
        let mut name = path.as_os_str().to_os_string();
        name.push(suffix);
        std::path::PathBuf::from(name)
    })
}

pub fn restrict(path: &std::path::Path, mode: u32) -> Result<Restricted> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let permissions = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(path, permissions).map_err(Error::Io)?;
        Ok(Restricted::Mode(mode))
    }
    #[cfg(not(unix))]
    {
        let _ = mode;
        let profile = std::env::var_os("USERPROFILE").map(std::path::PathBuf::from);
        Ok(exposure_of(path, profile.as_deref()))
    }
}

#[cfg_attr(unix, allow(dead_code))]
fn exposure_of(path: &std::path::Path, profile: Option<&std::path::Path>) -> Restricted {
    match profile {
        Some(profile) if under(path, profile) => Restricted::InheritedFromProfile,
        _ => Restricted::Unprotected,
    }
}

#[cfg_attr(unix, allow(dead_code))]
fn under(path: &std::path::Path, root: &std::path::Path) -> bool {
    match (path.canonicalize(), root.canonicalize()) {
        (Ok(path), Ok(root)) => path.starts_with(root),
        _ => false,
    }
}

#[cfg(test)]
fn on_disk() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("opened");
    (dir, store)
}

#[cfg(test)]
fn big_image(byte: u8) -> Item {
    Item {
        kind: Some(Kind::Image),
        formats: vec![cp_core::item::Format {
            id: "public.png".into(),
            payload: Payload::Blob(vec![byte; 200_000]),
        }],
    }
}

#[cfg(test)]
fn aged(path: &std::path::Path) {
    let file = std::fs::File::options()
        .write(true)
        .open(path)
        .expect("opened");
    file.set_modified(std::time::UNIX_EPOCH).expect("aged");
}

#[cfg(test)]
fn captured(text: &str) -> Item {
    Item {
        kind: Some(Kind::Text),
        formats: vec![
            cp_core::item::Format {
                id: "public.utf8-plain-text".into(),
                payload: Payload::Inline(text.as_bytes().to_vec()),
            },
            cp_core::item::Format {
                id: "public.rtf".into(),
                payload: Payload::Inline(format!("{{\\rtf1 {text}}}").into_bytes()),
            },
        ],
    }
}

#[cfg(test)]
fn search(store: &Store, query: &str) -> Vec<String> {
    let filter = Filter {
        query: Some(query.into()),
        ..Default::default()
    };
    store
        .list(&filter, Store::PAGE, None)
        .expect("queried")
        .rows
        .into_iter()
        .map(|one| one.preview)
        .collect()
}

#[path = "store_housekeeping.rs"]
mod upkeep;

pub use upkeep::{A_DAY, Held, Policy, Swept};

#[path = "store_weighing.rs"]
mod weighing;

#[path = "store_emptied.rs"]
mod emptied;

#[path = "store_glance.rs"]
mod glance;

#[path = "store_private.rs"]
mod private;

#[path = "store_identity.rs"]
mod lookup;

#[path = "store_seen.rs"]
mod seen;

pub use lookup::Found;
pub use private::{PRIVATE, PRIVATE_FOR, PRIVATE_WINDOW};

#[path = "store_rehash.rs"]
mod rehash;

pub use rehash::REHASH;
pub use seen::Seen;

#[path = "store_grouped.rs"]
mod grouped;

#[path = "store_tagged.rs"]
mod tagged;

pub(crate) use tagged::{BY_HAND, untagged_key};
pub use tagged::{
    TAG, TAG_ROOM, TagCount, key_of, same_tag, tag_of, tag_refused, tags_from, tags_in,
};

#[path = "store_clauses.rs"]
mod clauses;

pub(crate) use clauses::Clauses;

#[path = "store_paged.rs"]
mod paged;

use paged::{bound_key, page_columns, page_sql, ranked_sql, snippet_of};

#[path = "store_stemmed.rs"]
mod stemmed;

pub use stemmed::PREVIEW_UP_TO;
pub(crate) use stemmed::{head_of, stems_for};

use grouped::{grouped_bound, grouped_sql};

pub use glance::Glance;

#[cfg(test)]
#[path = "store_test.rs"]
mod tests;

#[cfg(test)]
#[path = "store_identity_test.rs"]
mod identity;

#[cfg(test)]
#[path = "store_listing_test.rs"]
mod listing;

#[cfg(test)]
#[path = "store_housekeeping_test.rs"]
mod housekeeping;

#[cfg(test)]
#[path = "store_glance_test.rs"]
mod glancing;

#[cfg(test)]
#[path = "store_tagged_test.rs"]
mod tagging;

#[cfg(test)]
#[path = "store_emptied_test.rs"]
mod emptying;

#[cfg(test)]
#[path = "store_held_test.rs"]
mod held;
