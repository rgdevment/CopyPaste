use crate::Result;
use crate::store::{Store, untagged_key};
use crate::{key_of, tag_of};
use cp_core::matching::Matcher;
use rusqlite::{OptionalExtension, params};

#[derive(Debug, Clone)]
pub struct TagRule {
    pub tag: String,
    pub matcher: Matcher,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Matched {
    pub items: i64,
    pub of: i64,
}

const AT_A_TIME: usize = 500;
const LETS_OTHERS_WRITE: std::time::Duration = std::time::Duration::from_millis(1);

impl Store {
    pub fn tag_by_rules(&self, id: i64, rules: &[TagRule], at: i64) -> Result<usize> {
        if rules.is_empty() {
            return Ok(0);
        }
        let text: Option<String> = self
            .raw()
            .query_row(
                "SELECT preview_text FROM items WHERE id = ?1 AND deleted_at IS NULL",
                [id],
                |row| row.get(0),
            )
            .optional()?;
        let Some(text) = text else {
            return Ok(0);
        };
        let mut tagged = 0;
        for rule in rules.iter().filter(|rule| rule.matcher.matches(&text)) {
            tagged += self.tag_all(&[id], &rule.tag, at)?;
        }
        Ok(tagged)
    }

    pub fn would_match(
        &self,
        matcher: &Matcher,
        still_asked: impl Fn() -> bool,
    ) -> Result<Option<Matched>> {
        let mut stmt = self.raw().prepare(
            "SELECT preview_text FROM items WHERE deleted_at IS NULL AND preview_text <> ''",
        )?;
        let mut rows = stmt.query([])?;
        let mut found = Matched::default();
        while let Some(row) = rows.next()? {
            if !still_asked() {
                return Ok(None);
            }
            found.of += 1;
            if row
                .get_ref(0)?
                .as_str()
                .is_ok_and(|text| matcher.matches(text))
            {
                found.items += 1;
            }
        }
        Ok(Some(found))
    }

    pub fn tag_kept(&self, rule: &TagRule, at: i64) -> Result<usize> {
        let wanted = self.untouched_by(rule)?;
        let mut tagged = 0;
        for some in wanted.chunks(AT_A_TIME) {
            tagged += self.tag_all(some, &rule.tag, at)?;
            std::thread::sleep(LETS_OTHERS_WRITE);
        }
        Ok(tagged)
    }

    pub fn forget_untagged(&self, tag: &str) -> Result<usize> {
        Ok(self
            .raw()
            .execute("DELETE FROM item_meta WHERE key = ?1", [untagged_key(tag)])?)
    }

    fn untouched_by(&self, rule: &TagRule) -> Result<Vec<i64>> {
        let mut stmt = self.raw().prepare(
            "SELECT id, preview_text FROM items
             WHERE deleted_at IS NULL AND preview_text <> ''
               AND NOT EXISTS (SELECT 1 FROM item_meta
                               WHERE item_id = items.id AND key IN (?1, ?2))",
        )?;
        let mut rows = stmt.query(params![key_of(&rule.tag), untagged_key(&rule.tag)])?;
        let mut wanted = Vec::new();
        while let Some(row) = rows.next()? {
            if row
                .get_ref(1)?
                .as_str()
                .is_ok_and(|text| rule.matcher.matches(text))
            {
                wanted.push(row.get(0)?);
            }
        }
        Ok(wanted)
    }

    fn tag_all(&self, ids: &[i64], said: &str, at: i64) -> Result<usize> {
        let Some(tag) = tag_of(said) else {
            return Ok(0);
        };
        let (key, untagged) = (key_of(&tag), untagged_key(&tag));
        let spelled = self.spelled(&key, tag)?;
        let transaction = self.raw().unchecked_transaction()?;
        let mut tagged = 0;
        {
            let mut put = self.raw().prepare_cached(
                "INSERT INTO item_meta (item_id, key, value)
                 SELECT id, ?2, ?3 FROM items
                 WHERE id = ?1 AND deleted_at IS NULL
                   AND NOT EXISTS (SELECT 1 FROM item_meta WHERE item_id = ?1 AND key = ?4)
                 ON CONFLICT(item_id, key) DO NOTHING",
            )?;
            let mut touch = self
                .raw()
                .prepare_cached("UPDATE items SET updated_at = ?2 WHERE id = ?1")?;
            for id in ids {
                if put.execute(params![id, key, spelled, untagged])? > 0 {
                    touch.execute(params![id, at])?;
                    tagged += 1;
                }
            }
        }
        transaction.commit()?;
        Ok(tagged)
    }
}

#[cfg(test)]
#[path = "ruled_test.rs"]
mod tests;
