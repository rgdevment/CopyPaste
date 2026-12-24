use super::super::marked_tests::{press, removing};
use super::super::scroll_tests::{mixed, pictures};
use super::super::tests::{Bench, id_at, tick, written};
use super::super::*;
use crate::wheel::{frames, notch, one, point};
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{LogicalPosition, SharedString};

const NOISE: f32 = 0.5;

#[derive(Debug, Clone, Copy)]
struct Laid {
    id: i32,
    at: i32,
    top: f32,
    tall: f32,
}

fn near(one: f32, other: f32) -> bool {
    (one - other).abs() < NOISE
}

fn same(before: &[Laid], after: &[Laid]) {
    let still = |(was, now): (&Laid, &Laid)| {
        (was.id, was.at) == (now.id, now.at) && near(was.top, now.top) && near(was.tall, now.tall)
    };
    assert!(
        before.len() == after.len() && before.iter().zip(after).all(still),
        "{before:?} went to {after:?}"
    );
}

fn laid(bench: &Bench) -> Vec<Laid> {
    laid_as(bench, "CardView")
}

fn laid_as(bench: &Bench, what: &str) -> Vec<Laid> {
    let rail = one(&bench.panel, "Rail::grip");
    let (from, to) = (
        rail.absolute_position().y,
        rail.absolute_position().y + rail.size().height,
    );
    let mut laid: Vec<Laid> = ElementHandle::find_by_element_type_name(&bench.panel, what)
        .filter_map(|card| {
            let at = i32::try_from(card.accessible_item_index()?).ok()?;
            let (top, tall) = (card.absolute_position().y, card.size().height);
            (top + tall > from && top < to).then(|| Laid {
                id: id_at(&bench.panel, at),
                at,
                top,
                tall,
            })
        })
        .collect();
    laid.sort_by_key(|card| card.at);
    laid
}

fn turn(bench: &Bench, notches: usize) {
    let at = LogicalPosition::new(
        200.0,
        one(&bench.panel, "Rail::grip").absolute_position().y + 200.0,
    );
    point(&bench.panel, at);
    for _ in 0..notches {
        notch(&bench.panel, at, -240.0);
        frames(4);
    }
}

fn wheel(bench: &Bench, notches: usize) {
    turn(bench, notches);
    frames(40);
}

fn click(panel: &Panel, position: LogicalPosition) {
    let button = PointerEventButton::Left;
    let window = panel.window();
    window.dispatch_event(WindowEvent::PointerPressed { position, button });
    window.dispatch_event(WindowEvent::PointerReleased { position, button });
}

fn click_on(bench: &Bench, card: Laid, says: &str) {
    point(
        &bench.panel,
        LogicalPosition::new(60.0, card.top + card.tall / 2.0),
    );
    frames(4);
    let button = ElementHandle::find_by_accessible_label(&bench.panel, says)
        .find(|button| {
            let middle = button.absolute_position().y + button.size().height / 2.0;
            (card.top..card.top + card.tall).contains(&middle)
        })
        .unwrap_or_else(|| panic!("no «{says}» on {card:?}"));
    let (corner, size) = (button.absolute_position(), button.size());
    let middle = LogicalPosition::new(corner.x + size.width / 2.0, corner.y + size.height / 2.0);
    point(&bench.panel, middle);
    click(&bench.panel, middle);
}

fn settled(bench: &Bench) {
    written(bench);
    frames(40);
}

fn delete(bench: &Bench, card: Laid) {
    click_on(bench, card, crate::say::say(panel::REMOVE));
    settled(bench);
}

fn stroke(bench: &Bench, key: Key) {
    press(&bench.panel, &[], &SharedString::from(key));
    frames(10);
}

fn supr(bench: &Bench) {
    let (_, held, text) = removing(&bench.panel);
    press(&bench.panel, &held, &text);
    settled(bench);
}

fn still_but_for(before: &[Laid], after: &[Laid], gone: Laid) {
    assert!(
        after.iter().all(|card| card.id != gone.id),
        "{gone:?} stays"
    );
    for card in before.iter().filter(|card| card.at < gone.at) {
        let now = after.iter().find(|now| now.id == card.id);
        let now = now.unwrap_or_else(|| panic!("{card:?} left the view: {after:?}"));
        assert!(near(now.top, card.top), "{card:?} went to {now:?}");
    }
    let next = before.iter().find(|card| card.at == gone.at + 1);
    if let Some(next) = next {
        let now = after.iter().find(|now| now.id == next.id);
        let now = now.unwrap_or_else(|| panic!("{next:?} left the view: {after:?}"));
        assert!(near(now.top, gone.top), "{now:?} is not where {gone:?} was");
    }
}

fn whole(bench: &Bench) -> Vec<Laid> {
    let rail = one(&bench.panel, "Rail::grip");
    let from = rail.absolute_position().y;
    let to = from + rail.size().height;
    laid(bench)
        .into_iter()
        .filter(|card| card.top >= from && card.top + card.tall <= to)
        .collect()
}

#[test]
fn deleting_with_the_button_far_down_leaves_the_list_where_it_was() {
    for notches in [6, 40, 160] {
        let bench = mixed(1_000);
        wheel(&bench, notches);
        let before = laid(&bench);
        let gone = whole(&bench)[1];
        assert!(gone.at > 5, "{gone:?}");
        delete(&bench, gone);
        still_but_for(&before, &laid(&bench), gone);
    }
}

#[test]
fn several_deleted_in_a_row_leave_the_list_where_it_was() {
    let bench = mixed(300);
    wheel(&bench, 40);
    for _ in 0..6 {
        let before = laid(&bench);
        let gone = whole(&bench)[2];
        delete(&bench, gone);
        still_but_for(&before, &laid(&bench), gone);
    }
}

#[test]
fn deleting_the_card_cut_by_the_top_leaves_the_next_one_in_sight() {
    let bench = mixed(300);
    let top = one(&bench.panel, "Rail::grip").absolute_position().y;
    for notches in 20..32 {
        wheel(&bench, notches % 7 + 1);
        let before = laid(&bench);
        let gone = before[0];
        let cut = top - gone.top;
        assert!(cut > -10.0, "{gone:?}");
        bench.panel.invoke_remove(gone.id);
        settled(&bench);
        let after = laid(&bench);
        let next = after.iter().find(|card| card.id == before[1].id);
        let next = next.unwrap_or_else(|| panic!("{:?} left the view: {after:?}", before[1]));
        assert!(
            next.top > gone.top - NOISE && next.top < gone.top.max(top) + NOISE,
            "{next:?} for {gone:?} under {top}"
        );
    }
}

#[test]
fn deleting_at_the_very_top_stays_at_the_top() {
    let bench = mixed(300);
    let before = laid(&bench);
    let gone = before[0];
    delete(&bench, gone);
    let after = laid(&bench);
    assert_eq!(after[0].id, before[1].id);
    assert!(near(after[0].top, gone.top), "{after:?}");
    assert_eq!(bench.panel.get_scroll_y(), 0.0);
}

#[test]
fn deleting_the_last_card_leaves_the_end_of_the_list_in_sight() {
    let bench = mixed(300);
    wheel(&bench, 200);
    for _ in 0..3 {
        let before = laid(&bench);
        let gone = *before.last().expect("cards");
        assert_eq!(gone.at + 1, bench.panel.get_cards().row_count() as i32);
        delete(&bench, gone);
        let after = laid(&bench);
        let last = after.last().expect("cards");
        assert_eq!(last.at + 1, gone.at, "the end is not in sight");
        assert_eq!(last.id, before[before.len() - 2].id);
        assert!(
            near(last.top + last.tall, gone.top + gone.tall),
            "{after:?}"
        );
    }
}

#[test]
fn deleting_with_another_card_chosen_by_keys_does_not_go_to_it() {
    let bench = mixed(300);
    bench.panel.invoke_focus_search();
    for _ in 0..3 {
        stroke(&bench, Key::DownArrow);
    }
    let chosen = id_at(&bench.panel, 3);
    wheel(&bench, 40);
    let before = laid(&bench);
    let gone = whole(&bench)[1];
    delete(&bench, gone);
    still_but_for(&before, &laid(&bench), gone);
    assert_eq!(id_at(&bench.panel, bench.panel.get_current()), chosen);
}

#[test]
fn pinning_and_unpinning_with_the_button_leaves_the_list_where_it_was() {
    let bench = mixed(300);
    wheel(&bench, 40);
    let before = laid(&bench);
    let card = whole(&bench)[1];
    for (says, pinned) in [(panel::PIN, true), (panel::UNPIN, false)] {
        click_on(&bench, card, crate::say::say(says));
        settled(&bench);
        same(&before, &laid(&bench));
        let now = bench.panel.get_cards().row_data(card.at as usize);
        assert_eq!(now.expect("the card").pinned, pinned);
    }
}

#[test]
fn unpinning_among_the_pinned_ones_takes_only_that_card_away() {
    let bench = mixed(300);
    for at in 0..60 {
        let id = i64::from(id_at(&bench.panel, at));
        let store = bench.app.state.borrow().store.clone();
        store.set_pinned(id, true, 1).expect("pinned");
    }
    bench.panel.invoke_pin_filter();
    frames(20);
    assert_eq!(bench.panel.get_cards().row_count(), 60);
    wheel(&bench, 8);
    let before = laid(&bench);
    let gone = whole(&bench)[1];
    click_on(&bench, gone, crate::say::say(panel::UNPIN));
    settled(&bench);
    still_but_for(&before, &laid(&bench), gone);
}

#[test]
fn deleting_a_card_leaves_another_one_open_and_the_list_where_it_was() {
    let bench = mixed(300);
    wheel(&bench, 40);
    let open = whole(&bench)[0];
    bench.panel.invoke_unfold_at(open.at);
    frames(40);
    let before = laid(&bench);
    let gone = before[2];
    delete(&bench, gone);
    still_but_for(&before, &laid(&bench), gone);
    assert!(bench.panel.get_opened());
    assert_eq!(id_at(&bench.panel, bench.panel.get_current()), open.id);
}

#[test]
fn deleting_the_open_card_puts_the_next_one_in_its_place_shut() {
    let bench = mixed(300);
    wheel(&bench, 40);
    let open = whole(&bench)[1];
    bench.panel.invoke_unfold_at(open.at);
    frames(40);
    let before = laid(&bench);
    let gone = before.iter().find(|card| card.id == open.id).copied();
    let gone = gone.expect("the open card");
    delete(&bench, gone);
    still_but_for(&before, &laid(&bench), gone);
    assert!(!bench.panel.get_opened());
}

#[test]
fn deleting_the_chosen_card_by_the_bottom_does_not_pull_the_next_one_up() {
    let bench = mixed(300);
    let mut pulled = 0;
    for _ in 0..6 {
        wheel(&bench, 7);
        let gone = *whole(&bench).last().expect("a whole card");
        bench.panel.set_current(gone.at);
        frames(10);
        let before = laid(&bench);
        let gone = *before.iter().find(|card| card.id == gone.id).expect("it");
        delete(&bench, gone);
        let after = laid(&bench);
        still_but_for(&before, &after, gone);
        let rail = one(&bench.panel, "Rail::grip");
        let bottom = rail.absolute_position().y + rail.size().height;
        let next = after.iter().find(|card| card.at == gone.at);
        pulled += usize::from(next.is_some_and(|next| next.top + next.tall > bottom));
    }
    assert!(pulled > 0, "no card was left cut, so this proves nothing");
}

#[test]
fn several_answers_at_once_leave_the_list_where_it_was() {
    let bench = mixed(300);
    wheel(&bench, 40);
    let before = laid(&bench);
    let first = bench.panel.get_first_seen();
    let above = [first - 3, first - 2, first - 1].map(|at| id_at(&bench.panel, at));
    for id in above {
        bench.panel.invoke_remove(id);
    }
    settled(&bench);
    let after = laid(&bench);
    for (was, now) in before.iter().zip(&after) {
        assert_eq!((was.id, was.at - 3), (now.id, now.at));
        assert!(near(was.top, now.top), "{was:?} went to {now:?}");
    }
}

#[test]
fn deleting_a_card_above_the_chosen_one_takes_its_sheet_and_its_mark_along() {
    let bench = mixed(300);
    bench.panel.invoke_focus_search();
    for _ in 0..4 {
        stroke(&bench, Key::DownArrow);
    }
    bench.panel.invoke_remove(id_at(&bench.panel, 1));
    settled(&bench);
    let state = bench.app.state.borrow();
    let rows = state.rows.as_ref().expect("rows");
    let (top, tall) = rows.span_of(3).expect("the chosen card");
    let panel = &bench.panel;
    assert_eq!((panel.get_current(), panel.get_mark_row()), (3, 3));
    assert_eq!(
        (panel.get_mark_anchor(), panel.get_mark_span()),
        (top, tall)
    );
    assert_eq!(
        (panel.get_sheet_anchor(), panel.get_sheet_span()),
        (top, tall)
    );
}

#[test]
fn a_key_pressed_while_the_wheel_glides_keeps_the_chosen_card_in_sight() {
    let bench = mixed(300);
    bench.panel.invoke_focus_search();
    let at = LogicalPosition::new(
        200.0,
        one(&bench.panel, "Rail::grip").absolute_position().y + 200.0,
    );
    point(&bench.panel, at);
    notch(&bench.panel, at, -240.0);
    frames(3);
    stroke(&bench, Key::DownArrow);
    frames(60);
    let chosen = bench.panel.get_current();
    assert!(
        whole(&bench).iter().any(|card| card.at == chosen),
        "{chosen} is cut"
    );
}

#[test]
fn deleting_every_card_ends_in_the_empty_panel() {
    let bench = mixed(3);
    for left in [2, 1, 0] {
        bench.panel.invoke_remove(id_at(&bench.panel, 0));
        settled(&bench);
        assert_eq!(bench.panel.get_cards().row_count(), left);
    }
    assert_eq!(bench.panel.get_current(), -1);
    assert!(!bench.panel.get_empty_title().is_empty());
}

#[test]
fn the_delete_key_after_the_wheel_does_not_take_the_list_back() {
    let bench = mixed(300);
    bench.panel.invoke_focus_search();
    wheel(&bench, 40);
    for _ in 0..4 {
        let before = laid(&bench);
        let marked = whole(&bench)[2];
        point(
            &bench.panel,
            LogicalPosition::new(60.0, marked.top + marked.tall / 2.0),
        );
        frames(4);
        assert_eq!(bench.panel.get_marked(), marked.at);
        supr(&bench);
        still_but_for(&before, &laid(&bench), marked);
    }
}

#[test]
fn the_delete_key_on_a_card_chosen_by_keys_leaves_the_list_and_marks_the_next() {
    let bench = mixed(300);
    bench.panel.invoke_focus_search();
    for _ in 0..30 {
        stroke(&bench, Key::DownArrow);
    }
    for _ in 0..3 {
        stroke(&bench, Key::UpArrow);
    }
    for _ in 0..3 {
        let before = laid(&bench);
        let at = bench.panel.get_current();
        let gone = *before.iter().find(|card| card.at == at).expect("in sight");
        let next = id_at(&bench.panel, at + 1);
        supr(&bench);
        still_but_for(&before, &laid(&bench), gone);
        assert_eq!(id_at(&bench.panel, bench.panel.get_current()), next);
    }
}

fn down_to(bench: &Bench, at: i32) {
    bench.panel.invoke_focus_search();
    while bench.panel.get_current() < at {
        stroke(bench, Key::DownArrow);
    }
    frames(60);
}

fn chosen(bench: &Bench) -> Laid {
    let at = bench.panel.get_current();
    let found = laid(bench).into_iter().find(|card| card.at == at);
    found.unwrap_or_else(|| panic!("card {at} is out of sight"))
}

fn bottom(bench: &Bench) -> f32 {
    let rail = one(&bench.panel, "Rail::grip");
    rail.absolute_position().y + rail.size().height
}

#[test]
fn the_delete_key_on_the_last_whole_card_moves_the_list_only_as_far_as_the_next_one_needs() {
    let bench = mixed(300);
    let (mut fitted, mut taller) = (0, 0);
    for at in 13..40 {
        down_to(&bench, at);
        let before = laid(&bench);
        let gone = chosen(&bench);
        let next = id_at(&bench.panel, at + 1);
        supr(&bench);
        let now = chosen(&bench);
        assert_eq!(now.id, next);
        assert!(
            now.top + now.tall < bottom(&bench) + NOISE,
            "{now:?} is cut"
        );
        if gone.top + now.tall < bottom(&bench) {
            still_but_for(&before, &laid(&bench), gone);
            fitted += 1;
        } else {
            assert!(now.top < gone.top, "{now:?} for {gone:?}");
            assert!(gone.top - now.top < now.tall - gone.tall + 9.0, "too far");
            taller += 1;
        }
    }
    assert!(
        fitted > 3 && taller > 0,
        "{fitted} fitted, {taller} did not"
    );
}

#[test]
fn the_delete_key_after_a_touch_of_the_wheel_still_shows_the_next_card_whole() {
    let bench = mixed(300);
    let mut taller = 0;
    for at in 13..30 {
        down_to(&bench, at);
        let over = LogicalPosition::new(200.0, bottom(&bench) - 200.0);
        point(&bench.panel, over);
        notch(&bench.panel, over, -4.0);
        let window = bench.panel.window();
        window.dispatch_event(WindowEvent::PointerExited);
        frames(40);
        assert!(bench.panel.get_gliding() && bench.panel.get_hovered() < 0);
        let gone = chosen(&bench);
        supr(&bench);
        let now = chosen(&bench);
        assert!(
            now.top + now.tall < bottom(&bench) + NOISE,
            "{now:?} is cut"
        );
        taller += usize::from(gone.top + now.tall > bottom(&bench));
    }
    assert!(taller > 0, "every next card fitted, so this proves nothing");
}

#[test]
fn the_delete_key_on_the_first_whole_card_leaves_the_list_where_it_was() {
    let bench = mixed(300);
    down_to(&bench, 40);
    while bench.panel.get_current() > 24 {
        stroke(&bench, Key::UpArrow);
    }
    frames(60);
    for _ in 0..4 {
        let before = laid(&bench);
        let gone = chosen(&bench);
        supr(&bench);
        still_but_for(&before, &laid(&bench), gone);
    }
}

#[test]
fn pinning_with_the_keys_the_last_whole_card_leaves_the_list_where_it_was() {
    let bench = mixed(300);
    for at in [13, 17, 22] {
        down_to(&bench, at);
        let before = laid(&bench);
        press(&bench.panel, &[Key::Control], &"p".into());
        settled(&bench);
        same(&before, &laid(&bench));
    }
}

#[test]
fn deleting_with_the_button_the_last_whole_card_leaves_the_list_where_it_was() {
    let bench = mixed(300);
    for at in [13, 17, 22] {
        down_to(&bench, at);
        let gone = chosen(&bench);
        point(
            &bench.panel,
            LogicalPosition::new(60.0, gone.top + gone.tall / 2.0),
        );
        frames(10);
        let before = laid(&bench);
        delete(&bench, gone);
        still_but_for(&before, &laid(&bench), gone);
    }
}

#[test]
fn the_delete_key_with_the_marked_card_out_of_sight_leaves_the_list_where_it_was() {
    let bench = mixed(300);
    bench.panel.invoke_focus_search();
    turn(&bench, 40);
    let window = bench.panel.window();
    window.dispatch_event(WindowEvent::PointerExited);
    frames(40);
    assert_eq!(bench.panel.get_marked(), 0);
    let before = laid(&bench);
    let first = id_at(&bench.panel, 0);
    supr(&bench);
    let after = laid(&bench);
    assert!(id_at(&bench.panel, 0) != first);
    assert_eq!(after.len(), before.len());
    for (was, now) in before.iter().zip(&after) {
        assert_eq!((was.id, was.at - 1), (now.id, now.at));
        assert!(near(was.top, now.top), "{was:?} went to {now:?}");
    }
}

#[test]
fn asking_to_delete_a_pinned_card_far_down_does_not_move_the_list() {
    let bench = mixed(300);
    wheel(&bench, 40);
    let gone = whole(&bench)[2];
    let store = bench.app.state.borrow().store.clone();
    store
        .set_pinned(i64::from(gone.id), true, 1)
        .expect("pinned");
    let before = laid(&bench);
    click_on(&bench, gone, crate::say::say(panel::REMOVE));
    frames(40);
    assert!(bench.panel.get_sheet_open());
    same(&before, &laid(&bench));
    bench
        .panel
        .invoke_sheet_chosen(crate::removing::REMOVE.into());
    settled(&bench);
    still_but_for(&before, &laid(&bench), gone);
}

#[test]
fn the_delete_key_on_a_picture_far_down_leaves_the_grid_where_it_was() {
    let bench = pictures(301);
    bench.panel.invoke_focus_search();
    wheel(&bench, 60);
    tick(100);
    let before = laid_as(&bench, "GridCell");
    let gone = before[2];
    assert!(gone.at > 120, "{gone:?}");
    point(
        &bench.panel,
        LogicalPosition::new(60.0, gone.top + gone.tall / 2.0),
    );
    frames(4);
    assert_eq!(bench.panel.get_marked(), gone.at);
    supr(&bench);
    let after = laid_as(&bench, "GridCell");
    assert_eq!(after.len(), before.len());
    for (was, now) in before.iter().zip(&after) {
        assert_eq!(was.at, now.at);
        assert!(near(was.top, now.top), "{was:?} went to {now:?}");
    }
    assert_eq!(after[2].id, before[3].id);
}
