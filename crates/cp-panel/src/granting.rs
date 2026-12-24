use crate::{Chooser, Grant, Panel};
use cp_core::language::Text;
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
const NOWHERE: i32 = -1;

pub trait Bears: ComponentHandle + 'static {
    fn grant(&self) -> Grant;
    fn wear(&self, grant: Grant, at: i32);
}

impl Bears for Panel {
    fn grant(&self) -> Grant {
        self.get_grant()
    }

    fn wear(&self, grant: Grant, at: i32) {
        self.set_grant(grant);
        self.set_notice_at(at);
    }
}

impl Bears for Chooser {
    fn grant(&self) -> Grant {
        self.get_grant()
    }

    fn wear(&self, grant: Grant, at: i32) {
        self.set_grant(grant);
        self.set_notice_at(at);
    }
}

thread_local! {
    static ASKED: Cell<bool> = const { Cell::new(false) };
    static OWED: Cell<bool> = const { Cell::new(false) };
    static LOOKING: slint::Timer = slint::Timer::default();
    static LATER: slint::Timer = slint::Timer::default();
}

pub fn offered(why: Failure) -> bool {
    why == Failure::SendDenied && !there::may_paste()
}

pub fn show(ui: &impl Bears) {
    show_at(ui, panel::GRANT_LINE, TAKE);
}

pub fn show_unmarked(ui: &impl Bears) {
    show_at(ui, panel::GRANT_LINE, NOWHERE);
}

pub fn later(after: Duration, offer: impl FnMut() + 'static) {
    LATER.with(|timer| timer.start(slint::TimerMode::SingleShot, after, offer));
}

// what was asked for and is still missing is offered again each time the window opens
pub fn show_if_owed(ui: &impl Bears) {
    put_away(ui);
    if !OWED.get() {
        return;
    }
    if there::may_paste() {
        settled();
    } else {
        show_at(ui, panel::GRANT_AGAIN, NOWHERE);
    }
}

fn worn(ui: &impl Bears) -> bool {
    !ui.grant().line.is_empty()
}

fn show_at(ui: &impl Bears, line: Text, at: i32) {
    ui.wear(said(crate::say::say(line)), at);
    let weak = ui.as_weak();
    LOOKING.with(|timer| {
        timer.start(slint::TimerMode::Repeated, LOOKS, move || {
            let Some(ui) = weak.upgrade().filter(worn) else {
                return stop_looking();
            };
            if there::may_paste() {
                settled();
                put_away(&ui);
            } else if !ui.window().is_visible() {
                put_away(&ui);
            }
        });
    });
}

pub fn dismiss(ui: &impl Bears) {
    LATER.with(slint::Timer::stop);
    OWED.set(false);
    put_away(ui);
}

fn put_away(ui: &impl Bears) {
    if worn(ui) {
        ui.wear(Grant::default(), NOWHERE);
        stop_looking();
    }
}

fn settled() {
    ASKED.set(false);
    OWED.set(false);
}

// the system draws its dialog below a window that is always on top
pub fn take(ui: &impl Bears, step_aside: impl FnOnce()) {
    OWED.set(true);
    put_away(ui);
    step_aside();
    if ASKED.replace(true) {
        there::open_settings();
    } else {
        there::ask();
    }
}

fn said(line: &str) -> Grant {
    let say = |id| crate::say::say(id).into();
    Grant {
        line: line.into(),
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
