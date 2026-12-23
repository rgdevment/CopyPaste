use super::tests::cleared;
use super::*;
use cp_core::emptying::Span;

#[test]
fn an_empty_history_is_all_zeros() {
    let store = Store::in_memory().expect("store");
    assert_eq!(store.glance(0).expect("glance"), Glance::default());
}

#[test]
fn today_counts_what_was_copied_or_copied_again_since_midnight() {
    let store = Store::in_memory().expect("store");
    let old = store.insert_text("uuid-1", "yesterday", 100).expect("old");
    store
        .insert_text("uuid-2", "this morning", 1_000)
        .expect("new");
    store
        .insert_text("uuid-3", "this afternoon", 1_100)
        .expect("later");
    let gone = store
        .insert_text("uuid-4", "deleted", 1_200)
        .expect("deleted");
    store.mark_deleted(gone, 1_300).expect("marked");
    assert_eq!(store.glance(1_000).expect("glance").today, 2);
    store.reactivate(old, 1_400).expect("again");
    let seen = store.glance(1_000).expect("glance");
    assert_eq!((seen.items, seen.today), (3, 3));
}

#[test]
fn pinned_leaves_out_what_was_deleted() {
    let store = Store::in_memory().expect("store");
    let kept = store.insert_text("uuid-1", "kept", 1).expect("kept");
    let gone = store.insert_text("uuid-2", "gone", 2).expect("gone");
    store.set_pinned(kept, true, 3).expect("pinned");
    store.set_pinned(gone, true, 3).expect("pinned");
    store.mark_deleted(gone, 4).expect("deleted");
    assert_eq!(store.glance(0).expect("glance").pinned, 1);
}

#[test]
fn an_empty_history_has_nothing_loose_and_nothing_pinned() {
    let store = Store::in_memory().expect("store");
    assert_eq!(store.loose_and_pinned().expect("counts"), (0, 0));
}

#[test]
fn loose_and_pinned_count_each_side_apart() {
    let store = Store::in_memory().expect("store");
    store.insert_text("uuid-1", "one", 1).expect("one");
    store.insert_text("uuid-2", "two", 2).expect("two");
    let kept = store.insert_text("uuid-3", "three", 3).expect("three");
    store.set_pinned(kept, true, 4).expect("pinned");
    assert_eq!(store.loose_and_pinned().expect("counts"), (2, 1));
}

#[test]
fn loose_and_pinned_with_only_pinned_items_has_no_loose() {
    let store = Store::in_memory().expect("store");
    let kept = store.insert_text("uuid-1", "kept", 1).expect("kept");
    store.set_pinned(kept, true, 2).expect("pinned");
    assert_eq!(store.loose_and_pinned().expect("counts"), (0, 1));
}

#[test]
fn loose_and_pinned_leave_out_what_was_deleted() {
    let store = Store::in_memory().expect("store");
    store.insert_text("uuid-1", "stays", 1).expect("stays");
    let loose = store.insert_text("uuid-2", "loose", 2).expect("loose");
    let pinned = store.insert_text("uuid-3", "pinned", 3).expect("pinned");
    store.set_pinned(pinned, true, 4).expect("pinned");
    store.mark_deleted(loose, 5).expect("deleted");
    assert_eq!(store.loose_and_pinned().expect("counts"), (1, 1));
    store.mark_deleted(pinned, 6).expect("deleted");
    assert_eq!(store.loose_and_pinned().expect("counts"), (1, 0));
}

#[test]
fn after_emptying_what_was_loose_is_gone_and_the_pinned_stay() {
    let store = Store::in_memory().expect("store");
    store.insert_text("uuid-1", "one", 1).expect("one");
    store.insert_text("uuid-2", "two", 2).expect("two");
    let kept = store.insert_text("uuid-3", "three", 3).expect("three");
    store.set_pinned(kept, true, 4).expect("pinned");
    let (loose, _) = store.loose_and_pinned().expect("counts");
    let erased = cleared(&store, Span::All, 5).expect("emptied");
    assert_eq!(erased as i64, loose);
    assert_eq!(store.loose_and_pinned().expect("counts"), (0, 1));
}

#[test]
fn loose_count_since_counts_unpinned_live_items_from_the_cutoff_on() {
    let store = Store::in_memory().expect("store");
    store.insert_text("uuid-1", "one", 100).expect("one");
    store.insert_text("uuid-2", "two", 200).expect("two");
    let pinned = store.insert_text("uuid-3", "three", 300).expect("three");
    let gone = store.insert_text("uuid-4", "four", 400).expect("four");
    store.set_pinned(pinned, true, 500).expect("pinned");
    store.mark_deleted(gone, 500).expect("deleted");
    assert_eq!(store.loose_count_since(0).expect("count"), 2);
    assert_eq!(store.loose_count_since(200).expect("count"), 1);
    assert_eq!(store.loose_count_since(201).expect("count"), 0);
}

#[test]
fn loose_count_since_sees_a_recent_paste_of_an_old_item() {
    let store = Store::in_memory().expect("store");
    let old = store.insert_text("uuid-1", "old", 100).expect("old");
    assert_eq!(store.loose_count_since(1_000).expect("count"), 0);
    store.record_paste(old, 1_500).expect("used");
    assert_eq!(store.loose_count_since(1_000).expect("count"), 1);
}

#[test]
fn pinned_of_says_what_the_history_holds_and_nothing_for_what_is_gone() {
    let store = Store::in_memory().expect("store");
    let kept = store.insert_text("uuid-1", "kept", 1).expect("kept");
    let loose = store.insert_text("uuid-2", "loose", 2).expect("loose");
    let gone = store.insert_text("uuid-3", "gone", 3).expect("gone");
    store.set_pinned(kept, true, 4).expect("pinned");
    store.set_pinned(gone, true, 4).expect("pinned");
    store.mark_deleted(gone, 5).expect("deleted");
    assert_eq!(store.pinned_of(kept).expect("a read"), Some(true));
    assert_eq!(store.pinned_of(loose).expect("a read"), Some(false));
    assert_eq!(store.pinned_of(gone).expect("a read"), None);
    assert_eq!(store.pinned_of(9_999).expect("a read"), None);
}
