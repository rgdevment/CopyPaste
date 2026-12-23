use super::*;

fn quick() -> Retry {
    Retry {
        attempts: 3,
        pause: std::time::Duration::from_millis(1),
    }
}

#[test]
fn a_slow_source_that_answers_on_the_second_try_is_kept() {
    let mut tries = 0;
    let got = insisting(
        quick(),
        || 7,
        || {
            tries += 1;
            if tries < 2 {
                Captured::TooSlow
            } else {
                Captured::Kept(Item::plain("late, but it got here"))
            }
        },
    );
    assert_eq!(got, Captured::Kept(Item::plain("late, but it got here")));
}

#[test]
fn a_source_that_stays_slow_is_too_slow_in_the_end() {
    let mut tries = 0;
    let got = insisting(
        quick(),
        || 7,
        || {
            tries += 1;
            Captured::TooSlow
        },
    );
    assert_eq!(got, Captured::TooSlow);
    assert_eq!(tries, 3);
}

#[test]
fn an_empty_clipboard_is_an_answer_not_a_delay() {
    let mut tries = 0;
    let got = insisting(
        quick(),
        || 7,
        || {
            tries += 1;
            Captured::Nothing
        },
    );
    assert_eq!(got, Captured::Nothing);
    assert_eq!(tries, 1);
}

#[test]
fn a_refusal_is_final_on_the_first_try() {
    let mut tries = 0;
    let got = insisting(
        quick(),
        || 7,
        || {
            tries += 1;
            Captured::Refused(Refusal::Marked("org.nspasteboard.ConcealedType"))
        },
    );
    assert_eq!(
        got,
        Captured::Refused(Refusal::Marked("org.nspasteboard.ConcealedType"))
    );
    assert_eq!(tries, 1);
}

#[test]
fn a_copy_made_while_insisting_supersedes_the_slow_one() {
    let count = std::cell::Cell::new(7);
    let got = insisting(
        quick(),
        || count.get(),
        || {
            count.set(8);
            Captured::TooSlow
        },
    );
    assert_eq!(got, Captured::Superseded);
}

#[test]
fn only_what_was_kept_is_an_item() {
    let item = Item::plain("hello");
    assert_eq!(Captured::Kept(item.clone()).kept(), Some(item));
    assert_eq!(Captured::Nothing.kept(), None);
    assert_eq!(Captured::TooSlow.kept(), None);
    assert_eq!(Captured::Superseded.kept(), None);
    assert_eq!(Captured::Refused(Refusal::Declined("x")).kept(), None);
}

#[test]
fn a_clipboard_held_by_someone_else_is_insisted_on_like_a_slow_one() {
    let mut tries = 0;
    let got = insisting(
        quick(),
        || 7,
        || {
            tries += 1;
            if tries < 3 {
                Captured::Busy
            } else {
                Captured::Nothing
            }
        },
    );
    assert_eq!(got, Captured::Nothing);
    assert_eq!(tries, 3, "Busy is retried, not taken as an answer");
}

#[test]
fn a_read_that_never_comes_back_stays_a_timeout_and_is_not_swallowed() {
    let got = insisting_afresh(
        quick(),
        std::time::Duration::from_millis(5),
        std::time::Duration::from_millis(20),
        || 7,
        || {
            crate::reading::begin(|| {
                std::thread::sleep(std::time::Duration::from_secs(30));
                Captured::Nothing
            })
        },
    );
    assert_eq!(
        got,
        Captured::TooSlow,
        "a read still running is a timeout the engine must log"
    );
}

#[test]
fn a_busy_clipboard_becomes_superseded_only_when_a_newer_copy_arrived() {
    let moved = std::sync::atomic::AtomicI64::new(1);
    let got = insisting_afresh(
        quick(),
        std::time::Duration::from_secs(5),
        std::time::Duration::ZERO,
        || moved.fetch_add(1, std::sync::atomic::Ordering::SeqCst),
        || crate::reading::begin(|| Captured::Busy),
    );
    assert_eq!(got, Captured::Superseded);

    let still = insisting_afresh(
        quick(),
        std::time::Duration::from_secs(5),
        std::time::Duration::ZERO,
        || 7,
        || crate::reading::begin(|| Captured::Busy),
    );
    assert_eq!(still, Captured::Busy, "nothing newer, so it stays busy");
}

fn slow_by(pause: u64, answer: Captured) -> Pending<Captured> {
    crate::reading::begin(move || {
        std::thread::sleep(std::time::Duration::from_millis(pause));
        answer
    })
}

fn after_slow(count: impl Fn() -> i64, pause: u64, answer: Captured) -> Captured {
    let mut once = Some(answer);
    insisting_afresh(
        Retry {
            attempts: 2,
            pause: std::time::Duration::from_millis(1),
        },
        std::time::Duration::from_millis(5),
        std::time::Duration::from_secs(5),
        count,
        move || slow_by(pause, once.take().unwrap_or(Captured::Nothing)),
    )
}

#[test]
fn a_read_that_answers_after_the_retries_is_still_kept() {
    let got = after_slow(|| 7, 80, Captured::Kept(Item::plain("came from the phone")));
    assert_eq!(got, Captured::Kept(Item::plain("came from the phone")));
}

#[test]
fn a_late_answer_is_dropped_if_a_newer_copy_arrived_meanwhile() {
    let gate = std::sync::Arc::new(std::sync::Barrier::new(2));
    let opened = gate.clone();
    let looks = std::cell::Cell::new(0);
    let mut once = Some(Captured::Kept(Item::plain("stale")));
    let got = insisting_afresh(
        Retry {
            attempts: 2,
            pause: std::time::Duration::from_millis(1),
        },
        std::time::Duration::from_millis(5),
        std::time::Duration::from_secs(5),
        || {
            looks.set(looks.get() + 1);
            if looks.get() == 4 {
                opened.wait();
            }
            i64::from(looks.get() > 4)
        },
        move || {
            let answer = once.take().unwrap_or(Captured::Nothing);
            let gate = gate.clone();
            crate::reading::begin(move || {
                gate.wait();
                answer
            })
        },
    );
    assert_eq!(got, Captured::Superseded);
}

#[test]
fn each_way_the_system_blocks_reading_has_its_own_words() {
    assert_ne!(Unreadable::Asks.said(), Unreadable::Denied.said());
    assert!(Unreadable::Denied.said().contains("does not let"));
}

fn empty(captured: &Captured) -> bool {
    matches!(captured, Captured::Nothing)
}

#[test]
fn a_copy_read_before_its_writer_finished_is_read_again_until_it_is_there() {
    let reads = std::cell::Cell::new(0);
    let paused = std::cell::Cell::new(0);
    let got = once_written(
        quick(),
        || 7,
        empty,
        || {
            reads.set(reads.get() + 1);
            if reads.get() < 3 {
                Captured::Nothing
            } else {
                Captured::Kept(Item::plain("written at last"))
            }
        },
        |_| paused.set(paused.get() + 1),
        || std::time::Duration::ZERO,
    );
    assert_eq!(got.captured, Captured::Kept(Item::plain("written at last")));
    assert_eq!(got.rereads, 2);
    assert_eq!(got.waited, std::time::Duration::from_millis(2));
    assert_eq!(paused.get(), 2);
}

#[test]
fn a_finished_copy_is_read_once_and_nobody_waits() {
    let reads = std::cell::Cell::new(0);
    let got = once_written(
        quick(),
        || 7,
        empty,
        || {
            reads.set(reads.get() + 1);
            Captured::Kept(Item::plain("whole from the start"))
        },
        |_| panic!("nothing to wait for"),
        || std::time::Duration::ZERO,
    );
    assert_eq!(
        got.captured,
        Captured::Kept(Item::plain("whole from the start"))
    );
    assert_eq!(got.rereads, 0);
    assert_eq!(got.waited, std::time::Duration::ZERO);
    assert_eq!(reads.get(), 1);
}

#[test]
fn a_clipboard_left_empty_is_given_up_on_after_the_last_read() {
    let reads = std::cell::Cell::new(0);
    let got = once_written(
        quick(),
        || 7,
        empty,
        || {
            reads.set(reads.get() + 1);
            Captured::Nothing
        },
        |_| {},
        || std::time::Duration::ZERO,
    );
    assert_eq!(got.captured, Captured::Nothing);
    assert_eq!(got.rereads, 3);
    assert_eq!(reads.get(), 4);
}

#[test]
fn a_newer_copy_while_waiting_supersedes_the_unfinished_one() {
    let looks = std::cell::Cell::new(0);
    let reads = std::cell::Cell::new(0);
    let got = once_written(
        quick(),
        || {
            looks.set(looks.get() + 1);
            i64::from(looks.get() > 2)
        },
        empty,
        || {
            reads.set(reads.get() + 1);
            Captured::Nothing
        },
        |_| {},
        || std::time::Duration::ZERO,
    );
    assert_eq!(got.captured, Captured::Superseded);
    assert_eq!(got.rereads, 1);
    assert_eq!(reads.get(), 2);
}

#[test]
fn waiting_for_a_writer_stays_under_a_second() {
    let most = MID_WRITE.pause * u32::from(MID_WRITE.attempts);
    assert!(most <= std::time::Duration::from_secs(1));
    assert!(most >= std::time::Duration::from_millis(300));
}

#[test]
fn a_read_that_already_took_the_whole_budget_is_not_repeated() {
    let reads = std::cell::Cell::new(0);
    let got = once_written(
        quick(),
        || 7,
        empty,
        || {
            reads.set(reads.get() + 1);
            Captured::Nothing
        },
        |_| {},
        || std::time::Duration::from_millis(3),
    );
    assert_eq!(got.captured, Captured::Nothing);
    assert_eq!(got.rereads, 0);
    assert_eq!(reads.get(), 1);
}

#[test]
fn rereads_stop_once_the_time_spent_reaches_the_budget() {
    let reads = std::cell::Cell::new(0);
    let got = once_written(
        quick(),
        || 7,
        empty,
        || {
            reads.set(reads.get() + 1);
            Captured::Nothing
        },
        |_| {},
        || std::time::Duration::from_millis(reads.get() as u64),
    );
    assert_eq!(got.rereads, 2);
    assert_eq!(reads.get(), 3);
}

#[test]
fn a_clipboard_only_held_open_past_the_patience_ends_as_a_read_that_never_came_back() {
    let mut reads = 0;
    let got = insisting_afresh(
        Retry {
            attempts: 2,
            pause: std::time::Duration::from_millis(1),
        },
        std::time::Duration::from_millis(200),
        std::time::Duration::ZERO,
        || 7,
        || {
            reads += 1;
            let still_opening = if reads == 1 { 0 } else { 10_000 };
            slow_by(still_opening, Captured::Busy)
        },
    );
    assert_eq!(
        got,
        Captured::TooSlow,
        "a busy answer slower than the patience is told as a hung read, so the stage must be logged"
    );
}

const CONCEALED: &str = "org.nspasteboard.ConcealedType";

fn marker_refusal(types: &[String]) -> Option<Refusal> {
    types
        .iter()
        .any(|t| t == CONCEALED)
        .then_some(Refusal::Marked(CONCEALED))
}

fn offer(count: i64, types: &[&str]) -> Offer {
    Offer {
        count,
        types: types.iter().map(|t| t.to_string()).collect(),
    }
}

fn scripted(looks: Vec<Offer>) -> impl Fn() -> Offer {
    let looks = std::cell::RefCell::new(std::collections::VecDeque::from(looks));
    move || {
        let mut left = looks.borrow_mut();
        if left.len() > 1 {
            left.pop_front().unwrap()
        } else {
            left.front().cloned().expect("at least one look scripted")
        }
    }
}

fn tiny(rounds: u8) -> Steady {
    Steady {
        pause: std::time::Duration::from_millis(1),
        rounds,
    }
}

#[test]
fn a_normal_copy_waits_one_pause_and_is_offered() {
    let pauses = std::cell::Cell::new(0);
    let got = steadied(
        tiny(4),
        scripted(vec![offer(5, &["public.utf8-plain-text"])]),
        marker_refusal,
        |_| pauses.set(pauses.get() + 1),
    );
    assert_eq!(got, Steadied::Offer(offer(5, &["public.utf8-plain-text"])));
    assert_eq!(pauses.get(), 1);
}

#[test]
fn a_marker_that_arrives_during_the_pause_refuses_with_the_count_unchanged() {
    let got = steadied(
        tiny(4),
        scripted(vec![
            offer(5, &["public.utf8-plain-text"]),
            offer(5, &["public.utf8-plain-text", CONCEALED]),
        ]),
        marker_refusal,
        |_| {},
    );
    assert_eq!(got, Steadied::Refused(Refusal::Marked(CONCEALED)));
}

#[test]
fn a_marker_that_arrives_during_the_pause_refuses_with_the_count_raised() {
    let got = steadied(
        tiny(4),
        scripted(vec![
            offer(5, &["public.utf8-plain-text"]),
            offer(6, &["public.utf8-plain-text", CONCEALED]),
        ]),
        marker_refusal,
        |_| {},
    );
    assert_eq!(got, Steadied::Refused(Refusal::Marked(CONCEALED)));
}

#[test]
fn a_marker_present_from_the_first_look_refuses_without_pausing() {
    let pauses = std::cell::Cell::new(0);
    let got = steadied(
        tiny(4),
        scripted(vec![offer(5, &["public.utf8-plain-text", CONCEALED])]),
        marker_refusal,
        |_| pauses.set(pauses.get() + 1),
    );
    assert_eq!(got, Steadied::Refused(Refusal::Marked(CONCEALED)));
    assert_eq!(pauses.get(), 0);
}

#[test]
fn types_that_grow_without_a_marker_keep_waiting_for_the_steady_offer() {
    let pauses = std::cell::Cell::new(0);
    let got = steadied(
        tiny(4),
        scripted(vec![
            offer(5, &["public.utf8-plain-text"]),
            offer(5, &["public.utf8-plain-text", "public.html"]),
        ]),
        marker_refusal,
        |_| pauses.set(pauses.get() + 1),
    );
    assert_eq!(
        got,
        Steadied::Offer(offer(5, &["public.utf8-plain-text", "public.html"]))
    );
    assert_eq!(pauses.get(), 2);
}

#[test]
fn types_that_never_settle_are_moving_after_exactly_the_rounds() {
    let pauses = std::cell::Cell::new(0);
    let n = std::cell::Cell::new(0);
    let got = steadied(
        tiny(3),
        || {
            n.set(n.get() + 1);
            offer(5, &[&format!("public.type-{}", n.get())])
        },
        marker_refusal,
        |_| pauses.set(pauses.get() + 1),
    );
    assert_eq!(got, Steadied::Moving);
    assert_eq!(pauses.get(), 3);
}

#[test]
fn a_marker_on_the_last_look_of_a_moving_pasteboard_still_refuses() {
    let n = std::cell::Cell::new(0);
    let got = steadied(
        tiny(2),
        || {
            n.set(n.get() + 1);
            if n.get() == 3 {
                offer(9, &["public.utf8-plain-text", CONCEALED])
            } else {
                offer(n.get(), &["public.utf8-plain-text"])
            }
        },
        marker_refusal,
        |_| {},
    );
    assert_eq!(got, Steadied::Refused(Refusal::Marked(CONCEALED)));
}

#[test]
fn the_steady_wait_stays_within_a_tenth_of_a_second() {
    let total = STEADY.pause * u32::from(STEADY.rounds);
    assert!(total <= std::time::Duration::from_millis(100));
}

fn kept() -> Captured {
    Captured::Kept(Item::plain("a copy"))
}

#[test]
fn a_marker_that_arrives_while_the_data_is_read_refuses_what_was_read() {
    let got = confirmed(
        kept(),
        &offer(5, &["public.utf8-plain-text"]),
        || offer(5, &["public.utf8-plain-text", CONCEALED]),
        marker_refusal,
    );
    assert_eq!(got, Captured::Refused(Refusal::Marked(CONCEALED)));
}

#[test]
fn a_count_that_changed_while_the_data_was_read_is_superseded() {
    let got = confirmed(
        kept(),
        &offer(5, &["public.utf8-plain-text"]),
        || offer(6, &["public.utf8-plain-text"]),
        marker_refusal,
    );
    assert_eq!(got, Captured::Superseded);
}

#[test]
fn a_marker_wins_over_a_changed_count_after_the_read() {
    let got = confirmed(
        kept(),
        &offer(5, &["public.utf8-plain-text"]),
        || offer(6, &["public.utf8-plain-text", CONCEALED]),
        marker_refusal,
    );
    assert_eq!(got, Captured::Refused(Refusal::Marked(CONCEALED)));
}

#[test]
fn an_unchanged_pasteboard_keeps_what_was_read() {
    let same = offer(5, &["public.utf8-plain-text"]);
    assert_eq!(
        confirmed(kept(), &same, || same.clone(), marker_refusal),
        kept()
    );
    let private = Captured::Private(Item::plain("secret"), Some(30));
    assert_eq!(
        confirmed(private.clone(), &same, || same.clone(), marker_refusal),
        private
    );
}

#[test]
fn what_is_not_a_capture_is_passed_through_without_looking_again() {
    let looked = std::cell::Cell::new(0);
    for passed in [
        Captured::Nothing,
        Captured::Busy,
        Captured::TooSlow,
        Captured::Refused(Refusal::Marked(CONCEALED)),
    ] {
        let got = confirmed(
            passed.clone(),
            &offer(5, &["public.utf8-plain-text"]),
            || {
                looked.set(looked.get() + 1);
                offer(6, &[CONCEALED])
            },
            marker_refusal,
        );
        assert_eq!(got, passed);
    }
    assert_eq!(looked.get(), 0);
}

fn lingering_of(pause_ms: u64, span_ms: u64) -> Lingering {
    Lingering {
        pause: std::time::Duration::from_millis(pause_ms),
        span: std::time::Duration::from_millis(span_ms),
    }
}

struct Clock {
    paused: std::cell::Cell<u32>,
    looks: std::cell::Cell<u32>,
}

impl Clock {
    fn new() -> Self {
        Clock {
            paused: std::cell::Cell::new(0),
            looks: std::cell::Cell::new(0),
        }
    }

    fn elapsed(&self, pause_ms: u64) -> std::time::Duration {
        std::time::Duration::from_millis(pause_ms * u64::from(self.paused.get()))
    }
}

fn late_with(
    lingering: Lingering,
    clock: &Clock,
    kept_at: i64,
    looks: Vec<Offer>,
    refusal: impl Fn(&[String]) -> Option<Refusal>,
    stop: impl Fn() -> bool,
) -> Late {
    let next = scripted(looks);
    marked_late(
        lingering,
        kept_at,
        || {
            clock.looks.set(clock.looks.get() + 1);
            next()
        },
        refusal,
        |_| clock.paused.set(clock.paused.get() + 1),
        || clock.elapsed(lingering.pause.as_millis() as u64),
        stop,
    )
}

#[test]
fn a_marker_already_there_at_the_first_look_marks_the_copy_late_without_pausing() {
    let clock = Clock::new();
    let got = late_with(
        lingering_of(10, 100),
        &clock,
        5,
        vec![offer(5, &["public.utf8-plain-text", CONCEALED])],
        marker_refusal,
        || false,
    );
    assert_eq!(got, Late::Marked(Refusal::Marked(CONCEALED)));
    assert_eq!(clock.paused.get(), 0);
}

#[test]
fn a_marker_that_shows_up_on_a_later_look_with_the_same_count_marks_the_copy_late() {
    let clock = Clock::new();
    let got = late_with(
        lingering_of(10, 100),
        &clock,
        5,
        vec![
            offer(5, &["public.utf8-plain-text"]),
            offer(5, &["public.utf8-plain-text"]),
            offer(5, &["public.utf8-plain-text", CONCEALED]),
        ],
        marker_refusal,
        || false,
    );
    assert_eq!(got, Late::Marked(Refusal::Marked(CONCEALED)));
    assert_eq!(clock.paused.get(), 2);
}

#[test]
fn a_count_that_moves_before_any_marker_means_the_copy_was_replaced() {
    let clock = Clock::new();
    let got = late_with(
        lingering_of(10, 100),
        &clock,
        5,
        vec![
            offer(5, &["public.utf8-plain-text"]),
            offer(6, &["public.utf8-plain-text", CONCEALED]),
        ],
        marker_refusal,
        || false,
    );
    assert_eq!(got, Late::Moved);
}

#[test]
fn a_marker_seen_while_the_count_already_moved_never_marks_the_older_copy() {
    let clock = Clock::new();
    let got = late_with(
        lingering_of(10, 100),
        &clock,
        5,
        vec![offer(6, &["public.utf8-plain-text", CONCEALED])],
        marker_refusal,
        || false,
    );
    assert_eq!(got, Late::Moved);
}

#[test]
fn a_marker_whose_recheck_finds_a_new_count_is_moved_and_never_deletes_the_older_copy() {
    let clock = Clock::new();
    let got = late_with(
        lingering_of(10, 100),
        &clock,
        5,
        vec![
            offer(5, &["public.utf8-plain-text", CONCEALED]),
            offer(6, &["public.utf8-plain-text"]),
        ],
        marker_refusal,
        || false,
    );
    assert_eq!(got, Late::Moved);
    assert_eq!(clock.looks.get(), 2);
}

#[test]
fn a_copy_that_never_gets_a_marker_is_quiet_once_the_span_has_gone_by() {
    let clock = Clock::new();
    let got = late_with(
        lingering_of(10, 100),
        &clock,
        5,
        vec![offer(5, &["public.utf8-plain-text"])],
        marker_refusal,
        || false,
    );
    assert_eq!(got, Late::Quiet);
    assert_eq!(clock.paused.get(), 10);
    assert_eq!(clock.looks.get(), 11);
}

#[test]
fn the_real_lingering_pauses_a_bounded_number_of_times_before_it_goes_quiet() {
    let clock = Clock::new();
    let got = late_with(
        LINGERING,
        &clock,
        5,
        vec![offer(5, &["public.utf8-plain-text"])],
        marker_refusal,
        || false,
    );
    assert_eq!(got, Late::Quiet);
    let most = (LINGERING.span.as_millis() / LINGERING.pause.as_millis()) as u32;
    assert_eq!(clock.paused.get(), most);
}

#[test]
fn the_real_lingering_sees_a_late_marker_within_15_ms_of_its_arrival() {
    let arrives = std::time::Duration::from_millis(301);
    let now = std::cell::Cell::new(std::time::Duration::ZERO);
    let got = marked_late(
        LINGERING,
        5,
        || match now.get() < arrives {
            true => offer(5, &["public.utf8-plain-text"]),
            false => offer(5, &["public.utf8-plain-text", CONCEALED]),
        },
        marker_refusal,
        |pause| now.set(now.get() + pause),
        || now.get(),
        || false,
    );
    assert!(matches!(got, Late::Marked(_)), "it was {got:?}");
    let took = now.get() - arrives;
    assert!(
        took <= std::time::Duration::from_millis(15),
        "the marker was there for {took:?} before anyone looked"
    );
}

#[test]
fn a_stop_before_the_first_look_ends_the_wait_without_looking() {
    let clock = Clock::new();
    let got = late_with(
        lingering_of(10, 100),
        &clock,
        5,
        vec![offer(5, &["public.utf8-plain-text", CONCEALED])],
        marker_refusal,
        || true,
    );
    assert_eq!(got, Late::Stopped);
    assert_eq!(clock.looks.get(), 0);
    assert_eq!(clock.paused.get(), 0);
}

#[test]
fn a_stop_in_the_middle_of_the_wait_ends_it_at_the_next_round() {
    let clock = Clock::new();
    let rounds = std::cell::Cell::new(0);
    let got = late_with(
        lingering_of(10, 100),
        &clock,
        5,
        vec![offer(5, &["public.utf8-plain-text"])],
        marker_refusal,
        || {
            rounds.set(rounds.get() + 1);
            rounds.get() > 3
        },
    );
    assert_eq!(got, Late::Stopped);
    assert_eq!(clock.looks.get(), 3);
}

#[test]
fn a_type_the_catalog_does_not_refuse_never_marks_the_copy_late() {
    let clock = Clock::new();
    let got = late_with(
        lingering_of(10, 100),
        &clock,
        5,
        vec![offer(5, &["public.utf8-plain-text", CONCEALED])],
        |_| None,
        || false,
    );
    assert_eq!(got, Late::Quiet);
}

#[test]
fn the_refusal_the_catalog_gives_is_the_one_that_comes_back() {
    let clock = Clock::new();
    let got = late_with(
        lingering_of(10, 100),
        &clock,
        5,
        vec![offer(5, &["public.utf8-plain-text", "x.other"])],
        |types| {
            types
                .iter()
                .any(|t| t == "x.other")
                .then_some(Refusal::Declined("x.other"))
        },
        || false,
    );
    assert_eq!(got, Late::Marked(Refusal::Declined("x.other")));
}

#[test]
fn a_busy_clipboard_is_read_afresh_once_per_retry_left() {
    let reads = std::cell::Cell::new(0);
    let got = insisting_afresh(
        quick(),
        std::time::Duration::from_secs(5),
        std::time::Duration::ZERO,
        || 7,
        || {
            reads.set(reads.get() + 1);
            crate::reading::begin(|| Captured::Busy)
        },
    );
    assert_eq!(got, Captured::Busy);
    assert_eq!(
        reads.get(),
        3,
        "the first read and one more for each retry still left, none after the last"
    );
}

#[test]
fn an_empty_read_becomes_superseded_when_a_newer_copy_arrived_after_it() {
    let looks = std::cell::Cell::new(0);
    let got = insisting_afresh(
        Retry {
            attempts: 1,
            pause: std::time::Duration::from_millis(1),
        },
        std::time::Duration::from_secs(5),
        std::time::Duration::ZERO,
        || {
            looks.set(looks.get() + 1);
            i64::from(looks.get() > 2)
        },
        || crate::reading::begin(|| Captured::Nothing),
    );
    assert_eq!(got, Captured::Superseded);
    assert_eq!(
        looks.get(),
        3,
        "the newer copy is only seen by the last look, after the read answered"
    );
}
