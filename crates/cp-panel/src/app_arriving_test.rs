use super::*;
use crate::app::marked_tests::press;
use crate::app::tests::{Bench, bench_of, id_at, tick, written};
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, WindowEvent};

fn bench() -> Bench {
    let bench = bench_of(6, false, |at| format!("clip {at}"));
    bench.panel.invoke_focus_search();
    bench
}

fn stroke(bench: &Bench, key: impl Into<slint::SharedString>) {
    press(&bench.panel, &[], &key.into());
    tick(300);
}

fn lands(bench: &Bench, keeps_the_mark: bool) -> i32 {
    let id = Store::open(&bench.db)
        .expect("another hand on the store")
        .insert_text("newer", "newer", 1_000)
        .expect("a new clip");
    bench.panel.invoke_arrived(keeps_the_mark);
    tick(300);
    i32::try_from(id).expect("a small id")
}

fn listed(bench: &Bench) -> usize {
    bench.panel.get_cards().row_count()
}

fn marked(bench: &Bench) -> i32 {
    id_at(&bench.panel, bench.panel.get_marked())
}

#[test]
fn a_copy_made_after_opening_leaves_the_mark_on_the_first_card() {
    let bench = bench();
    let seen = marked(&bench);
    let newer = lands(&bench, true);
    assert_eq!(id_at(&bench.panel, 0), newer);
    assert_eq!(bench.panel.get_current(), 1);
    assert_eq!(marked(&bench), seen);
}

#[test]
fn a_copy_made_before_opening_takes_the_mark_when_it_lands() {
    let bench = bench();
    let newer = lands(&bench, false);
    assert_eq!(marked(&bench), newer);
}

#[test]
fn the_card_under_the_pointer_stays_marked_when_a_copy_lands() {
    for keeps in [true, false] {
        let bench = bench();
        bench.panel.set_hovered(3);
        let seen = marked(&bench);
        lands(&bench, keeps);
        assert_eq!(marked(&bench), seen);
        assert_eq!(bench.panel.get_marked(), 4);
    }
}

#[test]
fn an_open_card_stays_open_when_a_copy_lands() {
    let bench = bench();
    bench.panel.set_current(2);
    bench.panel.invoke_unfold_at(2);
    let seen = marked(&bench);
    lands(&bench, true);
    assert_eq!(marked(&bench), seen);
    assert!(bench.panel.get_opened());
}

#[test]
fn a_copy_that_lands_leaves_the_tag_sheet_and_what_was_typed() {
    let bench = bench();
    let seen = marked(&bench);
    bench.panel.invoke_ask_tags(seen);
    tick(300);
    stroke(&bench, "w");
    lands(&bench, false);
    stroke(&bench, "o");
    assert!(bench.panel.get_tags_open());
    assert_eq!(bench.panel.get_tags_text(), "wo");
    assert_eq!(bench.panel.get_query(), "");
    assert_eq!(listed(&bench), 6, "the list waits for the sheet");

    stroke(&bench, Key::Escape);
    assert!(!bench.panel.get_tags_open());
    assert_eq!(listed(&bench), 7);
    assert_eq!(marked(&bench), seen);
}

#[test]
fn a_copy_that_lands_leaves_the_large_view_and_then_the_open_card() {
    let bench = bench();
    bench.panel.set_current(2);
    bench.panel.invoke_unfold_at(2);
    bench.panel.invoke_unfold_at(2);
    tick(300);
    let seen = marked(&bench);
    lands(&bench, false);
    assert!(bench.panel.get_expanded());
    stroke(&bench, Key::LeftArrow);
    assert!(!bench.panel.get_expanded());
    assert_eq!(listed(&bench), 7);
    assert_eq!(marked(&bench), seen);
    assert!(bench.panel.get_opened());
}

#[test]
fn a_copy_that_lands_leaves_the_name_being_typed() {
    let bench = bench();
    let seen = marked(&bench);
    stroke(&bench, Key::F2);
    stroke(&bench, "w");
    lands(&bench, false);
    stroke(&bench, "o");
    stroke(&bench, Key::Return);
    written(&bench);
    let store = bench.app.state.borrow().store.clone();
    let name = store.label_of(i64::from(seen)).expect("a read");
    assert_eq!(name.as_deref(), Some("wo"));
    assert_eq!(bench.panel.get_naming(), -1);
    assert_eq!(listed(&bench), 7);
    assert_eq!(marked(&bench), seen);
}

#[test]
fn a_copy_that_lands_behind_a_sheet_is_listed_when_it_closes() {
    let bench = bench();
    long_sheet(&bench, 3);
    lands(&bench, false);
    assert!(bench.panel.get_sheet_open());
    assert_eq!(listed(&bench), 6);
    stroke(&bench, Key::Escape);
    assert!(!bench.panel.get_sheet_open());
    assert_eq!(listed(&bench), 7);
}

#[test]
fn tab_closes_the_tag_sheet_and_gives_the_keys_back_to_the_search() {
    for held in [&[][..], &[Key::Shift][..]] {
        let bench = bench();
        bench.panel.invoke_ask_tags(id_at(&bench.panel, 0));
        tick(300);
        press(&bench.panel, held, &Key::Tab.into());
        tick(300);
        assert!(!bench.panel.get_tags_open());
        stroke(&bench, "w");
        assert_eq!(bench.panel.get_query(), "w");
    }
}

fn long_sheet(bench: &Bench, count: usize) {
    let rows = (0..count).map(|at| FormRow {
        key: slint::format!("row{at}"),
        label: slint::format!("row {at}"),
        ..Default::default()
    });
    open_sheet(&bench.panel, "many", rows.collect());
    tick(300);
}

fn row_of(bench: &Bench, at: usize) -> Option<(f32, f32)> {
    let said = format!("row {at}");
    ElementHandle::find_by_element_type_name(&bench.panel, "Text")
        .find(|text| text.accessible_label().is_some_and(|label| label == said))
        .map(|text| (text.absolute_position().y, text.size().height))
}

fn in_sight(bench: &Bench, at: usize) -> bool {
    let bottom = bench.panel.window().size().to_logical(1.0).height - 10.0;
    row_of(bench, at).is_some_and(|(top, tall)| top >= 10.0 && top + tall <= bottom)
}

#[test]
fn a_sheet_longer_than_the_panel_follows_the_chosen_row() {
    let bench = bench();
    long_sheet(&bench, 30);
    assert!(in_sight(&bench, 0));
    assert!(!in_sight(&bench, 29));
    for _ in 0..29 {
        press(&bench.panel, &[], &Key::DownArrow.into());
    }
    tick(300);
    assert_eq!(bench.panel.get_sheet_current(), 29);
    assert!(in_sight(&bench, 29), "{:?}", row_of(&bench, 29));
    for _ in 0..29 {
        press(&bench.panel, &[], &Key::UpArrow.into());
    }
    tick(300);
    assert!(in_sight(&bench, 0), "{:?}", row_of(&bench, 0));
}

fn wheel(bench: &Bench) {
    let position = slint::LogicalPosition::new(240.0, 400.0);
    let window = bench.panel.window();
    window.dispatch_event(WindowEvent::PointerMoved { position });
    for _ in 0..40 {
        window.dispatch_event(WindowEvent::PointerScrolled {
            position,
            delta_x: 0.0,
            delta_y: -120.0,
        });
        tick(30);
    }
}

#[test]
fn the_wheel_moves_a_long_sheet_to_its_end_and_leaves_it_open() {
    let bench = bench();
    long_sheet(&bench, 30);
    wheel(&bench);
    assert!(bench.panel.get_sheet_open());
    assert!(in_sight(&bench, 29), "{:?}", row_of(&bench, 29));
}

#[test]
fn a_copy_counts_as_later_only_once_the_watcher_had_time_to_catch_up() {
    let bench = bench();
    let now = Instant::now();
    crate::showing::appear(&bench.panel);
    let late = now + cp_core::watching::CAUGHT_UP_WITHIN + Duration::from_millis(500);
    assert!(!crate::showing::was_open_before(now));
    assert!(!crate::showing::was_open_before(Instant::now()));
    assert!(crate::showing::was_open_before(late));
}

fn long_list() -> Bench {
    let bench = bench_of(200, false, |at| format!("clip {at}"));
    bench.panel.invoke_focus_search();
    bench
}

#[test]
fn a_copy_that_lands_far_down_the_list_leaves_the_marked_card_in_sight() {
    let bench = long_list();
    wheel(&bench);
    tick(600);
    let seen = marked(&bench);
    assert!(bench.panel.get_first_seen() > 10);
    lands(&bench, true);
    assert_eq!(marked(&bench), seen);
    let (first, last) = (bench.panel.get_first_seen(), bench.panel.get_last_seen());
    let at = bench.panel.get_marked();
    assert!(
        (first..=last).contains(&at),
        "{at} out of {first} to {last}"
    );
}

#[test]
fn the_wheel_that_closes_a_sheet_is_not_undone_by_the_copy_that_waited() {
    let bench = long_list();
    long_sheet(&bench, 3);
    lands(&bench, false);
    let position = slint::LogicalPosition::new(240.0, 500.0);
    let window = bench.panel.window();
    window.dispatch_event(WindowEvent::PointerMoved { position });
    for _ in 0..30 {
        window.dispatch_event(WindowEvent::PointerScrolled {
            position,
            delta_x: 0.0,
            delta_y: -120.0,
        });
        tick(30);
    }
    tick(600);
    assert!(!bench.panel.get_sheet_open());
    let scroll = bench.panel.get_scroll_y();
    assert!(scroll < -1_000.0, "the list went back to {scroll}");
}

#[test]
fn a_name_scrolled_out_of_sight_does_not_hold_back_the_copies() {
    let bench = long_list();
    stroke(&bench, Key::F2);
    wheel(&bench);
    tick(600);
    assert!(bench.panel.get_first_seen() > 0);
    let before = listed(&bench);
    lands(&bench, false);
    let newer = id_at(&bench.panel, 0);
    assert!(listed(&bench) >= before);
    assert_eq!(i64::from(newer), 201);
}

#[test]
fn a_name_on_the_first_card_is_kept_after_the_list_jumps_back_to_the_top() {
    let bench = long_list();
    wheel(&bench);
    tick(600);
    assert!(bench.panel.get_first_seen() > 0);
    refresh(&bench.panel, &bench.app.state);
    tick(300);
    assert_eq!(bench.panel.get_scroll_y(), 0.0);
    bench.panel.set_hovered(-1);
    stroke(&bench, Key::F2);
    stroke(&bench, "w");
    lands(&bench, false);
    assert_ne!(bench.panel.get_naming(), -1);
}

#[test]
fn a_copy_missed_while_hidden_is_listed_when_the_notice_that_brought_the_panel_back_ends() {
    let bench = bench();
    let before = listed(&bench);
    bench.panel.hide().expect("the panel hides");
    let store = Store::open(&bench.db).expect("another hand on the store");
    store.insert_text("missed", "missed", 900).expect("a clip");
    bench.app.state.borrow_mut().behind = true;
    bench.panel.show().expect("the panel shows");
    complain(&bench.panel, "a notice");
    tick(2_500);
    assert_eq!(listed(&bench), before + 1);
}
