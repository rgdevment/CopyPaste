use super::Store;
use crate::Result;
use cp_core::stem::{Stems, stems_of};
use rusqlite::OptionalExtension;

pub(crate) struct Originals {
    pub(crate) preview: String,
    pub(crate) label: Option<String>,
    pub(crate) ocr: Option<String>,
}

pub(crate) fn stems_for(preview: &str, label: Option<&str>, ocr: Option<&str>) -> Stems {
    let mut texts = vec![head_of(preview)];
    texts.extend(label);
    texts.extend(ocr);
    stems_of(&texts)
}

impl Store {
    pub(crate) fn originals(&self, id: i64) -> Result<Option<Originals>> {
        Ok(self
            .db
            .query_row(
                "SELECT preview_text, label, NULLIF(COALESCE(ocr_text, search_ocr), '')
                 FROM items WHERE id = ?1 AND deleted_at IS NULL",
                [id],
                |row| {
                    Ok(Originals {
                        preview: row.get(0)?,
                        label: row.get(1)?,
                        ocr: row.get(2)?,
                    })
                },
            )
            .optional()?)
    }
}

pub const PREVIEW_UP_TO: usize = 64 * 1024;

pub(crate) fn head_of(text: &str) -> &str {
    let mut end = text.len().min(PREVIEW_UP_TO);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}
