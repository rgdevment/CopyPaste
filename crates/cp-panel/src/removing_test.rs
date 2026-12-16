use super::*;
use crate::tongues::{en, es, zh, zh_hant};

fn tongues() -> [crate::say::Language; 4] {
    [es(), en(), zh(), zh_hant()]
}

#[test]
fn the_keys_of_the_two_answers_are_keep_and_remove() {
    assert_eq!(KEEP, "keep");
    assert_eq!(REMOVE, "remove");
    assert_ne!(KEEP, REMOVE);
}

#[test]
fn cancel_is_the_first_row_so_enter_or_one_never_deletes() {
    for language in tongues() {
        let keys: Vec<String> = rows(language).iter().map(|r| r.key.to_string()).collect();
        assert_eq!(keys, [KEEP, REMOVE]);
    }
}

#[test]
fn cancel_has_no_preview_and_delete_carries_the_warning() {
    for language in tongues() {
        let sheet = rows(language);
        assert!(sheet[0].preview.is_empty());
        assert!(!sheet[1].preview.is_empty());
    }
}

#[test]
fn every_label_says_something_and_the_two_differ_in_each_tongue() {
    for language in tongues() {
        let sheet = rows(language);
        assert!(!sheet[0].label.is_empty());
        assert!(!sheet[1].label.is_empty());
        assert_ne!(sheet[0].label, sheet[1].label);
    }
}

#[test]
fn the_labels_follow_the_tongue() {
    let labels = |language| {
        rows(language)
            .iter()
            .map(|r| r.label.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(labels(en()), ["Cancel", "Delete"]);
    assert_eq!(labels(es()), ["Cancelar", "Borrar"]);
    assert_ne!(labels(zh()), labels(en()));
    assert_ne!(labels(zh_hant()), labels(en()));
    assert_ne!(labels(zh()), labels(zh_hant()));
}

#[test]
fn the_title_asks_and_is_not_the_one_of_the_empty_sheet() {
    for language in tongues() {
        assert!(!title(language).is_empty());
        assert_ne!(title(language), language.say(panel::EMPTY_SURE_TITLE));
    }
}

#[test]
fn the_title_differs_between_the_tongues() {
    let all = tongues();
    for (at, one) in all.iter().enumerate() {
        for other in &all[at + 1..] {
            assert_ne!(title(*one), title(*other));
        }
    }
}
