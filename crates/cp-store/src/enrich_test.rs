use super::*;
use cp_core::item::{Format, Item, Payload, SYNTHETIC_TEXT};

fn of_kind(kind: Kind, text: &str) -> Item {
    Item {
        kind: Some(kind),
        formats: vec![Format {
            id: SYNTHETIC_TEXT.into(),
            payload: Payload::Inline(text.as_bytes().to_vec()),
        }],
    }
}

fn kept(store: &Store, kind: Kind, text: &str, at: i64) -> i64 {
    store
        .insert_item(&format!("uuid-{at}"), &of_kind(kind, text), text, at)
        .expect("stored")
}

fn group_of(store: &Store, id: i64) -> String {
    store
        .raw()
        .query_row("SELECT group_key FROM items WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .expect("read")
}

#[test]
fn what_has_no_group_yet_is_what_comes_back_to_be_grouped() {
    let store = Store::in_memory().expect("schema");
    let link = kept(&store, Kind::Link, "https://example.com/one", 1);
    let file = kept(&store, Kind::File, "C:/one.txt", 2);
    let folder = kept(&store, Kind::Folder, "C:/somewhere", 3);

    let waiting = store.ungrouped(10).expect("asked");

    let ids: Vec<i64> = waiting.iter().map(|(id, _, _)| *id).collect();
    assert_eq!(ids, vec![folder, file, link], "newest first");
    assert_eq!(
        waiting.first().map(|(_, kind, _)| *kind),
        Some(Some(Kind::Folder)),
        "the kind comes back so the caller knows how to group it"
    );
    assert_eq!(
        waiting.first().map(|(_, _, preview)| preview.as_str()),
        Some("C:/somewhere"),
        "and the text it has to be grouped by"
    );
}

#[test]
fn once_it_has_a_group_it_stops_coming_back() {
    let store = Store::in_memory().expect("schema");
    let link = kept(&store, Kind::Link, "https://example.com/one", 1);
    let other = kept(&store, Kind::Link, "https://example.com/two", 2);
    assert_eq!(store.ungrouped(10).expect("asked").len(), 2);

    store.set_group(link, "example.com").expect("grouped");

    assert_eq!(
        group_of(&store, link),
        "example.com",
        "the group the caller decided is the one that got written"
    );
    let ids: Vec<i64> = store
        .ungrouped(10)
        .expect("asked")
        .iter()
        .map(|(id, _, _)| *id)
        .collect();
    assert_eq!(ids, vec![other], "only the one still without a group");
    assert_eq!(group_of(&store, other), "", "and nobody else was touched");
}

#[test]
fn a_group_can_be_changed_and_can_be_taken_away() {
    let store = Store::in_memory().expect("schema");
    let link = kept(&store, Kind::Link, "https://example.com/one", 1);
    store.set_group(link, "example.com").expect("grouped");
    store.set_group(link, "elsewhere.org").expect("regrouped");
    assert_eq!(group_of(&store, link), "elsewhere.org");

    store.set_group(link, "").expect("ungrouped again");
    assert_eq!(group_of(&store, link), "");
    assert_eq!(
        store.ungrouped(10).expect("asked").len(),
        1,
        "emptying the group puts it back in the queue"
    );
}

#[test]
fn only_the_kinds_that_are_grouped_by_anything_come_back() {
    let store = Store::in_memory().expect("schema");
    kept(&store, Kind::Text, "just words", 1);
    kept(&store, Kind::Json, "{}", 2);
    kept(&store, Kind::Image, "", 3);
    let link = kept(&store, Kind::Link, "https://example.com/one", 4);

    let ids: Vec<i64> = store
        .ungrouped(10)
        .expect("asked")
        .iter()
        .map(|(id, _, _)| *id)
        .collect();
    assert_eq!(ids, vec![link], "text, json and images group by nothing");
}

#[test]
fn what_was_deleted_is_not_waiting_to_be_grouped() {
    let store = Store::in_memory().expect("schema");
    let link = kept(&store, Kind::Link, "https://example.com/one", 1);
    store.mark_deleted(link, 2).expect("deleted");
    assert!(store.ungrouped(10).expect("asked").is_empty());
}

#[test]
fn the_limit_is_honoured_and_asking_for_none_brings_none() {
    let store = Store::in_memory().expect("schema");
    for at in 1..=5 {
        kept(&store, Kind::Link, &format!("https://example.com/{at}"), at);
    }
    assert_eq!(store.ungrouped(2).expect("asked").len(), 2);
    assert_eq!(store.ungrouped(0).expect("asked").len(), 0);
    assert_eq!(store.ungrouped(99).expect("asked").len(), 5);
}

#[test]
fn setting_the_group_of_something_that_is_not_there_is_not_an_error() {
    let store = Store::in_memory().expect("schema");
    store
        .set_group(4_242, "nowhere")
        .expect("no row, no change");
    assert!(store.ungrouped(10).expect("asked").is_empty());
}

#[test]
fn the_thumbnail_of_one_item_is_read_once_it_is_written() {
    let store = Store::in_memory().expect("schema");
    let id = kept(&store, Kind::Image, "", 1);
    let other = kept(&store, Kind::Image, "", 2);
    assert_eq!(store.thumb_path(id).expect("read"), None);
    store.set_thumb(id, Some("/thumbs/1.png"), 3).expect("set");
    assert_eq!(
        store.thumb_path(id).expect("read").as_deref(),
        Some("/thumbs/1.png")
    );
    assert_eq!(store.thumb_path(other).expect("read"), None);
    assert_eq!(store.thumb_path(9_999).expect("read"), None);
}

fn files_of(store: &Store, id: i64) -> Option<i64> {
    store
        .list(&crate::Filter::default(), 100, None)
        .expect("listed")
        .rows
        .into_iter()
        .find(|row| row.id == id)
        .expect("listed row")
        .files
}

#[test]
fn a_clip_never_counted_lists_no_files_and_a_counted_one_lists_its_count() {
    let store = Store::in_memory().expect("schema");
    let plain = kept(&store, Kind::Text, "plain", 1);
    let many = kept(&store, Kind::File, "several", 2);
    assert_eq!(files_of(&store, many), None);
    store.set_files(many, 3).expect("counted");
    assert_eq!(files_of(&store, many), Some(3));
    assert_eq!(files_of(&store, plain), None);
}

#[test]
fn counting_files_again_replaces_the_count_and_a_missing_clip_is_not_an_error() {
    let store = Store::in_memory().expect("schema");
    let id = kept(&store, Kind::File, "several", 1);
    store.set_files(id, 3).expect("counted");
    store.set_files(id, 3).expect("counted again");
    store.set_files(id, 5).expect("recounted");
    assert_eq!(files_of(&store, id), Some(5));
    store.set_files(9_999, 2).expect("nothing there");
}

fn with_thumb(store: &Store, kind: Kind, at: i64) -> i64 {
    let id = kept(store, kind, "a picture", at);
    store.set_thumb(id, Some("a.png"), at).expect("thumb");
    id
}

fn rethumbs(store: &Store) -> Vec<i64> {
    let mut ids = store.take_pending(RETHUMB, i64::MAX, 100).expect("queue");
    ids.sort_unstable();
    ids
}

#[test]
fn only_live_non_audio_thumbnails_of_another_size_are_queued_again() {
    let store = Store::in_memory().expect("schema");
    let old = with_thumb(&store, Kind::Image, 1);
    let stamped_other = with_thumb(&store, Kind::Image, 2);
    store
        .set_meta(stamped_other, THUMB_SIDE, "160")
        .expect("meta");
    let stamped_same = with_thumb(&store, Kind::Image, 3);
    store
        .set_meta(stamped_same, THUMB_SIDE, "768")
        .expect("meta");
    let _no_thumb = kept(&store, Kind::Image, "bare", 4);
    let audio = with_thumb(&store, Kind::Audio, 5);
    let gone = with_thumb(&store, Kind::Image, 6);
    store
        .raw()
        .execute("UPDATE items SET deleted_at = 9 WHERE id = ?1", [gone])
        .expect("deleted");
    assert_eq!(store.queue_rethumbs(768, 256).expect("queued"), 2);
    let queued = rethumbs(&store);
    assert_eq!(queued, vec![old, stamped_other]);
    assert!(!queued.contains(&audio));
}

#[test]
fn a_thumbnail_without_a_stamp_counts_as_the_size_it_was_made_at() {
    let store = Store::in_memory().expect("schema");
    let id = with_thumb(&store, Kind::Image, 1);
    assert_eq!(store.queue_rethumbs(256, 256).expect("queued"), 0);
    assert_eq!(store.queue_rethumbs(160, 256).expect("queued"), 1);
    assert_eq!(rethumbs(&store), vec![id]);
}

#[test]
fn asking_twice_queues_nothing_twice() {
    let store = Store::in_memory().expect("schema");
    with_thumb(&store, Kind::Image, 1);
    assert_eq!(store.queue_rethumbs(768, 256).expect("queued"), 1);
    assert_eq!(store.queue_rethumbs(768, 256).expect("queued"), 0);
    assert_eq!(rethumbs(&store).len(), 1);
}

#[test]
fn when_every_stamp_matches_nothing_is_queued() {
    let store = Store::in_memory().expect("schema");
    let id = with_thumb(&store, Kind::Image, 1);
    store.set_meta(id, THUMB_SIDE, "256").expect("meta");
    assert_eq!(store.queue_rethumbs(256, 160).expect("queued"), 0);
    assert!(rethumbs(&store).is_empty());
}

fn fail_until_given_up(store: &Store, id: i64, job: &str) {
    for _ in 1..Store::MAX_ATTEMPTS {
        assert!(store.work_failed(id, job, "broken", 0).expect("failed"));
    }
    assert!(!store.work_failed(id, job, "broken", 0).expect("failed"));
}

fn attempts_of(store: &Store, id: i64, job: &str) -> Option<i64> {
    store
        .raw()
        .query_row(
            "SELECT attempts FROM pending_work WHERE item_id = ?1 AND job = ?2",
            params![id, job],
            |row| row.get(0),
        )
        .optional()
        .expect("read")
}

#[test]
fn a_job_given_up_for_good_is_not_taken_again_and_asking_for_it_again_does_not_bring_it_back() {
    let store = Store::in_memory().expect("schema");
    let id = kept(&store, Kind::Image, "broken", 1);
    store.enqueue(id, "thumb").expect("queued");
    fail_until_given_up(&store, id, "thumb");

    store.enqueue(id, "thumb").expect("asked again");

    assert!(
        store
            .take_pending("thumb", i64::MAX, 10)
            .expect("queue")
            .is_empty(),
        "the give-up mark keeps it out of the queue"
    );
    assert_eq!(
        attempts_of(&store, id, "thumb"),
        Some(Store::MAX_ATTEMPTS),
        "the mark stays where it was"
    );
    assert!(
        !store.work_failed(id, "thumb", "broken", 0).expect("failed"),
        "and it is still given up on"
    );
}

#[test]
fn a_job_that_has_not_run_out_of_attempts_is_taken_again() {
    let store = Store::in_memory().expect("schema");
    let id = kept(&store, Kind::Image, "flaky", 1);
    store.enqueue(id, "thumb").expect("queued");
    for _ in 1..Store::MAX_ATTEMPTS {
        store.work_failed(id, "thumb", "flaky", 0).expect("failed");
    }

    assert_eq!(
        store.take_pending("thumb", i64::MAX, 10).expect("queue"),
        vec![id]
    );
}

#[test]
fn a_rethumb_given_up_at_one_size_is_queued_again_when_the_size_changes() {
    let store = Store::in_memory().expect("schema");
    let id = with_thumb(&store, Kind::Image, 1);
    assert_eq!(store.queue_rethumbs(768, 256).expect("queued"), 1);
    fail_until_given_up(&store, id, RETHUMB);
    store.set_meta(id, THUMB_SIDE, "768").expect("stamped");

    assert_eq!(store.queue_rethumbs(768, 256).expect("same size"), 0);
    assert!(rethumbs(&store).is_empty(), "given up at this size");

    assert_eq!(store.queue_rethumbs(160, 256).expect("new size"), 1);
    assert_eq!(rethumbs(&store), vec![id]);
    assert_eq!(attempts_of(&store, id, RETHUMB), Some(0));
}

#[test]
fn a_rethumb_still_mid_attempts_is_left_as_it_is_for_the_same_size() {
    let store = Store::in_memory().expect("schema");
    let id = with_thumb(&store, Kind::Image, 1);
    assert_eq!(store.queue_rethumbs(768, 256).expect("queued"), 1);
    store.work_failed(id, RETHUMB, "once", 0).expect("failed");
    assert_eq!(attempts_of(&store, id, RETHUMB), Some(1));

    assert_eq!(store.queue_rethumbs(768, 256).expect("again"), 0);

    assert_eq!(attempts_of(&store, id, RETHUMB), Some(1));
}

#[test]
fn a_thumbnail_lands_with_its_size_and_its_job_or_not_at_all() {
    let store = Store::in_memory().expect("schema");
    let id = with_thumb(&store, Kind::Image, 1);
    store.set_thumb(id, None, 1).expect("none yet");
    store.enqueue(id, "thumb").expect("queued");
    let (content, _) = store.content_stamp(id).expect("read").expect("there");
    let land = |content| {
        store
            .land_thumb(id, content, ("1.png", 768), "thumb", 2)
            .expect("asked")
    };

    assert!(!land(content + 1), "the copy holds something else");
    assert_eq!(store.thumb_path(id).expect("read"), None);
    assert_eq!(store.meta(id, THUMB_SIDE).expect("read"), None);
    assert_eq!(store.take_pending("thumb", 3, 9).expect("queue"), [id]);

    assert!(land(content));
    assert_eq!(
        store.thumb_path(id).expect("read").as_deref(),
        Some("1.png")
    );
    assert_eq!(
        store.meta(id, THUMB_SIDE).expect("read").as_deref(),
        Some("768")
    );
    assert!(store.take_pending("thumb", 3, 9).expect("queue").is_empty());
}
