use crate::kind::Kind;
use crate::search::fold;
use std::num::IntErrorKind;

pub const AN_HOUR_MS: i64 = 60 * 60 * 1_000;

pub const AT_MOST_HOURS: u32 = 24 * 365 * 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lasts {
    Skip,
    Restart,
    Forever,
    History,
    Hours(u32),
}

impl Lasts {
    pub fn read(said: &str) -> Option<Lasts> {
        let said = said.trim().to_ascii_lowercase();
        match said.as_str() {
            "skip" => Some(Lasts::Skip),
            "restart" => Some(Lasts::Restart),
            "forever" => Some(Lasts::Forever),
            "history" => Some(Lasts::History),
            _ => said.strip_suffix('h').and_then(hours_in).map(Lasts::Hours),
        }
    }

    pub fn said(self) -> String {
        match self {
            Lasts::Skip => "skip".to_owned(),
            Lasts::Restart => "restart".to_owned(),
            Lasts::Forever => "forever".to_owned(),
            Lasts::History => "history".to_owned(),
            Lasts::Hours(hours) => format!("{hours}h"),
        }
    }
}

fn hours_in(said: &str) -> Option<u32> {
    match said.parse::<u32>() {
        Ok(0) => None,
        Ok(hours) => Some(hours.min(AT_MOST_HOURS)),
        Err(why) => (*why.kind() == IntErrorKind::PosOverflow).then_some(AT_MOST_HOURS),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub app: Option<String>,
    pub kind: Option<Kind>,
    pub lasts: Lasts,
}

impl Rule {
    fn reaches(&self, app: Option<&str>, kind: Option<Kind>) -> bool {
        let app_fits = match (&self.app, app) {
            (None, _) => true,
            (Some(wanted), Some(app)) => fold(wanted) == fold(app),
            (Some(_), None) => false,
        };
        let kind_fits = self.kind.is_none() || self.kind == kind;
        app_fits && kind_fits
    }

    fn weight(&self) -> u8 {
        match (self.app.is_some(), self.kind.is_some()) {
            (true, true) => 3,
            (true, false) => 2,
            (false, true) => 1,
            (false, false) => 0,
        }
    }
}

pub fn ruling<'a>(rules: &'a [Rule], app: Option<&str>, kind: Option<Kind>) -> Option<&'a Rule> {
    rules
        .iter()
        .filter(|rule| rule.reaches(app, kind))
        .max_by_key(|rule| rule.weight())
}

pub fn left_out(rules: &[Rule], app: Option<&str>, kind: Option<Kind>) -> bool {
    rules
        .iter()
        .filter(|rule| rule.app.is_some())
        .any(|rule| rule.lasts == Lasts::Skip && rule.reaches(app, kind))
}

pub fn keeping(rules: &[Rule], app: Option<&str>, kind: Option<Kind>) -> Lasts {
    rules
        .iter()
        .filter(|rule| rule.lasts != Lasts::Skip && rule.reaches(app, kind))
        .max_by_key(|rule| rule.weight())
        .map_or(Lasts::History, |rule| rule.lasts)
}

pub fn cutoff(
    lasts: Lasts,
    now: i64,
    history_for: Option<i64>,
    booted_at: Option<i64>,
) -> Option<i64> {
    match lasts {
        Lasts::Skip | Lasts::History => history_for.map(|span| now - span),
        Lasts::Forever => None,
        Lasts::Restart => booted_at,
        Lasts::Hours(hours) => Some(now - i64::from(hours) * AN_HOUR_MS),
    }
}

#[cfg(test)]
#[path = "keeping_test.rs"]
mod tests;
