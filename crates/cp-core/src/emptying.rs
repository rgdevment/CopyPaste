use crate::kind::Kind;

pub const EMPTY: &str = "empty";
pub const HOUR: &str = "hour";
pub const WEEK: &str = "week";
pub const MONTH: &str = "month";

const OF_KIND: &str = "kind ";
const NUMBER: &str = " #";
const DONE: &str = "emptying-done";
const FAILED: &str = "emptying-failed";

const AN_HOUR: i64 = crate::keeping::AN_HOUR_MS;
const A_DAY: i64 = 24 * AN_HOUR;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Span {
    Since(i64),
    Kind(Kind),
    All,
}

pub fn span_of(key: &str, now: i64) -> Option<Span> {
    match key {
        HOUR => Some(Span::Since(now - AN_HOUR)),
        WEEK => Some(Span::Since(now - 7 * A_DAY)),
        MONTH => Some(Span::Since(now - 30 * A_DAY)),
        EMPTY => Some(Span::All),
        _ => kind_in(key).map(Span::Kind),
    }
}

pub fn ordered(said: &str) -> Option<&str> {
    let rest = said.strip_prefix(EMPTY)?;
    if rest.is_empty() {
        return Some(EMPTY);
    }
    let key = rest.strip_prefix(' ')?;
    let known = [HOUR, WEEK, MONTH, EMPTY].contains(&key) || kind_in(key).is_some();
    known.then_some(key)
}

pub fn order_for(kind: Kind) -> String {
    format!("{EMPTY} {OF_KIND}{}", kind.as_str())
}

pub fn numbered(order: &str, number: u64) -> String {
    format!("{order}{NUMBER}{number}")
}

pub fn without_number(said: &str) -> (&str, Option<u64>) {
    said.rsplit_once(NUMBER)
        .and_then(|(order, number)| Some((order, Some(number.parse().ok()?))))
        .unwrap_or((said, None))
}

pub fn answer(number: u64, done: bool) -> String {
    numbered(if done { DONE } else { FAILED }, number)
}

pub fn answered(said: &str) -> Option<(u64, bool)> {
    match without_number(said) {
        (DONE, Some(number)) => Some((number, true)),
        (FAILED, Some(number)) => Some((number, false)),
        _ => None,
    }
}

fn kind_in(key: &str) -> Option<Kind> {
    key.strip_prefix(OF_KIND).and_then(Kind::from_name)
}

#[cfg(test)]
#[path = "emptying_test.rs"]
mod tests;
