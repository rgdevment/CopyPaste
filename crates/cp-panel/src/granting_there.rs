pub use platform::{ask, may_paste, open_settings};

#[cfg(target_os = "macos")]
mod platform {
    use cp_mac_sys::permissions::{Readiness, accessibility, can_post_events};

    const PRIVACY_PANE: &str =
        "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";

    pub fn may_paste() -> bool {
        Readiness::probe().can_paste()
    }

    pub fn ask() {
        if !can_post_events() {
            accessibility(true);
        }
    }

    pub fn open_settings() {
        if !crate::here::open_link(PRIVACY_PANE) {
            crate::note::note("the accessibility settings could not be opened");
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    pub fn may_paste() -> bool {
        true
    }

    pub fn ask() {}

    pub fn open_settings() {}
}
