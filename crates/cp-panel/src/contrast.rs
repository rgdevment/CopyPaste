use crate::Panel;
use crate::kept::Kept;
use slint::ComponentHandle;
use std::cell::Cell;
use std::time::Duration;

const LOOKS: Duration = Duration::from_millis(250);

thread_local! {
    static WATCH: slint::Timer = slint::Timer::default();
}

pub fn watch(ui: &Panel, worn: Kept, dress: impl Fn(&Panel, Kept) + 'static) {
    let weak = ui.as_weak();
    let was = Cell::new(crate::here::system_wants_contrast());
    WATCH.with(|timer| {
        timer.start(slint::TimerMode::Repeated, LOOKS, move || {
            let Some(ui) = weak.upgrade().filter(|ui| ui.window().is_visible()) else {
                WATCH.with(slint::Timer::stop);
                return;
            };
            let system = System {
                contrast: crate::here::system_wants_contrast(),
                light: crate::here::system_is_light(),
            };
            follow(&ui, &worn, was.replace(system.contrast), system, &dress);
        });
    });
}

#[derive(Clone, Copy)]
struct System {
    contrast: bool,
    light: bool,
}

fn follow(ui: &Panel, worn: &Kept, was: bool, system: System, dress: impl Fn(&Panel, Kept)) {
    let now = worn.clone().following(system.contrast);
    let theme = ui.global::<crate::Theme>();
    let relit = (was || system.contrast) && now.light(system.light) != theme.get_light();
    if relit || now.look.contrast != theme.get_contrast() {
        dress(ui, now);
    }
}

#[cfg(test)]
#[path = "contrast_test.rs"]
mod tests;
