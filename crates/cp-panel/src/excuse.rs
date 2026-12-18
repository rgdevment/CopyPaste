use crate::say::Language;
use cp_core::paste::Failure;
use cp_core::words::panel;

pub fn why_not(failure: Failure, language: Language) -> &'static str {
    language.say(match failure {
        Failure::NotForeground | Failure::ForegroundTimeout => panel::NOT_FOREGROUND,
        Failure::NoKeyboardFocus => panel::NO_KEYBOARD_FOCUS,
        Failure::TargetGone => panel::TARGET_GONE,
        Failure::SendDenied if cfg!(target_os = "macos") => panel::SEND_DENIED_MAC,
        Failure::SendDenied => panel::SEND_DENIED,
        Failure::InputProtected => panel::INPUT_PROTECTED,
        Failure::TargetElevated => panel::TARGET_ELEVATED,
    })
}

pub fn cannot_open() -> &'static str {
    crate::say::say(panel::CANNOT_OPEN)
}

pub fn cannot_open_link() -> &'static str {
    crate::say::say(panel::CANNOT_OPEN_LINK)
}

pub fn cannot_name() -> &'static str {
    crate::say::say(panel::CANNOT_NAME)
}

pub fn cannot_pin(on: bool) -> &'static str {
    crate::say::say(if on {
        panel::CANNOT_PIN
    } else {
        panel::CANNOT_UNPIN
    })
}

pub fn cannot_remove() -> &'static str {
    crate::say::say(panel::CANNOT_REMOVE)
}

#[cfg(test)]
#[path = "excuse_test.rs"]
mod tests;
