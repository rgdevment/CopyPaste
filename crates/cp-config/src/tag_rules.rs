use cp_core::matching::{How, Matcher, Unread};
use cp_core::tag::{same_tag, tag_of};
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Contains,
    Regex,
    #[serde(untagged)]
    Unknown(String),
}

impl Mode {
    pub fn read(&self, text: &str) -> Result<Matcher, Unread> {
        let how = match self {
            Mode::Contains => How::Contains,
            Mode::Regex => How::Regex,
            Mode::Unknown(_) => return Err(Unread::NoSuchMode),
        };
        Matcher::read(how, text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagRule {
    pub tag: String,
    pub how: Mode,
    pub text: String,
}

impl TagRule {
    pub fn read(&self) -> Result<Matcher, Unread> {
        self.how.read(&self.text)
    }
}

pub fn deserialize<'de, D: Deserializer<'de>>(reader: D) -> Result<Vec<TagRule>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum One {
        Rule(TagRule),
        Other(serde::de::IgnoredAny),
    }

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Said {
        Rules(Vec<One>),
        Other(serde::de::IgnoredAny),
    }

    Ok(match Said::deserialize(reader)? {
        Said::Rules(rules) => rules
            .into_iter()
            .filter_map(|one| match one {
                One::Rule(rule) => Some(rule),
                One::Other(_) => None,
            })
            .collect(),
        Said::Other(_) => Vec::new(),
    })
}

#[must_use]
pub fn tidied(rules: Vec<TagRule>) -> Vec<TagRule> {
    let mut kept: Vec<TagRule> = Vec::with_capacity(rules.len());
    for rule in rules {
        let text = rule.text.trim().to_owned();
        let Some(tag) = tag_of(&rule.tag).filter(|_| !text.is_empty()) else {
            continue;
        };
        kept.retain(|one| !same_tag(&one.tag, &tag));
        kept.push(TagRule { tag, text, ..rule });
    }
    kept
}

pub fn listed(rules: &[TagRule], own: &mut Vec<String>) {
    for rule in rules {
        if !own.iter().any(|one| same_tag(one, &rule.tag)) {
            own.push(rule.tag.clone());
        }
    }
}

#[cfg(test)]
#[path = "tag_rules_test.rs"]
mod tests;
