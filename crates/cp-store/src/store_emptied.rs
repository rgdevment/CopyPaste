use super::Store;
use crate::Result;
use rusqlite::params;

const EMPTIED: &str = "preview_text = '', search_text = '', search_label = '',
     search_app = '', search_ocr = '', ocr_text = NULL, label = NULL,
     search_stems_en = '', search_stems_es = '', app_source = NULL,
     thumb_path = NULL, content_hash = 0, group_key = '', kind = NULL,
     file_count = NULL, card_color = 0, paste_count = 0, pinned = 0,
     last_used_at = NULL, source_modified_at = NULL, broken_since = NULL";

const HALF_FULL: &str = "deleted_at IS NOT NULL
     AND (group_key <> '' OR kind IS NOT NULL OR file_count IS NOT NULL
          OR preview_text <> '' OR search_text <> '' OR search_label <> ''
          OR search_app <> '' OR search_ocr <> '' OR ocr_text IS NOT NULL
          OR label IS NOT NULL OR app_source IS NOT NULL OR thumb_path IS NOT NULL
          OR search_stems_en <> '' OR search_stems_es <> '' OR content_hash <> 0
          OR card_color <> 0 OR paste_count <> 0 OR pinned <> 0
          OR last_used_at IS NOT NULL OR source_modified_at IS NOT NULL
          OR broken_since IS NOT NULL)";

const HELD_BY_EMPTIED: &str = "item_id IN (SELECT id FROM items WHERE deleted_at IS NOT NULL)";

impl Store {
    pub(super) fn empty(&self, id: i64, at: i64) -> Result<()> {
        self.db.execute(
            &format!("UPDATE items SET deleted_at = ?2, updated_at = ?2, {EMPTIED} WHERE id = ?1"),
            params![id, at],
        )?;
        Ok(())
    }

    pub(super) fn empty_the_half_full(&self) -> Result<usize> {
        let tables = ["item_meta", "pending_work", "item_formats"];
        let mut any: bool = self.db.query_row(
            &format!("SELECT EXISTS (SELECT 1 FROM items WHERE {HALF_FULL})"),
            [],
            |row| row.get(0),
        )?;
        for table in tables {
            any |= self.db.query_row(
                &format!("SELECT EXISTS (SELECT 1 FROM {table} WHERE {HELD_BY_EMPTIED})"),
                [],
                |row| row.get::<_, bool>(0),
            )?;
        }
        if !any {
            return Ok(0);
        }
        let transaction = self.writing()?;
        for table in tables {
            self.db
                .execute(&format!("DELETE FROM {table} WHERE {HELD_BY_EMPTIED}"), [])?;
        }
        let emptied = self
            .db
            .execute(&format!("UPDATE items SET {EMPTIED} WHERE {HALF_FULL}"), [])?;
        transaction.commit()?;
        Ok(emptied)
    }
}
