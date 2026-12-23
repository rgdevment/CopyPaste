use super::*;
use crate::app::marked_tests::{press, removing, to_the_edge};
use crate::app::scroll_tests::{mixed, pictures};
use crate::app::tests::{Bench, bench_of, id_at, tick, written};
use slint::SharedString;
use slint::platform::{Key, WindowEvent};

type Heard = Rc<RefCell<Vec<(&'static str, i32)>>>;

fn bench() -> Bench {
    let bench = bench_of(6, false, |at| format!("clip {at}"));
    bench.panel.invoke_focus_search();
    bench
}

fn strike(bench: &Bench, held: &[Key], text: impl Into<SharedString>) {
    press(&bench.panel, held, &text.into());
    tick(300);
}

fn strike_digit(bench: &Bench, held: &[Key], digit: i32, writes: &str) {
    let window = bench.panel.window();
    for key in held {
        let text = SharedString::from(*key);
        window.dispatch_event(WindowEvent::KeyPressed { text });
    }
    bench.panel.set_digit(digit);
    let text = SharedString::from(writes);
    window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    bench.panel.set_digit(0);
    window.dispatch_event(WindowEvent::KeyReleased { text });
    for key in held {
        let text = SharedString::from(*key);
        window.dispatch_event(WindowEvent::KeyReleased { text });
    }
    tick(300);
}

fn hold(bench: &Bench, key: Key) {
    let text = SharedString::from(key);
    let window = bench.panel.window();
    window.dispatch_event(WindowEvent::KeyPressRepeated { text });
    tick(300);
}

fn write(bench: &Bench, said: &str) {
    for one in said.chars() {
        strike(bench, &[], SharedString::from(one));
    }
}

fn copies(bench: &Bench) -> Heard {
    let heard = Heard::default();
    let told = heard.clone();
    bench
        .panel
        .on_copy(move |id| told.borrow_mut().push(("copy", id)));
    heard
}

fn in_sight(bench: &Bench) -> bool {
    bench.panel.invoke_in_sight(bench.panel.get_current())
}

#[test]
fn control_c_copies_the_marked_card_without_pasting_it() {
    let bench = bench();
    let heard = copies(&bench);
    bench.panel.set_hovered(3);
    strike(&bench, &[Key::Control], "c");
    assert_eq!(*heard.borrow(), [("copy", id_at(&bench.panel, 3))]);
    assert_eq!(bench.panel.get_current(), 3);
}

#[test]
fn control_c_leaves_the_words_selected_in_the_search_to_the_search() {
    let bench = bench();
    let heard = copies(&bench);
    write(&bench, "clip");
    strike(&bench, &[Key::Shift], Key::LeftArrow);
    strike(&bench, &[Key::Control], "c");
    assert!(heard.borrow().is_empty());
}

#[test]
fn a_letter_written_with_altgr_neither_copies_nor_opens_the_views() {
    let bench = pictures(4);
    bench.panel.invoke_focus_search();
    let heard = copies(&bench);
    strike(&bench, &[Key::Control, Key::Alt], "c");
    strike(&bench, &[Key::Control, Key::Alt], "j");
    assert!(heard.borrow().is_empty());
    assert!(!bench.panel.get_sheet_open());
}

#[test]
fn copying_in_the_large_view_leaves_it_open() {
    let bench = bench();
    bench.panel.invoke_unfold_at(2);
    bench.panel.invoke_unfold_at(2);
    tick(300);
    assert!(bench.panel.get_expanded());
    strike(&bench, &[Key::Control], "c");
    assert!(bench.panel.get_expanded());
}

#[test]
fn control_j_opens_the_views_of_the_chosen_kind_under_its_chip() {
    let bench = pictures(4);
    bench.panel.invoke_focus_search();
    let chip = |key: &str, selected| crate::Chip {
        key: key.into(),
        label: key.into(),
        selected,
        has_ways: true,
        ..Default::default()
    };
    let chips = vec![chip("json", false), chip("image", true)];
    bench
        .panel
        .set_chips(slint::ModelRc::new(slint::VecModel::from(chips)));
    tick(300);
    strike(&bench, &[Key::Control], "j");
    assert!(bench.panel.get_sheet_open());
    assert!(bench.panel.get_chip_x() > 40.0);
    strike(&bench, &[], Key::DownArrow);
    strike(&bench, &[], Key::Return);
    assert_eq!(bench.panel.get_way(), "rows");
}

#[test]
fn control_j_does_nothing_where_there_is_one_view() {
    let bench = bench();
    strike(&bench, &[Key::Control], "j");
    assert!(!bench.panel.get_sheet_open());
}

fn told_of_a_version(bench: &Bench) -> Heard {
    let heard = Heard::default();
    let told = heard.clone();
    bench
        .panel
        .on_update_put_away(move || told.borrow_mut().push(("later", 0)));
    let told = heard.clone();
    bench
        .panel
        .on_update_taken(move || told.borrow_mut().push(("take", 0)));
    let told = heard.clone();
    bench
        .panel
        .on_paste(move |id| told.borrow_mut().push(("paste", id)));
    bench.panel.set_update_line("a new version".into());
    heard
}

#[test]
fn up_from_the_first_card_reaches_later_on_the_notice() {
    let bench = bench();
    let heard = told_of_a_version(&bench);
    strike(&bench, &[], Key::DownArrow);
    strike(&bench, &[], Key::UpArrow);
    assert_eq!(bench.panel.get_notice_at(), -1);
    strike(&bench, &[], Key::UpArrow);
    assert_eq!(bench.panel.get_notice_at(), 0);
    strike(&bench, &[], Key::Return);
    assert_eq!(*heard.borrow(), [("later", 0)]);
    assert_eq!(bench.panel.get_notice_at(), -1);
}

#[test]
fn the_notice_also_offers_to_update_and_down_goes_back_to_the_list() {
    let bench = bench();
    let heard = told_of_a_version(&bench);
    strike(&bench, &[], Key::UpArrow);
    strike(&bench, &[], Key::RightArrow);
    strike(&bench, &[], Key::Return);
    assert_eq!(*heard.borrow(), [("take", 0)]);
    strike(&bench, &[], Key::UpArrow);
    strike(&bench, &[], Key::DownArrow);
    assert_eq!(bench.panel.get_notice_at(), -1);
    assert_eq!(bench.panel.get_current(), 0);
    strike(&bench, &[], Key::Return);
    assert_eq!(heard.borrow().last().map(|one| one.0), Some("paste"));
}

#[test]
fn holding_up_stops_at_the_first_card() {
    let bench = bench();
    told_of_a_version(&bench);
    bench.panel.set_current(2);
    for _ in 0..6 {
        hold(&bench, Key::UpArrow);
    }
    assert_eq!(bench.panel.get_current(), 0);
    assert_eq!(bench.panel.get_notice_at(), -1);
}

#[test]
fn typing_from_the_notice_searches() {
    let bench = bench();
    told_of_a_version(&bench);
    strike(&bench, &[], Key::UpArrow);
    write(&bench, "clip");
    assert_eq!(bench.panel.get_query(), "clip");
    assert_eq!(bench.panel.get_notice_at(), -1);
}

#[test]
fn without_a_notice_up_stays_on_the_first_card() {
    let bench = bench();
    strike(&bench, &[], Key::UpArrow);
    assert_eq!(bench.panel.get_notice_at(), -1);
}

#[test]
fn a_page_down_and_a_page_up_move_the_choice_and_keep_it_in_sight() {
    let bench = mixed(90);
    bench.panel.invoke_focus_search();
    strike(&bench, &[], Key::PageDown);
    let first = bench.panel.get_current();
    assert!(first > 1, "it moved to {first}");
    assert!(in_sight(&bench));
    strike(&bench, &[], Key::PageDown);
    assert!(bench.panel.get_current() > first);
    assert!(in_sight(&bench));
    strike(&bench, &[], Key::PageUp);
    strike(&bench, &[], Key::PageUp);
    assert_eq!(bench.panel.get_current(), 0);
    assert!(in_sight(&bench));
}

#[test]
fn a_page_in_the_grid_keeps_the_column() {
    let bench = pictures(45);
    bench.panel.invoke_focus_search();
    bench.panel.set_current(1);
    strike(&bench, &[], Key::PageDown);
    let at = bench.panel.get_current();
    assert!(at > 2 && at % 2 == 1, "it moved to {at}");
    assert!(in_sight(&bench));
}

#[test]
fn end_reaches_the_last_card_of_a_long_history_and_home_comes_back() {
    let bench = mixed(700);
    bench.panel.invoke_focus_search();
    strike(&bench, &[], Key::End);
    crate::wheel::frames(60);
    assert_eq!(bench.panel.get_current(), 699);
    assert!(in_sight(&bench));
    strike(&bench, &[], Key::Home);
    crate::wheel::frames(60);
    assert_eq!(bench.panel.get_current(), 0);
    assert!(in_sight(&bench), "from {}", bench.panel.get_first_seen());
}

#[test]
fn with_words_in_the_search_home_and_the_arrows_correct_them() {
    let bench = bench();
    write(&bench, "clp");
    strike(&bench, &[], Key::LeftArrow);
    strike(&bench, &[], Key::LeftArrow);
    strike(&bench, &[], Key::RightArrow);
    assert!(!bench.panel.get_opened());
    strike(&bench, &[], Key::LeftArrow);
    strike(&bench, &[], Key::RightArrow);
    write(&bench, "l");
    assert_eq!(bench.panel.get_query(), "cllp");
    to_the_edge(&bench.panel, Key::Home);
    tick(300);
    write(&bench, "x");
    assert_eq!(bench.panel.get_query(), "xcllp");
}

#[test]
fn right_opens_the_card_once_the_cursor_is_at_the_end_of_the_words() {
    let bench = bench();
    write(&bench, "clip");
    to_the_edge(&bench.panel, Key::Home);
    strike(&bench, &[], Key::RightArrow);
    assert!(!bench.panel.get_opened());
    to_the_edge(&bench.panel, Key::End);
    strike(&bench, &[], Key::RightArrow);
    assert!(bench.panel.get_opened());
}

#[test]
fn going_to_the_start_of_the_words_leaves_the_open_card_open() {
    let bench = bench();
    write(&bench, "clip");
    strike(&bench, &[], Key::RightArrow);
    assert!(bench.panel.get_opened());
    to_the_edge(&bench.panel, Key::Home);
    tick(300);
    assert!(bench.panel.get_opened());
    write(&bench, "x");
    assert_eq!(bench.panel.get_query(), "xclip");
}

#[test]
fn the_left_arrow_alone_closes_the_open_card_before_it_moves_the_cursor() {
    let bench = bench();
    write(&bench, "clip");
    strike(&bench, &[], Key::RightArrow);
    strike(&bench, &[], Key::LeftArrow);
    assert!(!bench.panel.get_opened());
    write(&bench, "x");
    assert_eq!(bench.panel.get_query(), "clipx");
}

#[test]
fn delete_with_words_in_the_search_needs_a_card_chosen_with_the_keys() {
    let bench = bench();
    if bench.panel.global::<crate::Theme>().get_apple() {
        return;
    }
    let heard = Heard::default();
    let told = heard.clone();
    bench
        .panel
        .on_remove(move |id| told.borrow_mut().push(("remove", id)));
    let (_, held, delete) = removing(&bench.panel);
    write(&bench, "clip");
    strike(&bench, &held, delete.clone());
    assert!(heard.borrow().is_empty(), "nobody chose a card yet");
    strike(&bench, &[], Key::DownArrow);
    hold(&bench, Key::Delete);
    assert!(heard.borrow().is_empty(), "a key held down edits");
    strike(&bench, &held, delete.clone());
    assert_eq!(*heard.borrow(), [("remove", id_at(&bench.panel, 1))]);
    heard.borrow_mut().clear();
    strike(&bench, &[], Key::LeftArrow);
    strike(&bench, &held, delete);
    assert!(heard.borrow().is_empty());
    assert_eq!(bench.panel.get_query(), "cli");
}

#[test]
fn a_french_row_of_numbers_works_by_the_key_and_not_by_what_it_writes() {
    let bench = bench();
    let heard = Rc::new(RefCell::new(0));
    let told = heard.clone();
    bench.panel.on_pin_filter(move || *told.borrow_mut() += 1);
    strike_digit(&bench, &[Key::Control], 2, "é");
    assert_eq!(*heard.borrow(), 1);
    let writes: &[Key] = if bench.panel.global::<crate::Theme>().get_apple() {
        &[Key::Alt]
    } else {
        &[Key::Control, Key::Alt]
    };
    strike_digit(&bench, writes, 2, "~");
    assert_eq!(*heard.borrow(), 1);
    strike_digit(&bench, &[], 2, "é");
    assert_eq!(bench.panel.get_query(), "~é");
}

#[test]
fn a_french_row_of_numbers_chooses_in_the_sheet() {
    let bench = pictures(4);
    bench.panel.invoke_focus_search();
    strike(&bench, &[Key::Control], "j");
    strike_digit(&bench, &[], 2, "é");
    assert_eq!(bench.panel.get_way(), "rows");
    assert_eq!(bench.panel.get_query(), "");
}

#[test]
fn a_picture_of_the_grid_can_be_named_and_tagged_with_the_keys() {
    let bench = pictures(6);
    bench.panel.invoke_focus_search();
    strike(&bench, &[], Key::DownArrow);
    let id = id_at(&bench.panel, 1);
    strike(&bench, &[], Key::F2);
    write(&bench, "sea");
    strike(&bench, &[], Key::Return);
    written(&bench);
    let store = bench.app.state.borrow().store.clone();
    let name = store.label_of(i64::from(id)).expect("a read");
    assert_eq!(name.as_deref(), Some("sea"));
    assert_eq!(bench.panel.get_query(), "");
    let tags = if bench.panel.global::<crate::Theme>().get_apple() {
        "3"
    } else {
        "t"
    };
    strike(&bench, &[Key::Control], tags);
    assert!(bench.panel.get_tags_open());
}

#[test]
fn the_pointer_takes_the_ring_off_the_notice() {
    let bench = bench();
    let heard = told_of_a_version(&bench);
    strike(&bench, &[], Key::UpArrow);
    tick(300);
    for x in [180.0, 240.0] {
        let position = slint::LogicalPosition::new(x, 400.0);
        let window = bench.panel.window();
        window.dispatch_event(WindowEvent::PointerMoved { position });
        tick(100);
    }
    assert_eq!(bench.panel.get_notice_at(), -1);
    strike(&bench, &[], Key::Return);
    assert_eq!(heard.borrow().last().map(|one| one.0), Some("paste"));
}

#[test]
fn a_sheet_opened_over_the_notice_gets_the_keys() {
    let bench = bench();
    let heard = told_of_a_version(&bench);
    let told = heard.clone();
    bench
        .panel
        .on_sheet_chosen(move |_| told.borrow_mut().push(("form", 0)));
    strike(&bench, &[], Key::UpArrow);
    bench.panel.invoke_ask_forms(id_at(&bench.panel, 0));
    assert!(bench.panel.get_sheet_open());
    strike(&bench, &[], Key::Return);
    assert_eq!(*heard.borrow(), [("form", 0)]);
}

#[test]
fn a_change_of_filter_asks_to_choose_again_before_delete_removes() {
    let bench = bench();
    if bench.panel.global::<crate::Theme>().get_apple() {
        return;
    }
    let heard = Heard::default();
    let told = heard.clone();
    bench
        .panel
        .on_remove(move |id| told.borrow_mut().push(("remove", id)));
    write(&bench, "clip");
    strike(&bench, &[], Key::DownArrow);
    bench.app.choose_chip("text");
    tick(300);
    strike(&bench, &[], Key::Delete);
    assert!(heard.borrow().is_empty());
}

#[test]
fn delete_with_words_in_the_search_removes_one_card_after_another() {
    let bench = bench();
    if bench.panel.global::<crate::Theme>().get_apple() {
        return;
    }
    write(&bench, "clip");
    strike(&bench, &[], Key::DownArrow);
    strike(&bench, &[], Key::Delete);
    written(&bench);
    tick(300);
    strike(&bench, &[], Key::Delete);
    written(&bench);
    assert_eq!(bench.panel.get_cards().row_count(), 4);
}

fn wheeled(bench: &Bench) -> slint::LogicalPosition {
    bench.panel.invoke_focus_search();
    let at = slint::LogicalPosition::new(200.0, bench.panel.get_list_top() + 200.0);
    crate::wheel::point(&bench.panel, at);
    for _ in 0..12 {
        crate::wheel::notch(&bench.panel, at, -240.0);
        crate::wheel::frames(5);
    }
    crate::wheel::frames(40);
    assert!(bench.panel.get_hovered() > 5, "the pointer marks a card");
    at
}

fn search_for_clips(bench: &Bench) {
    write(bench, "clip");
}

fn filter_by_text(bench: &Bench) {
    bench.panel.invoke_chip_chosen("text".into(), false);
    tick(300);
}

fn everything_told(bench: &Bench) -> Heard {
    let heard = copies(bench);
    let told = heard.clone();
    bench
        .panel
        .on_paste(move |id| told.borrow_mut().push(("paste", id)));
    let told = heard.clone();
    bench
        .panel
        .on_remove(move |id| told.borrow_mut().push(("remove", id)));
    heard
}

#[test]
fn after_the_wheel_a_new_list_is_marked_on_its_first_card() {
    for change in [search_for_clips, filter_by_text] {
        let bench = bench_of(200, false, |at| format!("clip {at}"));
        let at = wheeled(&bench);
        change(&bench);
        assert_eq!(bench.panel.get_marked(), 0);
        assert!(in_sight(&bench));
        let first = id_at(&bench.panel, 0);
        let heard = everything_told(&bench);
        strike(&bench, &[], Key::Return);
        assert_eq!(*heard.borrow(), [("paste", first)]);
        strike(&bench, &[Key::Control], "c");
        assert_eq!(heard.borrow().last(), Some(&("copy", first)));
        strike(&bench, &[], Key::DownArrow);
        assert_eq!(bench.panel.get_marked(), 1);
        for by in [30.0, 60.0] {
            let to = slint::LogicalPosition::new(at.x + by, at.y);
            crate::wheel::point(&bench.panel, to);
        }
        assert!(bench.panel.get_hovered() > 0, "a real move marks again");
    }
}

#[test]
fn delete_after_the_wheel_and_a_new_list_never_reaches_a_hidden_card() {
    let bench = bench_of(200, false, |at| format!("clip {at}"));
    wheeled(&bench);
    search_for_clips(&bench);
    let heard = everything_told(&bench);
    let (_, held, delete) = removing(&bench.panel);
    strike(&bench, &held, delete.clone());
    assert!(heard.borrow().is_empty());

    let bench = bench_of(200, false, |at| format!("clip {at}"));
    wheeled(&bench);
    filter_by_text(&bench);
    let heard = everything_told(&bench);
    strike(&bench, &held, delete);
    assert_eq!(*heard.borrow(), [("remove", id_at(&bench.panel, 0))]);
}

#[test]
fn after_the_wheel_another_view_is_marked_on_its_first_card() {
    let bench = pictures(45);
    wheeled(&bench);
    strike(&bench, &[Key::Control], "j");
    strike(&bench, &[], Key::DownArrow);
    strike(&bench, &[], Key::Return);
    assert_eq!(bench.panel.get_way(), "rows");
    assert_eq!(bench.panel.get_marked(), 0);
    let heard = everything_told(&bench);
    strike(&bench, &[], Key::Return);
    assert_eq!(*heard.borrow(), [("paste", id_at(&bench.panel, 0))]);
}
