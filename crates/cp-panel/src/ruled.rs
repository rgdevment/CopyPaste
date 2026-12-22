use crate::note::note;
use cp_config::tag_rules::TagRule;
use cp_store::Store;

#[derive(Default)]
pub struct Ruler {
    said: Vec<TagRule>,
    read: Vec<cp_store::TagRule>,
}

impl Ruler {
    pub fn tag(&mut self, store: &Store, id: i64, rules: Vec<TagRule>, at: i64) {
        self.learn(rules);
        if let Err(why) = store.tag_by_rules(id, &self.read, at) {
            note(&format!(
                "{id} was left without the tags of its rules: {why}"
            ));
        }
    }

    fn learn(&mut self, rules: Vec<TagRule>) {
        if rules == self.said {
            return;
        }
        self.read = rules
            .iter()
            .filter_map(|rule| match rule.read() {
                Ok(matcher) => Some(cp_store::TagRule {
                    tag: rule.tag.clone(),
                    matcher,
                }),
                Err(why) => {
                    note(&format!(
                        "the rule of a tag cannot be read and does nothing: {}",
                        why.key()
                    ));
                    None
                }
            })
            .collect();
        self.said = rules;
    }
}

#[cfg(test)]
#[path = "ruled_test.rs"]
mod tests;
