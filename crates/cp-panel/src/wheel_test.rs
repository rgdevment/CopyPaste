use super::tests::{Bench, bench, grid_bench, theme_of, tick};
use super::*;
use i_slint_backend_testing::{ElementHandle, MotionPreference, set_motion_preference};
use i_slint_core::input::{BackendMouseEvent, TouchPhase};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition};

pub fn notch(panel: &Panel, at: LogicalPosition, delta: f32) {
    let mut turned = BackendMouseEvent::Wheel {
        position: Default::default(),
        delta_x: 0.0,
        delta_y: delta,
        phase: TouchPhase::Moved,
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

fn one(panel: &Panel, id: &str) -> ElementHandle {
    ElementHandle::find_by_element_id(panel, id)
        .next()
        .unwrap_or_else(|| panic!("no {id} in the panel"))
}

fn knob(panel: &Panel) -> (f32, f32, f32) {
    let knob = one(panel, "Rail::knob");
    let rail = one(panel, "Rail::grip");
    let top = knob.absolute_position().y - rail.absolute_position().y;
    (top, knob.size().height, rail.size().height)
}

fn drag(panel: &Panel, from: f32, to: f32) {
    let rail = one(panel, "Rail::grip");
    let corner = rail.absolute_position();
    let at = |y: f32| LogicalPosition::new(corner.x + 9.0, corner.y + y);
    let window = panel.window();
    point(panel, at(from));
    window.dispatch_event(WindowEvent::PointerPressed {
        position: at(from),
        button: PointerEventButton::Left,
    });
    point(panel, at((from + to) / 2.0));
    point(panel, at(to));
    window.dispatch_event(WindowEvent::PointerReleased {
        position: at(to),
        button: PointerEventButton::Left,
    });
    frames(20);
}

fn near(one: f32, other: f32) -> bool {
    (one - other).abs() < 1.0
}

fn last_in_sight(bench: &Bench) -> bool {
    let panel = &bench.panel;
    panel.get_last_seen() == i32::try_from(slint::Model::row_count(&panel.get_cards())).unwrap() - 1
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
fn the_knob_starts_at_the_top_and_ends_whole_at_the_bottom() {
    let bench = bench(1_000);
    let (top, tall, rail) = knob(&bench.panel);
    assert!(near(top, 0.0), "it starts at {top}");
    assert!(near(tall, 30.0), "a thousand cards leave it at {tall}");
    drag(&bench.panel, 5.0, rail + 200.0);
    let (top, tall, rail) = knob(&bench.panel);
    assert!(
        near(top + tall, rail),
        "it ends at {} of {rail}",
        top + tall
    );
    assert!(last_in_sight(&bench), "{}", bench.panel.get_last_seen());
}

#[test]
fn the_knob_stays_under_the_pointer_that_drags_it() {
    let bench = bench(300);
    for to in [90.0, 260.0, 40.0] {
        let (top, tall, _) = knob(&bench.panel);
        drag(&bench.panel, top + tall / 2.0, to);
        let (top, tall, _) = knob(&bench.panel);
        assert!(
            near(top + tall / 2.0, to),
            "dragged to {to}, it is at {}",
            top + tall / 2.0
        );
    }
}

#[test]
fn pressing_the_rail_away_from_the_knob_brings_it_there() {
    let bench = bench(300);
    drag(&bench.panel, 300.0, 300.0);
    let (top, tall, _) = knob(&bench.panel);
    assert!(near(top + tall / 2.0, 300.0), "it is at {top} by {tall}");
}

#[test]
fn a_list_that_fits_has_no_knob() {
    let bench = bench(2);
    assert_eq!(one(&bench.panel, "Rail::knob").computed_opacity(), 0.0);
}

#[test]
fn the_image_grid_has_the_same_rail_from_end_to_end() {
    let (bench, _) = grid_bench(200);
    let (top, tall, rail) = knob(&bench.panel);
    assert!(near(top, 0.0), "it starts at {top}");
    assert!(tall < rail, "{tall} of {rail}");
    drag(&bench.panel, 5.0, rail + 200.0);
    let (top, tall, rail) = knob(&bench.panel);
    assert!(
        near(top + tall, rail),
        "it ends at {} of {rail}",
        top + tall
    );
    drag(&bench.panel, rail - 5.0, -200.0);
    assert!(near(knob(&bench.panel).0, 0.0));
}

#[test]
fn the_wheel_moves_the_image_grid_and_its_knob() {
    let (bench, top) = grid_bench(200);
    let at = LogicalPosition::new(200.0, top + 200.0);
    point(&bench.panel, at);
    for _ in 0..20 {
        notch(&bench.panel, at, -60.0);
        frames(5);
    }
    frames(30);
    assert!(knob(&bench.panel).0 > 10.0, "{:?}", knob(&bench.panel));
}

#[test]
fn the_knob_is_thin_until_the_pointer_comes_near_and_only_shows_while_moving_on_a_mac() {
    let bench = bench(200);
    frames(100);
    let resting = one(&bench.panel, "Rail::knob");
    if theme_of(&bench.panel).get_apple() {
        assert_eq!(resting.computed_opacity(), 0.0);
        let at = middle(&bench.panel);
        point(&bench.panel, at);
        notch(&bench.panel, at, -60.0);
        frames(40);
        assert_eq!(resting.computed_opacity(), 1.0);
        frames(100);
        assert_eq!(resting.computed_opacity(), 0.0);
    } else {
        assert_eq!(resting.computed_opacity(), 1.0);
        assert_eq!(resting.size().width, 2.0);
    }
    let corner = one(&bench.panel, "Rail::grip").absolute_position();
    point(
        &bench.panel,
        LogicalPosition::new(corner.x + 9.0, corner.y + 200.0),
    );
    frames(20);
    assert_eq!(resting.computed_opacity(), 1.0);
    assert_eq!(resting.size().width, 6.0);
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
