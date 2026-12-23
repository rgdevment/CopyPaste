use super::*;
use tauri::async_runtime::block_on;

#[test]
fn each_one_who_waits_hears_only_the_answer_to_its_own_number() {
    let asked = Asked::default();
    let (first, one) = asked.wait(7).expect("a number");
    let (second, two) = asked.wait(7).expect("a number");
    assert_ne!(first, second);

    asked.answer(second, true);
    asked.answer(first, false);

    assert_eq!(block_on(heard(two)), Ok(()));
    assert!(block_on(heard(one)).is_err_and(|why| why.contains("could not empty")));
}

#[test]
fn an_answer_nobody_waits_for_changes_nothing() {
    let asked = Asked::default();
    let (number, answer) = asked.wait(7).expect("a number");
    asked.answer(number + 1, false);
    asked.answer(number, true);
    asked.answer(number, false);
    assert_eq!(block_on(heard(answer)), Ok(()));
}

#[test]
fn a_panel_that_closes_fails_what_it_was_asked_and_leaves_what_the_next_one_was() {
    let asked = Asked::default();
    let (_, old) = asked.wait(7).expect("a number");
    let (number, new) = asked.wait(8).expect("a number");

    asked.nobody_answers(7);
    asked.answer(number, true);

    assert!(block_on(heard(old)).is_err_and(|why| why.contains("closed before")));
    assert_eq!(block_on(heard(new)), Ok(()));
}
