use super::{Broken, Filter};
use crate::seek::{EVERYWHERE, encode, fts_expression, label_expression, near_expression};
use cp_core::kind::Kind;
use cp_core::search::{Term, fold, terms_of};
use rusqlite::types::ToSql;

const SCANNED: &str = "(instr(items.search_text, ?) > 0 OR instr(items.search_label, ?) > 0
     OR instr(items.search_app, ?) > 0 OR instr(items.search_ocr, ?) > 0)";

pub(super) fn listed(ids: &[i64]) -> String {
    let ids: Vec<String> = ids.iter().map(i64::to_string).collect();
    format!("[{}]", ids.join(","))
}

pub(crate) struct Clauses {
    pub(crate) joins_index: bool,
    pub(crate) conditions: Vec<String>,
    pub(crate) bound: Vec<Box<dyn ToSql>>,
}

impl Clauses {
    pub(crate) fn of(
        filter: &Filter,
        terms: &[Term],
        with_kinds: bool,
        with_apps: bool,
    ) -> Option<Self> {
        let mut clauses = Self {
            joins_index: false,
            conditions: vec!["items.deleted_at IS NULL".into()],
            bound: Vec::new(),
        };
        let mut index = Vec::new();
        if filter.query.is_some() {
            if terms.is_empty() {
                return None;
            }
            let matched: Vec<Term> = terms
                .iter()
                .filter(|term| !term.inside_wide)
                .cloned()
                .collect();
            if !matched.is_empty() {
                index.push(fts_expression(&matched)?);
            }
            if terms.iter().any(|term| term.whole) {
                clauses
                    .conditions
                    .push(format!("cp_holds({EVERYWHERE}, ?)"));
                clauses.bound.push(Box::new(encode(terms)));
            }
            for term in terms.iter().filter(|term| term.inside_wide) {
                clauses.conditions.push(format!(
                    "({SCANNED} OR items.id IN
                        (SELECT rowid FROM items_fts WHERE items_fts MATCH ?))"
                ));
                for _ in 0..4 {
                    clauses.bound.push(Box::new(term.text.clone()));
                }
                clauses.bound.push(Box::new(near_expression(term)?));
            }
        }
        if let Some(label) = &filter.label_query {
            let typed: Vec<Term> = terms_of(label)
                .into_iter()
                .map(|term| Term {
                    whole: false,
                    ..term
                })
                .collect();
            index.push(format!("search_label : ({})", label_expression(&typed)?));
        }
        if !index.is_empty() {
            clauses.joins_index = true;
            clauses.conditions.push("items_fts MATCH ?".into());
            clauses.bound.push(Box::new(index.join(" AND ")));
        }
        if with_kinds {
            clauses.kinds(&filter.kinds, false);
        }
        clauses.kinds(&filter.exclude_kinds, true);
        if with_apps {
            clauses.apps("IN", &filter.apps);
        }
        clauses.apps("NOT IN", &filter.exclude_apps);
        if !filter.tags.is_empty() {
            let marks = vec!["?"; filter.tags.len()].join(", ");
            clauses.conditions.push(format!(
                "EXISTS (SELECT 1 FROM item_meta
                         WHERE item_meta.item_id = items.id AND item_meta.key IN ({marks}))"
            ));
            for tag in &filter.tags {
                clauses.bound.push(Box::new(super::key_of(tag)));
            }
        }
        if !filter.colors.is_empty() {
            let list = filter
                .colors
                .iter()
                .map(i64::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            clauses
                .conditions
                .push(format!("items.card_color IN ({list})"));
        }
        if filter.pinned_only {
            clauses.conditions.push("items.pinned = 1".into());
        }
        if let Some(since) = filter.since {
            clauses.conditions.push("items.modified_at >= ?".into());
            clauses.bound.push(Box::new(since));
        }
        match filter.broken {
            Broken::Hidden => clauses.conditions.push("items.broken_since IS NULL".into()),
            Broken::Only => clauses
                .conditions
                .push("items.broken_since IS NOT NULL".into()),
            Broken::Shown => {}
        }
        if !filter.without.is_empty() {
            clauses
                .conditions
                .push("items.id NOT IN (SELECT value FROM json_each(?))".into());
            clauses.bound.push(Box::new(listed(&filter.without)));
        }
        Some(clauses)
    }

    fn kinds(&mut self, kinds: &[Kind], excluded: bool) {
        if kinds.is_empty() {
            return;
        }
        let list = kinds
            .iter()
            .map(|kind| format!("'{}'", kind.as_str()))
            .collect::<Vec<_>>()
            .join(", ");
        self.conditions.push(if excluded {
            format!("(items.kind IS NULL OR items.kind NOT IN ({list}))")
        } else {
            format!("items.kind IN ({list})")
        });
    }

    fn apps(&mut self, verb: &str, apps: &[String]) {
        if apps.is_empty() {
            return;
        }
        let marks = vec!["?"; apps.len()].join(", ");
        self.conditions
            .push(format!("items.search_app {verb} ({marks})"));
        for app in apps {
            self.bound.push(Box::new(fold(app)));
        }
    }

    pub(crate) fn source(&self) -> String {
        let conditions = self.conditions.join(" AND ");
        if self.joins_index {
            format!(
                "FROM items_fts CROSS JOIN items ON items.id = items_fts.rowid WHERE {conditions}"
            )
        } else {
            format!("FROM items WHERE {conditions}")
        }
    }
}
