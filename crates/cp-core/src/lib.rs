pub mod capture;
pub mod closing;
pub mod destination;
pub mod dib;
pub mod elsewhere;
pub mod emptying;
pub mod formats;
pub mod hash;
pub mod hours;
pub mod identity;
pub mod item;
pub mod keeping;
pub mod kind;
pub mod language;
pub mod linkunbound;
pub mod matching;
pub mod note;
pub mod ocr_lines;
pub mod paint;
pub mod paste;
pub mod paste_as;
mod preview;
pub mod reading;
pub mod resting;
pub mod search;
pub mod settling;
pub mod shots;
pub mod stamp;
pub mod stem;
pub mod tag;
pub mod thumbnail;
pub mod token;
pub mod trouble;
pub mod turns;
pub mod typo;
pub mod watch;
pub mod watching;

pub use capture::Captured;
pub use formats::Family;
pub use kind::Kind;
pub use language::words;

#[cfg(test)]
#[path = "../words/maker.rs"]
mod maker;
