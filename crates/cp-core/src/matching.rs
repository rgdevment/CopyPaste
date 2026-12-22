use crate::search::fold;
use regex::{Regex, RegexBuilder};
use regex_syntax::ast::ErrorKind;

pub const TEXT_ROOM: usize = 1_000;

const COMPILED_ROOM: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    Contains,
    Regex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unread {
    Empty,
    Broken,
    LooksAround,
    RefersBack,
    TooBig,
    NoSuchMode,
}

impl Unread {
    pub const fn key(self) -> &'static str {
        match self {
            Unread::Empty => "empty",
            Unread::Broken => "broken",
            Unread::LooksAround => "looks-around",
            Unread::RefersBack => "refers-back",
            Unread::TooBig => "too-big",
            Unread::NoSuchMode => "no-such-mode",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Matcher(Wanted);

#[derive(Debug, Clone)]
enum Wanted {
    Holds(String),
    Fits(Regex),
}

impl Matcher {
    pub fn read(how: How, said: &str) -> Result<Matcher, Unread> {
        let said = said.trim();
        if said.is_empty() {
            return Err(Unread::Empty);
        }
        if said.chars().count() > TEXT_ROOM {
            return Err(Unread::TooBig);
        }
        match how {
            How::Contains => {
                let wanted = fold(said);
                if wanted.is_empty() {
                    return Err(Unread::Empty);
                }
                Ok(Matcher(Wanted::Holds(wanted)))
            }
            How::Regex => RegexBuilder::new(said)
                .size_limit(COMPILED_ROOM)
                .build()
                .map(|regex| Matcher(Wanted::Fits(regex)))
                .map_err(|why| unread(said, &why)),
        }
    }

    pub fn matches(&self, text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        match &self.0 {
            Wanted::Holds(wanted) => fold(text).contains(wanted.as_str()),
            Wanted::Fits(regex) => regex.is_match(text),
        }
    }
}

fn unread(said: &str, why: &regex::Error) -> Unread {
    if matches!(why, regex::Error::CompiledTooBig(_)) {
        return Unread::TooBig;
    }
    let Err(why) = regex_syntax::ast::parse::Parser::new().parse(said) else {
        return Unread::Broken;
    };
    match why.kind() {
        ErrorKind::UnsupportedLookAround => Unread::LooksAround,
        ErrorKind::UnsupportedBackreference => Unread::RefersBack,
        ErrorKind::NestLimitExceeded(_) => Unread::TooBig,
        _ => Unread::Broken,
    }
}

#[cfg(test)]
#[path = "matching_test.rs"]
mod tests;
