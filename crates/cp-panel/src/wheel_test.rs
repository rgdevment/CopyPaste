use super::tests::{bench, tick};
use super::*;
use i_slint_backend_testing::{ElementHandle, MotionPreference, set_motion_preference};
use i_slint_core::input::{BackendMouseEvent, TouchPhase};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, LogicalPosition};

pub fn notch(panel: &Panel, at: LogicalPosition, delta: f32) {
    turn(panel, at, delta, TouchPhase::Moved);
}

pub fn turn(panel: &Panel, at: LogicalPosition, delta: f32, phase: TouchPhase) {
    let mut turned = BackendMouseEvent::Wheel {
        position: Default::default(),
        delta_x: 0.0,
        delta_y: delta,
        phase,
    };
    if let BackendMouseEvent::Wheel { position, .. } = &mut turned {
        position.x = at.x;
        position.y = at.y;
    }
    panel.window().dispatch_event(WindowEvent::internal(turned));
}

pub fn point(panel: &Panel, at: LogicalPosition) {
    panel
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: at });
}

pub fn frames(count: usize) {
    for _ in 0..count {
        tick(10);
    }
}

fn middle(panel: &Panel) -> LogicalPosition {
    LogicalPosition::new(200.0, panel.get_list_top() + 200.0)
}

fn scrolled_by_ten(every: usize) -> f32 {
    let bench = bench(200);
    let at = middle(&bench.panel);
    point(&bench.panel, at);
    for _ in 0..10 {
        notch(&bench.panel, at, -60.0);
        frames(every);
    }
    frames(60);
    bench.panel.get_scroll_y()
}

pub fn one(panel: &Panel, id: &str) -> ElementHandle {
    ElementHandle::find_by_element_id(panel, id)
        .next()
        .unwrap_or_else(|| panic!("no {id} in the panel"))
}

pub fn knob(panel: &Panel) -> (f32, f32, f32) {
    let knob = one(panel, "Rail::knob");
    let rail = one(panel, "Rail::grip");
    let top = knob.absolute_position().y - rail.absolute_position().y;
    (top, knob.size().height, rail.size().height)
}

fn near(one: f32, other: f32) -> bool {
    (one - other).abs() < 1.0
}

#[test]
fn a_notch_moves_the_list_by_itself_once() {
    let bench = bench(200);
    let at = middle(&bench.panel);
    point(&bench.panel, at);
    notch(&bench.panel, at, -60.0);
    let mut before = 0.0;
    for _ in 0..40 {
        tick(10);
        let now = bench.panel.get_scroll_y();
        assert!(now <= before, "the list went back from {before} to {now}");
        before = now;
    }
    assert!(near(before, -60.0), "a notch of 60 moved it {before}");
}

#[test]
fn ten_quick_notches_go_as_far_as_ten_slow_ones() {
    let slow = scrolled_by_ten(30);
    for every in [1, 2, 5, 10] {
        let quick = scrolled_by_ten(every);
        assert!(
            near(slow, quick),
            "{slow} against {quick}, one each {every}0 ms"
        );
    }
    assert!(slow < -500.0, "ten notches moved only {slow}");
}

#[test]
fn with_less_motion_a_notch_and_an_opening_card_land_at_once() {
    let bench = bench(200);
    set_motion_preference(MotionPreference::Reduced);
    let at = middle(&bench.panel);
    point(&bench.panel, at);
    notch(&bench.panel, at, -60.0);
    assert!(near(bench.panel.get_scroll_y(), -60.0));
    frames(40);
    bench.panel.set_current(2);
    bench.panel.set_hovered(2);
    bench.panel.set_opened(true);
    tick(1);
    let opened = bench.panel.get_mark_span();
    frames(40);
    set_motion_preference(MotionPreference::NoPreference);
    assert_eq!(opened, bench.panel.get_mark_span());
}

fn dots_seen(panel: &Panel) -> (f32, f32) {
    panel.set_sheet_rows(slint::VecModel::from_slice(&[FormRow {
        key: "one".into(),
        ..Default::default()
    }]));
    panel.set_sheet_busy(true);
    panel.set_sheet_making("one".into());
    panel.set_sheet_open(true);
    let mut seen = (1.0f32, 0.0f32);
    for _ in 0..150 {
        tick(10);
        let now = one(panel, "Panel::dots").computed_opacity();
        seen = (seen.0.min(now), seen.1.max(now));
    }
    panel.set_sheet_open(false);
    seen
}

#[test]
fn the_waiting_dots_beat_and_with_less_motion_stay_whole() {
    let bench = bench(5);
    let (dim, whole) = dots_seen(&bench.panel);
    assert!(dim < 0.5 && whole > 0.9, "{dim} to {whole}");
    set_motion_preference(MotionPreference::Reduced);
    let still = dots_seen(&bench.panel);
    set_motion_preference(MotionPreference::NoPreference);
    assert_eq!(still, (1.0, 1.0));
}
