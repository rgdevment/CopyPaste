use super::*;

pub mod there {
    use std::cell::Cell;

    thread_local! {
        pub static MAY_PASTE: Cell<bool> = const { Cell::new(true) };
        pub static ASKED: Cell<u32> = const { Cell::new(0) };
        pub static OPENED: Cell<u32> = const { Cell::new(0) };
    }

    pub fn may_paste() -> bool {
        MAY_PASTE.get()
    }

    pub fn ask() {
        ASKED.set(ASKED.get() + 1);
    }

    pub fn open_settings() {
        OPENED.set(OPENED.get() + 1);
    }
}

pub fn without_permission() {
    settled();
    there::MAY_PASTE.set(false);
    there::ASKED.set(0);
    there::OPENED.set(0);
}

pub fn granted() {
    there::MAY_PASTE.set(true);
}

pub fn revoked() {
    there::MAY_PASTE.set(false);
}

pub fn asked_and_opened() -> (u32, u32) {
    (there::ASKED.get(), there::OPENED.get())
}

#[test]
fn only_a_paste_denied_for_want_of_the_permission_offers_to_grant_it() {
    without_permission();
    assert!(offered(Failure::SendDenied));
    for other in [
        Failure::NotForeground,
        Failure::ForegroundTimeout,
        Failure::NoKeyboardFocus,
        Failure::TargetGone,
        Failure::InputProtected,
        Failure::TargetElevated,
    ] {
        assert!(!offered(other), "{other:?}");
    }
    granted();
    assert!(!offered(Failure::SendDenied));
}

#[test]
fn the_notice_says_what_the_excuse_says() {
    for tag in ["en", "es", "zh-Hans", "zh-Hant"] {
        let language = crate::say::language_for(Some(tag));
        assert_eq!(
            language.say(panel::GRANT_LINE).to_lowercase(),
            language.say(panel::SEND_DENIED_MAC).to_lowercase()
        );
    }
}

#[test]
fn what_comes_back_by_itself_does_not_speak_of_a_copy() {
    for tag in ["en", "es", "zh-Hans", "zh-Hant"] {
        let language = crate::say::language_for(Some(tag));
        let (line, again) = (
            language.say(panel::GRANT_LINE),
            language.say(panel::GRANT_AGAIN),
        );
        assert!(
            line.starts_with(again) && again.len() < line.len(),
            "{again}"
        );
    }
}
