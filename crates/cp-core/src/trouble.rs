#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    Unstarted,
    HistoryReplaced,
    HistoryUnopened,
    Undrawn,
    Unwatched,
    Unemptied,
    ClipboardDenied,
    Stopped,
    Unsteady,
    Unanswering,
    Unreachable,
}

pub const ALL: [Trouble; 11] = [
    Trouble::Unstarted,
    Trouble::HistoryReplaced,
    Trouble::HistoryUnopened,
    Trouble::Undrawn,
    Trouble::Unwatched,
    Trouble::Unemptied,
    Trouble::ClipboardDenied,
    Trouble::Stopped,
    Trouble::Unsteady,
    Trouble::Unanswering,
    Trouble::Unreachable,
];

impl Trouble {
    pub fn still_keeping(self) -> bool {
        matches!(self, Self::HistoryReplaced | Self::Unemptied)
    }

    pub fn key(self) -> &'static str {
        match self {
            Trouble::Unstarted => "unstarted",
            Trouble::HistoryReplaced => "history-replaced",
            Trouble::HistoryUnopened => "history-unopened",
            Trouble::Undrawn => "undrawn",
            Trouble::Unwatched => "unwatched",
            Trouble::Unemptied => "unemptied",
            Trouble::ClipboardDenied => "clipboard-denied",
            Trouble::Stopped => "stopped",
            Trouble::Unsteady => "unsteady",
            Trouble::Unanswering => "unanswering",
            Trouble::Unreachable => "unreachable",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        ALL.into_iter().find(|one| one.key() == key.trim())
    }

    pub fn worded_in(self, language: crate::language::Language) -> &'static str {
        use crate::words::troubles;
        language.say(match self {
            Trouble::Unstarted => troubles::UNSTARTED,
            Trouble::HistoryReplaced => troubles::HISTORY_REPLACED,
            Trouble::HistoryUnopened => troubles::HISTORY_UNOPENED,
            Trouble::Undrawn => troubles::UNDRAWN,
            Trouble::Unwatched => troubles::UNWATCHED,
            Trouble::Unemptied => troubles::UNEMPTIED,
            Trouble::ClipboardDenied => troubles::CLIPBOARD_DENIED,
            Trouble::Stopped => troubles::STOPPED,
            Trouble::Unsteady => troubles::UNSTEADY,
            Trouble::Unanswering => troubles::UNANSWERING,
            Trouble::Unreachable => troubles::UNREACHABLE,
        })
    }
}

#[cfg(test)]
#[path = "trouble_test.rs"]
mod tests;
