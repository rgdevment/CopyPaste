use super::super::tests::{Bench, bench_of, id_at, tick, written};
use super::super::*;
use super::took_some;

use crate::writer::{Settled, What};
use cp_core::item::{Format, Item, Payload};
use slint::Model;

const AT_ONCE: Duration = Duration::from_secs(2);
const HOUR: i64 = 60 * 60 * 1_000;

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

fn at_once(work: impl FnOnce()) {
    let began = Instant::now();
    work();
    assert!(
        began.elapsed() < AT_ONCE,
        "the window waited {:?}",
        began.elapsed()
    );
}

fn shown(id: i64) -> i32 {
    i32::try_from(id).expect("an id")
}

fn card(bench: &Bench, id: i64) -> Option<crate::Card> {
    bench
        .panel
        .get_cards()
        .iter()
        .find(|card| card.id == shown(id))
}

fn listed_ids(bench: &Bench) -> Vec<i64> {
    let cards = bench.panel.get_cards();
    let mut ids: Vec<i64> = (0..cards.row_count())
        .filter_map(|at| cards.row_data(at))
        .map(|card| i64::from(card.id))
        .collect();
    ids.sort_unstable();
    ids
}

fn alive(bench: &Bench, id: i64) -> bool {
    hand(bench).item(id).expect("a read").is_some()
}

fn pinned(bench: &Bench, id: i64) -> Option<bool> {
    hand(bench).pinned_of(id).expect("a read")
}

fn label(bench: &Bench, id: i64) -> Option<String> {
    hand(bench).label_of(id).expect("a read")
}

fn tags(bench: &Bench, id: i64) -> Vec<String> {
    hand(bench).tags_of(id).expect("the tags")
}

fn number(bench: &Bench, column: &str, id: i64) -> Option<i64> {
    hand(bench)
        .raw()
        .query_row(
            &format!("SELECT {column} FROM items WHERE id = ?1"),
            [id],
            |row| row.get(0),
        )
        .expect("a column")
}

fn paste_count(bench: &Bench, id: i64) -> Option<i64> {
    number(bench, "paste_count", id)
}

fn said(bench: &Bench) -> String {
    assert!(bench.panel.get_complaining(), "nothing was said");
    bench.panel.get_count_text().to_string()
}

fn arrived(bench: &Bench) {
    bench.panel.invoke_arrived(false);
    tick(100);
}

fn pin(bench: &Bench, id: i64, on: bool) {
    bench.panel.invoke_pin(shown(id), on);
}

fn pin_now_and_wait(bench: &Bench, id: i64) {
    pin(bench, id, true);
    written(bench);
    tick(600);
}

fn name(bench: &Bench, id: i64, said: &str) {
    bench.panel.invoke_named(shown(id), said.into());
}

fn remove(bench: &Bench, id: i64) {
    bench.panel.invoke_remove(shown(id));
}

fn type_tag(bench: &Bench, text: &str) {
    bench.panel.set_tags_text(text.into());
    bench.panel.invoke_tags_typed(text.into());
}

fn tag(bench: &Bench, id: i64, text: &str) {
    bench.panel.invoke_ask_tags(shown(id));
    type_tag(bench, text);
    bench.panel.invoke_tags_picked(0);
}

fn confirm_emptying(bench: &Bench, key: &str) {
    sheet_to_empty(bench, key);
    bench.panel.invoke_sheet_chosen(key.into());
}

fn sheet_to_empty(bench: &Bench, key: &str) {
    ask_to_empty(&bench.panel, &bench.app.state);
    bench.panel.invoke_sheet_chosen(key.into());
    assert!(bench.panel.get_sheet_sure(), "{key} asks before it deletes");
    tick(300);
}

fn use_it(bench: &Bench, id: i64) {
    let seen = hand(bench).seen_of(id).expect("a read").expect("there");
    assert!(bench.app.state.borrow().writer.ask(What::Used(seen)));
}

fn missing_file(bench: &Bench) -> i64 {
    let path = bench
        .db
        .with_file_name("never-written.txt")
        .to_string_lossy()
        .into_owned();
    #[cfg(windows)]
    let format = Format {
        id: "CF_HDROP".into(),
        payload: Payload::Inline(cp_win::drop::drop_of(std::slice::from_ref(&path))),
    };
    #[cfg(target_os = "macos")]
    let format = Format {
        id: "public.file-url".into(),
        payload: Payload::Inline(format!("file://{path}").into_bytes()),
    };
    let item = Item {
        kind: Some(Kind::File),
        formats: vec![format],
    };
    let id = hand(bench)
        .insert_item("gone-file", &item, &path, 50)
        .expect("a file");
    arrived(bench);
    id
}

fn private_copy(bench: &Bench, what: &str, at: i64) -> i64 {
    hand(bench)
        .insert_private(what, &Item::plain(what), what, at, None)
        .expect("a private copy")
}

fn kept_for_twelve_hours(bench: &Bench) {
    keep_private_for(bench, cp_config::PrivateFor::TwelveHours);
}

fn keep_private_for(bench: &Bench, span: cp_config::PrivateFor) {
    let shelf = bench.app.state.borrow().kept.clone();
    let mut kept = shelf.get();
    kept.private_for = span;
    shelf.set(kept);
}

fn reopen(bench: &Bench) {
    bench.panel.invoke_fresh_start();
    bench.panel.show().expect("the panel shows");
}

fn hide(bench: &Bench) {
    bench.panel.hide().expect("the panel hides");
    tick(100);
}

fn newest_id(bench: &Bench) -> i64 {
    i64::from(id_at(&bench.panel, 0))
}

#[test]
fn pinning_while_the_history_is_held_returns_at_once_and_lands_once_it_is_free() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);

    at_once(|| pin(&bench, id, true));
    bench.panel.invoke_writes_settled();

    assert_eq!(pinned(&bench, id), Some(false));
    assert!(!card(&bench, id).expect("listed").pinned);
    let_go(other, &bench);
    assert_eq!(pinned(&bench, id), Some(true));
    assert!(card(&bench, id).expect("listed").pinned);
    assert!(!bench.panel.get_complaining());
}

#[test]
fn unpinning_while_the_history_is_held_returns_at_once_and_lands_once_it_is_free() {
    let bench = bench();
    let id = newest_id(&bench);
    pin_now_and_wait(&bench, id);
    let other = held(&bench);

    at_once(|| pin(&bench, id, false));

    assert_eq!(pinned(&bench, id), Some(true));
    assert!(card(&bench, id).expect("listed").pinned);
    let_go(other, &bench);
    assert_eq!(pinned(&bench, id), Some(false));
    assert!(!card(&bench, id).expect("listed").pinned);
}

#[test]
fn deleting_while_the_history_is_held_returns_at_once_and_lands_once_it_is_free() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);

    at_once(|| remove(&bench, id));

    assert!(alive(&bench, id));
    assert!(card(&bench, id).is_some());
    let_go(other, &bench);
    assert!(!alive(&bench, id));
    assert!(card(&bench, id).is_none());
}

#[test]
fn emptying_everything_while_the_history_is_held_returns_at_once_and_lands_once_it_is_free() {
    let bench = bench();
    sheet_to_empty(&bench, "empty");
    let other = held(&bench);

    at_once(|| bench.panel.invoke_sheet_chosen("empty".into()));

    assert_eq!(hand(&bench).count().expect("a count"), 3);
    assert_eq!(listed_ids(&bench).len(), 3);
    let_go(other, &bench);
    assert_eq!(hand(&bench).count().expect("a count"), 0);
    assert!(listed_ids(&bench).is_empty());
    assert_eq!(
        said(&bench),
        crate::emptying::done(crate::say::current(), 0)
    );
}

#[test]
fn emptying_the_last_hour_while_the_history_is_held_returns_at_once_and_lands_once_it_is_free() {
    let bench = bench();
    let recent = hand(&bench)
        .insert_text("recent", "recent", now_ms() - 60_000)
        .expect("a clip");
    arrived(&bench);
    sheet_to_empty(&bench, "hour");
    let other = held(&bench);

    at_once(|| bench.panel.invoke_sheet_chosen("hour".into()));

    assert!(alive(&bench, recent));
    assert!(card(&bench, recent).is_some());
    let_go(other, &bench);
    assert!(!alive(&bench, recent));
    assert!(card(&bench, recent).is_none());
    assert_eq!(listed_ids(&bench).len(), 3);
    assert_eq!(
        said(&bench),
        crate::emptying::cleared(crate::say::current(), 1)
    );
}

#[test]
fn emptying_from_settings_while_the_history_is_held_returns_at_once_and_lands_once_it_is_free() {
    let bench = bench();
    let other = held(&bench);

    at_once(|| bench.panel.invoke_emptied("empty".into()));

    assert_eq!(hand(&bench).count().expect("a count"), 3);
    assert_eq!(listed_ids(&bench).len(), 3);
    let_go(other, &bench);
    assert_eq!(hand(&bench).count().expect("a count"), 0);
    assert!(listed_ids(&bench).is_empty());
    assert!(!bench.panel.get_complaining(), "settings say it themselves");
}

#[test]
fn naming_while_the_history_is_held_returns_at_once_and_lands_once_it_is_free() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);

    at_once(|| name(&bench, id, "a name"));

    assert_eq!(label(&bench, id), None);
    assert_eq!(card(&bench, id).expect("listed").name, "");
    assert_eq!(bench.panel.get_naming(), -1);
    let_go(other, &bench);
    assert_eq!(label(&bench, id).as_deref(), Some("a name"));
    assert_eq!(card(&bench, id).expect("listed").name, "a name");
}

#[test]
fn opening_a_file_that_is_gone_while_the_history_is_held_returns_at_once_and_marks_it_later() {
    let bench = bench();
    let id = missing_file(&bench);
    let other = held(&bench);

    at_once(|| bench.panel.invoke_open_asked(shown(id)));

    assert_eq!(said(&bench), crate::excuse::cannot_open());
    assert_eq!(number(&bench, "broken_since", id), None);
    let_go(other, &bench);
    assert!(number(&bench, "broken_since", id).is_some());
}

#[test]
fn tagging_while_the_history_is_held_returns_at_once_and_lands_once_it_is_free() {
    let bench = bench();
    let id = newest_id(&bench);
    bench.panel.invoke_ask_tags(shown(id));
    type_tag(&bench, "work");
    let other = held(&bench);

    at_once(|| bench.panel.invoke_tags_picked(0));

    assert!(tags(&bench, id).is_empty());
    assert_eq!(bench.panel.get_tags_text(), "work");
    let_go(other, &bench);
    assert_eq!(tags(&bench, id), ["work"]);
    assert_eq!(bench.panel.get_tags_text(), "");
    assert!(bench.panel.get_tags_open());
}

#[test]
fn untagging_while_the_history_is_held_returns_at_once_and_lands_once_it_is_free() {
    let bench = bench();
    let id = newest_id(&bench);
    hand(&bench).add_tag(id, "work", 10).expect("a tag");
    bench.panel.invoke_ask_tags(shown(id));
    let other = held(&bench);

    at_once(|| bench.panel.invoke_tags_picked(0));

    assert_eq!(tags(&bench, id), ["work"]);
    let_go(other, &bench);
    assert!(tags(&bench, id).is_empty());
}

#[test]
fn a_use_asked_while_the_history_is_held_returns_at_once_and_is_counted_later() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);

    at_once(|| use_it(&bench, id));

    assert_eq!(paste_count(&bench, id), Some(0));
    let_go(other, &bench);
    assert_eq!(paste_count(&bench, id), Some(1));
}

#[test]
fn a_use_counted_for_a_copied_card_keeps_the_choice_on_it() {
    let bench = bench();
    let id = i64::from(id_at(&bench.panel, 1));
    bench.panel.set_current(1);
    bench.app.state.borrow_mut().copied = Some((id, 1));
    let other = held(&bench);
    use_it(&bench, id);

    let_go(other, &bench);

    assert_eq!(
        i64::from(id_at(&bench.panel, bench.panel.get_current())),
        id
    );
    assert!(bench.app.state.borrow().copied.is_none());
}

#[test]
fn listing_with_expired_private_copies_returns_at_once_and_lets_them_go_later() {
    let bench = bench();
    kept_for_twelve_hours(&bench);
    let old = private_copy(&bench, "old secret", now_ms() - 13 * HOUR);
    let young = private_copy(&bench, "young secret", now_ms() - HOUR);
    let other = held(&bench);

    at_once(|| reopen(&bench));

    assert!(card(&bench, old).is_none());
    assert!(card(&bench, young).is_some());
    assert!(alive(&bench, old), "still kept while nobody can write");
    let_go(other, &bench);
    assert!(!alive(&bench, old));
    assert!(alive(&bench, young));
}

fn opened_copy() -> std::path::PathBuf {
    let room = crate::copies::opened(true);
    let copy = room.join("picture.png");
    // another test may be emptying the same folder
    let written = (0..100).any(|_| {
        std::fs::create_dir_all(&room)
            .and_then(|()| std::fs::write(&copy, "a copy to look at"))
            .is_ok()
    });
    assert!(written, "a copy");
    copy
}

#[test]
fn what_expires_on_opening_takes_its_temporary_copies_with_it() {
    let bench = bench();
    kept_for_twelve_hours(&bench);
    let old = private_copy(&bench, "old secret", now_ms() - 13 * HOUR);
    let copy = opened_copy();

    reopen(&bench);
    written(&bench);

    assert!(!alive(&bench, old));
    assert!(!copy.exists(), "nothing is left of it");
}

#[test]
fn only_what_did_expire_takes_temporary_copies_with_it() {
    assert!(took_some(&Settled::Cleared(1)));
    for none in [
        Settled::Cleared(0),
        Settled::Failed,
        Settled::Gone,
        Settled::Done,
    ] {
        assert!(!took_some(&none), "{none:?}");
    }
}

#[test]
fn a_private_copy_made_regular_during_the_wait_is_not_let_go_as_expired() {
    let bench = bench();
    keep_private_for(&bench, cp_config::PrivateFor::SevenDays);
    let id = private_copy(&bench, "was a secret", now_ms() - 13 * HOUR);
    reopen(&bench);
    let other = held(&bench);
    pin(&bench, id, true);
    pin(&bench, id, false);
    kept_for_twelve_hours(&bench);
    reopen(&bench);
    assert!(
        card(&bench, id).is_none(),
        "still private as far as is kept"
    );

    let_go(other, &bench);

    assert!(alive(&bench, id));
    assert_eq!(pinned(&bench, id), Some(false));
    assert!(!hand(&bench).is_private(id).expect("a look"));
    assert!(card(&bench, id).is_some(), "and it is listed again");
}

#[test]
fn what_is_expired_is_neither_searched_nor_counted_while_it_cannot_be_let_go() {
    let bench = bench();
    kept_for_twelve_hours(&bench);
    let old = private_copy(&bench, "old secret", now_ms() - 13 * HOUR);
    hand(&bench).add_tag(old, "hidden", 10).expect("a tag");
    let other = held(&bench);
    reopen(&bench);
    reopen(&bench);

    bench.panel.invoke_search("secret".into());
    tick(600);

    assert!(card(&bench, old).is_none());
    let (full, base, tagless) = {
        let state = bench.app.state.borrow();
        (
            filter_of(&state),
            base_filter_of(&state),
            tagless_filter_of(&state),
        )
    };
    let store = hand(&bench);
    assert_eq!(store.count_matching(&full).expect("a count"), 0);
    assert!(
        store
            .facets(&base)
            .expect("facets")
            .iter()
            .all(|one| one.count == 0)
    );
    assert!(store.tag_counts(&tagless).expect("tags").is_empty());
    drop(store);
    let_go(other, &bench);
    assert!(!alive(&bench, old));
}

#[test]
fn pinning_twice_while_held_pins_once_and_says_nothing() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);
    pin(&bench, id, true);
    pin(&bench, id, true);

    let_go(other, &bench);

    assert_eq!(pinned(&bench, id), Some(true));
    assert!(!bench.panel.get_complaining());
}

#[test]
fn pinning_and_unpinning_while_held_ends_unpinned() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);
    pin(&bench, id, true);
    pin(&bench, id, false);

    let_go(other, &bench);

    assert_eq!(pinned(&bench, id), Some(false));
}

#[test]
fn naming_one_then_another_then_the_first_again_ends_in_the_first() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);
    for said in ["A", "B", "A"] {
        name(&bench, id, said);
    }

    let_go(other, &bench);

    assert_eq!(label(&bench, id).as_deref(), Some("A"));
}

#[test]
fn deleting_a_card_whose_pin_is_still_waiting_asks_first() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);
    pin(&bench, id, true);

    remove(&bench, id);

    assert!(bench.panel.get_sheet_open());
    assert!(bench.panel.get_sheet_sure());
    let_go(other, &bench);
    assert!(alive(&bench, id));
    assert_eq!(pinned(&bench, id), Some(true));
    assert!(bench.panel.get_sheet_open(), "the question stays");
}

#[test]
fn deleting_twice_while_held_deletes_that_card_and_not_its_neighbour() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);
    remove(&bench, id);
    remove(&bench, id);

    let_go(other, &bench);

    assert!(!alive(&bench, id));
    assert_eq!(hand(&bench).count().expect("a count"), 2);
    assert!(!bench.panel.get_complaining());
}

#[test]
fn a_tag_typed_twice_while_held_is_put_once() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);
    tag(&bench, id, "work");
    bench.panel.invoke_tags_picked(0);

    let_go(other, &bench);

    assert_eq!(tags(&bench, id), ["work"]);
    assert!(!bench.panel.get_complaining());
}

#[test]
fn pinning_a_card_already_asked_to_be_deleted_says_it_could_not() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);
    remove(&bench, id);
    pin(&bench, id, true);

    let_go(other, &bench);

    assert!(!alive(&bench, id));
    assert_eq!(said(&bench), crate::excuse::cannot_pin(true));
}

#[test]
fn a_card_used_twice_while_held_counts_two() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);
    use_it(&bench, id);
    use_it(&bench, id);

    let_go(other, &bench);

    assert_eq!(paste_count(&bench, id), Some(2));
}

#[test]
fn a_copy_arriving_during_the_wait_survives_the_emptying() {
    let bench = bench();
    let other = held(&bench);
    confirm_emptying(&bench, "empty");
    let new = other.insert_text("late", "late", now_ms()).expect("a clip");

    let_go(other, &bench);

    assert!(alive(&bench, new));
    assert_eq!(listed_ids(&bench), [new]);
}

#[test]
fn a_copy_arriving_during_the_wait_survives_an_emptying_from_settings() {
    let bench = bench();
    let other = held(&bench);
    bench.panel.invoke_emptied("empty".into());
    let new = other.insert_text("late", "late", now_ms()).expect("a clip");

    let_go(other, &bench);

    assert!(alive(&bench, new));
    assert_eq!(hand(&bench).count().expect("a count"), 1);
}

#[test]
fn a_copy_arriving_while_the_question_is_open_survives_the_emptying() {
    let bench = bench();
    sheet_to_empty(&bench, "empty");
    let new = hand(&bench)
        .insert_text("late", "late", now_ms())
        .expect("a clip");

    bench.panel.invoke_sheet_chosen("empty".into());
    written(&bench);

    assert!(alive(&bench, new));
    assert_eq!(hand(&bench).count().expect("a count"), 1);
}

#[test]
fn a_clip_copied_again_during_the_wait_survives_the_emptying() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);
    confirm_emptying(&bench, "empty");
    other.reactivate(id, now_ms()).expect("copied again");

    let_go(other, &bench);

    assert!(alive(&bench, id));
    assert_eq!(hand(&bench).count().expect("a count"), 1);
    assert_eq!(
        said(&bench),
        crate::emptying::cleared(crate::say::current(), 2),
        "the history is not empty, so it is not called so"
    );
}

#[test]
fn a_clip_copied_again_during_the_wait_survives_being_deleted() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);
    remove(&bench, id);
    other.reactivate(id, now_ms()).expect("copied again");

    let_go(other, &bench);

    assert!(alive(&bench, id));
    assert!(card(&bench, id).is_some());
    assert!(bench.panel.get_complaining());
    assert_eq!(said(&bench), crate::excuse::cannot_remove());
}

#[test]
fn a_clip_already_gone_another_way_is_let_go_without_a_word() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);
    remove(&bench, id);
    other
        .raw()
        .execute(
            "UPDATE items SET deleted_at = 3, pinned = 0 WHERE id = ?1",
            [id],
        )
        .expect("gone another way");

    let_go(other, &bench);

    assert!(!alive(&bench, id));
    assert!(card(&bench, id).is_none());
    assert!(!bench.panel.get_complaining());
}

#[test]
fn a_new_clip_with_the_number_of_one_that_is_gone_brings_no_complaint() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);
    remove(&bench, id);
    other
        .raw()
        .execute("DELETE FROM items WHERE id = ?1", [id])
        .expect("gone for good");
    let newcomer = other
        .insert_text("newcomer", "newcomer", now_ms())
        .expect("a new clip");
    assert_eq!(newcomer, id, "the number is used again");

    let_go(other, &bench);

    assert!(alive(&bench, newcomer));
    assert!(!bench.panel.get_complaining());
}

#[test]
fn a_card_unpinned_after_the_question_opened_survives_the_emptying() {
    let bench = bench();
    let id = newest_id(&bench);
    pin_now_and_wait(&bench, id);
    sheet_to_empty(&bench, "empty");
    hand(&bench)
        .set_pinned(id, false, now_ms())
        .expect("unpinned");

    bench.panel.invoke_sheet_chosen("empty".into());
    written(&bench);

    assert!(alive(&bench, id));
    assert_eq!(hand(&bench).count().expect("a count"), 1);
}

#[test]
fn a_card_pinned_before_the_yes_survives_the_emptying() {
    let bench = bench();
    let id = newest_id(&bench);
    sheet_to_empty(&bench, "empty");
    hand(&bench).set_pinned(id, true, now_ms()).expect("pinned");

    bench.panel.invoke_sheet_chosen("empty".into());
    written(&bench);

    assert!(alive(&bench, id));
    assert_eq!(hand(&bench).count().expect("a count"), 1);
}

fn replaced_during_the_wait(bench: &Bench, ask: impl FnOnce(&Bench, i64)) -> i64 {
    let id = newest_id(bench);
    let other = held(bench);
    ask(bench, id);
    for sql in [
        "DELETE FROM item_formats WHERE item_id = ?1",
        "DELETE FROM items WHERE id = ?1",
    ] {
        other.raw().execute(sql, [id]).expect("gone for good");
    }
    let new = other
        .insert_text("newcomer", "newcomer", 500)
        .expect("a clip");
    assert_eq!(new, id, "the id is used again");
    let_go(other, bench);
    id
}

#[test]
fn a_reused_id_is_not_deleted_in_the_place_of_the_old_card() {
    let bench = bench();

    let id = replaced_during_the_wait(&bench, remove);

    assert!(alive(&bench, id));
}

#[test]
fn a_reused_id_is_not_pinned_in_the_place_of_the_old_card() {
    let bench = bench();

    let id = replaced_during_the_wait(&bench, |bench, id| pin(bench, id, true));

    assert_eq!(pinned(&bench, id), Some(false));
    assert_eq!(said(&bench), crate::excuse::cannot_pin(true));
}

#[test]
fn a_reused_id_is_not_tagged_in_the_place_of_the_old_card() {
    let bench = bench();

    let id = replaced_during_the_wait(&bench, |bench, id| tag(bench, id, "work"));

    assert!(tags(&bench, id).is_empty());
}

#[test]
fn a_reused_id_is_not_named_in_the_place_of_the_old_card() {
    let bench = bench();

    let id = replaced_during_the_wait(&bench, |bench, id| name(bench, id, "old name"));

    assert_eq!(label(&bench, id), None);
}

#[test]
fn a_reused_id_is_not_emptied_in_the_place_of_the_old_card() {
    let bench = bench();

    let id = replaced_during_the_wait(&bench, |bench, _| confirm_emptying(bench, "empty"));

    assert!(alive(&bench, id));
    assert_eq!(hand(&bench).count().expect("a count"), 1);
}

#[test]
fn a_reused_id_is_not_counted_as_used_in_the_place_of_the_old_card() {
    let bench = bench();

    let id = replaced_during_the_wait(&bench, use_it);

    assert_eq!(paste_count(&bench, id), Some(0));
}

fn refused(bench: &Bench, event: &str) {
    hand(bench)
        .raw()
        .execute_batch(&format!(
            "CREATE TRIGGER refused BEFORE {event} BEGIN SELECT RAISE(ABORT, 'refused'); END;"
        ))
        .expect("a trigger that refuses");
}

#[test]
fn a_pin_that_is_refused_says_so_and_leaves_the_card_as_it_was() {
    let bench = bench();
    let id = newest_id(&bench);
    refused(&bench, "UPDATE OF pinned ON items");

    pin(&bench, id, true);
    written(&bench);

    assert_eq!(said(&bench), crate::excuse::cannot_pin(true));
    assert!(!card(&bench, id).expect("listed").pinned);
    assert_eq!(pinned(&bench, id), Some(false));
}

#[test]
fn a_delete_that_is_refused_says_so_and_leaves_the_card() {
    let bench = bench();
    let id = newest_id(&bench);
    refused(&bench, "UPDATE OF deleted_at ON items");

    remove(&bench, id);
    written(&bench);

    assert_eq!(said(&bench), crate::excuse::cannot_remove());
    assert!(card(&bench, id).is_some());
    assert!(alive(&bench, id));
}

#[test]
fn an_emptying_that_is_refused_says_so_and_leaves_every_card() {
    for key in ["empty", "hour"] {
        let bench = bench();
        hand(&bench)
            .insert_text("recent", "recent", now_ms() - 60_000)
            .expect("a clip");
        arrived(&bench);
        refused(&bench, "UPDATE OF deleted_at ON items");

        confirm_emptying(&bench, key);
        written(&bench);

        assert_eq!(
            said(&bench),
            crate::emptying::failed(crate::say::current()),
            "{key}"
        );
        assert_eq!(listed_ids(&bench).len(), 4, "{key}");
        assert_eq!(hand(&bench).count().expect("a count"), 4, "{key}");
    }
}

#[test]
fn an_emptying_from_settings_that_is_refused_leaves_every_card_without_a_word() {
    let bench = bench();
    refused(&bench, "UPDATE OF deleted_at ON items");

    bench.panel.invoke_emptied("empty".into());
    written(&bench);

    assert!(!bench.panel.get_complaining());
    assert_eq!(listed_ids(&bench).len(), 3);
}

#[test]
fn a_name_that_is_refused_says_so_and_leaves_the_card_as_it_was() {
    let bench = bench();
    let id = newest_id(&bench);
    refused(&bench, "UPDATE OF label ON items");

    name(&bench, id, "a name");
    written(&bench);

    assert_eq!(said(&bench), crate::excuse::cannot_name());
    assert_eq!(card(&bench, id).expect("listed").name, "");
}

#[test]
fn a_tag_that_is_refused_says_so_and_puts_nothing() {
    let bench = bench();
    let id = newest_id(&bench);
    refused(&bench, "INSERT ON item_meta");

    tag(&bench, id, "work");
    written(&bench);

    assert_eq!(said(&bench), crate::tagging::failed(crate::say::current()));
    assert!(tags(&bench, id).is_empty());
}

#[test]
fn an_untag_that_is_refused_says_so_and_keeps_the_tag() {
    let bench = bench();
    let id = newest_id(&bench);
    hand(&bench).add_tag(id, "work", 10).expect("a tag");
    refused(&bench, "DELETE ON item_meta");
    bench.panel.invoke_ask_tags(shown(id));

    bench.panel.invoke_tags_picked(0);
    written(&bench);

    assert_eq!(said(&bench), crate::tagging::failed(crate::say::current()));
    assert_eq!(tags(&bench, id), ["work"]);
}

#[test]
fn a_failure_while_hidden_is_said_once_when_the_panel_opens_again() {
    let bench = bench();
    let id = newest_id(&bench);
    refused(&bench, "UPDATE OF pinned ON items");
    let other = held(&bench);
    pin(&bench, id, true);
    hide(&bench);
    let_go(other, &bench);
    assert!(!bench.panel.get_complaining());

    reopen(&bench);

    assert_eq!(said(&bench), crate::excuse::cannot_pin(true));
    tick(2_500);
    hide(&bench);
    reopen(&bench);
    assert!(!bench.panel.get_complaining());
}

#[test]
fn a_use_that_is_refused_says_nothing() {
    let bench = bench();
    let id = newest_id(&bench);
    refused(&bench, "UPDATE OF paste_count ON items");

    use_it(&bench, id);
    written(&bench);

    assert!(!bench.panel.get_complaining());
    assert_eq!(paste_count(&bench, id), Some(0));
}

#[test]
fn a_mark_of_a_gone_file_that_is_refused_says_nothing_more() {
    let bench = bench();
    let id = missing_file(&bench);
    refused(&bench, "UPDATE OF broken_since ON items");
    hide(&bench);
    bench.panel.invoke_open_asked(shown(id));
    tick(2_500);

    written(&bench);
    reopen(&bench);

    assert!(!bench.panel.get_complaining());
    assert_eq!(number(&bench, "broken_since", id), None);
}

#[test]
fn private_copies_that_cannot_be_let_go_say_nothing_and_stay_out_of_the_list() {
    let bench = bench();
    kept_for_twelve_hours(&bench);
    let old = private_copy(&bench, "old secret", now_ms() - 13 * HOUR);
    refused(&bench, "DELETE ON items");

    reopen(&bench);
    written(&bench);
    reopen(&bench);
    written(&bench);

    assert!(!bench.panel.get_complaining());
    assert!(card(&bench, old).is_none());
    assert!(alive(&bench, old));
    hand(&bench)
        .raw()
        .execute_batch("DROP TRIGGER refused;")
        .expect("no longer refusing");

    reopen(&bench);
    written(&bench);

    assert!(!alive(&bench, old), "asked again");
}

fn tall() -> Bench {
    bench_of(30, false, |at| format!("clip {at}"))
}

fn answered_while(bench: &Bench, begin: impl FnOnce(&Bench), ask: impl FnOnce(&Bench, i64)) -> i64 {
    let id = newest_id(bench);
    let other = held(bench);
    ask(bench, id);
    begin(bench);
    tick(100);
    let_go(other, bench);
    tick(100);
    id
}

#[test]
fn an_answer_leaves_an_open_sheet_and_the_list_catches_up_once_it_closes() {
    let bench = bench();

    let id = answered_while(&bench, |bench| sheet_to_empty(bench, "empty"), remove);

    assert!(bench.panel.get_sheet_open());
    assert!(bench.panel.get_sheet_sure());
    assert!(
        card(&bench, id).is_some(),
        "not listed anew under the sheet"
    );
    bench.panel.set_sheet_open(false);
    tick(100);
    assert!(card(&bench, id).is_none());
}

#[test]
fn an_answer_leaves_the_tags_of_another_card_open_and_the_list_catches_up_after() {
    let bench = bench();
    let other_card = i64::from(id_at(&bench.panel, 1));

    let id = answered_while(
        &bench,
        |bench| {
            bench.panel.invoke_ask_tags(shown(other_card));
            type_tag(bench, "half");
        },
        remove,
    );

    assert!(bench.panel.get_tags_open());
    assert_eq!(bench.panel.get_tags_text(), "half");
    assert!(card(&bench, id).is_some());
    bench.panel.set_tags_open(false);
    tick(100);
    assert!(card(&bench, id).is_none());
}

fn key(bench: &Bench, text: impl Into<slint::SharedString>) {
    let text = text.into();
    let window = bench.panel.window();
    window.dispatch_event(slint::platform::WindowEvent::KeyPressed { text: text.clone() });
    window.dispatch_event(slint::platform::WindowEvent::KeyReleased { text });
    tick(100);
}

fn half_named(bench: &Bench) {
    bench.panel.invoke_focus_search();
    bench.panel.set_current(1);
    bench.panel.invoke_moved(1);
    tick(600);
    key(bench, slint::platform::Key::F2);
    key(bench, "w");
    assert_ne!(bench.panel.get_naming(), -1, "a name is being typed");
}

fn finish_the_name(bench: &Bench, id: i64) {
    key(bench, "o");
    key(bench, slint::platform::Key::Return);
    written(bench);
    assert_eq!(label(bench, id).as_deref(), Some("wo"));
}

#[test]
fn an_answer_leaves_a_name_half_typed_on_another_card() {
    let bench = tall();
    let other_card = i64::from(id_at(&bench.panel, 1));

    let id = answered_while(&bench, half_named, remove);

    assert_eq!(bench.panel.get_naming(), shown(other_card));
    assert!(card(&bench, id).is_some());
    finish_the_name(&bench, other_card);
    tick(100);
    assert!(card(&bench, id).is_none());
}

#[test]
fn an_answer_leaves_another_card_widened_and_the_list_catches_up_after() {
    let bench = bench();

    let id = answered_while(
        &bench,
        |bench| {
            bench.panel.set_current(1);
            bench.panel.set_expanded(true);
        },
        remove,
    );

    assert!(bench.panel.get_expanded());
    assert!(card(&bench, id).is_some());
    bench.panel.set_expanded(false);
    tick(100);
    assert!(card(&bench, id).is_none());
}

#[test]
fn a_late_failure_about_another_card_does_not_close_the_widened_one_when_it_goes_quiet() {
    let bench = bench();
    refused(&bench, "UPDATE OF pinned ON items");

    answered_while(
        &bench,
        |bench| {
            bench.panel.set_current(1);
            bench.panel.set_expanded(true);
        },
        |bench, id| pin(bench, id, true),
    );
    assert!(bench.panel.get_expanded(), "the answer itself closed it");
    tick(2_500);

    assert!(bench.panel.get_expanded(), "the notice ending closed it");
}

#[test]
fn an_answer_leaves_a_name_half_typed_in_a_list_too_short_to_fill_the_panel() {
    let bench = bench();
    let other_card = i64::from(id_at(&bench.panel, 1));

    answered_while(&bench, half_named, remove);

    assert_eq!(bench.panel.get_naming(), shown(other_card));
}

#[test]
fn a_notice_that_ends_does_not_close_a_name_half_typed() {
    let bench = tall();
    refused(&bench, "UPDATE OF pinned ON items");
    let other_card = i64::from(id_at(&bench.panel, 1));
    answered_while(&bench, half_named, |bench, id| pin(bench, id, true));
    assert!(bench.panel.get_complaining());

    tick(2_500);

    assert!(!bench.panel.get_complaining());
    assert_eq!(bench.panel.get_naming(), shown(other_card));
    finish_the_name(&bench, other_card);
}

#[test]
fn the_choice_follows_its_card_when_an_answer_moves_it() {
    let bench = bench();
    let chosen = i64::from(id_at(&bench.panel, 2));

    answered_while(&bench, |bench| bench.panel.set_current(2), remove);

    assert_eq!(bench.panel.get_current(), 1);
    assert_eq!(i64::from(id_at(&bench.panel, 1)), chosen);
}

#[test]
fn closing_with_the_history_free_keeps_what_was_still_waiting() {
    let bench = bench();
    let id = newest_id(&bench);
    pin(&bench, id, true);
    name(&bench, id, "kept");

    bench.app.close();

    assert_eq!(pinned(&bench, id), Some(true));
    assert_eq!(label(&bench, id).as_deref(), Some("kept"));
}

#[test]
fn closing_with_the_history_held_does_not_wait_for_it() {
    let bench = bench();
    let id = newest_id(&bench);
    let other = held(&bench);
    pin(&bench, id, true);
    name(&bench, id, "never");
    let began = Instant::now();

    bench.app.close();

    assert!(
        began.elapsed() < cp_core::closing::PATIENCE + Duration::from_secs(1),
        "{:?}",
        began.elapsed()
    );
    other.raw().execute_batch("ROLLBACK;").expect("let go");
    drop(other);
    assert_eq!(pinned(&bench, id), Some(false));
    assert_eq!(label(&bench, id), None);
}
