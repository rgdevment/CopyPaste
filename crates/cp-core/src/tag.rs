use crate::search::fold;

pub const TAG_ROOM: usize = 40;

pub fn tag_of(said: &str) -> Option<String> {
    let bare = said.trim().trim_start_matches('#');
    let joined = bare.split_whitespace().collect::<Vec<_>>().join("-");
    let kept: String = joined
        .chars()
        .filter(|c| *c != ',' && *c != '"' && !c.is_control())
        .take(TAG_ROOM)
        .collect();
    let kept = kept.trim_matches('-');
    kept.chars()
        .any(char::is_alphanumeric)
        .then(|| kept.to_owned())
}

pub fn folded(tag: &str) -> String {
    fold(&tag_of(tag).unwrap_or_default())
}

pub fn same_tag(one: &str, other: &str) -> bool {
    folded(one) == folded(other)
}
