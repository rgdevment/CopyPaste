use super::*;
use crate::tongues::{en, es, zh, zh_hant};

const EVERY: [Failure; 7] = [
    Failure::NotForeground,
    Failure::ForegroundTimeout,
    Failure::NoKeyboardFocus,
    Failure::TargetGone,
    Failure::SendDenied,
    Failure::TargetElevated,
    Failure::InputProtected,
];

#[test]
fn every_way_a_paste_fails_says_something_in_both_tongues() {
    for failure in EVERY {
        for english in [es(), en()] {
            let said = why_not(failure, english);
            assert!(!said.is_empty(), "{failure:?} says nothing");
            assert!(
                said.len() > 20,
                "{failure:?} says too little to act on: {said}"
            );
        }
    }
}

#[test]
fn each_tongue_is_its_own() {
    for failure in EVERY {
        assert_ne!(
            why_not(failure, es()),
            why_not(failure, en()),
            "{failure:?} was left in one tongue"
        );
    }
}

#[test]
fn a_window_that_went_away_is_not_told_like_one_that_refused() {
    assert_ne!(
        why_not(Failure::TargetGone, es()),
        why_not(Failure::TargetElevated, es()),
        "two causes a person would act on differently cannot share one sentence"
    );
    assert_ne!(
        why_not(Failure::NoKeyboardFocus, es()),
        why_not(Failure::SendDenied, es())
    );
}

#[test]
fn the_reason_comes_first_because_the_tail_is_what_gets_cut() {
    for failure in EVERY {
        for english in [es(), en()] {
            let said = why_not(failure, english);
            let (reason, rest) = said.split_once(';').unwrap_or((said, ""));
            assert!(
                !rest.trim().is_empty(),
                "{failure:?} never says the copy survived: {said}"
            );
            assert!(
                reason.len() <= 52,
                "{failure:?} spends {} characters on the reason, and the footer elides well before that",
                reason.len()
            );
        }
    }
}

#[test]
fn what_is_said_always_ends_by_saying_the_copy_is_safe() {
    for failure in EVERY {
        for english in [es(), en()] {
            let said = why_not(failure, english);
            let safe = said.ends_with("sigue copiado") || said.ends_with("still copied");
            assert!(
                safe,
                "{failure:?} alarms without saying the copy survived: {said}"
            );
        }
    }
}

#[test]
fn the_two_ways_of_losing_the_front_are_told_the_same() {
    assert_eq!(
        why_not(Failure::NotForeground, es()),
        why_not(Failure::ForegroundTimeout, es()),
        "the difference between them is ours, not the person's"
    );
}

#[test]
fn what_could_not_be_opened_or_named_is_told_apart() {
    let said = [cannot_open(), cannot_open_link(), cannot_name()];
    for one in said {
        assert!(one.len() > 10, "{one}");
    }
    assert_ne!(said[0], said[1]);
    assert_ne!(said[1], said[2]);
    assert_ne!(said[0], said[2]);
}

#[test]
fn every_excuse_in_chinese_says_the_copy_is_still_there() {
    for failure in EVERY {
        let said = why_not(failure, zh());
        assert!(said.ends_with("内容仍在剪贴板中"), "{failure:?}: {said}");
        assert_ne!(said, why_not(failure, en()), "{failure:?}");
    }
}

#[test]
fn every_excuse_in_traditional_chinese_says_the_copy_is_still_there() {
    for failure in EVERY {
        let said = why_not(failure, zh_hant());
        assert!(said.ends_with("內容仍在剪貼簿中"), "{failure:?}: {said}");
        assert_ne!(said, why_not(failure, en()), "{failure:?}");
    }
}

#[test]
fn a_denied_send_is_explained_the_way_this_system_denies_it() {
    let expected = if cfg!(target_os = "macos") {
        panel::SEND_DENIED_MAC
    } else {
        panel::SEND_DENIED
    };
    for language in [en(), es()] {
        assert_eq!(
            why_not(Failure::SendDenied, language),
            language.say(expected)
        );
    }
    assert_ne!(
        en().say(panel::SEND_DENIED_MAC),
        en().say(panel::SEND_DENIED)
    );
}
