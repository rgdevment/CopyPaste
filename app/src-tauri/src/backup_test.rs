use super::Crossing;
use crate::settings::history;

#[test]
fn the_history_a_backup_speaks_for_is_the_one_the_panel_writes() {
    let Ok(db) = history() else {
        return;
    };
    let dir = crate::settings::folder().expect("a folder");
    assert!(db.starts_with(&dir));
    assert_eq!(
        db.file_name().and_then(|it| it.to_str()),
        Some("history.db")
    );
}

#[test]
fn only_one_may_put_the_history_out_of_reach_and_the_next_waits_for_it() {
    let crossing = Crossing::default();
    let first = crossing.claim();
    assert!(first.is_some() && crossing.underway());
    assert!(crossing.claim().is_none(), "a second one is turned away");
    drop(first);
    assert!(!crossing.underway());
    assert!(crossing.claim().is_some(), "and the next one may go");
}
