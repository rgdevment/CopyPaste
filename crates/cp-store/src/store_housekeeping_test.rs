use super::*;
use cp_core::item::Format;

fn image(byte: u8, size: usize) -> Item {
    Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: "public.png".into(),
            payload: Payload::stored(vec![byte; size]),
        }],
    }
}

fn fill(store: &Store, count: i64) -> Vec<i64> {
    (1..=count)
        .map(|at| {
            store
                .insert_text(&format!("uuid-{at}"), &format!("note {at}"), at)
                .expect("insert")
        })
        .collect()
}

fn settle_blobs(dir: &std::path::Path) {
    for path in crate::blobs::files_under(&dir.join("blobs")) {
        std::fs::File::options()
            .write(true)
            .open(&path)
            .expect("opened")
            .set_modified(std::time::UNIX_EPOCH)
            .expect("aged");
    }
}

fn alive(store: &Store) -> Vec<i64> {
    store
        .list(&Filter::default(), 100, None)
        .expect("listed")
        .rows
        .iter()
        .map(|one| one.id)
        .collect()
}

#[test]
fn a_policy_with_nothing_set_sweeps_nothing() {
    let store = Store::in_memory().expect("schema");
    fill(&store, 5);
    let swept = store.sweep(&Policy::default(), 100).expect("swept");
    assert_eq!(
        swept,
        Swept {
            truncated: true,
            ..Swept::default()
        }
    );
    assert_eq!(store.count().expect("counted"), 5);
}

#[test]
fn age_takes_the_old_and_leaves_what_was_pinned() {
    let store = Store::in_memory().expect("schema");
    let ids = fill(&store, 5);
    store.set_pinned(ids[0], true, 0).expect("pinned");
    let policy = Policy {
        keep_for: Some(3),
        ..Default::default()
    };
    let swept = store.sweep(&policy, 6).expect("swept");
    assert_eq!(swept.expired, 1, "the one from before 3 that is not pinned");
    assert_eq!(alive(&store), vec![ids[4], ids[3], ids[2], ids[0]]);
}

#[test]
fn a_count_limit_evicts_the_oldest_unpinned_beyond_it() {
    let store = Store::in_memory().expect("schema");
    let ids = fill(&store, 6);
    store
        .set_pinned(ids[0], true, 0)
        .expect("pins the oldest one");
    let policy = Policy {
        keep_at_most: Some(4),
        ..Default::default()
    };
    let swept = store.sweep(&policy, 10).expect("swept");
    assert_eq!(swept.over_count, 2);
    assert_eq!(
        alive(&store),
        vec![ids[5], ids[4], ids[3], ids[0]],
        "the pinned one counts toward the limit but does not go"
    );
    assert_eq!(store.sweep(&policy, 11).expect("again").over_count, 0);
}

#[test]
fn a_count_limit_already_met_touches_nothing() {
    let store = Store::in_memory().expect("schema");
    fill(&store, 3);
    for keep in [3, 5] {
        let policy = Policy {
            keep_at_most: Some(keep),
            ..Default::default()
        };
        assert_eq!(store.sweep(&policy, 10).expect("swept").over_count, 0);
        assert_eq!(
            store.count().expect("counted"),
            3,
            "with {keep} as the limit"
        );
    }
}

#[test]
fn usage_counts_what_is_actually_kept_and_shared_bytes_once() {
    let (_dir, store) = on_disk();
    let empty = store.usage().expect("usage");
    assert_eq!((empty.items, empty.bytes), (0, 0));
    store.insert_text("uuid-t", "hello", 1).expect("insert");
    store
        .insert_item("uuid-a", &image(1, 200_000), "", 2)
        .expect("a");
    store
        .insert_item("uuid-b", &image(1, 200_000), "", 3)
        .expect("b");
    let announced = Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: "public.tiff".into(),
            payload: Payload::Announced {
                size: Some(4_000_000),
            },
        }],
    };
    store.insert_item("uuid-c", &announced, "", 4).expect("c");
    let usage = store.usage().expect("usage");
    assert_eq!(usage.items, 4);
    assert_eq!(
        usage.bytes, 200_000,
        "the text has no stored formats, the shared image counts once, the announced one counts nothing"
    );
}

#[test]
fn a_byte_quota_evicts_the_oldest_until_it_fits() {
    let (dir, store) = on_disk();
    for at in 1..=4 {
        store
            .insert_item(
                &format!("uuid-{at}"),
                &image(at as u8, 100_000),
                "",
                at as i64,
            )
            .expect("insert");
    }
    settle_blobs(dir.path());
    let policy = Policy {
        bytes_at_most: Some(200_000),
        ..Default::default()
    };
    let swept = store.sweep(&policy, 10).expect("swept");
    assert_eq!(
        swept.over_bytes, 2,
        "landing exactly on the quota still fits"
    );
    assert_eq!(store.usage().expect("usage").bytes, 200_000);
    assert_eq!(alive(&store).len(), 2);
    let files = crate::blobs::files_under(&dir.path().join("blobs")).len();
    assert_eq!(files, 2, "the evicted bytes are gone from disk");
}

#[test]
fn a_quota_never_evicts_what_is_pinned_even_if_it_stays_over() {
    let (_dir, store) = on_disk();
    let id = store
        .insert_item("uuid-1", &image(1, 200_000), "", 1)
        .expect("insert");
    store.set_pinned(id, true, 0).expect("pinned");
    let policy = Policy {
        bytes_at_most: Some(1_000),
        ..Default::default()
    };
    let swept = store.sweep(&policy, 10).expect("swept");
    assert_eq!(swept.over_bytes, 0);
    assert_eq!(store.count().expect("counted"), 1);
}

#[test]
fn a_shared_blob_is_freed_only_when_its_last_owner_goes() {
    let (_dir, store) = on_disk();
    store
        .insert_item("uuid-1", &image(7, 100_000), "", 1)
        .expect("a");
    store
        .insert_item("uuid-2", &image(7, 100_000), "", 2)
        .expect("b");
    let policy = Policy {
        bytes_at_most: Some(50_000),
        ..Default::default()
    };
    let swept = store.sweep(&policy, 10).expect("swept");
    assert_eq!(
        swept.over_bytes, 2,
        "deleting the first one frees nothing, so it moves on to the second"
    );
    assert_eq!(store.usage().expect("usage").bytes, 0);
}

#[test]
fn purging_on_its_own_leaves_nothing_in_the_log_either() {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("opened");
    let secret = "secret-file-path";
    let id = store.insert_text("uuid-r", secret, 1).expect("insert");
    store.mark_broken(id, 2).expect("broken");
    store.purge_broken_before(10).expect("purged");
    let wal = std::fs::read(dir.path().join("history.db-wal")).expect("can be read");
    assert!(
        !wal.windows(secret.len())
            .any(|window| window == secret.as_bytes()),
        "purging is a deletion too"
    );
}

#[test]
fn what_goes_by_age_alone_is_not_left_legible_in_the_file_nor_in_the_log() {
    use cp_core::keeping::{Lasts, Rule};
    let everything = Rule {
        app: None,
        kind: None,
        lasts: Lasts::Hours(1),
    };
    for policy in [
        general(Lasts::Hours(1), None),
        general(Lasts::Forever, None).ruled_by(vec![everything], None),
    ] {
        let dir = tempfile::tempdir().expect("a folder");
        let store = Store::open(&dir.path().join("history.db")).expect("opened");
        let secret = "a one time code";
        store.insert_text("uuid-r", secret, 1).expect("insert");
        assert!(store.checkpoint().expect("into the file"));
        assert_eq!(store.expire_past(&policy, KEEPING_NOW).expect("gone"), 1);
        for name in ["history.db", "history.db-wal"] {
            let file = std::fs::read(dir.path().join(name)).expect("can be read");
            assert!(
                !file
                    .windows(secret.len())
                    .any(|window| window == secret.as_bytes()),
                "{name}: {policy:?}"
            );
        }
    }
}

#[test]
fn broken_items_go_after_their_grace_and_take_their_bytes_along() {
    let (dir, store) = on_disk();
    let id = store
        .insert_item("uuid-broken", &image(3, 100_000), "", 1)
        .expect("insert");
    store.mark_broken(id, 5).expect("broken");
    settle_blobs(dir.path());
    let policy = Policy {
        broken_for: Some(10),
        ..Default::default()
    };
    assert_eq!(store.sweep(&policy, 14).expect("not yet").broken, 0);
    assert_eq!(store.sweep(&policy, 16).expect("already").broken, 1);
    let files = crate::blobs::files_under(&dir.path().join("blobs")).len();
    assert_eq!(
        files, 0,
        "purging a broken one cannot leave its image on disk"
    );
}

#[test]
fn deleting_an_item_whose_blob_was_just_written_leaves_the_file_to_the_sweep() {
    let (dir, store) = on_disk();
    let id = store
        .insert_item("uuid-fresh", &image(6, 100_000), "", 1)
        .expect("insert");
    store.mark_deleted(id, 2).expect("removed");
    assert_eq!(
        crate::blobs::files_under(&dir.path().join("blobs")).len(),
        1,
        "another connection might be about to reference the same content"
    );
    assert_eq!(
        store.sweep(&Policy::default(), 3).expect("swept").orphans,
        0,
        "still fresh"
    );
    settle_blobs(dir.path());
    assert_eq!(
        store.sweep(&Policy::default(), 4).expect("swept").orphans,
        1
    );
    assert!(crate::blobs::files_under(&dir.path().join("blobs")).is_empty());
}

fn blobs_in(dir: &std::path::Path) -> usize {
    crate::blobs::files_under(&dir.join("blobs")).len()
}

#[test]
fn a_file_too_young_to_go_with_its_item_goes_once_it_has_settled() {
    let (dir, store) = on_disk();
    let id = store
        .insert_item("uuid-young", &image(6, 100_000), "", 1)
        .expect("insert");
    store.mark_deleted(id, 2).expect("removed");
    assert_eq!(store.let_go_of_the_young().expect("asked"), 0);
    assert_eq!(blobs_in(dir.path()), 1, "still young, and still waiting");

    settle_blobs(dir.path());

    assert_eq!(store.let_go_of_the_young().expect("asked"), 1);
    assert_eq!(blobs_in(dir.path()), 0);
    assert_eq!(store.let_go_of_the_young().expect("asked"), 0);
}

#[test]
fn another_hand_on_the_same_history_lets_go_of_the_young_file() {
    let (dir, store) = on_disk();
    let id = store
        .insert_item("uuid-young", &image(6, 100_000), "", 1)
        .expect("insert");
    let other = Store::join(&dir.path().join("history.db")).expect("another hand");
    other.mark_deleted(id, 2).expect("removed");
    drop(other);
    settle_blobs(dir.path());

    assert_eq!(store.let_go_of_the_young().expect("asked"), 1);
    assert_eq!(blobs_in(dir.path()), 0);
}

#[test]
fn a_young_file_an_identical_copy_took_up_again_is_never_let_go() {
    let (dir, store) = on_disk();
    let first = store
        .insert_item("uuid-first", &image(6, 100_000), "", 1)
        .expect("insert");
    store.mark_deleted(first, 2).expect("removed");
    let again = store
        .insert_item("uuid-again", &image(6, 100_000), "", 3)
        .expect("insert");
    settle_blobs(dir.path());

    assert_eq!(store.let_go_of_the_young().expect("asked"), 0);
    assert_eq!(
        store.payload_of(again, "public.png").expect("read"),
        Some(vec![6; 100_000])
    );

    store.mark_deleted(again, 4).expect("removed too");
    assert_eq!(blobs_in(dir.path()), 0, "and it goes with its last owner");
}

#[test]
fn a_young_file_shared_by_two_items_stays_while_one_is_left() {
    let (dir, store) = on_disk();
    let one = store
        .insert_item("uuid-one", &image(6, 100_000), "", 1)
        .expect("insert");
    let two = store
        .insert_item("uuid-two", &image(6, 100_000), "", 2)
        .expect("insert");
    store.mark_deleted(one, 3).expect("removed");
    settle_blobs(dir.path());

    assert_eq!(store.let_go_of_the_young().expect("asked"), 0);
    assert_eq!(
        store.payload_of(two, "public.png").expect("read"),
        Some(vec![6; 100_000])
    );
}

#[test]
fn an_identical_copy_being_written_makes_the_young_file_wait_again() {
    let (dir, store) = on_disk();
    let id = store
        .insert_item("uuid-young", &image(6, 100_000), "", 1)
        .expect("insert");
    store.mark_deleted(id, 2).expect("removed");
    settle_blobs(dir.path());
    let blobs = crate::Blobs::at(&dir.path().join("blobs")).expect("blobs");
    let digest = blobs
        .put(&vec![6; 100_000])
        .expect("written, not yet owned");

    assert_eq!(store.let_go_of_the_young().expect("asked"), 0);
    assert!(blobs.exists(&digest));

    settle_blobs(dir.path());
    assert_eq!(store.let_go_of_the_young().expect("asked"), 1);
    assert!(!blobs.exists(&digest));
}

fn locked(path: &std::path::Path) {
    let mut only_read = std::fs::metadata(path).expect("there").permissions();
    only_read.set_readonly(true);
    std::fs::set_permissions(path, only_read).expect("locked");
}

#[test]
fn a_file_that_cannot_be_removed_does_not_keep_the_others_of_an_emptying() {
    for stuck in 0..3 {
        let (dir, store) = on_disk();
        for byte in 1..=3 {
            store
                .insert_item(&format!("uuid-{byte}"), &image(byte, 100_000), "", 1)
                .expect("insert");
        }
        settle_blobs(dir.path());
        let files = crate::blobs::files_under(&dir.path().join("blobs"));
        locked(&files[stuck]);

        assert!(
            store.clear_older_than(10).is_err(),
            "what stayed is told, not hidden"
        );

        assert_eq!(
            crate::blobs::files_under(&dir.path().join("blobs")),
            [files[stuck].clone()]
        );
    }
}

fn unlocked(path: &std::path::Path) {
    let mut writable = std::fs::metadata(path).expect("there").permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    writable.set_readonly(false);
    std::fs::set_permissions(path, writable).expect("unlocked");
}

#[test]
fn a_sweep_ends_with_a_locked_file_and_says_so() {
    let (dir, store) = on_disk();
    let blobs = store.blobs().expect("blobs");
    for byte in 1..=3 {
        blobs.put(&vec![byte; 100_000]).expect("left loose");
    }
    settle_blobs(dir.path());
    let files = crate::blobs::files_under(&dir.path().join("blobs"));
    locked(&files[0]);

    let swept = store.sweep(&Policy::default(), 1).expect("it ends");

    assert!(swept.stuck.is_some(), "what stayed is told");
    assert!(swept.truncated, "and what comes after is done");
    assert_eq!(
        crate::blobs::files_under(&dir.path().join("blobs")),
        [files[0].clone()]
    );
}

#[test]
fn a_locked_file_is_tried_again_on_its_own_and_goes_once_it_is_free() {
    for swept in [false, true] {
        let (dir, store) = on_disk();
        let id = store
            .insert_item("uuid-locked", &image(6, 100_000), "", 1)
            .expect("insert");
        settle_blobs(dir.path());
        let file = crate::blobs::files_under(&dir.path().join("blobs")).remove(0);
        locked(&file);
        store.mark_deleted(id, 2).expect("removed");
        if swept {
            assert_eq!(store.let_go_of_the_young().ok(), None);
            store.sweep(&Policy::default(), 3).expect("it ends");
        }
        for _ in 0..2 {
            assert!(store.let_go_of_the_young().is_err(), "still held");
        }

        unlocked(&file);

        assert_eq!(store.let_go_of_the_young().expect("asked"), 1);
        assert_eq!(blobs_in(dir.path()), 0);
    }
}

#[test]
fn a_locked_thumbnail_does_not_keep_the_others() {
    for stuck in 0..3 {
        let (dir, store) = on_disk();
        let thumbs = dir.path().join("thumbs");
        let drawn = ["1.png", "2.png", "3.png"].map(|name| a_thumb(&thumbs, name));
        locked(&drawn[stuck]);

        assert!(store.sweep_thumbs(&thumbs).is_err(), "what stayed is told");

        assert_eq!(crate::blobs::files_under(&thumbs), [drawn[stuck].clone()]);
    }
}

#[test]
fn a_loose_file_still_young_for_the_sweep_goes_in_minutes_not_with_the_next_one() {
    let (dir, store) = on_disk();
    let blobs = store.blobs().expect("blobs");
    blobs
        .put(&vec![6; 100_000])
        .expect("left by another program");
    assert_eq!(
        store.sweep(&Policy::default(), 1).expect("swept").orphans,
        0
    );
    assert_eq!(store.let_go_of_the_young().expect("asked"), 0);

    settle_blobs(dir.path());

    assert_eq!(store.let_go_of_the_young().expect("asked"), 1);
    assert_eq!(blobs_in(dir.path()), 0);
}

#[test]
fn a_file_with_an_owner_is_never_noted_as_loose_by_the_sweep() {
    let (dir, store) = on_disk();
    let id = store
        .insert_item("uuid-kept", &image(6, 100_000), "", 1)
        .expect("insert");
    assert_eq!(
        store.sweep(&Policy::default(), 2).expect("swept").orphans,
        0
    );
    settle_blobs(dir.path());

    assert_eq!(store.let_go_of_the_young().expect("asked"), 0);
    assert_eq!(
        store.payload_of(id, "public.png").expect("read"),
        Some(vec![6; 100_000])
    );
}

#[test]
fn what_was_copied_after_the_sweep_made_its_list_is_held_all_the_same() {
    let (_dir, store) = on_disk();
    let listed = store.referenced_blobs().expect("listed");
    let id = store
        .insert_item("uuid-late", &image(6, 100_000), "", 1)
        .expect("insert");
    let digest = store.blobs_of(id).expect("read").remove(0);

    assert!(!listed.contains(&digest));
    assert!(store.still_held(&listed, &digest).expect("asked"));
    store.mark_deleted(id, 2).expect("removed");
    assert!(!store.still_held(&listed, &digest).expect("asked"));
}

#[test]
fn a_blob_nobody_points_at_is_swept_once_it_has_settled() {
    let (dir, store) = on_disk();
    let blobs = crate::Blobs::at(&dir.path().join("blobs")).expect("blobs");
    let digest = blobs.put(b"from an interrupted write").expect("stored");
    let path = dir
        .path()
        .join("blobs")
        .join(&digest[0..2])
        .join(&digest[2..4])
        .join(&digest);
    std::fs::File::options()
        .write(true)
        .open(&path)
        .expect("opened")
        .set_modified(std::time::UNIX_EPOCH)
        .expect("aged");
    let swept = store.sweep(&Policy::default(), 10).expect("swept");
    assert_eq!(swept.orphans, 1);
    assert!(!blobs.exists(&digest));
}

#[test]
fn a_blob_with_an_owner_is_never_an_orphan() {
    let (dir, store) = on_disk();
    store
        .insert_item("uuid-1", &image(9, 100_000), "", 1)
        .expect("insert");
    for path in crate::blobs::files_under(&dir.path().join("blobs")) {
        std::fs::File::options()
            .write(true)
            .open(&path)
            .expect("opened")
            .set_modified(std::time::UNIX_EPOCH)
            .expect("aged");
    }
    assert_eq!(
        store.sweep(&Policy::default(), 10).expect("swept").orphans,
        0
    );
    assert!(store.payload_of(1, "public.png").expect("read").is_some());
}

#[test]
fn everything_at_once_reports_each_count() {
    let (_dir, store) = on_disk();
    let ids = fill(&store, 6);
    store.mark_broken(ids[0], 1).expect("broken");
    let policy = Policy {
        keep_for: Some(6),
        keep_at_most: Some(2),
        bytes_at_most: Some(i64::MAX),
        broken_for: Some(1),
        ..Default::default()
    };
    let swept = store.sweep(&policy, 10).expect("swept");
    assert_eq!(
        swept,
        Swept {
            broken: 1,
            expired: 2,
            over_count: 1,
            over_bytes: 0,
            orphans: 0,
            stuck: None,
            truncated: true,
        },
        "each rule counts what is its own, in order, without counting twice"
    );
    assert_eq!(alive(&store), vec![ids[5], ids[4]]);
}

#[test]
fn the_preview_is_cut_before_a_character_that_straddles_the_limit() {
    let text = format!("{}ñ{}", "a".repeat(PREVIEW_UP_TO - 1), "b".repeat(10));
    let head = head_of(&text);
    assert_eq!(
        head.len(),
        PREVIEW_UP_TO - 1,
        "a multi-byte character does not fit whole and gets left out"
    );
    assert!(head.bytes().all(|b| b == b'a'));
    assert_eq!(head_of("short"), "short");
    let exact = "x".repeat(PREVIEW_UP_TO);
    assert_eq!(head_of(&exact).len(), PREVIEW_UP_TO);
}

#[test]
fn a_capture_connection_can_leave_checkpoints_to_maintenance() {
    let (_dir, store) = on_disk();
    assert_eq!(
        store.autocheckpoint().expect("read"),
        1_000,
        "SQLite's factory default"
    );
    store.without_autocheckpoint().expect("turned off");
    assert_eq!(store.autocheckpoint().expect("read"), 0);
    for at in 0..200 {
        store
            .insert_text(&format!("uuid-{at}"), &"x".repeat(2_000), at)
            .expect("insert");
    }
    assert!(
        store.checkpoint_passive().expect("passive") > 0,
        "there are WAL pages to move into the database without waiting for anyone"
    );
    assert!(store.checkpoint().expect("truncated"));
    assert_eq!(
        store.checkpoint_passive().expect("again"),
        0,
        "after truncating there is nothing left to move"
    );
}

#[test]
fn a_sweep_leaves_nothing_in_the_write_ahead_log() {
    let (dir, store) = on_disk();
    let secret = "key-that-goes-away";
    store.insert_text("uuid-s", secret, 1).expect("insert");
    let policy = Policy {
        keep_for: Some(1),
        ..Default::default()
    };
    store.sweep(&policy, 10).expect("swept");
    for file in ["history.db", "history.db-wal"] {
        let bytes = std::fs::read(dir.path().join(file)).expect("can be read");
        assert!(
            !bytes
                .windows(secret.len())
                .any(|window| window == secret.as_bytes()),
            "the old text is still legible in {file}"
        );
    }
}

#[test]
fn editing_replaces_the_content_and_drops_the_renderings_that_no_longer_match() {
    let store = Store::in_memory().expect("schema");
    let id = store
        .insert_item("uuid-e", &captured("hello world"), "hello world", 1)
        .expect("insert");
    store.update_text(id, "goodbye world", 2).expect("edited");

    let card = &store
        .list(&Filter::default(), 10, None)
        .expect("listed")
        .rows[0];
    assert_eq!(card.preview, "goodbye world");
    assert_eq!(
        card.modified_at, 1,
        "editing does not bump it up: the user already has it in front of them"
    );
    assert_eq!(
        store.formats_of(id).expect("formats"),
        vec![cp_core::item::SYNTHETIC_TEXT.to_string()],
        "the RTF said «hello world» and pasting it would mean pasting the old one"
    );
    assert_eq!(
        store
            .payload_of(id, cp_core::item::SYNTHETIC_TEXT)
            .expect("read")
            .as_deref(),
        Some("goodbye world".as_bytes())
    );
}

#[test]
fn the_edited_text_is_what_gets_found_and_classified() {
    let store = Store::in_memory().expect("schema");
    let id = store
        .insert_item("uuid-e", &captured("hello world"), "hello world", 1)
        .expect("insert");
    store.update_text(id, "#FF8800", 2).expect("edited");
    assert!(search(&store, "hello").is_empty());
    assert_eq!(search(&store, "ff8800").len(), 1);
    let card = &store
        .list(&Filter::default(), 10, None)
        .expect("listed")
        .rows[0];
    assert_eq!(card.kind, Some(Kind::Color));
    assert_eq!(
        store.find_by_hash(&Item::plain("#FF8800")).expect("hash"),
        Some(id),
        "the identity is that of the new text"
    );
    assert!(
        store
            .changed_since(1)
            .expect("changes")
            .contains(&"uuid-e".to_string()),
        "the version moves forward"
    );
}

#[test]
fn editing_an_image_into_text_takes_its_bytes_off_the_disk() {
    let (dir, store) = on_disk();
    let id = store
        .insert_item("uuid-img", &image(2, 100_000), "", 1)
        .expect("insert");
    store.set_ocr_text(id, "read text", 2).expect("ocr");
    store.set_meta(id, "width", "800").expect("meta");
    settle_blobs(dir.path());
    store.update_text(id, "read text", 3).expect("edited");
    assert_eq!(
        crate::blobs::files_under(&dir.path().join("blobs")).len(),
        0
    );
    assert!(store.all_meta(id).expect("meta").is_empty());
    assert_eq!(search(&store, "read").len(), 1, "now it is content");
    assert!(store.pending_ocr("1", &[], 10).expect("ocr").is_empty());
}

#[test]
fn what_was_edited_away_is_not_left_lying_in_the_database_or_its_log() {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("opened");
    let secret = "hunter2-the-old-one";
    let id = store.insert_text("uuid-s", secret, 1).expect("insert");
    store
        .checkpoint()
        .expect("it is already in the main database");
    store.update_text(id, "innocent text", 2).expect("edited");
    for file in ["history.db", "history.db-wal"] {
        let bytes = std::fs::read(dir.path().join(file)).expect("can be read");
        assert!(
            !bytes
                .windows(secret.len())
                .any(|window| window == secret.as_bytes()),
            "the old text is still legible in {file}"
        );
    }
}

#[test]
fn editing_a_broken_file_makes_it_a_whole_text_again() {
    let store = Store::in_memory().expect("schema");
    let id = store
        .insert_text("uuid-broken", "/tmp/gone.txt", 1)
        .expect("insert");
    store.mark_broken(id, 5).expect("broken");
    store
        .update_text(id, "what it used to say", 6)
        .expect("edited");
    let rows = store
        .list(&Filter::default(), 10, None)
        .expect("listed")
        .rows;
    assert_eq!(rows.len(), 1, "a text item cannot be broken");
    assert_eq!(rows[0].broken_since, None);
}

#[test]
fn an_edit_that_cannot_be_written_leaves_the_item_as_it_was() {
    let (dir, store) = on_disk();
    let id = store
        .insert_item("uuid-e", &captured("intact"), "intact", 1)
        .expect("insert");
    let blobs = dir.path().join("blobs");
    let long = "x".repeat(cp_core::item::INLINE_UP_TO + 1);
    std::fs::remove_dir_all(&blobs).expect("blobs folder gone");
    std::fs::write(&blobs, b"I am not a folder").expect("gets in the way");
    assert!(
        store.update_text(id, &long, 2).is_err(),
        "there is nowhere to put the blob"
    );
    let card = &store
        .list(&Filter::default(), 10, None)
        .expect("listed")
        .rows[0];
    assert_eq!(card.preview, "intact", "the row did not change");
    assert_eq!(
        store.formats_of(id).expect("formats").len(),
        2,
        "and the previous formats are still there"
    );
    assert_eq!(
        store
            .payload_of(id, "public.utf8-plain-text")
            .expect("read")
            .as_deref(),
        Some("intact".as_bytes())
    );
}

#[test]
fn an_edit_bigger_than_a_blob_is_refused_before_touching_the_row() {
    let (_dir, store) = on_disk();
    let id = store.insert_text("uuid-x", "short", 1).expect("insert");
    let absurd = "x".repeat(cp_core::item::BLOB_UP_TO + 1);
    assert!(matches!(
        store.update_text(id, &absurd, 2),
        Err(Error::TooBig { .. })
    ));
    assert_eq!(
        store
            .list(&Filter::default(), 10, None)
            .expect("listed")
            .rows[0]
            .preview,
        "short"
    );
    assert!(matches!(
        store.insert_text("uuid-y", &absurd, 3),
        Err(Error::TooBig { .. })
    ));
}

#[test]
fn editing_an_image_forgets_what_was_read_in_it() {
    let (dir, store) = on_disk();
    let id = store
        .insert_item("uuid-img", &image(2, 100_000), "", 1)
        .expect("insert");
    store.set_ocr_text(id, "qzzsecret read", 2).expect("ocr");
    assert_eq!(search(&store, "qzzsecret").len(), 1);
    settle_blobs(dir.path());
    store.update_text(id, "something else", 3).expect("edited");
    assert!(
        search(&store, "qzzsecret").is_empty(),
        "what was read belonged to the image that is no longer there"
    );
}

#[test]
fn marking_present_what_was_already_purged_is_a_quiet_no_op() {
    let store = Store::in_memory().expect("schema");
    let id = store.insert_text("uuid-r", "/tmp/gone", 1).expect("insert");
    store.mark_broken(id, 5).expect("broken");
    store.purge_broken_before(10).expect("purged");
    store
        .mark_present(id)
        .expect("it no longer exists, and nothing happens");
    assert_eq!(store.count().expect("counted"), 0);
}

#[test]
fn a_broken_item_exactly_at_the_cutoff_is_not_purged_yet() {
    let store = Store::in_memory().expect("schema");
    let id = store.insert_text("uuid-r", "/tmp/gone", 1).expect("insert");
    store.mark_broken(id, 5).expect("broken");
    let policy = Policy {
        broken_for: Some(10),
        ..Default::default()
    };
    assert_eq!(
        store.sweep(&policy, 15).expect("precisely").broken,
        0,
        "5 is not less than 15 - 10"
    );
    assert_eq!(store.sweep(&policy, 16).expect("already").broken, 1);
}

#[test]
fn the_count_limit_runs_before_the_byte_quota() {
    let (dir, store) = on_disk();
    for at in 1..=4 {
        store
            .insert_item(
                &format!("uuid-{at}"),
                &image(at as u8, 100_000),
                "",
                at as i64,
            )
            .expect("insert");
    }
    settle_blobs(dir.path());
    let policy = Policy {
        keep_at_most: Some(2),
        bytes_at_most: Some(150_000),
        ..Default::default()
    };
    let swept = store.sweep(&policy, 10).expect("swept");
    assert_eq!(
        (swept.over_count, swept.over_bytes),
        (2, 1),
        "the quota sees what the limit left behind"
    );
    assert_eq!(store.count().expect("counted"), 1);
}

#[test]
fn editing_what_does_not_exist_or_was_deleted_is_refused() {
    let store = Store::in_memory().expect("schema");
    assert!(matches!(
        store.update_text(404, "nothing", 1),
        Err(Error::NoSuchItem { id: 404 })
    ));
    let id = store.insert_text("uuid-d", "something", 1).expect("insert");
    store.mark_deleted(id, 2).expect("removed");
    assert!(store.update_text(id, "resurrects", 3).is_err());
    assert_eq!(store.count().expect("counted"), 0);
}

#[test]
fn a_long_edit_goes_to_disk_and_an_absurd_one_is_refused() {
    let (_dir, store) = on_disk();
    let id = store.insert_text("uuid-l", "short", 1).expect("insert");
    let long = "x".repeat(cp_core::item::INLINE_UP_TO + 1);
    store.update_text(id, &long, 2).expect("edited");
    assert_eq!(store.usage().expect("usage").bytes as usize, long.len());

    let memory = Store::in_memory().expect("schema");
    let id = memory.insert_text("uuid-m", "short", 1).expect("insert");
    assert!(
        matches!(
            memory.update_text(id, &long, 2),
            Err(Error::NeedsBlobStore { .. })
        ),
        "with no folder there is nowhere to put it"
    );
    assert_eq!(
        search(&memory, "short").len(),
        1,
        "and what was there before stays intact"
    );
}

#[test]
fn the_parser_and_the_list_speak_the_same_filter() {
    let store = Store::in_memory().expect("schema");
    let rows = [
        ("uuid-1", "monday meeting", "Slack", 10),
        ("uuid-2", "tuesday meeting", "Code", 20),
        ("uuid-3", "something else", "Slack", 30),
    ];
    for (uuid, text, app, at) in rows {
        let id = store.insert_text(uuid, text, at).expect("insert");
        store.set_source(id, app, at).expect("sourced");
    }
    let clock = crate::query::Clock {
        now: 40,
        day_start: 0,
    };
    let filter = crate::query::parse("meeting @slack", &clock);
    let found = store.list(&filter, 10, None).expect("listed").rows;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].preview, "monday meeting");
    assert_eq!(
        found[0]
            .snippet
            .as_ref()
            .map(|snippet| snippet.excerpt.plain()),
        Some("monday meeting".into())
    );
}

#[test]
fn every_quota_set_to_zero_with_everything_pinned_sweeps_nothing_and_does_not_loop_forever() {
    let store = Store::in_memory().expect("schema");
    let ids = fill(&store, 5);
    for id in &ids {
        store.set_pinned(*id, true, 0).expect("pinned");
    }
    let policy = Policy {
        keep_for: Some(1),
        keep_at_most: Some(0),
        bytes_at_most: Some(0),
        broken_for: Some(0),
        ..Default::default()
    };
    let swept = store.sweep(&policy, 1_000).expect("swept");
    assert_eq!(
        swept,
        Swept {
            truncated: true,
            ..Swept::default()
        },
        "a quota of zero is still a quota of zero, but pinned items are exempt from every one of them"
    );
    assert_eq!(store.count().expect("counted"), 5);
}

#[test]
fn a_loose_blob_is_collected_even_when_nothing_is_ever_meant_to_expire() {
    let (_dir, store) = on_disk();
    let blobs = store.blobs().expect("a blob store");
    let digest = blobs.put(b"nobody will ever claim me").expect("stored");
    aged(&blobs.where_it_is(&digest).expect("a real digest"));

    let keeping_everything = Policy::keeping(None, None);
    assert_eq!(
        keeping_everything,
        Policy::default(),
        "«always» and «no limit» is the policy that asks for nothing"
    );

    let swept = store.sweep(&keeping_everything, 1_000).expect("swept");

    assert_eq!(swept.expired, 0, "nothing was meant to expire");
    assert_eq!(swept.over_bytes, 0);
    assert_eq!(
        swept.orphans, 1,
        "but a blob nobody references is still nobody's"
    );
    assert!(!blobs.exists(&digest));
}

#[test]
fn a_blob_that_an_item_still_holds_survives_a_sweep_that_asks_for_nothing() {
    let (_dir, store) = on_disk();
    let id = store
        .insert_item("uuid-held", &big_image(31), "", 1)
        .expect("insert");
    let blobs = store.blobs().expect("a blob store");
    let digest = store
        .blobs_of(id)
        .expect("blobs")
        .pop()
        .expect("there is one");
    aged(&blobs.where_it_is(&digest).expect("a real digest"));

    let swept = store.sweep(&Policy::default(), 1_000).expect("swept");

    assert_eq!(swept.orphans, 0);
    assert!(blobs.exists(&digest), "it has an owner");
}

fn a_thumb(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    std::fs::create_dir_all(dir).expect("a folder");
    let path = dir.join(name);
    std::fs::write(&path, b"a drawn thumbnail").expect("a thumb");
    aged(&path);
    path
}

#[test]
fn a_thumbnail_nobody_shows_any_more_is_let_go() {
    let (dir, store) = on_disk();
    let thumbs = dir.path().join("thumbs");
    let id = store
        .insert_text("uuid-thumbed", "a copy", 1)
        .expect("insert");
    let held = a_thumb(&thumbs, "1.png");
    store
        .set_thumb(id, Some(&held.to_string_lossy()), 2)
        .expect("noted");
    let loose = a_thumb(&thumbs, "9999.png");

    assert_eq!(store.sweep_thumbs(&thumbs).expect("swept"), 1);

    assert!(held.exists(), "an item still shows this one");
    assert!(!loose.exists(), "and nobody shows this one");
}

#[test]
fn the_thumbnail_of_a_deleted_item_stops_being_shown_and_goes() {
    let (dir, store) = on_disk();
    let thumbs = dir.path().join("thumbs");
    let id = store.insert_text("uuid-gone", "a copy", 1).expect("insert");
    let drawn = a_thumb(&thumbs, "1.png");
    store
        .set_thumb(id, Some(&drawn.to_string_lossy()), 2)
        .expect("noted");
    assert_eq!(store.sweep_thumbs(&thumbs).expect("swept"), 0);

    store.mark_deleted(id, 3).expect("deleted");
    let again = a_thumb(&thumbs, "1.png");

    assert_eq!(store.sweep_thumbs(&thumbs).expect("swept"), 1);
    assert!(!again.exists());
}

#[test]
fn a_thumbnail_just_written_is_left_alone_until_it_settles() {
    let (dir, store) = on_disk();
    let thumbs = dir.path().join("thumbs");
    std::fs::create_dir_all(&thumbs).expect("a folder");
    let fresh = thumbs.join("7.png");
    std::fs::write(&fresh, b"only just drawn").expect("a thumb");

    assert_eq!(
        store.sweep_thumbs(&thumbs).expect("swept"),
        0,
        "the row that will point at it may not be written yet"
    );
    assert!(fresh.exists());
}

#[test]
fn sweeping_a_folder_that_is_not_there_is_nothing() {
    let (dir, store) = on_disk();
    assert_eq!(
        store
            .sweep_thumbs(&dir.path().join("never-made"))
            .expect("swept"),
        0
    );
}

#[test]
fn a_sweep_gives_the_freed_pages_back_and_does_not_wait_to_be_asked() {
    let (_dir, store) = on_disk();
    for at in 1..400 {
        let id = store
            .insert_text(&format!("uuid-{at}"), &"x".repeat(200), at)
            .expect("insert");
        store.mark_broken(id, at).expect("marked");
    }
    store.purge_broken_before(i64::MAX).expect("purged");
    let before: i64 = store
        .db
        .query_row("PRAGMA freelist_count", [], |row| row.get(0))
        .expect("queried");
    assert!(before > 0, "so many deletions have to free pages");

    store
        .sweep(&Policy::default(), 1_000)
        .expect("a sweep that asks for nothing still tidies up");

    let after: i64 = store
        .db
        .query_row("PRAGMA freelist_count", [], |row| row.get(0))
        .expect("queried");
    assert!(
        after < before,
        "after emptying two gigabytes the file cannot still weigh two gigabytes: before {before}, after {after}"
    );
}

#[test]
fn what_was_pasted_recently_outlives_age_while_an_untouched_one_goes() {
    let store = Store::in_memory().expect("schema");
    let copied_ms = 1_000;
    let pasted_ms = 40 * A_DAY;
    let now_ms = 45 * A_DAY;
    let used = store
        .insert_text("uuid-used", "used", copied_ms)
        .expect("used");
    let idle = store
        .insert_text("uuid-idle", "idle", copied_ms)
        .expect("idle");
    store.record_paste(used, pasted_ms).expect("pasted");
    let policy = Policy {
        keep_for: Some(30 * A_DAY),
        ..Default::default()
    };
    let swept = store.sweep(&policy, now_ms).expect("swept");
    assert_eq!(swept.expired, 1);
    assert_eq!(alive(&store), vec![used]);
    assert!(!alive(&store).contains(&idle));
}

#[test]
fn an_old_paste_does_not_keep_an_item_past_its_age() {
    let store = Store::in_memory().expect("schema");
    let id = store.insert_text("uuid-a", "a", 1_000).expect("a");
    store.record_paste(id, 2_000).expect("pasted");
    let policy = Policy {
        keep_for: Some(30 * A_DAY),
        ..Default::default()
    };
    assert_eq!(store.sweep(&policy, 40 * A_DAY).expect("swept").expired, 1);
}

#[test]
fn the_count_limit_spares_what_was_pasted_recently() {
    let store = Store::in_memory().expect("schema");
    let ids = fill(&store, 4);
    store.record_paste(ids[0], 500).expect("pasted");
    let policy = Policy {
        keep_at_most: Some(2),
        ..Default::default()
    };
    store.sweep(&policy, 1_000).expect("swept");
    assert_eq!(alive(&store), vec![ids[0], ids[3]]);
}

#[test]
fn the_byte_quota_spares_what_was_pasted_recently() {
    let (dir, store) = on_disk();
    let mut ids = Vec::new();
    for at in 1..=3 {
        let id = store
            .insert_item(
                &format!("uuid-{at}"),
                &image(at as u8, 100_000),
                "",
                at as i64,
            )
            .expect("insert");
        ids.push(id);
    }
    settle_blobs(dir.path());
    store.record_paste(ids[0], 500).expect("pasted");
    let policy = Policy {
        bytes_at_most: Some(100_000),
        ..Default::default()
    };
    let swept = store.sweep(&policy, 1_000).expect("swept");
    assert_eq!(swept.over_bytes, 2);
    assert_eq!(alive(&store), vec![ids[0]]);
}

#[test]
fn a_count_cap_sweep_waits_for_another_writer_and_counts_the_clips_it_added_meanwhile() {
    let (dir, mut store) = on_disk();
    let keep = 2;
    fill(&store, keep + 1);
    static WAITING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    fn waits(tries: i32) -> bool {
        WAITING.store(true, std::sync::atomic::Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(5));
        tries < 1_000
    }
    WAITING.store(false, std::sync::atomic::Ordering::SeqCst);
    store.db.busy_handler(Some(waits)).expect("a busy handler");
    let (held, holding) = std::sync::mpsc::channel();
    let path = dir.path().join("history.db");
    let added = 2_usize;
    let other = std::thread::spawn(move || {
        let other = rusqlite::Connection::open(path).expect("a second writer");
        other
            .execute_batch("BEGIN IMMEDIATE;")
            .expect("the write lock is taken");
        held.send(()).expect("told");
        let since = std::time::Instant::now();
        while !WAITING.load(std::sync::atomic::Ordering::SeqCst)
            && since.elapsed() < std::time::Duration::from_secs(5)
        {
            std::thread::yield_now();
        }
        for at in 0..added {
            other
                .execute(
                    "INSERT INTO items (uuid, kind, preview_text, created_at, modified_at,
                                        updated_at, content_hash, search_text)
                     VALUES (?1, 'text', ?2, 100, 100, 100, ?3, ?2)",
                    rusqlite::params![
                        format!("late-{at}"),
                        format!("late {at}"),
                        1_000 + at as i64
                    ],
                )
                .expect("added while the sweep waits");
        }
        other.execute_batch("COMMIT;").expect("let go");
    });
    holding.recv().expect("the other writer holds the lock");
    let policy = Policy {
        keep_at_most: Some(keep),
        ..Policy::default()
    };

    let swept = store.sweep(&policy, 1_000);

    other.join().expect("the other writer finished");
    assert!(
        WAITING.load(std::sync::atomic::Ordering::SeqCst),
        "the sweep met the other writer's lock"
    );
    assert_eq!(
        swept.expect("swept once the lock is free").over_count,
        added + 1
    );
    assert_eq!(store.count().expect("counted"), keep);
}

#[test]
fn a_day_is_twenty_four_hours_of_milliseconds() {
    assert_eq!(A_DAY, 86_400_000);
}

#[test]
fn the_settings_in_days_and_megabytes_become_the_policy_in_milliseconds_and_bytes() {
    assert_eq!(
        Policy::keeping(Some(30), Some(10)),
        Policy {
            keep_for: Some(30 * 86_400_000),
            keep_at_most: None,
            bytes_at_most: Some(10 * 1024 * 1024),
            broken_for: None,
            ..Default::default()
        }
    );
    assert_eq!(
        Policy::keeping(Some(1), Some(1)),
        Policy {
            keep_for: Some(86_400_000),
            keep_at_most: None,
            bytes_at_most: Some(1_048_576),
            broken_for: None,
            ..Default::default()
        }
    );
}

#[test]
fn a_setting_of_zero_or_nothing_is_no_limit_at_all() {
    assert_eq!(Policy::keeping(None, None), Policy::default());
    assert_eq!(Policy::keeping(Some(0), Some(0)), Policy::default());
    assert_eq!(
        Policy::keeping(Some(7), None),
        Policy {
            keep_for: Some(7 * 86_400_000),
            ..Policy::default()
        }
    );
    assert_eq!(
        Policy::keeping(None, Some(5)),
        Policy {
            bytes_at_most: Some(5 * 1_048_576),
            ..Policy::default()
        }
    );
}

fn rule(
    app: Option<&str>,
    kind: Option<cp_core::kind::Kind>,
    lasts: cp_core::keeping::Lasts,
) -> cp_core::keeping::Rule {
    cp_core::keeping::Rule {
        app: app.map(str::to_owned),
        kind,
        lasts,
    }
}

const HOUR: i64 = cp_core::keeping::AN_HOUR_MS;

#[test]
fn a_rule_for_an_app_shortens_its_items_and_leaves_the_rest_to_the_history() {
    use cp_core::keeping::Lasts;
    let store = Store::in_memory().expect("schema");
    let ids = fill(&store, 4);
    store.set_source(ids[0], "ShareX", 1).expect("source");
    store.set_source(ids[1], "sharex", 2).expect("source");
    store.set_source(ids[2], "Vivaldi", 3).expect("source");
    let policy = Policy::keeping(None, None)
        .ruled_by(vec![rule(Some("ShareX"), None, Lasts::Hours(1))], None);
    let swept = store.sweep(&policy, 2 * HOUR).expect("swept");
    assert_eq!(
        swept.expired, 2,
        "both spellings of ShareX, older than an hour"
    );
    assert_eq!(alive(&store), vec![ids[3], ids[2]]);
}

#[test]
fn forever_shields_from_the_history_and_pins_shield_from_every_rule() {
    use cp_core::keeping::Lasts;
    let store = Store::in_memory().expect("schema");
    let ids = fill(&store, 3);
    store.set_source(ids[0], "Keeper", 1).expect("source");
    store.set_source(ids[1], "Dropper", 2).expect("source");
    store.set_pinned(ids[2], true, 3).expect("pinned");
    let policy = Policy::keeping(Some(1), None).ruled_by(
        vec![
            rule(Some("Keeper"), None, Lasts::Forever),
            rule(None, Some(Kind::Text), Lasts::Hours(1)),
        ],
        None,
    );
    let swept = store.sweep(&policy, 5 * A_DAY).expect("swept");
    assert_eq!(swept.expired, 1);
    assert_eq!(alive(&store), vec![ids[2], ids[0]]);
}

#[test]
fn until_restart_takes_what_came_before_the_boot_and_nothing_without_one() {
    use cp_core::keeping::Lasts;
    let store = Store::in_memory().expect("schema");
    let ids = fill(&store, 4);
    let rules = vec![rule(None, Some(Kind::Text), Lasts::Restart)];
    let unknown = Policy::default().ruled_by(rules.clone(), None);
    assert_eq!(store.sweep(&unknown, 10).expect("swept").expired, 0);
    let booted = Policy::default().ruled_by(rules, Some(3));
    assert_eq!(store.sweep(&booted, 10).expect("swept").expired, 2);
    assert_eq!(alive(&store), vec![ids[3], ids[2]]);
}

#[test]
fn skipping_an_app_does_not_reach_what_is_already_kept() {
    use cp_core::keeping::Lasts;
    let store = Store::in_memory().expect("schema");
    let ids = fill(&store, 2);
    store.set_source(ids[0], "ShareX", 1).expect("source");
    let policy = Policy::default().ruled_by(vec![rule(Some("ShareX"), None, Lasts::Skip)], None);
    assert_eq!(store.sweep(&policy, 10 * A_DAY).expect("swept").expired, 0);
}

#[test]
fn what_a_rule_would_take_is_counted_without_taking_it() {
    use cp_core::keeping::Lasts;
    let (_dir, store) = on_disk();
    let first = store
        .insert_item("uuid-a", &image(1, 200_000), "", 1)
        .expect("a");
    let second = store
        .insert_item("uuid-b", &image(2, 100_000), "", 2)
        .expect("b");
    store.insert_text("uuid-t", "hello", 3).expect("text");
    let policy =
        Policy::default().ruled_by(vec![rule(None, Some(Kind::Image), Lasts::Hours(1))], None);
    let would = store
        .would_sweep(&policy, Vec::new(), 2 * HOUR)
        .expect("counted");
    assert_eq!((would.items, would.bytes), (2, 300_000));
    assert_eq!(alive(&store).len(), 3);
    assert!(alive(&store).contains(&first) && alive(&store).contains(&second));
}

#[test]
fn what_is_held_is_told_by_kind_and_app() {
    let store = Store::in_memory().expect("schema");
    let ids = fill(&store, 3);
    store.set_source(ids[0], "ShareX", 1).expect("source");
    store.set_source(ids[1], "sharex", 2).expect("source");
    let mut held = store.held().expect("held");
    held.sort_by(|one, other| one.app.cmp(&other.app));
    assert_eq!(held.len(), 2);
    assert_eq!(held[0].app, None);
    assert_eq!(held[0].items, 1);
    assert_eq!(held[1].items, 2, "one app whatever its spelling");
    assert_eq!(held[1].kind.as_deref(), Some("text"));
}

#[test]
fn what_was_touched_exactly_at_the_cut_is_kept_and_one_millisecond_earlier_goes() {
    let now = 100 * A_DAY;
    let hour = cp_core::keeping::AN_HOUR_MS;
    let history = Policy {
        keep_for: Some(30 * A_DAY),
        ..Policy::default()
    };
    assert!(!history.lets_go(None, Some(Kind::Text), now - 30 * A_DAY, now));
    assert!(history.lets_go(None, Some(Kind::Text), now - 30 * A_DAY - 1, now));
    let ruled = history.ruled_by(
        vec![cp_core::keeping::Rule {
            app: None,
            kind: Some(Kind::Image),
            lasts: cp_core::keeping::Lasts::Hours(2),
        }],
        None,
    );
    assert!(!ruled.lets_go(None, Some(Kind::Image), now - 2 * hour, now));
    assert!(ruled.lets_go(None, Some(Kind::Image), now - 2 * hour - 1, now));
    assert!(!ruled.lets_go(None, Some(Kind::Text), now - 2 * hour - 1, now));
}

#[test]
fn a_restart_cuts_at_the_boot_and_forever_or_no_time_never_lets_go() {
    let now = 100 * A_DAY;
    let booted = 99 * A_DAY;
    let restarting = Policy::default().ruled_by(
        vec![cp_core::keeping::Rule {
            app: None,
            kind: Some(Kind::Text),
            lasts: cp_core::keeping::Lasts::Restart,
        }],
        Some(booted),
    );
    assert!(!restarting.lets_go(None, Some(Kind::Text), booted, now));
    assert!(restarting.lets_go(None, Some(Kind::Text), booted - 1, now));
    assert!(!restarting.lets_go(None, Some(Kind::Image), 0, now));
    let shielded = Policy {
        keep_for: Some(A_DAY),
        ..Policy::default()
    }
    .ruled_by(
        vec![cp_core::keeping::Rule {
            app: Some("Mail".to_owned()),
            kind: None,
            lasts: cp_core::keeping::Lasts::Forever,
        }],
        None,
    );
    assert!(!shielded.lets_go(Some("mail"), None, 0, now));
    assert!(shielded.lets_go(Some("Vivaldi"), None, 0, now));
    assert!(shielded.lets_go(None, None, 0, now));
}

const KEEPING_NOW: i64 = 100 * A_DAY;
const BOOT: i64 = KEEPING_NOW - 2 * cp_core::keeping::AN_HOUR_MS;

fn aged_history() -> (tempfile::TempDir, Store, Vec<i64>) {
    let (dir, store) = on_disk();
    let hour = cp_core::keeping::AN_HOUR_MS;
    let ids: Vec<i64> = [
        ("old", "from long ago", 40 * A_DAY),
        ("before-boot", "before the boot", 3 * hour),
        ("after-boot", "after the boot", hour / 2),
        ("pinned", "pinned and ancient", 90 * A_DAY),
        ("used", "old but pasted since", 40 * A_DAY),
        ("address", "10.0.0.1", 3 * A_DAY),
        ("mail-app", "from the mail app", 3 * A_DAY),
    ]
    .iter()
    .map(|(uuid, what, age)| {
        store
            .insert_text(uuid, what, KEEPING_NOW - age)
            .expect("insert")
    })
    .collect();
    store.set_pinned(ids[3], true, 1).expect("pinned");
    store
        .record_paste(ids[4], KEEPING_NOW - hour / 2)
        .expect("pasted");
    store.set_source(ids[6], "Mail", 1).expect("source");
    (dir, store, ids)
}

fn general(lasts: cp_core::keeping::Lasts, booted_at: Option<i64>) -> Policy {
    Policy::default()
        .lasting(lasts)
        .ruled_by(Vec::new(), booted_at)
}

fn left_after(policy: &Policy) -> Vec<usize> {
    let (_dir, store, ids) = aged_history();
    store.sweep(policy, KEEPING_NOW).expect("swept");
    let alive = alive(&store);
    (0..ids.len())
        .filter(|at| alive.contains(&ids[*at]))
        .collect()
}

#[test]
fn letting_go_of_what_is_past_its_time_takes_what_a_whole_sweep_would_by_age() {
    use cp_core::keeping::{AN_HOUR_MS, Lasts, Rule};
    let one_kind = Rule {
        app: None,
        kind: Some(cp_core::kind::Kind::Text),
        lasts: Lasts::Hours(1),
    };
    for policy in [
        general(Lasts::Hours(1), None),
        general(Lasts::Restart, Some(BOOT)),
        general(Lasts::Forever, None),
        general(Lasts::Forever, None).ruled_by(vec![one_kind], None),
    ] {
        let (_dir, store, _) = aged_history();
        let gone = store.expire_past(&policy, KEEPING_NOW).expect("let go");
        let (_other, whole, _) = aged_history();
        let swept = whole.sweep(&policy, KEEPING_NOW).expect("swept");
        assert_eq!(gone, swept.expired, "{policy:?}");
        assert_eq!(alive(&store), alive(&whole), "{policy:?}");
    }
    assert_eq!(general(Lasts::Hours(1), None).shortest(), Some(AN_HOUR_MS));
}

#[test]
fn the_shortest_time_in_use_is_the_general_one_or_a_rule_s() {
    use cp_core::keeping::{AN_HOUR_MS, Lasts, Rule};
    let rule = |lasts| Rule {
        app: None,
        kind: None,
        lasts,
    };
    for (all, rules, shortest) in [
        (Lasts::Forever, vec![], None),
        (Lasts::Restart, vec![rule(Lasts::Restart)], None),
        (Lasts::Hours(720), vec![], Some(720)),
        (Lasts::Hours(720), vec![rule(Lasts::Forever)], Some(720)),
        (
            Lasts::Hours(720),
            vec![rule(Lasts::Hours(24)), rule(Lasts::Hours(2))],
            Some(2),
        ),
        (Lasts::Hours(1), vec![rule(Lasts::Hours(24))], Some(1)),
        (Lasts::Forever, vec![rule(Lasts::Hours(3))], Some(3)),
    ] {
        let policy = general(all, None).ruled_by(rules.clone(), None);
        assert_eq!(
            policy.shortest(),
            shortest.map(|hours: i64| hours * AN_HOUR_MS),
            "{all:?} {rules:?}"
        );
    }
}

#[test]
fn a_general_time_of_hours_forever_or_restart_takes_only_what_is_past_it() {
    use cp_core::keeping::Lasts;
    let boot = Some(BOOT);
    assert_eq!(left_after(&general(Lasts::Hours(1), None)), [2, 3, 4]);
    assert_eq!(
        left_after(&general(Lasts::Hours(96), None)),
        [1, 2, 3, 4, 5, 6]
    );
    assert_eq!(
        left_after(&general(Lasts::Forever, boot)),
        [0, 1, 2, 3, 4, 5, 6]
    );
    assert_eq!(left_after(&general(Lasts::Restart, boot)), [2, 3, 4]);
    assert_eq!(
        left_after(&general(Lasts::Restart, None)),
        [0, 1, 2, 3, 4, 5, 6]
    );
}

#[test]
fn a_restart_with_no_known_boot_takes_nothing_even_beside_rules() {
    use cp_core::keeping::Lasts;
    let policy = Policy::default().lasting(Lasts::Restart).ruled_by(
        vec![
            rule(None, Some(Kind::Image), Lasts::Hours(1)),
            rule(Some("Mail"), None, Lasts::Restart),
        ],
        None,
    );
    assert_eq!(left_after(&policy), [0, 1, 2, 3, 4, 5, 6]);
}

#[test]
fn a_rule_wins_over_the_general_time_in_both_directions() {
    use cp_core::keeping::Lasts;
    for (kind, app) in [
        (Some(Kind::Ip), None),
        (None, Some("mail")),
        (Some(Kind::Text), Some("mail")),
    ] {
        let at = if kind == Some(Kind::Ip) { 5 } else { 6 };
        let shield = Policy::default()
            .lasting(Lasts::Restart)
            .ruled_by(vec![rule(app, kind, Lasts::Forever)], Some(BOOT));
        assert_eq!(left_after(&shield), [2, 3, 4, at], "{app:?} {kind:?}");
        let cut = Policy::default()
            .lasting(Lasts::Forever)
            .ruled_by(vec![rule(app, kind, Lasts::Hours(1))], None);
        let left: Vec<usize> = (0..7).filter(|one| *one != at).collect();
        assert_eq!(left_after(&cut), left, "{app:?} {kind:?}");
    }
}

#[test]
fn what_is_counted_is_exactly_what_the_sweep_then_takes_for_every_general_time_and_rule() {
    use cp_core::keeping::Lasts;
    let times = [
        Lasts::Hours(1),
        Lasts::Hours(36),
        Lasts::Hours(96),
        Lasts::Hours(720),
        Lasts::Restart,
        Lasts::Forever,
    ];
    let ruled = [
        Vec::new(),
        vec![rule(None, Some(Kind::Ip), Lasts::Forever)],
        vec![rule(None, Some(Kind::Ip), Lasts::Hours(1))],
        vec![rule(Some("mail"), None, Lasts::Restart)],
        vec![rule(Some("mail"), Some(Kind::Text), Lasts::Hours(100))],
        vec![rule(None, Some(Kind::Text), Lasts::History)],
    ];
    for lasts in times {
        for rules in &ruled {
            for boot in [None, Some(BOOT)] {
                let policy = Policy::default()
                    .lasting(lasts)
                    .ruled_by(rules.clone(), boot);
                let case = format!("{lasts:?} {rules:?} {boot:?}");
                let (_dir, store, ids) = aged_history();
                let (would, extra) = store
                    .would_sweep_beyond(
                        (&policy, Vec::new()),
                        (&Policy::default(), Vec::new()),
                        KEEPING_NOW,
                    )
                    .expect("counted");
                assert_eq!(alive(&store).len(), 7, "counting takes nothing: {case}");
                let swept = store.sweep(&policy, KEEPING_NOW).expect("swept");
                assert_eq!(would.items, swept.expired as i64, "{case}");
                assert_eq!(extra, would.items, "{case}");
                assert_eq!(alive(&store).len(), 7 - swept.expired, "{case}");
                assert!(alive(&store).contains(&ids[3]), "pinned: {case}");
                assert!(alive(&store).contains(&ids[4]), "pasted since: {case}");
            }
        }
    }
}

#[test]
fn going_from_a_restart_to_a_month_adds_nothing_and_the_way_back_does() {
    use cp_core::keeping::Lasts;
    let (_dir, store, _) = aged_history();
    let month = general(Lasts::Hours(720), None);
    let restart = general(Lasts::Restart, Some(BOOT));
    let beyond = |proposed: &Policy, kept: &Policy| {
        store
            .would_sweep_beyond((proposed, Vec::new()), (kept, Vec::new()), KEEPING_NOW)
            .expect("counted")
            .1
    };
    assert_eq!(beyond(&month, &restart), 0);
    assert_eq!(beyond(&restart, &month), 3);
}

fn log_of(dir: &std::path::Path) -> u64 {
    std::fs::metadata(dir.join("history.db-wal")).map_or(0, |log| log.len())
}

#[test]
fn starting_the_log_leaves_no_slow_write_for_whoever_comes_next() {
    let (dir, store) = on_disk();
    assert!(store.checkpoint().expect("emptied"));
    assert_eq!(log_of(dir.path()), 0, "the next write is the slow one");

    store.start_the_log().expect("started");

    assert!(log_of(dir.path()) > 0);
}

#[test]
fn starting_the_log_does_not_wait_for_a_history_that_is_held() {
    let (dir, store) = on_disk();
    let other = Store::join(&dir.path().join("history.db")).expect("another program");
    let held = other.writing().expect("held");
    let began = std::time::Instant::now();

    assert!(store.start_the_log().is_err());

    assert!(began.elapsed() < std::time::Duration::from_secs(2));
    drop(held);
    store.start_the_log().expect("nobody holds it now");
}

#[test]
fn what_is_done_briefly_leaves_every_store_as_patient_as_it_was() {
    let (dir, store) = on_disk();
    let other = Store::join(&dir.path().join("history.db")).expect("another program");
    let waits = || -> i64 {
        store
            .raw()
            .query_row("PRAGMA busy_timeout", [], |row| row.get(0))
            .expect("read")
    };
    assert_eq!(waits(), 5_000);
    for patience in [5_000, 15_000] {
        store
            .raw()
            .busy_timeout(std::time::Duration::from_millis(patience))
            .expect("set");
        store.start_the_log().expect("started");
        store.checkpoint_briefly().expect("emptied");
        assert_eq!(waits(), patience as i64);
        let held = other.writing().expect("held");
        assert!(store.start_the_log().is_err());
        assert_eq!(waits(), patience as i64, "also when it gives up");
        drop(held);
    }
}
