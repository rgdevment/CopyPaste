use cp_core::keeping::{Lasts, Rule};
use cp_core::kind::Kind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeepRule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    pub keep: String,
}

impl KeepRule {
    #[must_use]
    pub fn understood(&self) -> Option<Rule> {
        let kind = match &self.kind {
            Some(named) => Some(Kind::from_name(named)?),
            None => None,
        };
        let app = self.app.clone();
        if app.is_none() && kind.is_none() {
            return None;
        }
        Some(Rule {
            app,
            kind,
            lasts: Lasts::read(&self.keep)?,
        })
    }
}

// 3.15 could stop saving a kind; that kind is saved again and only its filter stays out of the panel
#[must_use]
pub fn once_unsaved(said: &toml::Table, rules: &[KeepRule]) -> Vec<Kind> {
    let listed = said
        .get("skipped-kinds")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str);
    let ruled = rules
        .iter()
        .filter(|rule| rule.app.as_deref().is_none_or(|app| app.trim().is_empty()))
        .filter(|rule| Lasts::read(&rule.keep) == Some(Lasts::Skip))
        .filter_map(|rule| rule.kind.as_deref());
    listed
        .chain(ruled)
        .filter_map(|named| Kind::from_name(&named.trim().to_ascii_lowercase()))
        .collect()
}

#[must_use]
pub fn tidied(rules: Vec<KeepRule>) -> Vec<KeepRule> {
    let mut kept: Vec<KeepRule> = Vec::with_capacity(rules.len());
    for rule in rules {
        let app = rule
            .app
            .map(|app| app.trim().to_owned())
            .filter(|app| !app.is_empty());
        let kind = rule
            .kind
            .map(|kind| kind.trim().to_ascii_lowercase())
            .filter(|kind| !kind.is_empty());
        let Some(lasts) = Lasts::read(&rule.keep) else {
            continue;
        };
        let tidy = KeepRule {
            app,
            kind,
            keep: lasts.said(),
        };
        let Some(understood) = tidy.understood() else {
            continue;
        };
        if understood.app.is_none() && matches!(lasts, Lasts::Skip | Lasts::History) {
            continue;
        }
        let same = |one: &KeepRule| {
            one.kind == tidy.kind
                && one.app.as_deref().map(cp_core::search::fold)
                    == tidy.app.as_deref().map(cp_core::search::fold)
        };
        kept.retain(|one| !same(one));
        kept.push(tidy);
    }
    kept
}

#[cfg(test)]
#[path = "rules_test.rs"]
mod tests;
