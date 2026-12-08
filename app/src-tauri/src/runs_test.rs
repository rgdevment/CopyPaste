use super::*;

#[test]
fn a_first_run_says_nothing_about_the_one_before() {
    let (runs, said) = next(None, "3.13.0", 1_000);
    assert!(said.is_empty(), "{said:?}");
    assert_eq!(runs.version, "3.13.0");
    assert!(!runs.ended);
}

fn before(ended: bool) -> Runs {
    Runs {
        version: "3.12.0".to_owned(),
        started_ms: 500,
        ended,
        updated_from: None,
        updated_ms: None,
        backed_up_ms: None,
    }
}

#[test]
fn a_run_that_ended_well_leaves_nothing_to_say() {
    let (runs, said) = next(Some(&before(true)), "3.12.0", 2_000);
    assert!(said.is_empty(), "{said:?}");
    assert_eq!(runs.started_ms, 2_000);
    assert_eq!(runs.updated_from, None);
    assert_eq!(runs.updated_ms, None);
}

#[test]
fn a_run_that_did_not_end_is_told_on_the_next_one() {
    let (_, said) = next(Some(&before(false)), "3.12.0", 2_000);
    assert_eq!(said, vec![WITHOUT_GOODBYE.to_owned()]);
}

#[test]
fn a_new_version_says_from_which_one_it_came_and_when() {
    let (runs, said) = next(Some(&before(true)), "3.13.0", 2_000);
    assert_eq!(said, vec![format!("{UPDATED} 3.12.0 to 3.13.0")]);
    assert_eq!(runs.version, "3.13.0");
    assert_eq!(runs.updated_from.as_deref(), Some("3.12.0"));
    assert_eq!(runs.updated_ms, Some(2_000));
}

#[test]
fn an_update_after_a_run_that_did_not_end_says_both_in_order() {
    let (_, said) = next(Some(&before(false)), "3.13.0", 2_000);
    assert_eq!(
        said,
        vec![
            WITHOUT_GOODBYE.to_owned(),
            format!("{UPDATED} 3.12.0 to 3.13.0")
        ]
    );
}

#[test]
fn the_same_version_keeps_the_earlier_update_and_the_last_backup() {
    let mut earlier = before(true);
    earlier.updated_from = Some("3.11.0".to_owned());
    earlier.updated_ms = Some(300);
    earlier.backed_up_ms = Some(400);
    let (runs, _) = next(Some(&earlier), "3.12.0", 2_000);
    assert_eq!(runs.updated_from.as_deref(), Some("3.11.0"));
    assert_eq!(runs.updated_ms, Some(300));
    assert_eq!(runs.backed_up_ms, Some(400));
}

#[test]
fn a_new_version_replaces_the_earlier_update_but_keeps_the_last_backup() {
    let mut earlier = before(true);
    earlier.updated_from = Some("3.11.0".to_owned());
    earlier.updated_ms = Some(300);
    earlier.backed_up_ms = Some(400);
    let (runs, _) = next(Some(&earlier), "3.13.0", 2_000);
    assert_eq!(runs.updated_from.as_deref(), Some("3.12.0"));
    assert_eq!(runs.updated_ms, Some(2_000));
    assert_eq!(runs.backed_up_ms, Some(400));
}

#[test]
fn a_record_without_a_version_is_not_an_update() {
    let mut empty = before(true);
    empty.version = String::new();
    let (runs, said) = next(Some(&empty), "3.13.0", 2_000);
    assert!(said.is_empty(), "{said:?}");
    assert_eq!(runs.updated_from, None);
}

#[test]
fn every_new_run_starts_not_ended() {
    let (runs, _) = next(Some(&before(true)), "3.12.0", 2_000);
    assert!(!runs.ended);
    assert_eq!(runs.version, "3.12.0");
}

#[test]
fn what_was_written_reads_back_the_same() {
    let mut runs = before(true);
    runs.updated_from = Some("3.11.0".to_owned());
    runs.updated_ms = Some(300);
    runs.backed_up_ms = Some(400);
    let text = serde_json::to_string(&runs).expect("it serializes");
    assert!(text.contains("started-ms"), "{text}");
    assert_eq!(serde_json::from_str::<Runs>(&text).expect("it reads"), runs);
}

#[test]
fn a_partial_or_unknown_record_still_reads() {
    let partial: Runs = serde_json::from_str(r#"{"version":"3.12.0","extra":1}"#).expect("reads");
    assert_eq!(partial.version, "3.12.0");
    assert_eq!(partial.started_ms, 0);
    assert!(!partial.ended);
    let empty: Runs = serde_json::from_str("{}").expect("reads");
    assert_eq!(empty, Runs::default());
}
