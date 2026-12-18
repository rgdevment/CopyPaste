use super::*;

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

#[test]
fn the_latest_read_still_running_is_the_stuck_one_with_its_stage() {
    let reads = Reads::new();
    let start = Instant::now();
    let first = reads.begin(start);
    reads.end(first, "a copy", start + ms(5));
    let second = reads.begin(start + ms(10));
    reads.at(second, Stage::Listing, start + ms(20));
    reads.at(second, Stage::Reading(8), start + ms(30));
    let Some(Latest::Running(stuck)) = reads.latest(start + ms(2_630)) else {
        panic!("the second read is running");
    };
    assert_eq!(stuck.id, second);
    assert_eq!(stuck.stage, Stage::Reading(8));
    assert_eq!(stuck.at_stage, ms(2_600));
    assert_eq!(stuck.in_all, ms(2_620));
}

#[test]
fn every_failed_open_keeps_the_time_since_opening_began() {
    let reads = Reads::new();
    let start = Instant::now();
    let id = reads.begin(start);
    reads.at(id, Stage::Opening(Some(Blocked::Held)), start + ms(300));
    reads.at(
        id,
        Stage::Opening(Some(Blocked::OurOtherRead)),
        start + ms(600),
    );
    let Some(Latest::Running(stuck)) = reads.latest(start + ms(800)) else {
        panic!("running");
    };
    assert_eq!(stuck.stage, Stage::Opening(Some(Blocked::OurOtherRead)));
    assert_eq!(stuck.at_stage, ms(800), "still the same step: opening");
}

#[test]
fn the_latest_read_that_answered_just_after_the_give_up_says_so() {
    let reads = Reads::new();
    let start = Instant::now();
    let older = reads.begin(start);
    let id = reads.begin(start);
    assert!(matches!(reads.latest(start), Some(Latest::Running(one)) if one.id == id));
    reads.end(id, "nothing", start + ms(3_100));
    assert_eq!(
        reads.latest(start + ms(3_200)),
        Some(Latest::Answered {
            id,
            took: ms(3_100),
            with: "nothing"
        }),
        "an older read still running is not blamed"
    );
    assert_eq!(reads.ended(older), None);
}

#[test]
fn only_the_last_few_reads_are_remembered() {
    let reads = Reads::new();
    let start = Instant::now();
    let oldest = reads.begin(start);
    reads.end(oldest, "a copy", start);
    for _ in 0..REMEMBERED {
        let id = reads.begin(start);
        reads.end(id, "a copy", start);
    }
    assert_eq!(reads.ended(oldest), None);
}

#[test]
fn a_read_still_running_outlives_newer_reads_that_answered() {
    let reads = Reads::new();
    let start = Instant::now();
    let hung = reads.begin(start);
    for _ in 0..REMEMBERED * 2 {
        let id = reads.begin(start);
        reads.end(id, "a copy", start);
    }
    reads.end(hung, "a copy", start + ms(9_000));
    assert_eq!(reads.ended(hung), Some((ms(9_000), "a copy")));
}

#[test]
fn a_held_clipboard_is_told_with_who_held_it() {
    let stuck = Stuck {
        id: 1,
        stage: Stage::Opening(Some(Blocked::Held)),
        at_stage: ms(2_100),
        in_all: ms(2_130),
    };
    let named = holder_named(Holder::Window(Some(42)), |_| Some("cbdhsvc.exe".into()));
    assert_eq!(
        told(&stuck, |_| unreachable!(), Some(named)),
        "could not open the clipboard for 2100 ms, as cbdhsvc.exe (process 42) held it, 2130 ms after it began"
    );
}

#[test]
fn a_slow_format_is_told_by_its_name() {
    let stuck = Stuck {
        id: 1,
        stage: Stage::Reading(17),
        at_stage: ms(2_400),
        in_all: ms(2_600),
    };
    assert_eq!(
        told(&stuck, |id| format!("format {id}"), None),
        "was reading format 17 for 2400 ms, 2600 ms after it began"
    );
}

#[test]
fn a_holder_without_a_window_is_told_as_nobody_or_some_windowless_program() {
    assert_eq!(
        holder_named(Holder::NoWindow, |_| None),
        "nobody by now, or a program without a window"
    );
    assert_eq!(holder_named(Holder::Window(Some(7)), |_| None), "process 7");
}

#[test]
fn a_tracked_read_records_how_it_ended() {
    let track = track();
    let id = track.id;
    at(Stage::Transcoding);
    let stage = READS
        .lock()
        .iter()
        .find(|one| one.id == id)
        .map(|one| one.stage);
    assert_eq!(stage, Some(Stage::Transcoding));
    assert_eq!(ended(id), None, "still running");
    track.ended(&Captured::Nothing);
    assert_eq!(ended(id).map(|(_, said)| said), Some("nothing"));
}

fn stuck_at(stage: Stage) -> Stuck {
    Stuck {
        id: 1,
        stage,
        at_stage: ms(500),
        in_all: ms(700),
    }
}

#[test]
fn every_stage_is_told_in_words() {
    let cases = [
        (
            Stage::Opening(None),
            "was still opening the clipboard after 500 ms",
        ),
        (
            Stage::Opening(Some(Blocked::OurWrite)),
            "was waiting 500 ms for a write of ours to finish",
        ),
        (
            Stage::Opening(Some(Blocked::OurOtherRead)),
            "was waiting 500 ms for another read of ours to let go",
        ),
        (
            Stage::Opening(Some(Blocked::Held)),
            "could not open the clipboard for 500 ms, as someone held it",
        ),
        (Stage::Listing, "was listing the formats for 500 ms"),
        (Stage::Reading(2), "was reading #2 for 500 ms"),
        (
            Stage::Transcoding,
            "was turning the bitmap into a PNG for 500 ms",
        ),
        (Stage::Fetching, "was fetching the virtual files for 500 ms"),
    ];
    for (stage, said) in cases {
        assert_eq!(
            told(&stuck_at(stage), |id| format!("#{id}"), None),
            format!("{said}, 700 ms after it began")
        );
    }
}

#[test]
fn every_outcome_has_a_name() {
    let item = cp_core::item::Item::plain("x");
    let outcomes = [
        (Captured::Kept(item.clone()), "a copy"),
        (Captured::Private(item, None), "a private copy"),
        (
            Captured::Refused(cp_core::formats::Refusal::Marked("Clipboard Viewer Ignore")),
            "a refusal",
        ),
        (Captured::Nothing, "nothing"),
        (Captured::TooSlow, "a timeout"),
        (Captured::Busy, "the clipboard still held by someone else"),
        (Captured::Superseded, "a newer copy"),
    ];
    for (captured, said) in outcomes {
        assert_eq!(outcome_of(&captured), said);
    }
}

#[test]
fn a_window_without_a_process_is_still_told() {
    assert_eq!(
        holder_named(Holder::Window(None), |_| None),
        "a window whose process could not be named"
    );
}

#[test]
fn the_system_names_the_format_and_the_holder() {
    assert_eq!(
        told_now(&stuck_at(Stage::Reading(13))),
        "was reading CF_UNICODETEXT for 500 ms, 700 ms after it began"
    );
    assert!(
        told_now(&stuck_at(Stage::Opening(Some(Blocked::Held))))
            .starts_with("could not open the clipboard for 500 ms, as ")
    );
}

#[test]
fn a_read_that_breaks_off_is_ended_and_the_newest_is_known() {
    let id = {
        let track = track();
        assert!(latest_now().is_some());
        track.id
    };
    assert_eq!(
        ended(id).map(|(_, said)| said),
        Some("nothing, as it broke off")
    );
    assert_eq!(Reads::default().latest(Instant::now()), None);
}
