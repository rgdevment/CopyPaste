use super::tests::{Bench, bench, group_at, names, opened, paths_kept, settled, taken_out};
use super::*;

const AT_ONCE: Duration = Duration::from_secs(2);

fn held(bench: &Bench) -> rusqlite::Connection {
    let db = bench.app.state.borrow().options.db.clone();
    let other = rusqlite::Connection::open(db).expect("another connection");
    other
        .execute_batch("BEGIN IMMEDIATE;")
        .expect("the write lock is taken");
    other
}

#[test]
fn taking_a_file_out_while_the_history_is_held_never_stops_the_window() {
    let bench = bench();
    let id = opened(&bench);
    let other = held(&bench);

    let began = Instant::now();
    bench.panel.invoke_spot_drop(1);

    assert!(
        began.elapsed() < AT_ONCE,
        "the window waited {:?}",
        began.elapsed()
    );
    assert_eq!(names(&bench.panel).len(), 4, "still kept, so still shown");
    assert_eq!(paths_kept(&bench, id).len(), 4);
    other.execute_batch("ROLLBACK;").expect("let go");
}

fn let_go(other: &rusqlite::Connection, bench: &Bench) {
    other.execute_batch("ROLLBACK;").expect("let go");
    settled(bench);
}

fn card(bench: &Bench, at: i32) -> crate::Card {
    bench
        .panel
        .get_cards()
        .row_data(usize::try_from(at).expect("a row"))
        .expect("a card")
}

fn loose_at(bench: &Bench) -> i32 {
    (0..bench.panel.get_cards().row_count())
        .find(|at| {
            bench
                .panel
                .get_cards()
                .row_data(*at)
                .is_some_and(|card| card.files_show.is_empty())
        })
        .and_then(|at| i32::try_from(at).ok())
        .expect("the loose clip")
}

fn chosen(bench: &Bench) -> String {
    let at = usize::try_from(bench.panel.get_spot_at()).expect("a spot");
    names(&bench.panel)[at].clone()
}

fn kept(bench: &Bench, places: &[usize]) -> Vec<String> {
    places.iter().map(|at| bench.paths[*at].clone()).collect()
}

fn opened_with_two() -> (Bench, i64) {
    let bench = bench();
    let id = opened(&bench);
    taken_out(&bench, 3);
    taken_out(&bench, 2);
    (bench, id)
}

#[test]
fn a_file_asked_for_while_the_history_is_held_leaves_once_it_is_free() {
    let bench = bench();
    let id = opened(&bench);
    let other = held(&bench);
    bench.panel.invoke_spot_drop(1);

    let_go(&other, &bench);

    assert_eq!(paths_kept(&bench, id), kept(&bench, &[0, 2, 3]));
    assert_eq!(names(&bench.panel), ["one.png", "three.png", "inner"]);
}

#[test]
fn asking_twice_for_the_same_file_takes_out_only_that_one() {
    let bench = bench();
    let id = opened(&bench);
    let other = held(&bench);
    bench.panel.invoke_spot_drop(1);
    bench.panel.invoke_spot_marked(2);
    bench.panel.invoke_spot_drop(1);
    assert_eq!(
        picked_now(&bench.app.state, id),
        Some(kept(&bench, &[2])),
        "a file already asked for is not asked for again"
    );

    let_go(&other, &bench);

    assert_eq!(paths_kept(&bench, id), kept(&bench, &[0, 2, 3]));
    assert!(!bench.panel.get_complaining());
}

#[test]
fn two_files_asked_for_during_the_wait_are_the_two_that_leave() {
    let bench = bench();
    let id = opened(&bench);
    let other = held(&bench);
    bench.panel.invoke_spot_drop(0);
    bench.panel.invoke_spot_drop(1);

    let_go(&other, &bench);

    assert_eq!(paths_kept(&bench, id), kept(&bench, &[2, 3]));
    assert_eq!(names(&bench.panel), ["three.png", "inner"]);
}

#[test]
fn asking_for_a_file_clears_the_marks_and_keeps_those_made_during_the_wait() {
    let bench = bench();
    let id = opened(&bench);
    bench.panel.invoke_spot_marked(3);
    assert_eq!(picked_now(&bench.app.state, id), Some(kept(&bench, &[3])));
    let other = held(&bench);

    bench.panel.invoke_spot_drop(1);
    assert_eq!(picked_now(&bench.app.state, id), None);
    bench.panel.invoke_spot_marked(2);
    let_go(&other, &bench);

    assert_eq!(picked_now(&bench.app.state, id), Some(kept(&bench, &[2])));
    let marks: Vec<bool> = (0..3)
        .filter_map(|at| bench.panel.get_spots().row_data(at))
        .map(|spot| spot.marked)
        .collect();
    assert_eq!(marks, [false, true, false]);
}

#[test]
fn a_choice_moved_during_the_wait_stays_on_its_own_file() {
    let bench = bench();
    opened(&bench);
    let other = held(&bench);
    bench.panel.invoke_spot_drop(0);
    bench.panel.set_spot_at(2);

    let_go(&other, &bench);

    assert_eq!(chosen(&bench), "three.png");
}

#[test]
fn a_choice_on_the_file_that_leaves_moves_to_the_next_one() {
    let bench = bench();
    opened(&bench);
    let other = held(&bench);
    bench.panel.invoke_spot_drop(1);
    bench.panel.set_spot_at(1);

    let_go(&other, &bench);

    assert_eq!(chosen(&bench), "three.png");
}

#[test]
fn a_choice_on_the_last_file_that_leaves_moves_to_the_new_last_one() {
    let bench = bench();
    opened(&bench);
    let other = held(&bench);
    bench.panel.invoke_spot_drop(3);
    bench.panel.set_spot_at(3);

    let_go(&other, &bench);

    assert_eq!(chosen(&bench), "three.png");
}

#[test]
fn a_card_closed_during_the_wait_still_shows_the_new_count() {
    let bench = bench();
    let id = opened(&bench);
    let at = group_at(&bench.panel);
    let other = held(&bench);
    bench.panel.invoke_spot_drop(1);
    bench.panel.set_opened(false);
    follow(&bench.panel, &bench.app.state);

    let_go(&other, &bench);

    assert_eq!(paths_kept(&bench, id), kept(&bench, &[0, 2, 3]));
    assert_eq!(card(&bench, at).files_count, 3);
    assert_eq!(bench.panel.get_spread(), -1);
    assert!(bench.app.state.borrow().spread.is_none());
}

#[test]
fn another_card_opened_during_the_wait_stays_open() {
    let (bench, id) = opened_with_two();
    let loose = loose_at(&bench);
    let group = group_at(&bench.panel);
    let other = held(&bench);
    bench.panel.invoke_spot_drop(1);
    bench.panel.set_current(loose);
    follow(&bench.panel, &bench.app.state);

    let_go(&other, &bench);

    assert_eq!(paths_kept(&bench, id), kept(&bench, &[0]));
    assert!(bench.panel.get_opened());
    assert_eq!(bench.panel.get_current(), loose);
    assert!(
        card(&bench, group).files_show.is_empty(),
        "a plain card now"
    );
    assert!(!bench.panel.get_complaining());
}

fn asked_as_the_group_is_deleted(bench: &Bench, id: i64) {
    let other = held(bench);
    bench.panel.invoke_spot_drop(1);
    other
        .execute("UPDATE items SET deleted_at = 3 WHERE id = ?1", [id])
        .expect("deleted");
    other
        .execute("DELETE FROM item_formats WHERE item_id = ?1", [id])
        .expect("emptied");
    other.execute_batch("COMMIT;").expect("landed");
}

#[test]
fn a_group_deleted_while_still_open_says_the_file_was_not_taken_out() {
    let bench = bench();
    let id = opened(&bench);
    asked_as_the_group_is_deleted(&bench, id);

    settled(&bench);

    assert!(bench.panel.get_complaining());
    assert_eq!(
        bench.panel.get_count_text().as_str(),
        crate::say::say(panel::SPOT_DROP_FAILED)
    );
}

#[test]
fn a_group_deleted_during_the_wait_is_let_go_without_a_word() {
    let bench = bench();
    let id = opened(&bench);
    asked_as_the_group_is_deleted(&bench, id);
    bench.panel.set_opened(false);
    follow(&bench.panel, &bench.app.state);

    settled(&bench);

    assert!(!bench.panel.get_complaining());
}

#[test]
fn asking_for_both_files_of_a_pair_keeps_one_and_says_so() {
    let (bench, id) = opened_with_two();
    let at = group_at(&bench.panel);
    let other = held(&bench);
    bench.panel.invoke_spot_drop(0);
    bench.panel.invoke_spot_drop(1);

    let_go(&other, &bench);

    assert_eq!(paths_kept(&bench, id), kept(&bench, &[1]));
    assert!(card(&bench, at).files_show.is_empty(), "a plain card again");
    assert!(bench.panel.get_complaining());
    assert_eq!(
        bench.panel.get_count_text().as_str(),
        crate::say::say(panel::SPOT_DROP_FAILED)
    );
}

fn landed_together(other: &rusqlite::Connection, bench: &Bench, id: i64, left: usize) {
    other.execute_batch("ROLLBACK;").expect("let go");
    let began = Instant::now();
    while paths_kept(bench, id).len() != left {
        assert!(began.elapsed() < Duration::from_secs(20), "never written");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn files_that_leave_together_down_to_one_close_the_card() {
    let bench = bench();
    let id = opened(&bench);
    let other = held(&bench);
    for at in 0..3 {
        bench.panel.invoke_spot_drop(at);
    }

    landed_together(&other, &bench, id, 1);
    settled(&bench);

    assert!(!bench.panel.get_opened());
    assert_eq!(bench.panel.get_spread(), -1);
    assert!(card(&bench, group_row(&bench, id)).files_show.is_empty());
}

#[test]
fn the_choice_goes_to_the_next_file_when_two_leave_together() {
    let bench = bench();
    let id = opened(&bench);
    let other = held(&bench);
    bench.panel.invoke_spot_drop(0);
    bench.panel.set_spot_at(1);
    bench.panel.invoke_spot_drop(1);

    landed_together(&other, &bench, id, 2);
    settled(&bench);

    assert_eq!(names(&bench.panel), ["three.png", "inner"]);
    assert_eq!(chosen(&bench), "three.png");
}

#[test]
fn a_card_just_opened_is_not_closed_by_the_answer_about_another() {
    let (bench, id) = opened_with_two();
    let loose = loose_at(&bench);
    let other = held(&bench);
    bench.panel.invoke_spot_drop(1);
    bench.panel.set_current(loose);

    let_go(&other, &bench);

    assert_eq!(paths_kept(&bench, id).len(), 1);
    assert!(bench.panel.get_opened());
    assert_eq!(bench.panel.get_current(), loose);
}

fn group_row(bench: &Bench, id: i64) -> i32 {
    (0..)
        .take(bench.panel.get_cards().row_count())
        .find(|at| i64::from(card(bench, *at).id) == id)
        .expect("the group is listed")
}

#[test]
fn a_first_file_taken_out_after_the_wait_queues_the_picture() {
    let bench = bench();
    let id = opened(&bench);
    taken_out(&bench, 1);
    let store = bench.app.state.borrow().store.clone();
    let queued = || {
        store
            .take_pending("thumb", i64::MAX, 5)
            .expect("the queue")
            .contains(&id)
    };
    assert!(!queued());
    let other = held(&bench);
    bench.panel.invoke_spot_drop(0);

    let_go(&other, &bench);

    assert!(queued());
}
