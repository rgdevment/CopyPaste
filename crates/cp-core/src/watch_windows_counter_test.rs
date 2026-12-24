use super::*;

fn windows() -> Watcher {
    Watcher::new(Cadence::Opaque)
}

#[test]
fn one_ordinary_copy_is_not_a_burst_of_four() {
    let mut watcher = windows();
    watcher.tick(51);
    assert_eq!(watcher.tick(56), Seen::Fresh { skipped: None });
    assert_eq!(watcher.missed(), None, "it is not known, and it says so");

    let mut as_if_mac = Watcher::new(Cadence::OnePerCopy);
    as_if_mac.tick(51);
    assert_eq!(
        as_if_mac.tick(56),
        Seen::Fresh { skipped: Some(4) },
        "the wrong cadence invents four lost copies"
    );
}

#[test]
fn every_measured_jump_is_a_single_copy() {
    for jump in [5, 9, 11, 12] {
        let mut watcher = windows();
        watcher.tick(1000);
        assert_eq!(
            watcher.tick(1000 + jump),
            Seen::Fresh { skipped: None },
            "a jump of {jump} is still one copy"
        );
    }
}

#[test]
fn a_counter_that_jumps_backwards_still_reports_each_poll() {
    let mut watcher = windows();
    watcher.tick(1000);
    assert_eq!(watcher.tick(0), Seen::Fresh { skipped: None });
    assert_eq!(watcher.tick(1005), Seen::Fresh { skipped: None });
    assert_eq!(watcher.missed(), None);
}

#[test]
fn our_own_write_is_still_discarded_exactly() {
    let mut watcher = windows();
    watcher.tick(100);
    watcher.wrote(112);
    assert_eq!(watcher.tick(112), Seen::Ours);
    assert_eq!(watcher.tick(124), Seen::Fresh { skipped: None });
}

#[test]
fn a_still_counter_is_still_not_an_event() {
    let mut watcher = windows();
    watcher.tick(7);
    assert_eq!(watcher.tick(7), Seen::Nothing);
}

#[test]
fn the_watcher_says_which_counter_it_is_reading() {
    assert_eq!(windows().cadence(), Cadence::Opaque);
    assert_eq!(
        Watcher::new(Cadence::OnePerCopy).cadence(),
        Cadence::OnePerCopy
    );
}

#[test]
fn the_whole_stretch_of_our_write_is_ours() {
    let mut watcher = windows();
    watcher.tick(32259);
    watcher.writing(32259);
    assert_eq!(watcher.tick(32260), Seen::Ours, "EmptyClipboard moved it");
    assert_eq!(watcher.tick(32261), Seen::Ours, "SetClipboardData moved it");
    watcher.wrote(32264);
    assert_eq!(
        watcher.tick(32264),
        Seen::Ours,
        "the three synthesized ones"
    );
    assert_eq!(watcher.tick(32267), Seen::Fresh { skipped: None });
}

#[test]
fn a_poll_inside_the_closed_stretch_does_not_shut_it_early() {
    let mut watcher = windows();
    watcher.tick(32259);
    watcher.writing(32259);
    watcher.wrote(32264);
    assert_eq!(watcher.tick(32262), Seen::Ours);
    assert_eq!(watcher.tick(32264), Seen::Ours, "the end is still ours");
    assert_eq!(watcher.tick(32267), Seen::Fresh { skipped: None });
}

#[test]
fn a_write_that_never_landed_does_not_deafen_the_watcher() {
    let mut watcher = windows();
    watcher.tick(100);
    watcher.writing(100);
    watcher.wrote(100);
    assert_eq!(
        watcher.tick(103),
        Seen::Fresh { skipped: None },
        "the clipboard was never taken, so what follows is theirs"
    );
}

#[test]
fn a_counter_below_the_open_stretch_is_a_new_session() {
    let mut watcher = windows();
    watcher.tick(100);
    watcher.writing(100);
    assert_eq!(watcher.tick(60), Seen::Fresh { skipped: None });
    assert_eq!(watcher.tick(61), Seen::Fresh { skipped: None });
}

#[test]
fn an_open_stretch_nobody_closes_lets_go_on_its_own() {
    let mut watcher = windows();
    watcher.tick(100);
    watcher.writing(100);
    assert_eq!(
        watcher.tick(103),
        Seen::Ours,
        "the write is still in flight"
    );
    assert_eq!(
        watcher.tick(100 + LONGEST_WRITE + 1),
        Seen::Fresh { skipped: None },
        "a mark that never arrives cannot leave the watcher deaf for good"
    );
    assert_eq!(watcher.tick(200), Seen::Fresh { skipped: None });
}

fn copies_seen(looks: &[(i64, bool)]) -> usize {
    let counter = Counter::default();
    let mut watcher = windows();
    looks
        .iter()
        .filter_map(|(raw, in_reach)| {
            counter.read((*raw != 0).then_some(*raw), || *raw == 0 && *in_reach)
        })
        .filter(|count| matches!(watcher.tick(*count), Seen::Fresh { .. }))
        .count()
}

#[test]
fn the_first_copy_of_a_session_is_seen() {
    assert_eq!(copies_seen(&[(0, true), (0, true), (5, true)]), 1);
}

#[test]
fn what_was_copied_before_we_could_look_is_not_taken_for_new() {
    assert_eq!(copies_seen(&[(0, false), (0, false), (915, true)]), 0);
    assert_eq!(copies_seen(&[(915, true), (915, true)]), 0);
}

#[test]
fn starting_out_of_reach_does_not_lose_the_first_copy_after_it() {
    assert_eq!(copies_seen(&[(0, false), (0, true), (5, true)]), 1);
    assert_eq!(copies_seen(&[(0, false), (915, true), (920, true)]), 1);
}

#[test]
fn a_lock_half_way_neither_invents_a_copy_nor_loses_one() {
    let before_any_copy = [(0, true), (0, false), (0, true), (5, true)];
    assert_eq!(copies_seen(&before_any_copy), 1);
    let after_a_copy = [(0, true), (5, true), (0, false), (5, true), (9, true)];
    assert_eq!(copies_seen(&after_a_copy), 2);
}

#[test]
fn once_written_a_zero_is_never_a_count_again() {
    let counter = Counter::default();
    assert_eq!(counter.read(Some(5), || unreachable!()), Some(5));
    assert_eq!(counter.read(None, || true), None);
}

#[test]
fn whether_it_was_ever_written_is_asked_until_it_is_known_and_no_more() {
    let counter = Counter::default();
    assert_eq!(counter.read(None, || false), None);
    assert_eq!(counter.read(None, || true), Some(0));
    assert_eq!(counter.read(None, || unreachable!()), Some(0));
}

#[test]
fn a_paste_of_ours_before_any_copy_is_ours_and_the_next_copy_is_not() {
    let mut watcher = windows();
    watcher.tick(0);
    watcher.writing(0);
    assert_eq!(watcher.tick(2), Seen::Ours, "the write is still in flight");
    watcher.wrote(9);
    assert_eq!(watcher.tick(9), Seen::Ours);
    assert_eq!(watcher.tick(14), Seen::Fresh { skipped: None });
}
