use super::super::tests::{Bench, bench_of, tick, written};
use super::*;

use crate::note::heard_during;

fn bench() -> Bench {
    bench_of(3, false, |at| format!("clip {at}"))
}

fn hand(bench: &Bench) -> Store {
    Store::join(&bench.db).expect("another hand on the store")
}

fn held(bench: &Bench) -> Store {
    let other = hand(bench);
    other
        .raw()
        .execute_batch("BEGIN IMMEDIATE;")
        .expect("the write lock is taken");
    other
}

fn let_go(other: Store, bench: &Bench) {
    other.raw().execute_batch("COMMIT;").expect("let go");
    drop(other);
    written(bench);
}

fn times(heard: &str, line: &str) -> usize {
    heard.lines().filter(|one| *one == line).count()
}

fn answers(heard: &str) -> usize {
    heard
        .lines()
        .filter(|one| one.starts_with("emptying-"))
        .count()
}

fn emptied_from_settings(bench: &Bench, key: &str) -> String {
    heard_during(|| {
        bench.panel.invoke_emptied(key.into());
        written(bench);
    })
}

#[test]
fn an_order_is_answered_only_once_the_history_is_free_and_it_is_emptied() {
    let bench = bench();
    let other = held(&bench);

    let while_held = heard_during(|| {
        bench.panel.invoke_emptied("empty #7".into());
        bench.panel.invoke_writes_settled();
    });
    assert_eq!(answers(&while_held), 0, "{while_held}");

    let after = heard_during(|| let_go(other, &bench));
    assert_eq!(times(&after, "emptying-done #7"), 1, "{after}");
    assert_eq!(times(&after, "well unemptied"), 1, "{after}");
    assert_eq!(answers(&after), 1, "{after}");
}

#[test]
fn an_order_the_history_refuses_is_answered_as_failed() {
    let bench = bench();
    hand(&bench)
        .raw()
        .execute_batch(
            "CREATE TRIGGER refused BEFORE UPDATE OF deleted_at ON items \
             BEGIN SELECT RAISE(ABORT, 'refused'); END;",
        )
        .expect("a trigger that refuses");

    let heard = emptied_from_settings(&bench, "empty #7");

    assert_eq!(times(&heard, "emptying-failed #7"), 1, "{heard}");
    assert_eq!(times(&heard, "trouble unemptied"), 1, "{heard}");
    assert_eq!(times(&heard, "emptying-done #7"), 0, "{heard}");
}

#[test]
fn two_of_the_same_order_waiting_are_each_answered() {
    let bench = bench();
    let other = held(&bench);
    bench.panel.invoke_emptied("empty #7".into());
    bench.panel.invoke_emptied("empty #8".into());

    let heard = heard_during(|| let_go(other, &bench));

    assert_eq!(times(&heard, "emptying-done #7"), 1, "{heard}");
    assert_eq!(times(&heard, "emptying-done #8"), 1, "{heard}");
}

#[test]
fn an_order_without_a_number_is_not_answered() {
    let bench = bench();

    let heard = emptied_from_settings(&bench, "empty");

    assert_eq!(times(&heard, "emptied 3"), 1, "{heard}");
    assert_eq!(answers(&heard), 0, "{heard}");
}

#[test]
fn emptying_from_the_sheet_of_the_panel_answers_nobody() {
    let bench = bench();
    ask_to_empty(&bench.panel, &bench.app.state);
    bench.panel.invoke_sheet_chosen("empty".into());
    tick(300);

    let heard = heard_during(|| {
        bench.panel.invoke_sheet_chosen("empty".into());
        written(&bench);
    });

    assert_eq!(times(&heard, "emptied 3"), 1, "{heard}");
    assert_eq!(answers(&heard), 0, "{heard}");
}

#[test]
fn a_numbered_order_for_a_key_nobody_knows_is_answered_as_failed() {
    let bench = bench();

    let heard = emptied_from_settings(&bench, "year #3");

    assert_eq!(times(&heard, "emptying-failed #3"), 1, "{heard}");
    assert_eq!(answers(&heard), 1, "{heard}");
    assert_eq!(hand(&bench).count().expect("a count"), 3);
}
