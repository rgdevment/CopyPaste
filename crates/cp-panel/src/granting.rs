use crate::{Chooser, Grant, Panel};
use cp_core::paste::Failure;
use cp_core::words::panel;
use slint::ComponentHandle;
use std::cell::Cell;
use std::time::Duration;

#[cfg(test)]
use tests::there;
#[cfg(test)]
pub use tests::{asked_and_opened, granted, revoked, without_permission};

pub const LOOKS: Duration = Duration::from_secs(1);

const TAKE: i32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Took {
    Asked,
    Opened,
}

pub trait Bears: ComponentHandle + 'static {
    fn worn(&self) -> bool;
    fn wear(&self, grant: Grant, at: i32);
}

impl Bears for Panel {
    fn worn(&self) -> bool {
        !self.get_grant().line.is_empty()
    }

    fn wear(&self, grant: Grant, at: i32) {
        self.set_grant(grant);
        self.set_notice_at(at);
    }
}

impl Bears for Chooser {
    fn worn(&self) -> bool {
        !self.get_grant().line.is_empty()
    }

    fn wear(&self, grant: Grant, at: i32) {
        self.set_grant(grant);
        self.set_notice_at(at);
    }
}

thread_local! {
    static ASKED: Cell<bool> = const { Cell::new(false) };
    static LOOKING: slint::Timer = slint::Timer::default();
}

pub fn offered(why: Failure) -> bool {
    why == Failure::SendDenied && !there::may_paste()
}

pub fn show(ui: &impl Bears) {
    ui.wear(said(), TAKE);
    let weak = ui.as_weak();
    LOOKING.with(|timer| {
        timer.start(slint::TimerMode::Repeated, LOOKS, move || {
            let Some(ui) = weak.upgrade().filter(Bears::worn) else {
                return stop_looking();
            };
            if there::may_paste() {
                ASKED.set(false);
                put_away(&ui);
            } else if !ui.window().is_visible() {
                put_away(&ui);
            }
        });
    });
}

pub fn put_away(ui: &impl Bears) {
    if ui.worn() {
        ui.wear(Grant::default(), -1);
        stop_looking();
    }
}

pub fn take(ui: &impl Bears) -> Took {
    if ASKED.replace(true) {
        put_away(ui);
        there::open_settings();
        return Took::Opened;
    }
    there::ask();
    ui.wear(said(), TAKE);
    Took::Asked
}

fn said() -> Grant {
    let say = |id| crate::say::say(id).into();
    Grant {
        line: say(panel::GRANT_LINE),
        take: say(if ASKED.get() {
            panel::GRANT_OPEN
        } else {
            panel::GRANT_ASK
        }),
        later: say(panel::UPDATE_LATER),
        key: say(panel::GRANT_KEY),
    }
}

fn stop_looking() {
    LOOKING.with(slint::Timer::stop);
}

#[cfg(not(test))]
#[path = "granting_there.rs"]
mod there;

#[cfg(test)]
#[path = "granting_test.rs"]
mod tests;
