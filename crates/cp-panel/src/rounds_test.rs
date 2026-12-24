use super::*;

const A_DAY_MS: i64 = 24 * AN_HOUR_MS;

#[test]
fn the_shorter_the_time_the_sooner_it_looks_and_never_later_than_every_hour() {
    for (shortest, every) in [
        (None, AN_HOUR_MS),
        (Some(1), A_MINUTE_MS),
        (Some(AN_HOUR_MS), A_MINUTE_MS),
        (Some(2 * AN_HOUR_MS), 2 * A_MINUTE_MS),
        (Some(A_DAY_MS), 24 * A_MINUTE_MS),
        (Some(3 * A_DAY_MS), AN_HOUR_MS),
        (Some(365 * A_DAY_MS), AN_HOUR_MS),
    ] {
        assert_eq!(looks_every(shortest), every, "{shortest:?}");
    }
}

#[test]
fn what_was_never_done_is_due_at_once() {
    assert!(Since::default().past(AN_HOUR_MS, 0));
}

#[test]
fn it_is_due_once_the_time_has_gone_by_and_not_before() {
    let mut since = Since::default();
    since.mark(1_000);
    assert!(!since.past(A_MINUTE_MS, 1_000));
    assert!(!since.past(A_MINUTE_MS, 1_000 + A_MINUTE_MS - 1));
    assert!(since.past(A_MINUTE_MS, 1_000 + A_MINUTE_MS));
}

#[test]
fn a_clock_set_back_makes_it_due_instead_of_waiting_for_the_old_time() {
    let mut since = Since::default();
    since.mark(10 * AN_HOUR_MS);
    assert!(since.past(AN_HOUR_MS, 9 * AN_HOUR_MS));
    since.mark(9 * AN_HOUR_MS);
    assert!(!since.past(AN_HOUR_MS, 9 * AN_HOUR_MS + 1));
}
