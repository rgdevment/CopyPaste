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

#[must_use]
pub fn tidied(rules: Vec<KeepRule>, skipped_kinds: &mut Vec<String>) -> Vec<KeepRule> {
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
        if understood.app.is_none() {
            let named = tidy.kind.clone().unwrap_or_default();
            if lasts == Lasts::Skip {
                if !skipped_kinds.contains(&named) {
                    skipped_kinds.push(named);
                }
                continue;
            }
            if lasts == Lasts::History || skipped_kinds.contains(&named) {
                continue;
            }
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
