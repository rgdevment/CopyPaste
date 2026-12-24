use objc2_application_services::{AXIsProcessTrustedWithOptions, kAXTrustedCheckOptionPrompt};
use objc2_core_foundation::{CFBoolean, CFDictionary, CFRetained, CFString};

unsafe extern "C" {
    fn CGPreflightPostEventAccess() -> bool;
    fn AXIsProcessTrusted() -> bool;
    fn IsSecureEventInputEnabled() -> bool;
}

pub fn can_post_events() -> bool {
    unsafe { CGPreflightPostEventAccess() }
}

// CGRequestPostEventAccess stays silent once AXIsProcessTrusted was called, and we call it at launch.
pub fn accessibility(prompts: bool) -> bool {
    let options = options(prompts);
    unsafe { AXIsProcessTrustedWithOptions(Some(options.as_opaque())) }
}

fn options(prompts: bool) -> CFRetained<CFDictionary<CFString, CFBoolean>> {
    let prompt = unsafe { kAXTrustedCheckOptionPrompt };
    CFDictionary::from_slices(&[prompt], &[CFBoolean::new(prompts)])
}

pub fn is_accessibility_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

pub fn is_secure_input_enabled() -> bool {
    unsafe { IsSecureEventInputEnabled() }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Readiness {
    pub can_post: bool,
    pub accessibility: bool,
    pub secure_input: bool,
}

impl Readiness {
    pub fn probe() -> Self {
        Self {
            can_post: can_post_events(),
            accessibility: is_accessibility_trusted(),
            secure_input: is_secure_input_enabled(),
        }
    }

    pub fn can_paste(&self) -> bool {
        self.can_post || self.accessibility
    }

    pub fn can_use_menu_fallback(&self) -> bool {
        self.accessibility
    }
}

#[cfg(test)]
#[path = "permissions_test.rs"]
mod tests;
