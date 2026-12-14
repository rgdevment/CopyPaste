use super::*;

#[test]
fn the_bubble_is_a_panel_of_the_system() {
    assert!(Keyless::class().superclass() == Some(NSPanel::class()));
}

#[test]
fn the_bubble_fits_inside_a_plain_window() {
    assert!(crate::floating::fits(Keyless::class(), NSWindow::class()));
}

#[test]
fn a_thread_that_never_made_a_bubble_has_nothing_to_put_back() {
    assert_eq!(BORN_AS.with(Cell::get), None);
}

#[test]
fn off_the_main_thread_no_bubble_is_dressed() {
    if MainThreadMarker::new().is_some() {
        return;
    }
    assert!(!born(NonNull::dangling(), 12.0));
    assert!(!corner(NonNull::dangling(), 12.0));
}

#[test]
fn off_the_main_thread_no_bubble_is_ordered() {
    if MainThreadMarker::new().is_some() {
        return;
    }
    assert!(!ordered(NonNull::dangling(), None, true));
    assert!(!ordered(
        NonNull::dangling(),
        Some(NonNull::dangling()),
        false
    ));
}

#[test]
fn off_the_main_thread_no_bubble_is_seen() {
    if MainThreadMarker::new().is_some() {
        return;
    }
    assert_eq!(on_screen(NonNull::dangling()), None);
}

#[test]
fn off_the_main_thread_no_bubble_is_put_back() {
    if MainThreadMarker::new().is_some() {
        return;
    }
    assert!(!grounded(NonNull::dangling()));
}

#[test]
fn off_the_main_thread_the_probe_has_nothing_to_say() {
    if MainThreadMarker::new().is_some() {
        return;
    }
    assert_eq!(a_bubble_would_wear(12.0), None);
}
