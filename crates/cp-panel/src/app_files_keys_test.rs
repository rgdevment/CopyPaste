use super::tests::{Bench, bench, names, opened, paths_kept, settled, taken_out};
use super::*;
use crate::app::marked_tests::{Stroke, press, removing};
use slint::platform::Key;

fn tick() {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(300));
}

fn strike(bench: &Bench, held: &[Key], text: impl Into<slint::SharedString>) {
    press(&bench.panel, held, &text.into());
    tick();
}

fn remove(bench: &Bench) {
    let (_, held, text): Stroke = removing(&bench.panel);
    strike(bench, &held, text);
    settled(bench);
}

fn spread_out() -> (Bench, i64) {
    let bench = bench();
    tick();
    bench.panel.invoke_focus_search();
    let id = opened(&bench);
    tick();
    (bench, id)
}

fn alive(bench: &Bench, id: i64) -> bool {
    let store = bench.app.state.borrow().store.clone();
    store.item(id).expect("a read").is_some()
}

#[test]
fn the_remove_key_takes_out_only_the_file_chosen_with_the_arrows() {
    let (bench, id) = spread_out();
    strike(&bench, &[], Key::RightArrow);
    remove(&bench);
    assert!(alive(&bench, id));
    assert_eq!(names(&bench.panel), ["one.png", "three.png", "inner"]);
    assert_eq!(paths_kept(&bench, id).len(), 3);
}

#[test]
fn control_o_opens_the_file_chosen_with_the_arrows() {
    for letter in ["o", "O"] {
        let (bench, _) = spread_out();
        let heard = Rc::new(RefCell::new(Vec::new()));
        let told = heard.clone();
        bench
            .panel
            .on_spot_open(move |at| told.borrow_mut().push(("file", at)));
        let told = heard.clone();
        bench
            .panel
            .on_open_asked(move |id| told.borrow_mut().push(("card", id)));
        strike(&bench, &[], Key::RightArrow);
        strike(&bench, &[], Key::RightArrow);
        strike(&bench, &[Key::Control], letter);
        assert_eq!(*heard.borrow(), [("file", 2)], "{letter}");
    }
}

#[test]
fn removing_down_to_the_last_file_leaves_a_plain_card() {
    let (bench, id) = spread_out();
    strike(&bench, &[], Key::RightArrow);
    for left in [3, 2, 1] {
        remove(&bench);
        assert!(alive(&bench, id), "with {left} left");
        assert_eq!(paths_kept(&bench, id).len(), left);
    }
    assert!(!bench.panel.get_opened());
    assert_eq!(bench.panel.get_spread(), -1);
}

#[test]
fn with_several_files_marked_the_remove_key_takes_out_only_the_chosen_one() {
    let (bench, id) = spread_out();
    strike(&bench, &[], Key::Space);
    strike(&bench, &[], Key::RightArrow);
    strike(&bench, &[], Key::Space);
    strike(&bench, &[], Key::RightArrow);
    remove(&bench);
    assert_eq!(names(&bench.panel), ["one.png", "two.txt", "inner"]);
    assert_eq!(picked_now(&bench.app.state, id), None);
}

#[test]
fn a_pinned_pile_loses_the_chosen_file_and_stays_pinned() {
    let (bench, id) = spread_out();
    let store = bench.app.state.borrow().store.clone();
    store.set_pinned(id, true, 12).expect("pinned");
    strike(&bench, &[], Key::RightArrow);
    remove(&bench);
    assert!(!bench.panel.get_sheet_open());
    assert_eq!(paths_kept(&bench, id).len(), 3);
    assert_eq!(store.pinned_of(id).expect("a read"), Some(true));
}

#[test]
fn a_pile_with_no_file_chosen_is_removed_whole() {
    let (bench, id) = spread_out();
    remove(&bench);
    assert!(!alive(&bench, id));
}

#[test]
fn a_pile_closed_again_is_removed_whole() {
    let (bench, id) = spread_out();
    strike(&bench, &[], Key::RightArrow);
    strike(&bench, &[], Key::Escape);
    assert!(!bench.panel.get_opened());
    remove(&bench);
    assert!(!alive(&bench, id));
}

#[test]
fn a_card_marked_by_the_pointer_goes_before_the_file_chosen_in_another() {
    let (bench, id) = spread_out();
    strike(&bench, &[], Key::RightArrow);
    let other = i32::from(bench.panel.get_current() == 0);
    let marked = id_at(&bench.panel, other).expect("a card");
    bench.panel.set_hovered(other);
    remove(&bench);
    assert!(!alive(&bench, marked));
    assert_eq!(paths_kept(&bench, id).len(), 4);
}

#[test]
fn the_remove_key_leaves_the_files_alone_while_it_edits_the_search() {
    let (bench, id) = spread_out();
    strike(&bench, &[], Key::RightArrow);
    bench.panel.set_query("one".into());
    remove(&bench);
    assert_eq!(paths_kept(&bench, id).len(), 4);
}

#[test]
fn in_the_large_view_the_remove_key_takes_out_the_chosen_file() {
    let (bench, id) = spread_out();
    bench.panel.set_expanded(true);
    tick();
    strike(&bench, &[], Key::RightArrow);
    bench
        .panel
        .set_hovered(i32::from(bench.panel.get_current() == 0));
    remove(&bench);
    assert_eq!(names(&bench.panel), ["one.png", "three.png", "inner"]);
    assert_eq!(paths_kept(&bench, id).len(), 3);
}

fn chosen(bench: &Bench) -> String {
    let at = usize::try_from(bench.panel.get_spot_at()).expect("a place");
    names(&bench.panel)[at].clone()
}

#[test]
fn removing_twice_in_the_middle_takes_the_chosen_file_and_the_one_after_it() {
    let (bench, _) = spread_out();
    strike(&bench, &[], Key::RightArrow);
    remove(&bench);
    assert_eq!(chosen(&bench), "three.png");
    remove(&bench);
    assert_eq!(names(&bench.panel), ["one.png", "inner"]);
    assert_eq!(chosen(&bench), "inner");
}

#[test]
fn removing_twice_at_the_end_takes_the_last_file_and_the_one_before_it() {
    let (bench, _) = spread_out();
    for _ in 0..3 {
        strike(&bench, &[], Key::RightArrow);
    }
    remove(&bench);
    assert_eq!(chosen(&bench), "three.png");
    remove(&bench);
    assert_eq!(names(&bench.panel), ["one.png", "two.txt"]);
    assert_eq!(chosen(&bench), "two.txt");
}

#[test]
fn the_button_on_another_file_leaves_the_choice_on_its_own() {
    let (bench, _) = spread_out();
    for _ in 0..2 {
        strike(&bench, &[], Key::RightArrow);
    }
    assert_eq!(chosen(&bench), "three.png");
    taken_out(&bench, 3);
    tick();
    assert_eq!(chosen(&bench), "three.png");
    taken_out(&bench, 0);
    tick();
    assert_eq!(names(&bench.panel), ["two.txt", "three.png"]);
    assert_eq!(chosen(&bench), "three.png");
}

#[test]
fn the_button_on_the_chosen_file_leaves_the_choice_in_its_place() {
    let (bench, _) = spread_out();
    strike(&bench, &[], Key::RightArrow);
    taken_out(&bench, 1);
    tick();
    assert_eq!(chosen(&bench), "three.png");
}

#[test]
fn control_c_copies_only_the_file_chosen_with_the_arrows() {
    let (bench, _) = spread_out();
    let heard = Rc::new(RefCell::new(Vec::new()));
    let told = heard.clone();
    bench
        .panel
        .on_spot_copy(move |at| told.borrow_mut().push(("file", at)));
    let told = heard.clone();
    bench
        .panel
        .on_copy(move |id| told.borrow_mut().push(("card", id)));
    strike(&bench, &[], Key::RightArrow);
    strike(&bench, &[Key::Control], "c");
    assert_eq!(*heard.borrow(), [("file", 1)]);
}

#[test]
fn delete_with_words_in_the_search_takes_out_the_file_chosen_with_the_arrows() {
    let (bench, id) = spread_out();
    if bench.panel.global::<crate::Theme>().get_apple() {
        return;
    }
    for one in ["o", "n", "e"] {
        strike(&bench, &[], one);
    }
    strike(&bench, &[], Key::RightArrow);
    strike(&bench, &[], Key::RightArrow);
    remove(&bench);
    assert_eq!(paths_kept(&bench, id).len(), 3);
}

#[test]
fn the_chosen_file_and_its_place_are_told() {
    let (bench, _) = spread_out();
    strike(&bench, &[], Key::RightArrow);
    let at = usize::try_from(bench.panel.get_spot_at()).expect("a file");
    let name = &names(&bench.panel)[at];
    let place = format!("{name}, {} de 4", at + 1);
    assert_eq!(bench.panel.get_told(), place.as_str());
}
