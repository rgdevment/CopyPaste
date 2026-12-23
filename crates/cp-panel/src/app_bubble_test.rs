use super::marked_tests::press;
use super::tests::{Bench, bench_of, id_at};
use super::*;
use crate::wheel::{frames, notch, point};
use i_slint_backend_testing::ElementHandle;
use slint::LogicalPosition;
use slint::platform::{Key, WindowEvent};

fn long(at: i64) -> String {
    format!(
        "clip {at}\n{}",
        "a line that goes on for a while\n".repeat(12)
    )
}

fn bench() -> Bench {
    let bench = bench_of(0, false, |_| String::new());
    let store = Store::open(&bench.db).expect("another hand on the store");
    for at in 1..=60 {
        let text = long(at);
        store
            .insert_item(&text, &cp_core::item::Item::plain(&text), &text, at)
            .expect("a clip");
    }
    bench.app.refresh();
    let shelf = bench.app.state.borrow().kept.clone();
    let mut kept = shelf.get();
    kept.look.bubble.on = true;
    shelf.set(kept);
    bench.panel.invoke_focus_search();
    bench.panel.set_quiet(false);
    frames(40);
    bench
}

fn over(bench: &Bench, at: i32, x: f32) -> LogicalPosition {
    let card = ElementHandle::find_by_element_type_name(&bench.panel, "CardView")
        .find(|card| card.accessible_item_index() == usize::try_from(at).ok())
        .unwrap_or_else(|| panic!("no card {at}"));
    LogicalPosition::new(x, card.absolute_position().y + 16.0)
}

fn up(bench: &Bench) -> Option<i32> {
    bench.app.state.borrow().balloon.showing()
}

fn jump(bench: &Bench, at: i32) {
    point(&bench.panel, over(bench, at, 100.0));
    frames(60);
}

fn budge(bench: &Bench, at: i32) {
    point(&bench.panel, over(bench, at, 104.0));
    frames(60);
}

fn rises(bench: &Bench, at: i32) {
    let wanted = id_at(&bench.panel, at);
    let panel = &bench.panel;
    assert_eq!(
        up(bench),
        Some(wanted),
        "card {at}: hovered {} chosen {} quiet {} mark-row {}",
        panel.get_hovered(),
        panel.get_current(),
        panel.get_quiet(),
        panel.get_mark_row(),
    );
}

#[test]
fn a_pointer_that_jumps_from_card_to_card_raises_each_bubble_wherever_it_lands() {
    for x in [40.0, 150.0, 250.0, 300.0, 330.0, 360.0, 400.0, 440.0] {
        let bench = bench();
        for at in [1, 2, 4, 3, 0] {
            point(&bench.panel, over(&bench, at, x));
            frames(60);
            rises(&bench, at);
        }
        point(&bench.panel, over(&bench, 2, x));
        frames(3);
        point(&bench.panel, over(&bench, 1, x));
        frames(60);
        rises(&bench, 1);
    }
}

#[test]
fn a_pointer_that_jumps_after_a_key_marks_the_card_it_lands_on() {
    let bench = bench();
    jump(&bench, 1);
    press(&bench.panel, &[], &Key::DownArrow.into());
    frames(60);
    rises(&bench, 2);
    jump(&bench, 3);
    rises(&bench, 3);
}

#[test]
fn a_pointer_that_jumps_after_a_copy_lands_marks_the_card_it_lands_on() {
    let bench = bench();
    jump(&bench, 1);
    bench.panel.invoke_arrived(false);
    frames(60);
    jump(&bench, 3);
    rises(&bench, 3);
}

#[test]
fn a_pointer_that_only_trembles_after_a_key_leaves_the_card_chosen_by_the_key() {
    let bench = bench();
    jump(&bench, 3);
    press(&bench.panel, &[], &Key::DownArrow.into());
    let chosen = bench.panel.get_marked();
    let still = over(&bench, 3, 100.0);
    for step in [0.0, 1.0, 2.0, 1.0] {
        point(&bench.panel, LogicalPosition::new(still.x + step, still.y));
        frames(4);
    }
    assert_eq!(bench.panel.get_marked(), chosen);
}

#[test]
fn a_panel_opened_under_a_still_pointer_keeps_the_newest_card_marked() {
    let bench = bench();
    jump(&bench, 1);
    press(&bench.panel, &[], &Key::DownArrow.into());
    bench.panel.hide().expect("hides");
    bench.panel.invoke_fresh_start();
    bench.panel.show().expect("shows");
    frames(60);
    rises(&bench, 0);
    jump(&bench, 3);
    assert_eq!(bench.panel.get_marked(), 0);
    budge(&bench, 3);
    rises(&bench, 3);
}

#[test]
fn the_bubble_rises_again_once_the_wheel_stops() {
    let bench = bench();
    jump(&bench, 1);
    let at = over(&bench, 2, 100.0);
    for _ in 0..5 {
        notch(&bench.panel, at, -60.0);
        frames(3);
    }
    frames(80);
    assert!(bench.panel.get_hovered() > 2);
    rises(&bench, bench.panel.get_hovered());
}

#[test]
fn moving_a_little_over_the_same_card_raises_the_bubble_that_losing_focus_put_away() {
    let bench = bench();
    jump(&bench, 2);
    rises(&bench, 2);
    let balloon = bench.app.state.borrow().balloon.clone();
    balloon.unfocused();
    frames(60);
    assert_eq!(up(&bench), None);
    budge(&bench, 2);
    rises(&bench, 2);
}

#[test]
fn a_pointer_back_from_outside_raises_the_bubble_of_the_same_card() {
    let bench = bench();
    jump(&bench, 2);
    let window = bench.panel.window();
    window.dispatch_event(WindowEvent::PointerExited);
    frames(60);
    jump(&bench, 2);
    rises(&bench, 2);
}
