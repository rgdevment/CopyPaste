use super::{Clauses, Filter, FoundIn, Listed, Store, snippet_of};
use crate::Result;
use crate::enrich::MetaByItem;
use crate::seek::terms_for;
use cp_core::tag::folded;
pub use cp_core::tag::{TAG_ROOM, same_tag, tag_of};
use rusqlite::types::ToSql;
use rusqlite::{OptionalExtension, params, params_from_iter};

pub const TAG: &str = "tag:";

pub const UNTAGGED: &str = "untag:";

pub(crate) const TAGGED: &str = "(key >= 'tag:' AND key < 'tag;')";

pub(crate) const BY_HAND: &str =
    "((key >= 'tag:' AND key < 'tag;') OR (key >= 'untag:' AND key < 'untag;'))";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagCount {
    pub tag: String,
    pub count: i64,
}

pub fn tags_in(said: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for tag in said.split(',').filter_map(tag_of) {
        if !found.iter().any(|one| key_of(one) == key_of(&tag)) {
            found.push(tag);
        }
    }
    found
}

pub fn key_of(tag: &str) -> String {
    format!("{TAG}{}", folded(tag))
}

pub(crate) fn untagged_key(tag: &str) -> String {
    format!("{UNTAGGED}{}", folded(tag))
}

pub fn tag_refused(said: &str) -> bool {
    let Some(tag) = tag_of(said) else {
        return true;
    };
    let folded = cp_core::language::folded(&tag);
    let color = crate::query::COLORS
        .iter()
        .any(|(color, _)| color.starts_with(folded.as_str()));
    let named = cp_core::language::kind_named(&folded).unwrap_or(&folded);
    color || cp_core::kind::Kind::from_name(named).is_some()
}

impl Store {
    pub fn add_tag(&self, id: i64, said: &str, at: i64) -> Result<bool> {
        let Some(tag) = tag_of(said) else {
            return Ok(false);
        };
        let key = key_of(&tag);
        let spelled = self.spelled(&key, tag.clone())?;
        let transaction = self.db.unchecked_transaction()?;
        let live = self.db.execute(
            "UPDATE items SET updated_at = ?2 WHERE id = ?1 AND deleted_at IS NULL",
            params![id, at],
        )?;
        if live == 0 {
            return Ok(false);
        }
        self.db.execute(
            "INSERT INTO item_meta (item_id, key, value) VALUES (?1, ?2, ?3)
             ON CONFLICT(item_id, key) DO NOTHING",
            params![id, key, spelled],
        )?;
        self.db.execute(
            "DELETE FROM item_meta WHERE item_id = ?1 AND key = ?2",
            params![id, untagged_key(&tag)],
        )?;
        transaction.commit()?;
        Ok(true)
    }

    pub fn drop_tag(&self, id: i64, tag: &str, at: i64) -> Result<bool> {
        let transaction = self.db.unchecked_transaction()?;
        let gone = self.db.execute(
            "DELETE FROM item_meta WHERE item_id = ?1 AND key = ?2",
            params![id, key_of(tag)],
        )?;
        if gone == 0 {
            return Ok(false);
        }
        self.db.execute(
            "UPDATE items SET updated_at = ?2 WHERE id = ?1",
            params![id, at],
        )?;
        self.set_meta(id, &untagged_key(tag), &at.to_string())?;
        transaction.commit()?;
        Ok(true)
    }

    pub(crate) fn spelled(&self, key: &str, otherwise: String) -> Result<String> {
        Ok(self
            .db
            .query_row(
                "SELECT value FROM item_meta WHERE key = ?1 LIMIT 1",
                [key],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or(otherwise))
    }

    pub fn tags_of(&self, id: i64) -> Result<Vec<String>> {
        Ok(self
            .tags_for(&[id])?
            .remove(&id)
            .map(|found| tags_from(&found))
            .unwrap_or_default())
    }

    pub fn tags_for(&self, ids: &[i64]) -> Result<MetaByItem> {
        if ids.is_empty() {
            return Ok(MetaByItem::new());
        }
        let marks = vec!["?"; ids.len()].join(", ");
        let sql = format!(
            "SELECT item_id, key, value FROM item_meta
             WHERE item_id IN ({marks}) AND {TAGGED}"
        );
        let mut stmt = self.db.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(ids.iter()), |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        let mut found = MetaByItem::new();
        for row in rows {
            let (id, key, value) = row?;
            found.entry(id).or_default().insert(key, value);
        }
        Ok(found)
    }

    pub fn tag_counts(&self, filter: &Filter) -> Result<Vec<TagCount>> {
        let Some(terms) = terms_for(&self.db, &self.vocabulary, filter)? else {
            return Ok(Vec::new());
        };
        let Some(clauses) = Clauses::of(filter, &terms, true, true) else {
            return Ok(Vec::new());
        };
        let sql = format!(
            "SELECT MIN(value), COUNT(*) FROM item_meta
             WHERE {TAGGED} AND item_id IN (SELECT items.id {})
             GROUP BY key ORDER BY COUNT(*) DESC, key",
            clauses.source()
        );
        self.counted(&sql, &clauses.bound)
    }

    pub fn known_tags(&self) -> Result<Vec<TagCount>> {
        self.counted(
            &format!(
                "SELECT MIN(value), COUNT(*) FROM item_meta
                 WHERE {TAGGED} AND item_id IN (SELECT id FROM items WHERE deleted_at IS NULL)
                 GROUP BY key ORDER BY COUNT(*) DESC, key"
            ),
            &[],
        )
    }

    fn counted(&self, sql: &str, bound: &[Box<dyn ToSql>]) -> Result<Vec<TagCount>> {
        let mut stmt = self.db.prepare(sql)?;
        let rows = stmt.query_map(params_from_iter(bound.iter()), |row| {
            Ok(TagCount {
                tag: row.get(0)?,
                count: row.get(1)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

pub fn tags_from(meta: &std::collections::HashMap<String, String>) -> Vec<String> {
    let mut found: Vec<(&String, &String)> = meta
        .iter()
        .filter(|(key, _)| key.starts_with(TAG))
        .collect();
    found.sort();
    found.into_iter().map(|(_, value)| value.clone()).collect()
}

pub(super) fn marked<'a>(rows: impl Iterator<Item = &'a mut Listed>, tags: &[String]) {
    if tags.is_empty() {
        return;
    }
    let told = cp_core::search::terms_of(&tags.join(" "));
    for listed in rows {
        let found = snippet_of(listed, &listed.preview, "", &told);
        listed.snippet = found.filter(|one| one.found_in == FoundIn::Text);
    }
}
