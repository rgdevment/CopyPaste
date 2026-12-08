use super::*;

#[test]
fn a_timer_without_an_interval_is_refused() {
    assert!(!every(0.0, Box::new(|| {})));
    assert!(!every(-1.0, Box::new(|| {})));
}
