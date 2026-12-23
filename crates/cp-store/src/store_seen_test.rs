use super::*;
use crate::store::{Broken, Cursor, Filter, Order, PRIVATE};
use cp_core::item::{Format, Item, Payload};
use cp_core::kind::Kind;

fn store() -> Store {
    Store::in_memory().expect("a store")
}

fn filled(count: i64) -> (Store, Vec<i64>) {
    let store = store();
    let ids = (1..=count)
        .map(|at| {
            store
                .insert_text(&format!("u{at}"), &format!("clip {at}"), at)
                .expect("a clip")
        })
        .collect();
    (store, ids)
}

fn with_formats(store: &Store, name: &str) -> i64 {
    store
        .insert_item(name, &Item::plain(name), name, 1)
        .expect("a clip")
}

fn seen(store: &Store, id: i64) -> Seen {
    store.seen_of(id).expect("read").expect("there")
}

fn alive(store: &Store, id: i64) -> bool {
    store.seen_of(id).expect("read").is_some()
}

fn ids(seen: &[Seen]) -> Vec<i64> {
    let mut ids: Vec<i64> = seen.iter().map(|one| one.id).collect();
    ids.sort_unstable();
    ids
}

fn private(store: &Store, name: &str, at: i64) -> i64 {
    store
        .insert_private(name, &Item::plain(name), name, at, None)
        .expect("a private copy")
}

fn refused(store: &Store, event: &str) {
    store
        .raw()
        .execute_batch(&format!(
            "CREATE TRIGGER refused BEFORE {event} BEGIN SELECT RAISE(ABORT, 'refused'); END;"
        ))
        .expect("a trigger that refuses");
}

fn formats_of(store: &Store, id: i64) -> i64 {
    store
        .raw()
        .query_row(
            "SELECT COUNT(*) FROM item_formats WHERE item_id = ?1",
            [id],
            |row| row.get(0),
        )
        .expect("a count")
}

fn replaced(store: &Store, id: i64) -> i64 {
    for sql in [
        "DELETE FROM item_formats WHERE item_id = ?1",
        "DELETE FROM items WHERE id = ?1",
    ] {
        store.raw().execute(sql, [id]).expect("gone for good");
    }
    let new = store
        .insert_text("newcomer", "newcomer", 500)
        .expect("a clip");
    assert_eq!(new, id, "the id is used again");
    new
}

#[test]
fn a_card_is_seen_with_when_it_was_made_and_last_copied() {
    let (store, ids) = filled(1);
    store.reactivate(ids[0], 40).expect("copied again");

    assert_eq!(
        seen(&store, ids[0]),
        Seen {
            id: ids[0],
            created_at: 1,
            modified_at: 40,
        }
    );
}

#[test]
fn what_is_deleted_or_was_never_there_is_not_seen() {
    let (store, ids) = filled(1);
    store.mark_deleted(ids[0], 9).expect("deleted");

    assert_eq!(store.seen_of(ids[0]).expect("read"), None);
    assert_eq!(store.seen_of(99).expect("read"), None);
}

#[test]
fn what_is_loose_leaves_out_the_pinned_and_the_deleted() {
    let (store, all) = filled(3);
    store.set_pinned(all[0], true, 5).expect("pinned");
    store.mark_deleted(all[1], 6).expect("deleted");

    assert_eq!(ids(&store.loose_in(Span::All).expect("loose")), [all[2]]);
}

#[test]
fn what_is_loose_can_be_narrowed_to_a_time_or_a_kind() {
    let (store, all) = filled(2);
    let link = store
        .insert_text("link", "https://example.test/page", 100)
        .expect("a link");

    let since = store.loose_in(Span::Since(50)).expect("loose");
    let links = store.loose_in(Span::Kind(Kind::Link)).expect("loose");
    let texts = store.loose_in(Span::Kind(Kind::Text)).expect("loose");

    assert_eq!(ids(&since), [link]);
    assert_eq!(ids(&links), [link]);
    assert_eq!(ids(&texts), all);
}

#[test]
fn work_on_the_same_card_is_done_and_kept() {
    let (store, ids) = filled(1);

    let done = store
        .on_the_same(seen(&store, ids[0]), |store| {
            store.set_pinned(ids[0], true, 5)?;
            store.add_tag(ids[0], "work", 5)
        })
        .expect("written");

    assert_eq!(done, Some(true));
    assert_eq!(store.pinned_of(ids[0]).expect("read"), Some(true));
    assert_eq!(store.tags_of(ids[0]).expect("tags"), ["work"]);
}

#[test]
fn a_card_copied_again_is_still_the_same_one_to_work_on() {
    let (store, ids) = filled(1);
    let old = seen(&store, ids[0]);
    store.reactivate(ids[0], 40).expect("copied again");

    let done = store
        .on_the_same(old, |store| store.record_paste(ids[0], 41))
        .expect("written");

    assert_eq!(done, Some(()));
}

#[test]
fn work_is_not_done_on_a_card_that_took_the_id_or_is_gone() {
    let (store, ids) = filled(1);
    let old = seen(&store, ids[0]);
    replaced(&store, ids[0]);
    let mut ran = false;

    let done = store
        .on_the_same(old, |_| {
            ran = true;
            Ok(())
        })
        .expect("answered");

    assert_eq!(done, None);
    assert!(!ran);
    store.mark_deleted(ids[0], 9).expect("deleted");
    assert_eq!(store.on_the_same(old, |_| Ok(())).expect("answered"), None);
}

#[test]
fn work_that_fails_half_way_is_undone() {
    let (store, ids) = filled(1);

    let done = store.on_the_same(seen(&store, ids[0]), |store| {
        store.set_pinned(ids[0], true, 5)?;
        Err::<(), _>(crate::Error::NoSuchItem { id: ids[0] })
    });

    assert!(done.is_err());
    assert_eq!(store.pinned_of(ids[0]).expect("read"), Some(false));
}

#[test]
fn a_delete_that_fails_half_way_leaves_the_clip_whole() {
    let store = store();
    let ids = [with_formats(&store, "kept")];
    store.add_tag(ids[0], "work", 5).expect("a tag");
    let before = store.item(ids[0]).expect("read");
    let formats = formats_of(&store, ids[0]);
    assert!(formats > 0);
    refused(&store, "DELETE ON item_meta");

    assert!(store.mark_deleted(ids[0], 9).is_err());

    assert!(alive(&store, ids[0]));
    assert_eq!(formats_of(&store, ids[0]), formats);
    assert_eq!(store.item(ids[0]).expect("read"), before);
    assert_eq!(store.tags_of(ids[0]).expect("tags"), ["work"]);
}

#[test]
fn a_private_copy_that_cannot_be_deleted_is_left_whole() {
    let store = store();
    let id = private(&store, "secret", 1);
    let formats = formats_of(&store, id);
    assert!(formats > 0);
    refused(&store, "DELETE ON items");

    assert!(store.mark_deleted(id, 9).is_err());

    assert_eq!(formats_of(&store, id), formats);
    assert!(store.meta(id, PRIVATE).expect("read").is_some());
}

#[test]
fn what_is_deleted_as_seen_goes_and_its_neighbour_stays() {
    let (store, ids) = filled(2);

    assert!(store.delete_seen(seen(&store, ids[0]), 9).expect("deleted"));

    assert!(!alive(&store, ids[0]));
    assert!(alive(&store, ids[1]));
}

#[test]
fn what_was_copied_again_since_it_was_seen_is_not_deleted() {
    let (store, ids) = filled(1);
    let old = seen(&store, ids[0]);
    store.reactivate(ids[0], 40).expect("copied again");

    assert!(!store.delete_seen(old, 41).expect("answered"));

    assert!(alive(&store, ids[0]));
}

#[test]
fn a_card_that_took_the_id_is_not_deleted() {
    let (store, ids) = filled(1);
    let old = seen(&store, ids[0]);
    replaced(&store, ids[0]);

    assert!(!store.delete_seen(old, 9).expect("answered"));
    assert_eq!(store.clear_seen(&[old], 9).expect("answered"), 0);

    assert!(alive(&store, ids[0]));
}

#[test]
fn deleting_as_seen_that_fails_half_way_leaves_the_clip_whole() {
    let store = store();
    let ids = [with_formats(&store, "kept")];
    store.add_tag(ids[0], "work", 5).expect("a tag");
    let formats = formats_of(&store, ids[0]);
    assert!(formats > 0);
    refused(&store, "DELETE ON item_meta");

    assert!(store.delete_seen(seen(&store, ids[0]), 9).is_err());

    assert!(alive(&store, ids[0]));
    assert_eq!(formats_of(&store, ids[0]), formats);
}

#[test]
fn clearing_nothing_seen_clears_nothing() {
    let (store, ids) = filled(1);

    assert_eq!(store.clear_seen(&[], 9).expect("answered"), 0);

    assert!(alive(&store, ids[0]));
}

#[test]
fn clearing_takes_only_what_is_still_loose_and_as_it_was_seen() {
    let (store, ids) = filled(4);
    let doomed = store.loose_in(Span::All).expect("loose");
    store.set_pinned(ids[0], true, 20).expect("pinned");
    store.reactivate(ids[1], 21).expect("copied again");
    let late = store.insert_text("late", "late", 22).expect("a clip");

    assert_eq!(store.clear_seen(&doomed, 30).expect("cleared"), 2);

    assert_eq!(
        [ids[0], ids[1], ids[2], ids[3], late].map(|id| alive(&store, id)),
        [true, true, false, false, true]
    );
}

#[test]
fn forgetting_takes_only_what_is_still_private_and_as_it_was_seen() {
    let store = Store::in_memory().expect("schema");
    let kept = |name: &str| {
        store
            .insert_private(name, &Item::plain(name), name, 1, None)
            .expect("a private copy")
    };
    let [secret, opened, again] = ["secret", "opened", "again"].map(kept);
    let was = [secret, opened, again].map(|id| seen(&store, id));
    store.set_pinned(opened, true, 5).expect("pinned");
    store.set_pinned(opened, false, 6).expect("unpinned");
    store.reactivate(again, 7).expect("copied again");

    assert_eq!(store.forget_seen(&was, 9).expect("forgotten"), 1);

    assert_eq!(store.seen_of(secret).expect("read"), None);
    assert!(store.seen_of(opened).expect("read").is_some());
    assert!(store.seen_of(again).expect("read").is_some());
}

#[test]
fn clearing_purges_a_private_copy_for_good() {
    let store = store();
    let id = private(&store, "secret", 1);

    assert_eq!(
        store.clear_seen(&[seen(&store, id)], 9).expect("cleared"),
        1
    );

    let left: i64 = store
        .raw()
        .query_row("SELECT COUNT(*) FROM items", [], |row| row.get(0))
        .expect("a count");
    assert_eq!(left, 0);
}

#[test]
fn a_clearing_that_fails_half_way_takes_nothing() {
    let store = store();
    let all = ["a", "b", "c"].map(|name| with_formats(&store, name));
    let doomed = store.loose_in(Span::All).expect("loose");
    store
        .raw()
        .execute_batch(&format!(
            "CREATE TRIGGER refused BEFORE UPDATE OF deleted_at ON items WHEN old.id = {} \
             BEGIN SELECT RAISE(ABORT, 'refused'); END;",
            all[2]
        ))
        .expect("a trigger that refuses");

    assert!(store.clear_seen(&doomed, 9).is_err());

    assert_eq!(
        ids(&store.loose_in(Span::All).expect("loose")),
        all.to_vec()
    );
    assert!(all.iter().all(|id| formats_of(&store, *id) > 0));
}

fn with_a_blob_nobody_can_remove(delete: impl FnOnce(&Store, i64)) {
    let dir = tempfile::tempdir().expect("a scratch folder");
    let store = Store::open(&dir.path().join("history.db")).expect("a store");
    let item = Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: "public.png".into(),
            payload: Payload::Blob(vec![7; 200_000]),
        }],
    };
    let id = store
        .insert_item("uuid-1", &item, "a picture", 1)
        .expect("stored");
    let digest = store
        .blobs_of(id)
        .expect("blobs")
        .pop()
        .expect("there is one");
    let blobs = store.blobs().expect("a blob store");
    let blob = blobs.where_it_is(&digest).expect("a real digest");
    std::fs::File::options()
        .write(true)
        .open(&blob)
        .expect("opened")
        .set_modified(std::time::UNIX_EPOCH)
        .expect("aged");
    let writable = std::fs::metadata(&blob).expect("there").permissions();
    let mut locked = writable.clone();
    locked.set_readonly(true);
    std::fs::set_permissions(&blob, locked).expect("locked");

    delete(&store, id);
    let still_refuses = blobs.remove_if_settled(&digest).is_err();
    std::fs::set_permissions(&blob, writable).expect("unlocked");

    assert!(still_refuses, "the obstacle is one the removal trips on");
    assert!(!alive(&store, id));
    assert!(blob.exists());
    drop(store);
}

#[test]
fn a_blob_that_cannot_be_removed_does_not_turn_a_delete_into_a_failure() {
    with_a_blob_nobody_can_remove(|store, id| {
        store.mark_deleted(id, 9).expect("the delete stands");
    });
}

#[test]
fn a_blob_that_cannot_be_removed_does_not_turn_a_delete_as_seen_into_a_failure() {
    with_a_blob_nobody_can_remove(|store, id| {
        assert!(store.delete_seen(seen(store, id), 9).expect("it stands"));
    });
}

#[test]
fn a_blob_that_cannot_be_removed_does_not_turn_a_clearing_into_a_failure() {
    with_a_blob_nobody_can_remove(|store, id| {
        assert_eq!(
            store.clear_seen(&[seen(store, id)], 9).expect("it stands"),
            1
        );
    });
}

fn without(ids: &[i64]) -> Filter {
    Filter {
        without: ids.to_vec(),
        broken: Broken::Shown,
        ..Filter::default()
    }
}

fn every_listed(store: &Store, filter: &Filter) -> Vec<i64> {
    let mut all = Vec::new();
    let mut after: Option<Cursor> = None;
    loop {
        let page = store.list(filter, 1, after).expect("a page");
        all.extend(page.rows.iter().map(|row| row.id));
        match page.next {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    all.sort_unstable();
    all
}

#[test]
fn what_a_filter_leaves_out_is_not_listed_in_any_order_or_page() {
    let (store, ids) = filled(4);
    let kept = [ids[0], ids[2]];
    for order in Order::ALL {
        for query in [None, Some("clip")] {
            let filter = Filter {
                order,
                query: query.map(str::to_owned),
                ..without(&[ids[1], ids[3]])
            };

            assert_eq!(every_listed(&store, &filter), kept, "{order:?} {query:?}");
        }
    }
}

#[test]
fn what_a_filter_leaves_out_is_not_counted_either() {
    let (store, ids) = filled(3);
    for id in &ids {
        store.add_tag(*id, "work", 9).expect("a tag");
    }
    let filter = without(&ids[..2]);

    assert_eq!(store.count_matching(&filter).expect("a count"), 1);
    let facets = store.facets(&filter).expect("facets");
    assert_eq!(facets.iter().map(|one| one.count).sum::<i64>(), 1);
    let tags = store.tag_counts(&filter).expect("tags");
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0].count, 1);
}

#[test]
fn leaving_out_an_id_that_is_not_there_changes_nothing() {
    let (store, ids) = filled(2);

    assert_eq!(every_listed(&store, &without(&[999])), ids);
    assert_eq!(every_listed(&store, &without(&[])), ids);
}

#[test]
fn twenty_thousand_loose_clips_are_named_and_cleared() {
    const MANY: i64 = 20_000;
    let dir = tempfile::tempdir().expect("a scratch folder");
    let store = Store::open(&dir.path().join("history.db")).expect("a store");
    store
        .all_or_nothing(|| {
            for at in 1..=MANY {
                store.insert_text(&format!("u{at}"), &format!("clip {at}"), at)?;
            }
            Ok(())
        })
        .expect("seeded");

    let began = std::time::Instant::now();
    let doomed = store.loose_in(Span::All).expect("loose");
    eprintln!("loose_in of {MANY}: {:?}", began.elapsed());
    let began = std::time::Instant::now();
    let gone = store.clear_seen(&doomed, MANY + 1).expect("cleared");
    eprintln!("clear_seen of {MANY}: {:?}", began.elapsed());

    assert_eq!(doomed.len(), 20_000);
    assert_eq!(gone, 20_000);
    assert!(store.loose_in(Span::All).expect("loose").is_empty());
    drop(store);
}
