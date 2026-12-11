use super::{Clauses, FoundIn, Listed, Order, PREVIEW_CHARS, Snippet};
use cp_core::search::{EXCERPT_CHARS, Term, excerpt};
use rusqlite::types::ToSql;

pub(super) fn bound_key(order: Order, key: &str) -> Box<dyn ToSql> {
    match order {
        Order::ByGroup => Box::new(key.to_owned()),
        Order::Recent | Order::MostPasted | Order::LastUsed => {
            Box::new(key.parse::<i64>().unwrap_or(i64::MIN))
        }
    }
}

pub(super) fn page_columns() -> String {
    format!(
        "items.id, items.modified_at, items.created_at, items.kind,
         SUBSTR(items.preview_text, 1, {PREVIEW_CHARS}), items.app_source, items.label,
         items.card_color, items.thumb_path, items.paste_count, items.last_used_at,
         items.broken_since, items.pinned, items.file_count"
    )
}

pub(super) fn page_sql(clauses: &Clauses, key: &str) -> String {
    format!(
        "SELECT {}, '', page.key, '', items.group_key, 0, 0, 0
         FROM (SELECT items.id AS id, {key} AS key {}
               ORDER BY {key} DESC, items.id DESC LIMIT ?) AS page
         JOIN items ON items.id = page.id
         ORDER BY page.key DESC, page.id DESC",
        page_columns(),
        clauses.source()
    )
}

pub(super) fn ranked_sql(clauses: &Clauses, key: &str, rank: &str, resumed: bool) -> String {
    let past = if resumed {
        "WHERE rank > ? OR (rank = ? AND (key < ? OR (key = ? AND id < ?)))"
    } else {
        ""
    };
    format!(
        "WITH found AS MATERIALIZED (SELECT items.id AS id, {key} AS key, {rank} AS rank {})
         SELECT {}, COALESCE(items.ocr_text, items.search_ocr), page.key,
                items.preview_text, items.group_key, page.rank,
                items.search_stems_en <> '', items.search_stems_es <> ''
         FROM (SELECT id, key, rank FROM found {past}
               ORDER BY rank, key DESC, id DESC LIMIT ?) AS page
         JOIN items ON items.id = page.id
         ORDER BY page.rank, page.key DESC, page.id DESC",
        clauses.source(),
        page_columns()
    )
}

pub(super) fn snippet_of(
    listed: &Listed,
    whole: &str,
    ocr: &str,
    terms: &[Term],
) -> Option<Snippet> {
    if terms.is_empty() {
        return None;
    }
    let sources = [
        (FoundIn::Text, Some(whole)),
        (FoundIn::Label, listed.label.as_deref()),
        (FoundIn::App, listed.app.as_deref()),
        (FoundIn::Ocr, Some(ocr)),
    ];
    sources.into_iter().find_map(|(found_in, text)| {
        let excerpt = excerpt(text?, terms, EXCERPT_CHARS)?;
        Some(Snippet { found_in, excerpt })
    })
}
