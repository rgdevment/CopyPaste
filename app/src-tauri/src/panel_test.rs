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
