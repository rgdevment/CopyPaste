use crate::store::{BY_HAND, Gone, PRIVATE, PRIVATE_WINDOW, Store, head_of, stems_for};
use crate::{Error, Result};
use cp_core::item::Item;
use cp_core::search::searchable;
use rusqlite::params;

pub struct Narrowed<'a> {
    pub item: &'a Item,
    pub preview: &'a str,
    pub files: i64,
    pub first_gone: bool,
    pub jobs: &'a [&'a str],
}

impl Store {
    pub fn narrow_files(&self, id: i64, narrowed: &Narrowed<'_>, at: i64) -> Result<()> {
        let rows = self.rows_of(narrowed.item)?;
        let transaction = self.writing()?;
        let thumb = if narrowed.first_gone {
            self.thumb_path(id)?
        } else {
            None
        };
        let had = self.originals(id)?;
        let stems = stems_for(
            narrowed.preview,
            had.as_ref().and_then(|had| had.label.as_deref()),
            had.as_ref()
                .filter(|_| !narrowed.first_gone)
                .and_then(|had| had.ocr.as_deref()),
        );
        let changed = self.raw().execute(
            "UPDATE items
             SET preview_text = ?2, search_text = ?3, content_hash = ?4, file_count = ?5,
                 updated_at = ?6, search_stems_en = ?7, search_stems_es = ?8
             WHERE id = ?1 AND deleted_at IS NULL",
            params![
                id,
                head_of(narrowed.preview),
                searchable(narrowed.preview),
                narrowed.item.fingerprint() as i64,
                narrowed.files,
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
        if narrowed.first_gone {
            self.raw().execute(
                "UPDATE items SET thumb_path = NULL, ocr_text = NULL, search_ocr = '',
                     kind = ?2, group_key = ''
                 WHERE id = ?1",
                params![id, narrowed.item.kind.map(|kind| kind.as_str())],
            )?;
            self.raw().execute(
                &format!(
                    "DELETE FROM item_meta WHERE item_id = ?1 AND key NOT IN (?2, ?3)
                     AND NOT {BY_HAND}"
                ),
                params![id, PRIVATE, PRIVATE_WINDOW],
            )?;
            self.raw()
                .execute("DELETE FROM pending_work WHERE item_id = ?1", [id])?;
        }
        self.raw()
            .execute("DELETE FROM item_formats WHERE item_id = ?1", [id])?;
        self.write_rows(id, &rows)?;
        for job in narrowed.jobs {
            self.enqueue(id, job)?;
        }
        // the new thumbnail takes this same path, and may be drawn as soon as its job is committed
        if let Some(old) = thumb {
            let _ = crate::blobs::remove_at(std::path::Path::new(&old));
        }
        transaction.commit()?;
        let _ = self.forget(&previous);
        let _ = self.checkpoint_briefly();
        Ok(())
    }
}

#[cfg(test)]
#[path = "regroup_test.rs"]
mod tests;
