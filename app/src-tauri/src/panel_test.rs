use super::*;

#[test]
fn a_sidecar_starts_with_nobody_on_the_other_end() {
    let sidecar = Sidecar::default();
    assert!(sidecar.0.lock().expect("unpoisoned").is_none());
}

#[test]
fn the_empty_order_names_the_span_it_clears() {
    assert_eq!(empty_order(None), Some("empty"));
    assert_eq!(empty_order(Some("all")), Some("empty"));
    assert_eq!(empty_order(Some("hour")), Some("empty hour"));
    assert_eq!(empty_order(Some("week")), Some("empty week"));
    assert_eq!(empty_order(Some("month")), Some("empty month"));
}

#[test]
fn an_unknown_span_gives_no_order() {
    assert_eq!(empty_order(Some("year")), None);
    assert_eq!(empty_order(Some("")), None);
    assert_eq!(empty_order(Some("Hour")), None);
}

#[test]
fn a_press_while_the_panel_is_aside_starts_nothing_and_leaves_it_aside() {
    let parting = Parting::default();
    parting.leaves();
    for _ in 0..2 {
        assert!(
            parting
                .unless_leaving::<()>(|| panic!("a panel was started over a folder being moved"))
                .is_none()
        );
    }
    assert!(parting.taken().leaving);
}

#[test]
fn a_press_starts_the_panel_when_nobody_put_it_aside_and_once_it_is_back() {
    let parting = Parting::default();
    assert_eq!(parting.unless_leaving(|| "lit"), Some("lit"));
    parting.leaves();
    assert_eq!(parting.returns(|| "back"), "back");
    assert_eq!(parting.unless_leaving(|| "lit"), Some("lit"));
}

#[test]
fn nobody_puts_the_panel_aside_while_it_is_being_started() {
    let parting = Parting::default();
    let busy = || parting.turn.try_lock().is_err();
    assert_eq!(parting.unless_leaving(busy), Some(true));
    assert!(parting.returns(busy));
    assert!(!busy());
}

#[test]
fn the_panel_comes_back_when_what_put_it_aside_fails_or_panics() {
    let backs = std::cell::Cell::new(0);
    let aside = || Aside(Some(|| backs.set(backs.get() + 1)));

    let fails = || -> Result<(), &str> {
        let _aside = aside();
        Err("the disk is full")
    };
    assert!(fails().is_err());
    assert_eq!(backs.get(), 1);

    let panics = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _aside = aside();
        panic!("the disk went away");
    }));
    assert!(panics.is_err());
    assert_eq!(backs.get(), 2);
}

#[test]
fn a_panel_that_panicked_while_starting_can_still_be_put_aside_and_brought_back() {
    let parting = Parting::default();
    let fell = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        parting.unless_leaving::<()>(|| panic!("it would not start"))
    }));
    assert!(fell.is_err());
    parting.leaves();
    assert!(parting.unless_leaving(|| ()).is_none());
    parting.returns(|| ());
    assert!(parting.unless_leaving(|| ()).is_some());
}
