const A_DAY: i64 = cp_store::A_DAY;

use super::*;
use cp_core::item::{Format, Payload, SYNTHETIC_IMAGE, SYNTHETIC_TEXT};
use std::time::Duration;

fn keep(
    store: &Store,
    item: &Item,
    at: i64,
    from: Option<&str>,
    private: Option<(Option<&str>, cp_config::PrivateFor)>,
) -> Option<i64> {
    super::keep(store, item, at, from, private).map(|kept| kept.id)
}

fn text(what: &str) -> Item {
    Item {
        kind: Some(Kind::Text),
        formats: vec![Format {
            id: SYNTHETIC_TEXT.into(),
            payload: Payload::Inline(what.as_bytes().to_vec()),
        }],
    }
}

fn of_kind(kind: Kind) -> Item {
    Item {
        kind: Some(kind),
        formats: Vec::new(),
    }
}

fn image() -> Item {
    Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: SYNTHETIC_IMAGE.into(),
            payload: Payload::Inline(vec![0x89, b'P', b'N', b'G']),
        }],
    }
}

fn drawn(side: u32) -> Item {
    let square = image::RgbaImage::from_pixel(side, side, image::Rgba([12, 200, 140, 255]));
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(square)
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("drawn");
    Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: SYNTHETIC_IMAGE.into(),
            payload: Payload::Inline(out.into_inner()),
        }],
    }
}

#[cfg(target_os = "windows")]
fn files(paths: &[&str]) -> Item {
    Item {
        kind: Some(Kind::File),
        formats: vec![Format {
            id: "CF_HDROP".into(),
            payload: Payload::Inline(cp_win::drop::drop_of(paths)),
        }],
    }
}

#[cfg(target_os = "macos")]
fn files(paths: &[&str]) -> Item {
    let urls = paths
        .iter()
        .map(|path| format!("file://{path}"))
        .collect::<Vec<_>>()
        .join("\n");
    Item {
        kind: Some(Kind::File),
        formats: vec![Format {
            id: "public.file-url".into(),
            payload: Payload::Inline(urls.into_bytes()),
        }],
    }
}

#[cfg(target_os = "windows")]
const SOMEWHERE: [&str; 2] = ["C:\\uno.txt", "C:\\dos.txt"];
#[cfg(target_os = "macos")]
const SOMEWHERE: [&str; 2] = ["/tmp/uno.txt", "/tmp/dos.txt"];

#[test]
fn the_preview_of_text_is_the_text_itself() {
    assert_eq!(preview_of(&text("hello world")), "hello world");
}

#[test]
fn an_image_has_no_preview_until_the_reading_gives_it_one() {
    assert_eq!(preview_of(&image()), "");
}

#[test]
fn files_preview_as_their_paths_one_per_line() {
    let said = preview_of(&files(&SOMEWHERE));
    assert_eq!(said, SOMEWHERE.join("\n"));
}

#[test]
fn the_name_never_gives_away_what_was_copied() {
    let secret = text("a password");
    let one = name_for(1_000, &secret);
    let other = name_for(1_000, &secret);
    assert_ne!(one, other, "two identical copies never share a name");
    let fingerprint = format!("{:016x}", secret.fingerprint());
    assert!(
        !one.contains(&fingerprint),
        "the name gives away what was copied"
    );
}

#[test]
fn only_what_can_be_enriched_is_queued() {
    assert_eq!(
        jobs_for(&image()),
        ["thumb", "ocr", "media"],
        "a picture gets a thumbnail, its text read, and its sides measured"
    );
    assert_eq!(jobs_for(&of_kind(Kind::Video)), ["thumb", "media"]);
    assert_eq!(
        jobs_for(&of_kind(Kind::Audio)),
        ["thumb", "media"],
        "sound has no cover, so its thumbnail is its own waveform"
    );
    assert!(jobs_for(&text("nothing to do here")).is_empty());
}

#[test]
fn a_file_is_only_queued_where_its_thumbnail_can_be_drawn() {
    let queued = jobs_for(&files(&SOMEWHERE));
    if here::THUMBNAILS_FILES {
        assert_eq!(queued, ["thumb"]);
    } else {
        assert!(
            queued.is_empty(),
            "queueing what nobody will draw is no use"
        );
    }
}

fn somewhere() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("opened");
    (dir, store)
}

#[test]
fn without_a_window_in_front_the_card_simply_has_no_app() {
    let (_dir, store) = somewhere();
    let id = keep(&store, &text("from nowhere at all"), 1_000, None, None).expect("stored");
    let page = store
        .list(&cp_store::Filter::default(), 10, None)
        .expect("listed");
    let mine = page.rows.iter().find(|one| one.id == id).expect("is here");
    assert_eq!(mine.app, None);
}

#[test]
fn what_is_copied_lands_with_its_preview_and_its_kind() {
    let (_dir, store) = somewhere();
    let id = keep(&store, &text("the first thing"), 1_000, None, None).expect("stored");
    let kept = store.item(id).expect("read").expect("still there");
    assert_eq!(kept.kind, Some(Kind::Text));
    assert_eq!(store.count().expect("counted"), 1);
}

#[test]
fn the_same_thing_copied_twice_is_one_row_that_rises() {
    let (_dir, store) = somewhere();
    let first = keep(&store, &text("the same"), 1_000, None, None).expect("stored");
    let again = keep(&store, &text("the same"), 5_000, None, None).expect("recognised");
    assert_eq!(first, again);
    assert_eq!(store.count().expect("counted"), 1);
}

#[test]
fn two_different_copies_are_two_rows() {
    let (_dir, store) = somewhere();
    keep(&store, &text("one"), 1_000, None, None).expect("stored");
    keep(&store, &text("another"), 2_000, None, None).expect("stored");
    assert_eq!(store.count().expect("counted"), 2);
}

#[test]
fn an_image_leaves_its_reading_and_its_thumbnail_pending() {
    let (_dir, store) = somewhere();
    let id = keep(&store, &image(), 1_000, None, None).expect("stored");
    let mut waiting = store.take_pending("ocr", 2_000, 10).expect("the queue");
    waiting.extend(store.take_pending("thumb", 2_000, 10).expect("the queue"));
    assert_eq!(waiting, [id, id]);
}

#[test]
fn what_was_copied_remembers_the_app_it_came_from() {
    let (_dir, store) = somewhere();
    let id = keep(
        &store,
        &text("from the browser"),
        1_000,
        Some("chrome"),
        None,
    )
    .expect("stored");
    let page = store
        .list(&cp_store::Filter::default(), 10, None)
        .expect("listed");
    let mine = page.rows.iter().find(|one| one.id == id).expect("is here");
    assert_eq!(mine.app.as_deref(), Some("chrome"));
}

#[test]
fn a_picture_ends_up_with_a_thumbnail_it_can_show() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let id = keep(&store, &drawn(600), 1_000, None, None).expect("stored");
    assert!(errand(&store, &thumbs, &unseen), "there was work to do");
    let page = store
        .list(&cp_store::Filter::default(), 10, None)
        .expect("listed");
    let mine = page.rows.iter().find(|one| one.id == id).expect("is here");
    let made = mine.thumb_path.as_deref().expect("it has a thumbnail");
    assert!(
        std::path::Path::new(made).exists(),
        "{made} was never written"
    );
    let side = cp_core::thumbnail::size_of(&std::fs::read(made).expect("read")).expect("a size");
    assert!(side.width <= cp_core::thumbnail::MAX_SIDE);
    assert!(
        store
            .take_pending("thumb", 2_000, 10)
            .expect("the queue")
            .is_empty()
    );
}

#[test]
fn what_the_settings_say_becomes_what_the_store_sweeps() {
    let kept = cp_config::Config {
        keeps_days: Some(30),
        images_quota_mb: Some(512),
        ..cp_config::Config::default()
    };
    let policy = policy_of(&kept);
    assert_eq!(policy.keep_for, Some(30 * A_DAY));
    assert_eq!(policy.bytes_at_most, Some(512 * 1024 * 1024));
}

#[test]
fn keeping_things_forever_and_without_a_limit_sweeps_nothing() {
    let kept = cp_config::Config {
        keeps_days: None,
        images_quota_mb: None,
        ..cp_config::Config::default()
    };
    assert_eq!(policy_of(&kept), cp_store::Policy::default());
    let zeroed = cp_config::Config {
        keeps_days: Some(0),
        images_quota_mb: Some(0),
        ..cp_config::Config::default()
    };
    assert_eq!(policy_of(&zeroed), cp_store::Policy::default());
}

#[test]
fn what_is_older_than_the_setting_goes_and_what_is_pinned_stays() {
    let (_dir, store) = somewhere();
    let now = 100 * A_DAY;
    let old = keep(&store, &text("from long ago"), now - 40 * A_DAY, None, None).expect("stored");
    let recent = keep(&store, &text("from yesterday"), now - A_DAY, None, None).expect("stored");
    let pinned = keep(
        &store,
        &text("pinned and old"),
        now - 40 * A_DAY,
        None,
        None,
    )
    .expect("stored");
    store.set_pinned(pinned, true, now).expect("pinned");
    let kept = cp_config::Config {
        keeps_days: Some(30),
        ..cp_config::Config::default()
    };
    store.sweep(&policy_of(&kept), now).expect("swept");
    let page = store
        .list(&cp_store::Filter::default(), 10, None)
        .expect("listed");
    let left: Vec<i64> = page.rows.iter().map(|one| one.id).collect();
    assert!(!left.contains(&old), "what was old had to go");
    assert!(left.contains(&recent), "what is recent stays");
    assert!(left.contains(&pinned), "what is pinned never expires");
}

#[test]
fn nothing_waiting_means_nothing_to_do() {
    let (dir, store) = somewhere();
    assert!(!errand(&store, &dir.path().join("thumbs"), &unseen));
}

#[test]
fn something_that_cannot_be_drawn_waits_instead_of_spinning() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let id = keep(&store, &image(), 1_000, None, None).expect("stored");
    assert!(errand(&store, &thumbs, &unseen), "it gave it a try");
    let now = crate::app::now_ms();
    assert!(
        store
            .take_pending("thumb", now, 10)
            .expect("the queue")
            .is_empty(),
        "it is not retried straight away"
    );
    let later = store
        .take_pending("thumb", now + LATER + 1_000, 10)
        .expect("the queue");
    assert_eq!(later, [id], "its turn comes round again later");
}

#[test]
fn plain_text_asks_nobody_for_anything() {
    let (_dir, store) = somewhere();
    keep(&store, &text("with no trimmings"), 1_000, None, None).expect("stored");
    assert!(
        store
            .take_pending("thumb", 2_000, 10)
            .expect("the queue")
            .is_empty()
    );
    assert!(
        store
            .take_pending("ocr", 2_000, 10)
            .expect("the queue")
            .is_empty()
    );
}

fn aside(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("cp-engine-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder to work in");
    dir
}

#[test]
fn an_engine_that_started_closes_and_closing_it_twice_is_no_error() {
    let dir = aside("closing");
    let db = dir.join("history.db");
    let panels_own = Store::open(&db).expect("the store the panel keeps open meanwhile");
    let engine = Engine::start(&db, |_, _, _| {}, |_| {}).expect("an engine");
    let started = std::time::Instant::now();
    engine.close();
    engine.close();
    assert!(
        started.elapsed() < cp_core::closing::PATIENCE * 3,
        "closing cannot take longer than the patience it was given"
    );
    drop(engine);
    drop(panels_own);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_engine_nobody_closed_is_still_closed_by_dropping_it() {
    let dir = aside("dropping");
    let engine = Engine::start(&dir.join("history.db"), |_, _, _| {}, |_| {}).expect("an engine");
    let started = std::time::Instant::now();
    drop(engine);
    assert!(
        started.elapsed() < cp_core::closing::PATIENCE * 3,
        "the drop has the same deadline as the deliberate close"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_loose_blob_is_collected_even_when_the_user_keeps_everything_for_ever() {
    let dir = aside("keeping-everything");
    let store = Store::open(&dir.join("history.db")).expect("a store");
    let blobs = store.blobs().expect("a blob store");
    let digest = blobs.put(b"nobody will claim me").expect("stored");
    let kept = cp_config::Config {
        keeps_days: None,
        images_quota_mb: None,
        ..Default::default()
    };
    let path = dir.join("config.toml");
    cp_config::write(&path, &kept).expect("written");
    assert_eq!(
        policy_of(&cp_config::read(&path).expect("read")),
        cp_store::Policy::default(),
        "«always» and «no limit» is the policy that asks for nothing"
    );
    let old = std::time::UNIX_EPOCH;
    let file = std::fs::File::options()
        .write(true)
        .open(blobs.where_it_is(&digest).expect("a real digest"))
        .expect("opened");
    file.set_modified(old).expect("aged");
    drop(file);

    sweep_as_kept(&store, &path, &dir.join("thumbs"));

    assert!(
        !blobs.exists(&digest),
        "a blob nobody references is nobody's, whatever the retention says"
    );
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_copy_with_nothing_readable_is_not_stored_as_an_empty_card() {
    let (_dir, store) = somewhere();
    let unread = [
        Payload::TooBig {
            size: 70 * 1024 * 1024,
        },
        Payload::Announced { size: None },
        Payload::Absent,
    ];
    for payload in unread {
        let item = Item {
            kind: None,
            formats: vec![Format {
                id: "public.tiff".into(),
                payload,
            }],
        };
        assert_eq!(keep(&store, &item, 1_000, None, None), None);
    }
    assert_eq!(keep(&store, &of_kind(Kind::Text), 1_000, None, None), None);
    assert_eq!(store.count().expect("counted"), 0);
}

#[test]
fn a_copy_with_one_readable_format_among_unread_ones_is_still_kept() {
    let (_dir, store) = somewhere();
    let item = Item {
        kind: Some(Kind::Image),
        formats: vec![
            Format {
                id: "public.tiff".into(),
                payload: Payload::TooBig {
                    size: 70 * 1024 * 1024,
                },
            },
            Format {
                id: SYNTHETIC_IMAGE.into(),
                payload: Payload::Inline(vec![0x89, b'P', b'N', b'G']),
            },
        ],
    };
    assert!(keep(&store, &item, 1_000, None, None).is_some());
    assert_eq!(store.count().expect("counted"), 1);
}

fn refuse_writes_to_the_queue(store: &Store) {
    store
        .raw()
        .execute_batch(
            "CREATE TRIGGER no_room_left BEFORE DELETE ON pending_work
             BEGIN SELECT RAISE(ABORT, 'disk full'); END;
             CREATE TRIGGER no_room_left_either BEFORE UPDATE ON pending_work
             BEGIN SELECT RAISE(ABORT, 'disk full'); END;",
        )
        .expect("trigger");
}

#[test]
fn an_errand_whose_outcome_cannot_be_written_backs_off_instead_of_spinning() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    keep(&store, &image(), 1_000, None, None).expect("stored");
    refuse_writes_to_the_queue(&store);
    assert!(
        !errand(&store, &thumbs, &unseen),
        "the job is still waiting and the loop must nap"
    );
}

#[test]
fn done_and_giving_up_say_whether_they_were_written() {
    let (_dir, store) = somewhere();
    let id = keep(&store, &image(), 1_000, None, None).expect("stored");
    assert!(give_up(&store, id, "thumb", "no luck", 1_000));
    refuse_writes_to_the_queue(&store);
    assert!(!give_up(&store, id, "thumb", "no luck", 1_000));
    assert!(!done(&store, id, "thumb"));
}

fn run_out(store: &Store, thumbs: &std::path::Path) {
    for _ in 0..8 {
        if !errand(store, thumbs, &unseen) {
            return;
        }
    }
}

fn waiting(store: &Store, job: &str) -> Vec<i64> {
    store
        .take_pending(job, crate::app::now_ms() + LATER * 1_000, 10)
        .expect("the queue")
}

#[test]
fn each_kind_of_errand_is_taken_and_leaves_its_queue() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let id = keep(&store, &text("nothing to measure"), 1_000, None, None).expect("stored");
    for job in ["ocr", "media", "folder"] {
        store.enqueue(id, job).expect("queued");
        assert!(
            errand(&store, &thumbs, &unseen),
            "the {job} errand was taken"
        );
        assert!(waiting(&store, job).is_empty(), "the {job} errand is over");
    }
}

#[test]
fn a_real_folder_is_counted_and_a_missing_one_waits_for_later() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let folder = dir.path().join("a folder");
    std::fs::create_dir(&folder).expect("folder");
    std::fs::write(folder.join("one"), b"1").expect("one");
    let here = folder.to_string_lossy().into_owned();
    let id = keep(&store, &files(&[&here]), 1_000, None, None).expect("stored");
    store.enqueue(id, "folder").expect("queued");
    run_out(&store, &thumbs);
    assert!(waiting(&store, "folder").is_empty());
    std::fs::remove_dir_all(&folder).expect("gone");
    store.enqueue(id, "folder").expect("queued again");
    run_out(&store, &thumbs);
    assert_eq!(
        waiting(&store, "folder"),
        [id],
        "a folder that is not there is tried later"
    );
}

#[test]
fn a_file_the_system_knows_nothing_about_is_measured_later() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let plain = dir.path().join("notes.txt");
    std::fs::write(&plain, b"just words").expect("file");
    let here = plain.to_string_lossy().into_owned();
    let id = keep(&store, &files(&[&here]), 1_000, None, None).expect("stored");
    store.enqueue(id, "media").expect("queued");
    assert!(errand(&store, &thumbs, &unseen));
}

#[test]
fn an_errand_that_keeps_failing_is_let_go_and_still_counts_as_written() {
    let (_dir, store) = somewhere();
    let id = keep(&store, &image(), 1_000, None, None).expect("stored");
    for _ in 0..12 {
        assert!(give_up(&store, id, "thumb", "never", 1_000));
    }
    assert!(
        waiting(&store, "thumb").is_empty(),
        "it is not tried for ever"
    );
}

#[test]
fn an_image_that_cannot_be_drawn_is_not_queued_again_by_the_next_launch() {
    let (_dir, store) = somewhere();
    let id = keep(&store, &image(), 1_000, None, None).expect("stored");
    assert_eq!(waiting(&store, "thumb"), vec![id], "it starts out queued");
    for _ in 0..Store::MAX_ATTEMPTS {
        assert!(give_up(&store, id, "thumb", "cannot be decoded", 0));
    }
    assert!(waiting(&store, "thumb").is_empty());

    catch_up(&store);

    assert!(
        !waiting(&store, "thumb").contains(&id),
        "a new launch must not bring back what was given up for good"
    );
}

#[test]
fn every_kind_of_errand_naps_when_its_outcome_cannot_be_written() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let id = keep(&store, &text("nothing to measure"), 1_000, None, None).expect("stored");
    for job in ["ocr", "media", "folder"] {
        store.enqueue(id, job).expect("queued");
    }
    refuse_writes_to_the_queue(&store);
    assert!(
        !errand(&store, &thumbs, &unseen),
        "the loop naps instead of spinning"
    );
}

#[test]
fn an_idle_engine_rests_instead_of_asking_the_store_over_and_over() {
    let dir = aside("idle");
    let store = Store::open(&dir.join("history.db")).expect("a store");
    let rest = Arc::new(Rest::new());
    let closing = rest.clone();
    let thumbs = dir.join("thumbs");
    let serving = std::thread::spawn(move || {
        serve(
            &store,
            &thumbs,
            &rest,
            &Asked::default(),
            Duration::from_secs(60),
            &unseen,
        )
    });
    std::thread::sleep(Duration::from_millis(600));
    closing.close();
    let rounds = serving.join().expect("the loop ended");
    assert!(rounds <= 2, "{rounds} rounds in 600 ms with nothing to do");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn work_that_arrives_wakes_an_engine_that_was_resting() {
    let dir = aside("woken");
    let store = Store::open(&dir.join("history.db")).expect("a store");
    let rest = Arc::new(Rest::new());
    let closing = rest.clone();
    let thumbs = dir.join("thumbs");
    let serving = std::thread::spawn(move || {
        serve(
            &store,
            &thumbs,
            &rest,
            &Asked::default(),
            Duration::from_secs(60),
            &unseen,
        )
    });
    std::thread::sleep(Duration::from_millis(200));
    closing.wake();
    std::thread::sleep(Duration::from_millis(200));
    closing.close();
    let rounds = serving.join().expect("the loop ended");
    assert!(
        rounds >= 2,
        "a wake has to make it look again, {rounds} rounds"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

fn denied() -> Option<Unreadable> {
    Some(Unreadable::Denied)
}

fn asking() -> Option<Unreadable> {
    Some(Unreadable::Asks)
}

fn readable() -> Option<Unreadable> {
    None
}

#[test]
fn only_a_kept_copy_goes_on_to_be_stored() {
    let mut notice = Notice::default();
    let item = text("kept");
    assert_eq!(
        taken(Captured::Kept(item.clone()), readable, &mut notice),
        Some((item, None))
    );
    for lost in [
        Captured::Refused(cp_core::formats::Refusal::Marked("Clipboard Viewer Ignore")),
        Captured::TooSlow,
        Captured::Busy,
        Captured::Superseded,
        Captured::Nothing,
    ] {
        assert_eq!(taken(lost, readable, &mut notice), None);
    }
}

#[test]
fn a_refused_read_is_told_once_and_cleared_when_reading_comes_back() {
    let mut notice = Notice::default();
    assert_eq!(taken(Captured::Nothing, denied, &mut notice), None);
    assert!(notice.told, "the refusal was told");
    assert_eq!(taken(Captured::Nothing, denied, &mut notice), None);
    assert!(taken(Captured::Kept(text("back")), readable, &mut notice).is_some());
    assert!(!notice.told, "reading again clears it");
    assert_eq!(taken(Captured::Nothing, asking, &mut notice), None);
    assert!(notice.asked, "asking is noted once");
}

fn unseen(_: i64) {}

fn without_text() -> Reader {
    Reader::new(|_| Ok(None), GIVES_UP_AFTER)
}

fn told(store: &Store, thumbs: &std::path::Path) -> Vec<i64> {
    let seen = std::cell::RefCell::new(Vec::new());
    for _ in 0..8 {
        if !errand(store, thumbs, &|id| seen.borrow_mut().push(id)) {
            break;
        }
    }
    seen.into_inner()
}

#[test]
fn a_thumbnail_that_lands_is_told_so_its_card_can_be_drawn_again() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let id = keep(&store, &drawn(600), 1_000, None, None).expect("stored");
    assert_eq!(told(&store, &thumbs), [id]);
}

fn changes_while_it_is_drawn(store: &Store) {
    store
        .raw()
        .execute_batch(&format!(
            "CREATE TEMP TRIGGER meanwhile BEFORE INSERT ON item_meta WHEN NEW.key = '{}'
             BEGIN UPDATE items SET content_hash = content_hash + 1 WHERE id = NEW.item_id; END;",
            crate::media::WIDTH
        ))
        .expect("a trigger");
}

fn stays_as_it_is(store: &Store) {
    store
        .raw()
        .execute_batch("DROP TRIGGER meanwhile;")
        .expect("dropped");
}

#[test]
fn a_thumbnail_of_what_the_copy_no_longer_holds_is_let_go_and_drawn_again() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let id = keep(&store, &drawn(600), 1_000, None, None).expect("stored");
    let seen = std::cell::Cell::new(0);
    let told = |_| seen.set(seen.get() + 1);

    changes_while_it_is_drawn(&store);
    assert!(errand(&store, &thumbs, &told));
    assert_eq!(store.thumb_path(id).expect("read"), None);
    assert!(!thumbs.join(format!("{id}.png")).exists());
    assert_eq!(stamp_of(&store, id), None);
    assert_eq!(seen.get(), 0, "nobody is told");
    assert_eq!(waiting(&store, "thumb"), [id]);

    stays_as_it_is(&store);
    assert!(errand(&store, &thumbs, &told));
    assert!(thumbs.join(format!("{id}.png")).exists());
    assert!(store.thumb_path(id).expect("read").is_some());
    assert_eq!(seen.get(), 1);
    assert!(waiting(&store, "thumb").is_empty());
}

#[test]
fn a_redraw_overtaken_by_a_change_never_leaves_the_card_without_its_file() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let id = keep(&store, &drawn(1_500), 1_000, None, None).expect("stored");
    run_sized(&store, &thumbs, 160);
    store.enqueue(id, cp_store::RETHUMB).expect("queued");

    changes_while_it_is_drawn(&store);
    assert!(errand_sized(
        &store,
        &thumbs,
        &unseen,
        768,
        &mut without_text()
    ));
    let kept = store.thumb_path(id).expect("read").expect("a thumbnail");
    assert!(std::path::Path::new(&kept).exists());
    assert_eq!(stamp_of(&store, id), Some("160".into()));
    assert_eq!(waiting(&store, cp_store::RETHUMB), [id]);
}

#[test]
fn a_thumbnail_that_cannot_be_drawn_tells_nobody() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    keep(&store, &image(), 1_000, None, None).expect("stored");
    assert!(told(&store, &thumbs).is_empty());
}

#[test]
fn a_counted_folder_is_told_and_a_missing_one_is_not() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let folder = dir.path().join("counted");
    std::fs::create_dir(&folder).expect("folder");
    let here = folder.to_string_lossy().into_owned();
    let id = keep(&store, &files(&[&here]), 1_000, None, None).expect("stored");
    store.enqueue(id, "folder").expect("queued");
    assert!(told(&store, &thumbs).contains(&id));
    std::fs::remove_dir_all(&folder).expect("gone");
    store.enqueue(id, "folder").expect("queued again");
    assert!(told(&store, &thumbs).is_empty());
}

#[test]
fn a_write_given_up_is_handed_back_to_the_watcher() {
    let dir = aside("abandoning");
    let engine = Engine::start(&dir.join("history.db"), |_, _, _| {}, |_| {}).expect("an engine");
    let _ = engine.writing();
    assert!(
        engine.abandoned(),
        "giving a write up needs no clipboard, only the watcher"
    );
    drop(engine);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn only_a_clip_that_holds_files_is_worth_counting() {
    assert_eq!(files_worth_counting(0), None);
    assert_eq!(files_worth_counting(1), Some(1));
    assert_eq!(files_worth_counting(5), Some(5));
}

fn never() -> bool {
    false
}

fn always() -> bool {
    true
}

#[test]
fn a_private_copy_goes_on_to_be_stored_as_private() {
    let mut notice = Notice::default();
    let item = text("private");
    assert_eq!(
        taken(
            Captured::Private(item.clone(), Some(77)),
            readable,
            &mut notice
        ),
        Some((item, Some(Some(77))))
    );
}

#[test]
fn a_private_copy_with_no_known_owner_is_still_stored_as_private() {
    let mut notice = Notice::default();
    let item = text("private");
    assert_eq!(
        taken(Captured::Private(item.clone(), None), readable, &mut notice),
        Some((item, Some(None)))
    );
}

#[test]
fn a_declined_copy_is_left_alone_unless_private_windows_are_kept() {
    let declined = Captured::Refused(Refusal::Declined("CanIncludeInClipboardHistory"));
    assert_eq!(
        privately_if_asked(declined.clone(), never),
        declined,
        "the setting is off"
    );
}

#[test]
fn a_marked_copy_stays_refused_even_when_private_windows_are_kept() {
    let marked = Captured::Refused(Refusal::Marked("Clipboard Viewer Ignore"));
    assert_eq!(privately_if_asked(marked.clone(), always), marked);
    assert_eq!(
        privately_if_asked(Captured::Nothing, always),
        Captured::Nothing
    );
}

#[test]
fn a_private_copy_is_stored_with_its_mark() {
    let (_dir, store) = somewhere();
    let id = keep(
        &store,
        &text("closed"),
        1_000,
        None,
        Some((None, cp_config::PrivateFor::TwelveHours)),
    )
    .expect("stored");
    assert!(store.is_private(id).expect("read"));
}

#[test]
fn the_same_text_copied_outside_a_private_window_promotes_the_private_item() {
    let (_dir, store) = somewhere();
    let secret = keep(
        &store,
        &text("shared"),
        1_000,
        None,
        Some((None, cp_config::PrivateFor::TwelveHours)),
    )
    .expect("stored");
    let open = keep(&store, &text("shared"), 2_000, None, None).expect("stored");
    assert_eq!(secret, open);
    assert!(!store.is_private(secret).expect("read"));
    assert_eq!(store.count().expect("counted"), 1);
}

#[test]
fn the_same_text_copied_in_a_private_window_reuses_the_regular_item_and_leaves_it_regular() {
    let (_dir, store) = somewhere();
    let open = keep(&store, &text("shared"), 1_000, None, None).expect("stored");
    let secret = keep(
        &store,
        &text("shared"),
        2_000,
        None,
        Some((Some("1:2:3"), cp_config::PrivateFor::TwelveHours)),
    )
    .expect("recognised");
    assert_eq!(open, secret);
    assert!(!store.is_private(open).expect("read"));
    assert_eq!(
        store.meta(open, cp_store::PRIVATE_WINDOW).expect("read"),
        None
    );
    assert_eq!(store.count().expect("counted"), 1);
}

#[test]
fn a_private_copy_remembers_the_window_it_came_from() {
    let (_dir, store) = somewhere();
    let id = keep(
        &store,
        &text("closed"),
        1_000,
        None,
        Some((Some("1:2:3"), cp_config::PrivateFor::TwelveHours)),
    )
    .expect("stored");
    assert_eq!(
        store.meta(id, cp_store::PRIVATE_WINDOW).expect("read"),
        Some("1:2:3".into())
    );
}

#[test]
fn a_private_copy_repeated_in_a_private_window_is_reactivated_not_duplicated() {
    let (_dir, store) = somewhere();
    let first = keep(
        &store,
        &text("shared"),
        1_000,
        None,
        Some((Some("1:2:3"), cp_config::PrivateFor::TwelveHours)),
    )
    .expect("stored");
    let again = keep(
        &store,
        &text("shared"),
        2_000,
        None,
        Some((Some("1:2:3"), cp_config::PrivateFor::TwelveHours)),
    )
    .expect("again");
    assert_eq!(first, again);
    assert!(store.is_private(first).expect("read"));
    assert_eq!(store.count().expect("counted"), 1);
}

#[test]
fn a_private_repeat_in_another_window_moves_the_tie_to_that_window() {
    let (_dir, store) = somewhere();
    let first = keep(
        &store,
        &text("shared"),
        1000,
        None,
        Some((Some("1:2:3"), cp_config::PrivateFor::TwelveHours)),
    )
    .expect("stored");
    let again = keep(
        &store,
        &text("shared"),
        2000,
        None,
        Some((Some("4:5:6"), cp_config::PrivateFor::TwelveHours)),
    )
    .expect("again");
    assert_eq!(first, again);
    assert_eq!(
        store.meta(first, cp_store::PRIVATE_WINDOW).expect("read"),
        Some("4:5:6".into())
    );
}

#[test]
fn a_private_repeat_with_no_window_keeps_the_old_tie() {
    let (_dir, store) = somewhere();
    let first = keep(
        &store,
        &text("shared"),
        1000,
        None,
        Some((Some("1:2:3"), cp_config::PrivateFor::TwelveHours)),
    )
    .expect("stored");
    let again = keep(
        &store,
        &text("shared"),
        2000,
        None,
        Some((None, cp_config::PrivateFor::TwelveHours)),
    )
    .expect("again");
    assert_eq!(first, again);
    assert_eq!(
        store.meta(first, cp_store::PRIVATE_WINDOW).expect("read"),
        Some("1:2:3".into())
    );
}

#[test]
fn a_regular_repeat_of_a_tied_private_item_drops_both_marks() {
    let (_dir, store) = somewhere();
    let first = keep(
        &store,
        &text("shared"),
        1000,
        None,
        Some((Some("1:2:3"), cp_config::PrivateFor::TwelveHours)),
    )
    .expect("stored");
    let again = keep(&store, &text("shared"), 2_000, None, None).expect("again");
    assert_eq!(first, again);
    assert!(!store.is_private(first).expect("read"));
    assert_eq!(
        store.meta(first, cp_store::PRIVATE_WINDOW).expect("read"),
        None
    );
}

#[test]
fn a_private_repeat_rises_without_resetting_its_clock() {
    let (_dir, store) = somewhere();
    let first = keep(
        &store,
        &text("shared"),
        1_000,
        None,
        Some((None, cp_config::PrivateFor::TwelveHours)),
    )
    .expect("stored");
    let again = keep(
        &store,
        &text("shared"),
        5_000,
        None,
        Some((None, cp_config::PrivateFor::TwelveHours)),
    )
    .expect("recognised");
    assert_eq!(first, again);
    assert_eq!(
        store.meta(first, cp_store::PRIVATE).expect("read"),
        Some("1000".into())
    );
}

#[test]
fn a_private_repeat_after_its_time_is_a_fresh_item() {
    let (_dir, store) = somewhere();
    keep(
        &store,
        &text("late"),
        1_000,
        None,
        Some((None, cp_config::PrivateFor::TwelveHours)),
    )
    .expect("stored");
    let later = 1_000 + cp_store::PRIVATE_FOR + 1;
    let again = keep(
        &store,
        &text("late"),
        later,
        None,
        Some((None, cp_config::PrivateFor::TwelveHours)),
    )
    .expect("stored again");
    assert_eq!(store.count().expect("counted"), 1);
    assert_eq!(
        store.meta(again, cp_store::PRIVATE).expect("read"),
        Some(later.to_string())
    );
}

fn run_sized(store: &Store, thumbs: &std::path::Path, side: u32) -> Vec<i64> {
    let seen = std::cell::RefCell::new(Vec::new());
    let mut reader = without_text();
    for _ in 0..16 {
        if !errand_sized(
            store,
            thumbs,
            &|id| seen.borrow_mut().push(id),
            side,
            &mut reader,
        ) {
            break;
        }
    }
    seen.into_inner()
}

fn longest_side_of(store: &Store, id: i64) -> u32 {
    let made = store
        .thumb_path(id)
        .expect("looked up")
        .expect("a thumbnail");
    let size = cp_core::thumbnail::size_of(&std::fs::read(made).expect("read")).expect("a size");
    size.width.max(size.height)
}

fn stamp_of(store: &Store, id: i64) -> Option<String> {
    store.meta(id, cp_store::THUMB_SIDE).expect("meta")
}

fn parts_in(thumbs: &std::path::Path) -> usize {
    std::fs::read_dir(thumbs)
        .expect("the folder")
        .filter_map(Result::ok)
        .filter(|one| one.file_name().to_string_lossy().ends_with(".part"))
        .count()
}

#[test]
fn a_picture_is_drawn_no_larger_than_the_side_asked_and_stamped_with_it() {
    for side in [160, 768] {
        let (dir, store) = somewhere();
        let thumbs = dir.path().join("thumbs");
        let id = keep(&store, &drawn(1_500), 1_000, None, None).expect("stored");
        assert_eq!(run_sized(&store, &thumbs, side), [id]);
        let longest = longest_side_of(&store, id);
        assert!(longest <= side, "{longest} is over {side}");
        assert!(longest > side / 2, "{longest} is far under {side}");
        assert_eq!(stamp_of(&store, id), Some(side.to_string()));
    }
}

#[test]
fn a_new_side_redraws_the_thumbnails_already_there_in_the_background() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let id = keep(&store, &drawn(1_500), 1_000, None, None).expect("stored");
    run_sized(&store, &thumbs, 160);
    let small = longest_side_of(&store, id);
    assert_eq!(sized_as(&store, Some(160), 768), Some(768));
    assert_eq!(waiting(&store, cp_store::RETHUMB), [id]);
    assert_eq!(run_sized(&store, &thumbs, 768), [id]);
    assert!(
        longest_side_of(&store, id) > small,
        "the file was overwritten"
    );
    assert!(longest_side_of(&store, id) <= 768);
    assert_eq!(stamp_of(&store, id), Some("768".into()));
    assert_eq!(parts_in(&thumbs), 0, "no half-written file is left");
    assert!(waiting(&store, cp_store::RETHUMB).is_empty());
}

#[test]
fn the_same_side_as_before_queues_nothing() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    keep(&store, &drawn(600), 1_000, None, None).expect("stored");
    run_sized(&store, &thumbs, 256);
    assert_eq!(sized_as(&store, Some(256), 256), Some(256));
    assert!(waiting(&store, cp_store::RETHUMB).is_empty());
}

#[test]
fn a_redraw_whose_stamp_already_matches_only_leaves_the_queue() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let id = keep(&store, &drawn(1_500), 1_000, None, None).expect("stored");
    run_sized(&store, &thumbs, 160);
    let made = std::fs::metadata(store.thumb_path(id).expect("p").expect("p")).expect("meta");
    store.enqueue(id, cp_store::RETHUMB).expect("queued");
    assert!(run_sized(&store, &thumbs, 160).is_empty(), "nobody is told");
    assert!(waiting(&store, cp_store::RETHUMB).is_empty());
    let after = std::fs::metadata(store.thumb_path(id).expect("p").expect("p")).expect("meta");
    assert_eq!(made.modified().expect("t"), after.modified().expect("t"));
}

#[test]
fn a_redraw_waits_until_the_rest_of_the_work_is_done() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let id = keep(&store, &drawn(1_500), 1_000, None, None).expect("stored");
    run_sized(&store, &thumbs, 160);
    let other = keep(&store, &text("to read"), 2_000, None, None).expect("stored");
    store.enqueue(id, cp_store::RETHUMB).expect("queued");
    store.enqueue(other, "ocr").expect("queued");
    assert!(errand_sized(
        &store,
        &thumbs,
        &unseen,
        768,
        &mut without_text()
    ));
    assert!(waiting(&store, "ocr").is_empty(), "the reading came first");
    assert_eq!(
        waiting(&store, cp_store::RETHUMB),
        [id],
        "the redraw waited"
    );
    assert_eq!(stamp_of(&store, id), Some("160".into()));
    assert!(errand_sized(
        &store,
        &thumbs,
        &unseen,
        768,
        &mut without_text()
    ));
    assert!(waiting(&store, cp_store::RETHUMB).is_empty());
    assert_eq!(stamp_of(&store, id), Some("768".into()));
}

#[test]
fn a_redraw_that_keeps_failing_is_stamped_and_keeps_the_thumbnail_it_had() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let id = keep(&store, &image(), 1_000, None, None).expect("stored");
    store.work_done(id, "thumb").expect("cleared");
    store.set_thumb(id, Some("old.png"), 1_000).expect("thumb");
    store.enqueue(id, cp_store::RETHUMB).expect("queued");
    for _ in 0..cp_store::Store::MAX_ATTEMPTS {
        assert_eq!(
            stamp_of(&store, id),
            None,
            "not stamped before the last try"
        );
        store
            .raw()
            .execute("UPDATE pending_work SET not_before = 0", [])
            .expect("due");
        assert!(run_sized(&store, &thumbs, 160).is_empty());
    }
    assert_eq!(stamp_of(&store, id), Some("160".into()));
    assert!(waiting(&store, cp_store::RETHUMB).is_empty());
    assert_eq!(store.thumb_path(id).expect("p").as_deref(), Some("old.png"));
    assert_eq!(store.queue_rethumbs(160, 256).expect("queued"), 0);
}

#[test]
fn the_medium_side_is_the_one_every_thumbnail_was_drawn_at_before() {
    assert_eq!(
        cp_config::ThumbQuality::Medium.side(),
        cp_core::thumbnail::MAX_SIDE
    );
}

#[test]
fn a_first_copy_is_kept_as_new() {
    let (_dir, store) = somewhere();
    let kept = super::keep(&store, &text("first time here"), 1_000, None, None).expect("stored");
    assert!(kept.new);
}

#[test]
fn the_same_content_copied_again_is_the_same_item_and_not_new() {
    let (_dir, store) = somewhere();
    let first = super::keep(&store, &text("copied twice"), 1_000, None, None).expect("stored");
    let again = super::keep(&store, &text("copied twice"), 2_000, None, None).expect("stored");
    assert_eq!(again.id, first.id);
    assert!(first.new);
    assert!(!again.new);
}

type Said = std::cell::RefCell<Vec<(i64, bool)>>;

fn tell(said: &Said, id: i64, copied: Option<Copied>) {
    said.borrow_mut().push((id, copied.is_some()));
}

#[test]
fn a_copy_marked_a_moment_late_is_deleted_and_told_once_as_gone() {
    let (_dir, store) = somewhere();
    let id = keep(&store, &text("a password"), 1_000, None, None).expect("stored");
    let said = Said::default();
    let withdrawn = withdrawn_if_marked(
        &store,
        id,
        Late::Marked(Refusal::Marked("org.nspasteboard.ConcealedType")),
        2_000,
        &|id, copied, _| tell(&said, id, copied),
    );
    assert!(withdrawn);
    assert_eq!(store.item(id).expect("read"), None);
    assert_eq!(*said.borrow(), vec![(id, false)]);
}

#[test]
fn a_copy_that_was_only_moved_quiet_or_stopped_stays_and_nobody_is_told() {
    let (_dir, store) = somewhere();
    let id = keep(&store, &text("a plain note"), 1_000, None, None).expect("stored");
    let said = Said::default();
    for late in [Late::Moved, Late::Quiet, Late::Stopped] {
        let withdrawn = withdrawn_if_marked(&store, id, late, 2_000, &|id, copied, _| {
            tell(&said, id, copied)
        });
        assert!(!withdrawn);
    }
    assert!(store.item(id).expect("read").is_some());
    assert!(said.borrow().is_empty());
}

#[test]
fn the_other_copies_stay_when_one_is_taken_back_out() {
    let (_dir, store) = somewhere();
    let safe = keep(&store, &text("a note to keep"), 1_000, None, None).expect("stored");
    let secret = keep(&store, &text("a password"), 1_500, None, None).expect("stored");
    withdrawn_if_marked(
        &store,
        secret,
        Late::Marked(Refusal::Marked("org.nspasteboard.ConcealedType")),
        2_000,
        &|_, _, _| {},
    );
    assert!(store.item(safe).expect("read").is_some());
    assert_eq!(store.item(secret).expect("read"), None);
}

fn watch(id: i64) -> Watch {
    Watch { id, at: id * 10 }
}

#[test]
fn only_the_newest_of_several_queued_watches_is_looked_at() {
    let (sender, heard) = mpsc::channel();
    for id in 1..=4 {
        sender.send(watch(id)).expect("queued");
    }
    drop(sender);
    let rest = Rest::new();
    let seen = std::cell::RefCell::new(Vec::new());
    let withdrawn = linger(&heard, &rest, |one| {
        seen.borrow_mut().push(one);
        false
    });
    assert_eq!(*seen.borrow(), vec![watch(4)]);
    assert_eq!(withdrawn, 0);
}

#[test]
fn the_withdrawals_are_counted_and_the_loop_ends_when_the_sender_is_dropped() {
    let (sender, heard) = mpsc::channel();
    let rest = Rest::new();
    let feeder = std::thread::spawn(move || {
        for id in 1..=3 {
            sender.send(watch(id)).expect("queued");
            std::thread::sleep(Duration::from_millis(60));
        }
    });
    let withdrawn = linger(&heard, &rest, |one| one.id != 2);
    feeder.join().expect("fed");
    assert_eq!(withdrawn, 2);
}

#[test]
fn the_loop_ends_at_once_when_the_rest_is_closed() {
    let (sender, heard) = mpsc::channel();
    let rest = Rest::new();
    sender.send(watch(1)).expect("queued");
    rest.close();
    let called = std::cell::Cell::new(false);
    let withdrawn = linger(&heard, &rest, |_| {
        called.set(true);
        true
    });
    assert_eq!(withdrawn, 0);
    assert!(!called.get());
    drop(sender);
}

#[test]
fn the_loop_ends_after_a_watch_that_closes_the_rest() {
    let (sender, heard) = mpsc::channel();
    let rest = Rest::new();
    sender.send(watch(1)).expect("queued");
    let withdrawn = linger(&heard, &rest, |_| {
        rest.close();
        true
    });
    assert_eq!(withdrawn, 1);
    drop(sender);
}

fn wide(text: &str, nuls: usize) -> Vec<u8> {
    let mut bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    bytes.extend(std::iter::repeat_n(0u8, nuls * 2));
    bytes
}

fn formatted(text: &[u8], html: Option<&str>) -> Item {
    let mut formats = Vec::new();
    if let Some(html) = html {
        formats.push(Format {
            id: "HTML Format".into(),
            payload: Payload::Inline(html.as_bytes().to_vec()),
        });
    }
    formats.push(Format {
        id: "CF_UNICODETEXT".into(),
        payload: Payload::Inline(text.to_vec()),
    });
    Item {
        kind: Some(Kind::Text),
        formats,
    }
}

fn html_of(store: &Store, id: i64) -> Option<String> {
    store
        .payload_of(id, "HTML Format")
        .expect("read")
        .map(|bytes| String::from_utf8(bytes).expect("utf8"))
}

#[test]
fn a_plain_copy_of_a_rich_card_raises_it_and_keeps_its_html() {
    let (_dir, store) = somewhere();
    let text = wide("Informe", 1);
    let first = keep(
        &store,
        &formatted(&text, Some("<b>Informe</b>")),
        1_000,
        None,
        None,
    )
    .expect("stored");
    let again = keep(&store, &formatted(&text, None), 2_000, None, None).expect("recognised");
    assert_eq!(first, again);
    assert_eq!(store.count().expect("counted"), 1);
    assert_eq!(html_of(&store, first).as_deref(), Some("<b>Informe</b>"));
}

#[test]
fn a_rich_copy_with_other_html_replaces_the_html_of_the_same_card() {
    let (_dir, store) = somewhere();
    let text = wide("Informe", 1);
    let first = keep(
        &store,
        &formatted(&text, Some("<b>Informe</b>")),
        1_000,
        None,
        None,
    )
    .expect("stored");
    let again = keep(
        &store,
        &formatted(&text, Some("<i>Informe</i>")),
        2_000,
        None,
        None,
    )
    .expect("recognised");
    assert_eq!(first, again);
    assert_eq!(store.count().expect("counted"), 1);
    assert_eq!(html_of(&store, first).as_deref(), Some("<i>Informe</i>"));
}

#[test]
fn a_rich_copy_of_a_plain_card_adds_the_html_to_it() {
    let (_dir, store) = somewhere();
    let text = wide("Informe", 1);
    let first = keep(&store, &formatted(&text, None), 1_000, None, None).expect("stored");
    assert_eq!(html_of(&store, first), None);
    let again = keep(
        &store,
        &formatted(&text, Some("<b>Informe</b>")),
        2_000,
        None,
        None,
    )
    .expect("recognised");
    assert_eq!(first, again);
    assert_eq!(store.count().expect("counted"), 1);
    assert_eq!(html_of(&store, first).as_deref(), Some("<b>Informe</b>"));
}

#[test]
fn explorer_rewriting_the_text_with_an_extra_terminator_is_one_card_and_writes_nothing() {
    let (_dir, store) = somewhere();
    let html = "Version:0.9\r\n<b>Informe trimestral final</b>";
    let chrome = |text: Vec<u8>| Item {
        kind: Some(Kind::Text),
        formats: vec![
            Format {
                id: "HTML Format".into(),
                payload: Payload::Inline(html.as_bytes().to_vec()),
            },
            Format {
                id: "CF_UNICODETEXT".into(),
                payload: Payload::Inline(text),
            },
            Format {
                id: "Chromium internal source URL".into(),
                payload: Payload::Inline(b"https://example.com/".to_vec()),
            },
        ],
    };
    let first = keep(
        &store,
        &chrome(wide("Informe trimestral final", 1)),
        1_000,
        Some("msedge"),
        None,
    )
    .expect("stored");
    let again = keep(
        &store,
        &chrome(wide("Informe trimestral final", 2)),
        2_000,
        Some("explorer"),
        None,
    )
    .expect("recognised");
    assert_eq!(first, again);
    assert_eq!(store.count().expect("counted"), 1);
    let kept = store.item(first).expect("read").expect("there");
    assert_eq!(
        kept.format("CF_UNICODETEXT")
            .map(|format| format.payload.size()),
        Some(Some(50)),
        "the stored text is the one first copied, nothing was rewritten"
    );
    assert!(kept.format("Chromium internal source URL").is_some());
    assert_eq!(html_of(&store, first).as_deref(), Some(html));
}

#[test]
fn another_text_with_the_same_html_is_another_card() {
    let (_dir, store) = somewhere();
    keep(
        &store,
        &formatted(&wide("uno", 1), Some("<b>x</b>")),
        1_000,
        None,
        None,
    )
    .expect("stored");
    keep(
        &store,
        &formatted(&wide("dos", 1), Some("<b>x</b>")),
        2_000,
        None,
        None,
    )
    .expect("stored");
    assert_eq!(store.count().expect("counted"), 2);
}

fn rich_with_rtf(text: &[u8], html: Option<&str>, rtf: Option<&str>) -> Item {
    let mut item = formatted(text, html);
    if let Some(rtf) = rtf {
        item.formats.push(Format {
            id: "Rich Text Format".into(),
            payload: Payload::Inline(rtf.as_bytes().to_vec()),
        });
    }
    item
}

fn rtf_of(store: &Store, id: i64) -> Option<String> {
    store
        .payload_of(id, "Rich Text Format")
        .expect("read")
        .map(|bytes| String::from_utf8(bytes).expect("utf8"))
}

fn updated_formats(store: &Store, id: i64) -> Vec<(String, Option<i64>)> {
    let mut formats: Vec<_> = store
        .item(id)
        .expect("read")
        .expect("there")
        .formats
        .into_iter()
        .map(|format| (format.id, format.payload.size().map(|size| size as i64)))
        .collect();
    formats.sort();
    formats
}

#[test]
fn the_same_html_without_its_rtf_keeps_the_rtf_and_rewrites_nothing() {
    let (_dir, store) = somewhere();
    let text = wide("Informe", 1);
    let first = keep(
        &store,
        &rich_with_rtf(&text, Some("<b>x</b>"), Some("{\\rtf1 x}")),
        1_000,
        None,
        None,
    )
    .expect("stored");
    let before = updated_formats(&store, first);
    let again = keep(
        &store,
        &rich_with_rtf(&text, Some("<b>x</b>"), None),
        2_000,
        None,
        None,
    )
    .expect("recognised");
    assert_eq!(first, again);
    assert_eq!(store.count().expect("counted"), 1);
    assert_eq!(rtf_of(&store, first).as_deref(), Some("{\\rtf1 x}"));
    assert_eq!(updated_formats(&store, first), before);
}

#[test]
fn an_rtf_that_differs_only_in_its_rsid_rewrites_nothing() {
    let (_dir, store) = somewhere();
    let text = wide("Informe", 1);
    let first = keep(
        &store,
        &rich_with_rtf(&text, Some("<b>x</b>"), Some("{\\rtf1 \\rsid1 x}")),
        1_000,
        None,
        None,
    )
    .expect("stored");
    keep(
        &store,
        &rich_with_rtf(&text, Some("<b>x</b>"), Some("{\\rtf1 \\rsid22 x}")),
        2_000,
        None,
        None,
    )
    .expect("recognised");
    assert_eq!(store.count().expect("counted"), 1);
    assert_eq!(rtf_of(&store, first).as_deref(), Some("{\\rtf1 \\rsid1 x}"));
}

#[test]
fn a_private_copy_with_other_html_leaves_the_regular_card_as_it_was() {
    let (_dir, store) = somewhere();
    let text = wide("Informe", 1);
    let first = keep(
        &store,
        &formatted(&text, Some("<b>open</b>")),
        1_000,
        None,
        None,
    )
    .expect("stored");
    let again = keep(
        &store,
        &formatted(&text, Some("<i>secret</i>")),
        2_000,
        None,
        Some((None, cp_config::PrivateFor::TwelveHours)),
    )
    .expect("recognised");
    assert_eq!(first, again);
    assert_eq!(store.count().expect("counted"), 1);
    assert_eq!(html_of(&store, first).as_deref(), Some("<b>open</b>"));
    assert!(!store.is_private(first).expect("read"));
}

#[test]
fn an_open_plain_copy_over_a_private_card_leaves_it_regular_with_the_open_formats() {
    let (_dir, store) = somewhere();
    let text = wide("Informe", 1);
    let first = keep(
        &store,
        &formatted(&text, Some("<i>secret</i>")),
        1_000,
        None,
        Some((None, cp_config::PrivateFor::TwelveHours)),
    )
    .expect("stored");
    assert!(store.is_private(first).expect("read"));
    let again = keep(&store, &formatted(&text, None), 2_000, None, None).expect("recognised");
    assert_eq!(first, again);
    assert_eq!(store.count().expect("counted"), 1);
    assert!(!store.is_private(first).expect("read"));
    assert_eq!(html_of(&store, first), None);
    assert_eq!(
        updated_formats(&store, first)
            .into_iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>(),
        ["CF_UNICODETEXT"]
    );
}

#[test]
fn a_repeated_image_is_not_restyled() {
    let (_dir, store) = somewhere();
    let picture = |extra: &[u8]| Item {
        kind: Some(Kind::Image),
        formats: vec![
            Format {
                id: "public.png".into(),
                payload: Payload::Inline(vec![1, 2, 3]),
            },
            Format {
                id: "public.utf8-plain-text".into(),
                payload: Payload::Inline(b"caption".to_vec()),
            },
            Format {
                id: "HTML Format".into(),
                payload: Payload::Inline(extra.to_vec()),
            },
        ],
    };
    let first = keep(&store, &picture(b"<img>"), 1_000, None, None).expect("stored");
    let before = updated_formats(&store, first);
    let again = keep(&store, &picture(b"<img>"), 2_000, None, None).expect("recognised");
    assert_eq!(first, again);
    assert_eq!(updated_formats(&store, first), before);
    assert_eq!(html_of(&store, first).as_deref(), Some("<img>"));
}

#[test]
fn what_a_copy_may_do_to_the_card_it_matches_depends_on_privacy() {
    assert_eq!(Restyle::for_copy(false, true), Restyle::Never);
    assert_eq!(Restyle::for_copy(true, false), Restyle::Whole);
    assert_eq!(
        Restyle::for_copy(false, false),
        Restyle::IfItBringsNewStyles
    );
    assert_eq!(Restyle::for_copy(true, true), Restyle::IfItBringsNewStyles);
}

fn a_bitmap_header(width: i32, height: i32) -> Vec<u8> {
    let mut bmp = Vec::new();
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&58u32.to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&54u32.to_le_bytes());
    bmp.extend_from_slice(&40u32.to_le_bytes());
    bmp.extend_from_slice(&width.to_le_bytes());
    bmp.extend_from_slice(&height.to_le_bytes());
    bmp.extend_from_slice(&1u16.to_le_bytes());
    bmp.extend_from_slice(&24u16.to_le_bytes());
    bmp.extend_from_slice(&[0u8; 24]);
    bmp.extend_from_slice(&[0u8; 4]);
    bmp
}

#[test]
fn a_picture_too_large_to_unpack_is_not_read() {
    let wide = a_bitmap_header(40_000, 40_000);
    assert_eq!(
        cp_core::thumbnail::size_of(&wide).map(|sides| (sides.width, sides.height)),
        Some((40_000, 40_000)),
        "the header alone says how large it is"
    );
    assert!(too_many_pixels(&wide));
    assert!(!too_many_pixels(&a_bitmap_header(8_000, 8_000)));
    assert!(
        !too_many_pixels(b"not a picture"),
        "what cannot be measured passes"
    );

    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("huge.bmp");
    std::fs::write(&path, &wide).expect("written");
    assert_eq!(image_file(&path), None);
    let small = dir.path().join("small.bmp");
    std::fs::write(&small, a_bitmap_header(1, 1)).expect("written");
    assert!(image_file(&small).is_some());
}

#[test]
fn a_file_is_read_only_when_it_is_a_small_real_one() {
    let dir = tempfile::tempdir().expect("a folder");
    let small = dir.path().join("small.png");
    std::fs::write(&small, [1u8, 2, 3]).expect("written");
    let empty = dir.path().join("empty.png");
    std::fs::write(&empty, []).expect("written");

    assert_eq!(image_file(&small), Some(vec![1, 2, 3]));
    assert_eq!(image_file(&empty), None, "nothing inside");
    assert_eq!(image_file(dir.path()), None, "a folder is not a picture");
    assert_eq!(image_file(&dir.path().join("missing.png")), None);
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn a_picture_file(kind: Kind, path: &std::path::Path) -> Item {
    Item {
        kind: Some(kind),
        ..files(&[path.to_str().expect("utf8 path")])
    }
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
#[test]
fn an_image_file_is_read_from_disk_and_other_files_are_not() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("shot.png");
    std::fs::write(&path, [9u8, 8, 7]).expect("written");

    let image = a_picture_file(Kind::Image, &path);
    assert_eq!(
        image_to_read(&image).ok().flatten().as_deref(),
        Some(&[9u8, 8, 7][..])
    );
    assert!(
        image_to_read(&a_picture_file(Kind::File, &path)).is_ok_and(|read| read.is_none()),
        "a file that is not an image is not read"
    );
    let missing = a_picture_file(Kind::Image, &dir.path().join("gone.png"));
    assert!(image_to_read(&missing).is_ok_and(|read| read.is_none()));
}

#[test]
fn the_pixels_on_the_clipboard_come_before_any_file() {
    let item = image();
    assert_eq!(
        image_to_read(&item).ok().flatten().as_deref(),
        Some(&[0x89, b'P', b'N', b'G'][..])
    );
    assert!(image_to_read(&text("words")).is_ok_and(|read| read.is_none()));
}

#[test]
fn an_image_that_was_read_is_stamped_and_leaves_the_queue() {
    if !here::ocr_available() {
        return;
    }
    let (_dir, store) = somewhere();
    let id = keep(&store, &image(), 1_000, None, None).expect("stored");
    assert_eq!(store.meta(id, cp_store::OCR_ROUND).expect("meta"), None);

    assert!(read_out(&store, id, 1_000, &mut without_text()));

    assert_eq!(
        store
            .meta(id, cp_store::OCR_ROUND)
            .expect("meta")
            .as_deref(),
        Some(OCR_ROUND)
    );
    assert!(waiting(&store, "ocr").is_empty());
}

#[test]
fn an_image_never_read_is_queued_once_at_launch_and_not_again_after() {
    if !here::ocr_available() {
        return;
    }
    let (_dir, store) = somewhere();
    let id = keep(&store, &image(), 1_000, None, None).expect("stored");
    assert!(
        store
            .take_pending("ocr", crate::app::now_ms() + LATER * 1_000, 10)
            .expect("the queue")
            .contains(&id)
    );
    store.work_done(id, "ocr").expect("taken off");
    assert!(waiting(&store, "ocr").is_empty());

    unread_again(&store);
    assert_eq!(waiting(&store, "ocr"), vec![id], "it was never read");

    assert!(read_out(&store, id, 2_000, &mut without_text()));
    catch_up(&store);
    assert!(
        waiting(&store, "ocr").is_empty(),
        "what was read in this round is left alone"
    );
}

fn noted_during(work: impl FnOnce()) -> String {
    crate::note::heard_during(work)
}

fn by_hand() -> Engine {
    Engine {
        watching: here::watch_start(|| {}),
        rest: Arc::new(Rest::new()),
        asked: Arc::new(Asked::default()),
        errands: std::sync::Mutex::new(None),
        lingering: std::sync::Mutex::new(None),
        shots: None,
    }
}

fn eventually(what: &str, mut done: impl FnMut() -> bool) {
    let until = std::time::Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(std::time::Instant::now() < until, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(25));
    }
}

#[cfg(target_os = "windows")]
fn the_clipboard_answers() -> bool {
    cp_win_sys::permissions::Readiness::probe().can_watch()
}

#[cfg(target_os = "macos")]
fn the_clipboard_answers() -> bool {
    true
}

#[test]
fn the_engine_tells_what_its_watcher_can_tell() {
    let engine = by_hand();
    eventually(
        "both ends of a write told what the clipboard answers",
        || {
            let answers = the_clipboard_answers();
            engine.writing() == answers && engine.ours() == answers
        },
    );
    assert!(engine.abandoned());
}

#[test]
fn closing_the_engine_closes_its_rest_and_says_nothing_when_all_went_well() {
    let engine = by_hand();
    assert!(!engine.rest.closed());
    let said = noted_during(|| engine.close());
    assert!(engine.rest.closed());
    assert!(!said.contains("would not stop"), "{said}");
    assert!(!said.contains("could not be reached"), "{said}");
}

#[test]
fn waking_the_engine_wakes_whoever_rests_with_it() {
    let engine = by_hand();
    engine.wake();
    let started = std::time::Instant::now();
    assert!(engine.rest.rest(Duration::from_secs(30)));
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn dropping_the_engine_closes_its_rest() {
    let engine = by_hand();
    let rest = engine.rest.clone();
    drop(engine);
    assert!(rest.closed());
}

#[test]
fn an_engine_that_is_up_to_date_does_not_say_it_was_behind() {
    let engine = by_hand();
    let said = noted_during(|| engine.caught_up());
    assert!(!said.contains("still being kept"), "{said}");
}

#[test]
fn a_started_engine_makes_the_slow_first_write_before_anyone_copies() {
    let dir = aside("first-write");
    let db = dir.join("history.db");
    let log = || std::fs::metadata(dir.join("history.db-wal")).map_or(0, |log| log.len());
    let panels_own = Store::open(&db).expect("the store the panel keeps open meanwhile");
    assert!(panels_own.checkpoint().expect("emptied"));
    assert_eq!(log(), 0);

    let engine = Engine::start(&db, |_, _, _| {}, |_| {}).expect("an engine");
    let began = Instant::now();
    while log() == 0 && began.elapsed() < std::time::Duration::from_secs(5) {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }

    assert!(log() > 0, "the first copy would have to wait for the disk");
    engine.close();
    drop((engine, panels_own));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_private_copy_overdue_at_the_start_does_not_leave_the_slow_write_to_the_next_copy() {
    let dir = aside("first-write-after-private");
    let db = dir.join("history.db");
    let log = || std::fs::metadata(dir.join("history.db-wal")).map_or(0, |log| log.len());
    let store = Store::open(&db).expect("a store");
    let id = store
        .insert_private("overdue", &text("overdue"), "overdue", 1_000, Some("gone"))
        .expect("stored");
    assert!(store.checkpoint().expect("emptied"));

    let engine = Engine::start(&db, |_, _, _| {}, |_| {}).expect("an engine");
    eventually("the overdue private copy goes", || {
        store.item(id).expect("read").is_none()
    });
    std::thread::sleep(Duration::from_millis(500));

    assert!(log() > 0, "letting it go empties the log");
    engine.close();
    drop((engine, store));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_copy_is_kept_though_the_history_is_held_for_more_than_five_seconds() {
    let dir = aside("held-for-long");
    let db = dir.join("history.db");
    let store = patient(Store::open(&db).expect("the store the watcher writes to"));
    let (told, holds) = mpsc::channel();
    let other = std::thread::spawn({
        let db = db.clone();
        move || {
            let other = Store::open(&db).expect("another hand on the store");
            other
                .raw()
                .execute_batch("BEGIN IMMEDIATE;")
                .expect("the write lock is taken");
            told.send(()).expect("told");
            std::thread::sleep(Duration::from_millis(5_600));
            other.raw().execute_batch("COMMIT;").expect("let go");
        }
    });
    holds.recv().expect("it is held");

    assert!(keep(&store, &text("worth the wait"), 1, None, None).is_some());

    other.join().expect("it ended");
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_started_engine_has_a_thread_for_its_errands() {
    let dir = aside("errands-thread");
    let engine = Engine::start(&dir.join("history.db"), |_, _, _| {}, |_| {}).expect("an engine");
    assert!(engine.errands.lock().expect("held").is_some());
    engine.close();
    assert!(engine.errands.lock().expect("held").is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_engine_starts_while_the_history_is_held_and_lets_the_overdue_private_copy_go_later() {
    let dir = aside("held-at-start");
    let db = dir.join("history.db");
    let store = Store::open(&db).expect("a store");
    let id = store
        .insert_private("overdue", &text("overdue"), "overdue", 1_000, Some("gone"))
        .expect("stored");
    let other = Store::open(&db).expect("another hand on the store");
    other
        .raw()
        .execute_batch("BEGIN IMMEDIATE;")
        .expect("the write lock is taken");

    let began = std::time::Instant::now();
    let engine = Engine::start(&db, |_, _, _| {}, |_| {}).expect("an engine");
    let waited = began.elapsed();

    assert!(waited < Duration::from_secs(5), "waited {waited:?}");
    assert!(store.item(id).expect("read").is_some());
    other.raw().execute_batch("COMMIT;").expect("let go");
    eventually("the overdue private copy goes", || {
        store.item(id).expect("read").is_none()
    });
    engine.close();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_copy_made_once_the_history_is_let_go_is_kept_though_the_one_before_was_not() {
    use std::sync::atomic::{AtomicI64, AtomicUsize};
    let dir = aside("let-go-after-start");
    let db = dir.join("history.db");
    let store = Store::open(&db).expect("a store");
    let errand = Store::open(&db).expect("the store the errands use");
    let mine = Store::open(&db).expect("the store the watcher writes to");
    errand
        .raw()
        .busy_timeout(Duration::from_millis(50))
        .expect("a short wait");
    let other = Store::open(&db).expect("another hand on the store");
    other
        .raw()
        .execute_batch("BEGIN IMMEDIATE;")
        .expect("the write lock is taken");
    let rest = Arc::new(Rest::new());
    let (thumbs, resting) = (dir.join("thumbs"), rest.clone());
    let errands = std::thread::spawn(move || {
        serve(
            &errand,
            &thumbs,
            &resting,
            &Asked::default(),
            Duration::from_millis(20),
            &|_| {},
        );
    });
    let copies = Arc::new(AtomicI64::new(1));
    let looks = Arc::new(AtomicUsize::new(0));
    let tried = Arc::new(AtomicUsize::new(0));
    let (counted, looked) = (copies.clone(), looks.clone());
    let (copied, done) = (copies.clone(), tried.clone());
    let watching = cp_core::watching::Watching::every(
        cp_core::watch::Cadence::OnePerCopy,
        Duration::from_millis(5),
        Duration::from_millis(5),
        Arc::new(move || {
            looked.fetch_add(1, Ordering::SeqCst);
            Some(counted.load(Ordering::SeqCst))
        }),
        Arc::new(|| false),
        move || {
            let at = copied.load(Ordering::SeqCst);
            let wait = if at == 2 { 50 } else { 5_000 };
            mine.raw()
                .busy_timeout(Duration::from_millis(wait))
                .expect("a wait");
            let _ = super::keep(&mine, &text(&format!("copy {at}")), at, None, None);
            done.fetch_add(1, Ordering::SeqCst);
        },
    );
    eventually("the watcher looks", || looks.load(Ordering::SeqCst) > 1);

    copies.store(2, Ordering::SeqCst);
    eventually("the first copy is tried", || {
        tried.load(Ordering::SeqCst) == 1
    });
    assert_eq!(store.count().expect("counted"), 0, "nobody could write");
    other.raw().execute_batch("COMMIT;").expect("let go");
    copies.store(3, Ordering::SeqCst);

    eventually("the next copy is kept", || {
        tried.load(Ordering::SeqCst) == 2 && store.count().expect("counted") == 1
    });
    assert!(
        store
            .find_kept(&text("copy 3"))
            .expect("looked up")
            .is_some()
    );
    assert!(watching.close());
    rest.close();
    assert!(cp_core::closing::join_soon(errands));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_thread_that_waits_for_late_markers_starts_and_stops_with_its_rest() {
    let dir = aside("lingering-thread");
    let db = dir.join("history.db");
    let panels_own = Store::open(&db).expect("the store the panel keeps open meanwhile");
    let rest = Arc::new(Rest::new());
    let (watches, thread) = lingering(&db, rest.clone(), Arc::new(|_, _, _| {}));
    let (watches, thread) = (watches.expect("a way to send"), thread.expect("a thread"));
    drop(watches);
    rest.close();
    assert!(cp_core::closing::join_soon(thread));
    drop(panels_own);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_was_never_measured_is_queued_again_at_launch() {
    let (_dir, store) = somewhere();
    let picture = keep(&store, &image(), 1_000, None, None).expect("stored");
    let sound = keep(
        &store,
        &Item {
            kind: Some(Kind::Audio),
            ..files(&SOMEWHERE)
        },
        2_000,
        None,
        None,
    )
    .expect("stored");
    store.work_done(picture, "thumb").expect("taken off");
    store.work_done(sound, "media").expect("taken off");
    assert!(!waiting(&store, "thumb").contains(&picture));
    assert!(!waiting(&store, "media").contains(&sound));

    catch_up(&store);

    assert!(waiting(&store, "thumb").contains(&picture));
    assert!(waiting(&store, "media").contains(&sound));
}

#[test]
fn what_is_private_and_long_gone_is_forgotten_and_told() {
    let (_dir, store) = somewhere();
    keep(
        &store,
        &text("a secret from long ago"),
        1_000,
        None,
        Some((None, cp_config::PrivateFor::TwelveHours)),
    )
    .expect("stored");
    keep(&store, &text("in the open"), 1_000, None, None).expect("stored");
    let said = noted_during(|| {
        forget_private(&store);
    });
    assert!(said.contains("1 copied in a private window went"), "{said}");
    assert_eq!(store.count().expect("counted"), 1);
}

#[test]
fn with_nothing_private_there_is_nothing_to_forget_and_nothing_to_say() {
    let (_dir, store) = somewhere();
    keep(&store, &text("in the open"), 1_000, None, None).expect("stored");
    let said = noted_during(|| {
        forget_private(&store);
    });
    assert!(
        !said.contains("0 copied in a private window went"),
        "{said}"
    );
    assert_eq!(store.count().expect("counted"), 1);
}

#[test]
fn the_serving_loop_forgets_what_is_private_before_anything_else() {
    let dir = aside("serving-forgets");
    let db = dir.join("history.db");
    let store = Store::open(&db).expect("a store");
    keep(
        &store,
        &text("a secret from long ago"),
        1_000,
        None,
        Some((None, cp_config::PrivateFor::TwelveHours)),
    )
    .expect("stored");
    assert_eq!(store.count().expect("counted"), 1);
    let rest = Arc::new(Rest::new());
    let closing = rest.clone();
    let thumbs = dir.join("thumbs");
    let looking = Store::open(&db).expect("a second view");
    let serving = std::thread::spawn(move || {
        serve(
            &store,
            &thumbs,
            &rest,
            &Asked::default(),
            Duration::from_secs(60),
            &unseen,
        )
    });
    eventually("the secret goes in the first round", || {
        looking.count().expect("counted") == 0
    });
    closing.close();
    serving.join().expect("the loop ended");
    drop(looking);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_serving_loop_looks_at_the_side_wanted_before_anything_else() {
    let dir = aside("serving-looks");
    let db = dir.join("history.db");
    let store = Store::open(&db).expect("a store");
    let thumbs = dir.join("thumbs");
    let id = keep(&store, &drawn(900), crate::app::now_ms(), None, None).expect("stored");
    let first = if thumb_side() == 160 { 768 } else { 160 };
    run_sized(&store, &thumbs, first);
    assert_eq!(stamp_of(&store, id), Some(first.to_string()));
    let rest = Arc::new(Rest::new());
    let closing = rest.clone();
    let looking = Store::open(&db).expect("a second view");
    let serving = {
        let thumbs = thumbs.clone();
        std::thread::spawn(move || {
            serve(
                &store,
                &thumbs,
                &rest,
                &Asked::default(),
                Duration::from_secs(60),
                &unseen,
            )
        })
    };
    eventually("the thumbnail is drawn again at the wanted side", || {
        stamp_of(&looking, id) == Some(thumb_side().to_string())
    });
    closing.close();
    serving.join().expect("the loop ended");
    drop(looking);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_side_the_thumbnails_are_drawn_at_is_one_the_settings_offer() {
    assert!([160, 256, 768].contains(&thumb_side()), "{}", thumb_side());
}

#[test]
fn what_is_waiting_for_its_identity_again_is_given_it_and_leaves_the_queue() {
    let (_dir, store) = somewhere();
    let id = keep(&store, &text("same as ever"), 1_000, None, None).expect("stored");
    assert!(!rehashed_some(&store), "nothing waits");
    store.enqueue(id, cp_store::REHASH).expect("queued");
    assert!(rehashed_some(&store));
    assert!(waiting(&store, cp_store::REHASH).is_empty());
    assert!(!rehashed_some(&store), "it was only once");
}

#[test]
fn what_has_no_group_is_given_one_and_the_errand_counts_as_done() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let item = files(&SOMEWHERE);
    assert!(!grouped_some(&store), "nothing waits");
    let id = store
        .insert_item("loose", &item, &preview_of(&item), 1_000)
        .expect("stored");
    assert_eq!(store.ungrouped(10).expect("looked").len(), 1);
    assert!(errand(&store, &thumbs, &unseen));
    assert!(store.ungrouped(10).expect("looked").is_empty(), "{id}");
    assert!(!grouped_some(&store), "it was only once");
}

#[test]
fn a_redraw_that_fails_comes_back_after_the_pause_and_not_before() {
    let (_dir, store) = somewhere();
    let id = keep(&store, &image(), 1_000, None, None).expect("stored");
    store.enqueue(id, cp_store::RETHUMB).expect("queued");
    assert!(given_up(
        &store,
        id,
        cp_store::RETHUMB,
        160,
        "no luck",
        5_000
    ));
    let at = |when: i64| {
        store
            .take_pending(cp_store::RETHUMB, when, 10)
            .expect("queue")
    };
    assert!(at(5_000 + LATER - 1).is_empty());
    assert_eq!(at(5_000 + LATER), [id]);
}

#[test]
fn a_folder_is_queued_for_its_count_and_for_its_thumbnail_where_files_have_one() {
    let queued = jobs_for(&of_kind(Kind::Folder));
    if here::THUMBNAILS_FILES {
        assert_eq!(queued, ["thumb", "folder"]);
    } else {
        assert_eq!(queued, ["folder"]);
    }
}

#[test]
fn the_sides_of_a_picture_are_written_down_when_they_are_known() {
    let (_dir, store) = somewhere();
    let id = keep(&store, &image(), 1_000, None, None).expect("stored");
    measured_sides(&store, id, 640, 480);
    assert_eq!(
        store
            .meta(id, crate::media::WIDTH)
            .expect("meta")
            .as_deref(),
        Some("640")
    );
    assert_eq!(
        store
            .meta(id, crate::media::HEIGHT)
            .expect("meta")
            .as_deref(),
        Some("480")
    );
    let other = keep(&store, &text("flat"), 2_000, None, None).expect("stored");
    measured_sides(&store, other, 0, 7);
    assert_eq!(store.meta(other, crate::media::WIDTH).expect("meta"), None);
    assert_eq!(
        store
            .meta(other, crate::media::HEIGHT)
            .expect("meta")
            .as_deref(),
        Some("7")
    );
}

#[test]
fn a_file_is_read_up_to_the_largest_blob_and_not_a_byte_beyond() {
    let dir = tempfile::tempdir().expect("a folder");
    let sized = |name: &str, len: usize| {
        let path = dir.path().join(name);
        let file = std::fs::File::create(&path).expect("created");
        file.set_len(len as u64).expect("sized");
        path
    };
    let largest = cp_core::item::BLOB_UP_TO;
    assert_eq!(
        image_file(&sized("largest.bin", largest)).map(|bytes| bytes.len()),
        Some(largest)
    );
    assert_eq!(image_file(&sized("beyond.bin", largest + 1)), None);
}

fn a_tone(path: &std::path::Path) {
    let rate = 8_000u32;
    let data: Vec<u8> = (0..rate * 2)
        .flat_map(|at| {
            let wave = (f64::from(at) * 440.0 * std::f64::consts::TAU / f64::from(rate)).sin();
            ((wave * 12_000.0) as i16).to_le_bytes()
        })
        .collect();
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(data.len() as u32).to_le_bytes());
    wav.extend_from_slice(&data);
    std::fs::write(path, wav).expect("written");
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn drawn_of(item: &Item) -> Option<Vec<u8>> {
    thumb_of(item, picture_in(item).as_deref(), SIDE)
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
#[test]
fn a_sound_is_drawn_as_its_own_wave_and_other_files_are_not() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("tone.wav");
    a_tone(&path);
    let sound = a_picture_file(Kind::Audio, &path);
    let drawn = drawn_of(&sound).expect("a wave");
    let size = cp_core::thumbnail::size_of(&drawn).expect("a size");
    assert_eq!((size.width, size.height), (WAVE_WIDE, WAVE_HIGH));
    if let Some(other) = drawn_of(&a_picture_file(Kind::File, &path)) {
        let size = cp_core::thumbnail::size_of(&other).expect("a size");
        assert_ne!((size.width, size.height), (WAVE_WIDE, WAVE_HIGH));
    }
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
#[test]
fn a_picture_nobody_can_measure_is_not_drawn_again_at_every_start() {
    let (dir, store) = somewhere();
    let copied = a_picture_file(Kind::Image, &dir.path().join("odd.png"));
    let id = keep(&store, &copied, 1_000, None, None).expect("stored");
    store.work_done(id, "thumb").expect("drawn");
    catch_up(&store);
    assert_eq!(waiting(&store, "thumb"), [id], "nobody measured it yet");

    sized_as_said(&store, id, &[]);
    store.work_done(id, "thumb").expect("drawn");
    catch_up(&store);
    assert!(waiting(&store, "thumb").is_empty());
    let meta = store.meta_for(&[id], &crate::media::KEYS).expect("meta");
    assert_eq!(
        crate::media::said_in(meta.get(&id)).1,
        "",
        "and no size is shown"
    );
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
#[test]
fn a_size_already_known_is_not_lost_when_the_file_cannot_be_measured() {
    let (dir, store) = somewhere();
    let copied = a_picture_file(Kind::Image, &dir.path().join("photo.jpg"));
    let id = keep(&store, &copied, 1_000, None, None).expect("stored");
    let said = [
        (crate::media::WIDTH, "360".to_owned()),
        (crate::media::HEIGHT, "480".to_owned()),
    ];
    sized_as_said(&store, id, &said);
    sized_as_said(&store, id, &[]);
    let width = store.meta(id, crate::media::WIDTH).expect("read");
    assert_eq!(width.as_deref(), Some("360"));
}

#[cfg(target_os = "windows")]
#[test]
fn an_image_file_kept_without_its_size_is_measured_once_and_not_queued_by_the_next_start() {
    let (dir, store) = somewhere();
    let path = dir.path().join("wide.png");
    image::RgbaImage::from_pixel(640, 400, image::Rgba([12, 200, 140, 255]))
        .save(&path)
        .expect("written");
    let copied = a_picture_file(Kind::Image, &path);
    let id = keep(&store, &copied, 1_000, None, None).expect("stored");
    for job in ["thumb", "ocr", "media"] {
        store
            .work_done(id, job)
            .expect("as an earlier version left it");
    }

    catch_up(&store);
    assert_eq!(
        waiting(&store, "thumb"),
        [id],
        "the first start measures it"
    );
    run_out(&store, &dir.path().join("thumbs"));
    let meta = store.meta_for(&[id], &crate::media::KEYS).expect("meta");
    assert_eq!(crate::media::said_in(meta.get(&id)).1, "640×400");

    catch_up(&store);
    assert!(
        waiting(&store, "thumb").is_empty(),
        "the second one does not"
    );
}

#[cfg(target_os = "macos")]
fn a_square_file(path: &std::path::Path, side: u32) {
    image::RgbaImage::from_pixel(side, side, image::Rgba([12, 200, 140, 255]))
        .save(path)
        .expect("written");
}

#[cfg(target_os = "macos")]
#[test]
fn an_image_file_copied_on_its_own_ends_up_with_a_thumbnail() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let path = dir.path().join("square.png");
    a_square_file(&path, 600);
    let copied = a_picture_file(Kind::Image, &path);
    let id = keep(&store, &copied, 1_000, None, None).expect("stored");
    assert!(errand(&store, &thumbs, &unseen), "there was work to do");
    let made = store.thumb_path(id).expect("read").expect("a thumbnail");
    let size = cp_core::thumbnail::size_of(&std::fs::read(made).expect("read")).expect("a size");
    assert_eq!((size.width, size.height), (SIDE, SIDE));
    assert!(
        store
            .take_pending("thumb", i64::MAX, 10)
            .expect("the queue")
            .is_empty()
    );
}

#[cfg(target_os = "macos")]
#[test]
fn an_image_file_already_drawn_is_not_drawn_again_at_the_next_start() {
    let (dir, store) = somewhere();
    let path = dir.path().join("square.png");
    a_square_file(&path, 64);
    let copied = a_picture_file(Kind::Image, &path);
    let id = keep(&store, &copied, 1_000, None, None).expect("stored");
    run_out(&store, &dir.path().join("thumbs"));
    assert!(store.thumb_path(id).expect("read").is_some());
    let width = store.meta(id, crate::media::WIDTH).expect("read");
    assert_eq!(width.as_deref(), Some("64"));
    catch_up(&store);
    assert!(waiting(&store, "thumb").is_empty());
}

#[cfg(target_os = "macos")]
fn width_drawn(store: &Store, id: i64) -> u32 {
    let made = store.thumb_path(id).expect("read").expect("a thumbnail");
    let size = cp_core::thumbnail::size_of(&std::fs::read(made).expect("read"));
    size.expect("a size").width
}

#[cfg(target_os = "macos")]
#[test]
fn an_image_file_that_changed_shows_the_new_picture_when_it_is_copied_again() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let path = dir.path().join("logo.png");
    let copied = a_picture_file(Kind::Image, &path);
    a_square_file(&path, 64);
    let id = keep(&store, &copied, 1_000, None, None).expect("stored");
    assert_eq!(told(&store, &thumbs), [id]);
    assert_eq!(width_drawn(&store, id), 64);

    a_square_file(&path, 96);
    let again = keep(&store, &copied, 2_000, None, None);
    assert_eq!(again, Some(id), "it is the same card");

    assert_eq!(told(&store, &thumbs), [id]);
    assert_eq!(width_drawn(&store, id), 96);
}

#[cfg(target_os = "macos")]
#[test]
fn an_image_file_replaced_and_copied_while_it_was_being_drawn_is_drawn_once_more() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let path = dir.path().join("logo.png");
    a_square_file(&path, 64);
    let copied = a_picture_file(Kind::Image, &path);
    let id = keep(&store, &copied, 1_000, None, None).expect("stored");
    let landed = std::cell::Cell::new(0);
    let replaced = |id: i64| {
        if landed.replace(landed.get() + 1) == 0 {
            a_square_file(&path, 96);
            keep(&store, &copied, 2_000, None, None).expect("copied again");
            store.work_done(id, "thumb").expect("landing took its job");
        }
    };
    while errand(&store, &thumbs, &replaced) {}
    assert_eq!(width_drawn(&store, id), 96);
    assert_eq!(landed.get(), 2, "once for each picture");
}

#[cfg(target_os = "macos")]
#[test]
fn an_image_file_that_changes_on_its_own_is_not_drawn_over_and_over() {
    let (dir, store) = somewhere();
    let path = dir.path().join("camera.png");
    a_square_file(&path, 64);
    let copied = a_picture_file(Kind::Image, &path);
    keep(&store, &copied, 1_000, None, None).expect("stored");
    let landed = std::cell::Cell::new(0);
    let moving = |_: i64| {
        landed.set(landed.get() + 1);
        a_square_file(&path, 64 + landed.get());
    };
    for _ in 0..8 {
        errand(&store, &dir.path().join("thumbs"), &moving);
    }
    assert_eq!(landed.get(), 1);
}

#[cfg(target_os = "macos")]
#[test]
fn an_image_file_that_changed_into_one_nobody_can_draw_loses_its_old_picture() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let path = dir.path().join("logo.png");
    let copied = a_picture_file(Kind::Image, &path);
    a_square_file(&path, 64);
    let id = keep(&store, &copied, 1_000, None, None).expect("stored");
    assert_eq!(told(&store, &thumbs), [id]);

    std::fs::write(&path, "not a picture").expect("written");
    keep(&store, &copied, 2_000, None, None).expect("kept");
    assert_eq!(told(&store, &thumbs), [id]);
    assert_eq!(store.thumb_path(id).expect("read"), None);
}

#[cfg(target_os = "macos")]
#[test]
fn an_image_file_that_is_gone_keeps_the_picture_it_had() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let path = dir.path().join("logo.png");
    let copied = a_picture_file(Kind::Image, &path);
    a_square_file(&path, 64);
    let id = keep(&store, &copied, 1_000, None, None).expect("stored");
    assert_eq!(told(&store, &thumbs), [id]);

    std::fs::remove_file(&path).expect("removed");
    keep(&store, &copied, 2_000, None, None).expect("kept");
    assert!(told(&store, &thumbs).is_empty());
    assert_eq!(width_drawn(&store, id), 64);
}

#[cfg(target_os = "macos")]
#[test]
fn an_image_file_copied_again_as_it_was_is_not_drawn_again() {
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let path = dir.path().join("logo.png");
    let copied = a_picture_file(Kind::Image, &path);
    a_square_file(&path, 64);
    let id = keep(&store, &copied, 1_000, None, None).expect("stored");
    assert_eq!(told(&store, &thumbs), [id]);
    for at in 2..12 {
        keep(&store, &copied, at * 1_000, None, None).expect("kept");
        assert!(told(&store, &thumbs).is_empty(), "it was drawn again");
    }
    assert!(waiting(&store, "thumb").is_empty());
}

#[cfg(target_os = "macos")]
#[test]
fn an_image_file_copied_again_asks_for_nothing_while_the_history_refuses_writes() {
    let (dir, store) = somewhere();
    let copied = a_picture_file(Kind::Image, &dir.path().join("logo.png"));
    let id = keep(&store, &copied, 1_000, None, None).expect("stored");
    store
        .raw()
        .execute_batch(
            "CREATE TRIGGER held BEFORE UPDATE ON items
             BEGIN SELECT RAISE(ABORT, 'held'); END",
        )
        .expect("held");
    assert_eq!(keep(&store, &copied, 2_000, None, None), Some(id));
    assert_eq!(copied_again(&store, id), None, "one more wait for nothing");
}

#[cfg(target_os = "macos")]
#[test]
fn an_image_file_given_up_on_is_drawn_when_it_is_copied_again() {
    let (dir, store) = somewhere();
    let path = dir.path().join("logo.png");
    let copied = a_picture_file(Kind::Image, &path);
    a_square_file(&path, 64);
    let id = keep(&store, &copied, 1_000, None, None).expect("stored");
    while store.work_failed(id, "thumb", "broken", 0).expect("failed") {}
    assert!(waiting(&store, "thumb").is_empty());
    keep(&store, &copied, 2_000, None, None).expect("kept");
    run_out(&store, &dir.path().join("thumbs"));
    assert_eq!(width_drawn(&store, id), 64);
}

#[cfg(target_os = "macos")]
#[test]
fn an_image_file_that_is_gone_or_too_large_or_is_no_image_has_no_thumbnail() {
    let dir = tempfile::tempdir().expect("a folder");
    let gone = dir.path().join("gone.png");
    assert_eq!(drawn_of(&a_picture_file(Kind::Image, &gone)), None);
    let huge = dir.path().join("huge.bmp");
    std::fs::write(&huge, a_bitmap_header(40_000, 40_000)).expect("written");
    assert_eq!(drawn_of(&a_picture_file(Kind::Image, &huge)), None);
    let words = dir.path().join("words.png");
    std::fs::write(&words, "not a picture").expect("written");
    assert_eq!(drawn_of(&a_picture_file(Kind::Image, &words)), None);
    let square = dir.path().join("square.png");
    a_square_file(&square, 64);
    assert_eq!(
        drawn_of(&a_picture_file(Kind::File, &square)),
        None,
        "only what was kept as an image is opened"
    );
}

fn sweep_as_kept(store: &Store, path: &std::path::Path, thumbs: &std::path::Path) -> usize {
    super::sweep_as_kept(store, path, thumbs, crate::app::now_ms()).expect("swept")
}

fn minutes_a_copy_lasts(kept: &cp_config::Config, first_sweep: i64) -> i64 {
    const A_MINUTE: i64 = 60_000;
    let dir = tempfile::tempdir().expect("a folder of its own");
    let store = Store::open(&dir.path().join("history.db")).expect("a store");
    let path = dir.path().join("config.toml");
    cp_config::write(&path, kept).expect("written");
    let copied = crate::app::now_ms();
    keep(&store, &text("a code"), copied, None, None).expect("stored");
    let mut tidying = Tidying::default();
    (first_sweep..30 * 24 * 60)
        .find(|minute| {
            let now = copied + minute * A_MINUTE;
            tidying.turn(&store, &path, &dir.path().join("thumbs"), now, false) > 0
        })
        .expect("it goes")
}

#[test]
fn a_copy_kept_for_an_hour_goes_a_minute_past_it_at_most() {
    let all = cp_config::Config::default().lasting(cp_core::keeping::Lasts::Hours(1));
    let one_kind = ruled(vec![keep_rule(None, Some("text"), "1h")]);
    for kept in [all, one_kind] {
        for first_sweep in [0, 1, 30, 59] {
            let lasted = minutes_a_copy_lasts(&kept, first_sweep);
            assert!((60..=61).contains(&lasted), "{lasted} minutes");
        }
    }
}

#[test]
fn a_longer_time_is_late_by_a_sixtieth_of_it_and_by_an_hour_at_most() {
    use cp_core::keeping::Lasts;
    for (hours, late) in [(2, 2), (24, 24), (72, 60)] {
        let kept = cp_config::Config::default().lasting(Lasts::Hours(hours));
        let due = i64::from(hours) * 60;
        let lasted = minutes_a_copy_lasts(&kept, 1);
        assert!((due..=due + late).contains(&lasted), "{hours} h: {lasted}");
    }
}

#[test]
fn after_a_night_asleep_or_a_clock_set_back_the_first_look_takes_what_is_past() {
    let dir = aside("asleep");
    let store = Store::open(&dir.join("history.db")).expect("a store");
    let path = dir.join("config.toml");
    let kept = cp_config::Config::default().lasting(cp_core::keeping::Lasts::Hours(1));
    cp_config::write(&path, &kept).expect("written");
    let thumbs = dir.join("thumbs");
    let hour = cp_core::keeping::AN_HOUR_MS;
    let now = crate::app::now_ms();
    let mut tidying = Tidying::default();
    let mut turn = |store: &Store, now| tidying.turn(store, &path, &thumbs, now, false);
    let pinned = keep(&store, &text("pinned"), now - 9 * hour, None, None).expect("stored");
    store.set_pinned(pinned, true, now).expect("pinned");
    assert_eq!(turn(&store, now), 0);

    keep(&store, &text("last night"), now, None, None).expect("stored");
    assert_eq!(turn(&store, now + 8 * hour), 1);

    let earlier = now + 2 * hour;
    keep(&store, &text("before"), earlier - 2 * hour, None, None).expect("stored");
    assert_eq!(turn(&store, earlier), 1, "the clock went back six hours");
    assert_eq!(store.count().expect("counted"), 1, "the pinned one stays");
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_sweep_that_could_not_be_made_is_tried_again_at_the_next_look() {
    let dir = aside("sweep-again");
    let db = dir.join("history.db");
    let store = Store::open(&db).expect("a store");
    let path = dir.join("config.toml");
    let kept = cp_config::Config::default().lasting(cp_core::keeping::Lasts::Hours(720));
    cp_config::write(&path, &kept).expect("written");
    let now = crate::app::now_ms();
    keep(&store, &text("old"), now - 40 * A_DAY, None, None).expect("stored");
    let holding = rusqlite::Connection::open(&db).expect("another program");
    holding.execute_batch("BEGIN IMMEDIATE").expect("held");
    let mut tidying = Tidying::default();
    let mut turn = |now| tidying.turn(&store, &path, &dir.join("thumbs"), now, false);
    assert_eq!(turn(now), 0);
    holding.execute_batch("ROLLBACK").expect("let go");
    assert_eq!(turn(now + 60_000), 1);
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_locked_file_does_not_have_the_whole_sweep_made_again_every_minute() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, path, thumbs) = a_sweep(dir.path());
    let blobs = dir.path().join("blobs");
    let loose = |byte: u8| {
        let digest = store
            .blobs()
            .and_then(|blobs| blobs.put(&vec![byte; 100_000]).ok())
            .expect("left loose");
        let file = blobs.join(&digest[0..2]).join(&digest[2..4]).join(&digest);
        std::fs::File::options()
            .write(true)
            .open(&file)
            .and_then(|file| file.set_modified(std::time::UNIX_EPOCH))
            .expect("aged");
        file
    };
    let held = loose(1);
    let mut only_read = std::fs::metadata(&held).expect("there").permissions();
    only_read.set_readonly(true);
    std::fs::set_permissions(&held, only_read).expect("locked");
    let now = crate::app::now_ms();
    let mut tidying = Tidying::default();
    let mut turn = |now| tidying.turn(&store, &path, &thumbs, now, false);
    turn(now);

    let later = loose(2);
    turn(now + 60_000);
    assert!(later.exists(), "the next sweep is an hour away");

    turn(now + SWEEPS_EVERY);
    assert!(!later.exists());
    assert!(held.exists());
}

#[test]
fn a_sweep_whose_settings_cannot_be_reached_is_tried_again_at_the_next_look() {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("a store");
    let path = dir.path().join("config.toml");
    let thumbs = dir.path().join("thumbs");
    let now = crate::app::now_ms();
    keep(&store, &text("old"), now - 40 * A_DAY, None, None).expect("stored");
    std::fs::create_dir(&path).expect("something that cannot be read as a file");
    let mut tidying = Tidying::default();
    let mut turn = |now| tidying.turn(&store, &path, &thumbs, now, false);
    assert_eq!(turn(now), 0);
    std::fs::remove_dir(&path).expect("let go");
    let kept = cp_config::Config::default().lasting(cp_core::keeping::Lasts::Hours(720));
    cp_config::write(&path, &kept).expect("written");
    assert_eq!(turn(now + 60_000), 1);
}

fn a_sweep(dir: &std::path::Path) -> (Store, std::path::PathBuf, std::path::PathBuf) {
    let store = Store::open(&dir.join("history.db")).expect("a store");
    let path = dir.join("config.toml");
    cp_config::write(&path, &cp_config::Config::default()).expect("written");
    (store, path, dir.join("thumbs"))
}

fn big(byte: u8) -> Item {
    Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: "public.png".into(),
            payload: Payload::stored(vec![byte; 100_000]),
        }],
    }
}

fn files_in(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    read.flatten()
        .flat_map(|one| match one.path() {
            path if path.is_dir() => files_in(&path),
            path => vec![path],
        })
        .collect()
}

#[test]
fn the_round_of_each_minute_takes_the_files_that_were_deleted_too_young() {
    let dir = aside("deleted-young");
    let db = dir.join("history.db");
    let blobs = dir.join("blobs");
    let store = Store::open(&db).expect("a store");
    let writer = Store::join(&db).expect("the one that deletes");
    let gone = writer
        .insert_item("gone", &big(1), "", 1)
        .expect("a big copy");
    let twin = writer
        .insert_item("twin", &big(2), "", 2)
        .expect("a big copy");
    writer.mark_deleted(gone, 3).expect("deleted");
    writer.mark_deleted(twin, 3).expect("deleted");
    let again = writer
        .insert_item("again", &big(2), "", 4)
        .expect("copied again");

    forget_private(&store);
    assert_eq!(files_in(&blobs).len(), 2, "both are still young");

    for file in files_in(&blobs) {
        std::fs::File::options()
            .write(true)
            .open(file)
            .and_then(|file| file.set_modified(std::time::UNIX_EPOCH))
            .expect("aged");
    }
    forget_private(&store);

    assert_eq!(files_in(&blobs).len(), 1);
    assert_eq!(
        store.payload_of(again, "public.png").expect("read"),
        Some(vec![2; 100_000]),
        "the one copied again keeps its file"
    );
    drop((store, writer));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_private_copy_that_goes_by_age_or_room_takes_its_temporary_copies_with_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("a store");
    let root = dir.path().join("temporary");
    let opened = root.join("private").join("seen").join("a.txt");
    let again = || {
        std::fs::create_dir_all(opened.parent().expect("a folder")).expect("made");
        std::fs::write(&opened, "a secret").expect("written");
    };
    let old = keep(&store, &text("old"), 1, None, None).expect("stored");
    let secret = store
        .insert_private("secret", &text("secret"), "secret", 2, None)
        .expect("stored");

    again();
    let gone = with_their_private_copies(&store, &root, || {
        store.mark_deleted(old, 3).expect("gone by age");
        1
    });
    assert_eq!(gone, 1);
    assert!(opened.exists(), "nothing private went");

    let gone = with_their_private_copies(&store, &root, || {
        store.mark_deleted(secret, 3).expect("gone by age");
        1
    });
    assert_eq!(gone, 1);
    assert!(!opened.exists());

    again();
    with_their_private_copies(&store, &root, || 0);
    assert!(opened.exists(), "there was nothing private to go");

    let private = |said: &str, at| {
        store
            .insert_private(said, &text(said), said, at, None)
            .expect("stored")
    };
    let first = private("first", 4);
    with_their_private_copies(&store, &root, || {
        store.mark_deleted(first, 5).expect("gone by age");
        assert_eq!(private("next", 6), first, "it takes the free id");
        1
    });
    assert!(!opened.exists(), "another one under the same id is not it");
}

#[test]
fn a_sweep_that_finds_nothing_says_nothing() {
    let dir = aside("sweep-nothing");
    let (store, path, thumbs) = a_sweep(&dir);
    keep(&store, &text("fresh"), crate::app::now_ms(), None, None).expect("stored");
    let said = noted_during(|| {
        sweep_as_kept(&store, &path, &thumbs);
    });
    assert!(
        !said.contains("0 went by age, 0 by room, 0 blobs were left loose and 0 thumbnails"),
        "{said}"
    );
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_sweep_says_what_it_let_go_whichever_of_the_four_things_it_was() {
    let dir = aside("sweep-something");
    let (store, path, thumbs) = a_sweep(&dir);
    cp_config::write(
        &path,
        &cp_config::Config {
            keeps_days: Some(1),
            ..Default::default()
        },
    )
    .expect("written");
    keep(&store, &text("old news"), 1_000, None, None).expect("stored");
    let by_age = noted_during(|| {
        sweep_as_kept(&store, &path, &thumbs);
    });
    assert!(
        by_age.contains("1 went by age, 0 by room, 0 blobs"),
        "{by_age}"
    );
    assert!(by_age.contains("0 thumbnails had no owner"), "{by_age}");

    let blobs = store.blobs().expect("blobs");
    let digest = blobs.put(b"nobody will claim me").expect("stored");
    let file = std::fs::File::options()
        .write(true)
        .open(blobs.where_it_is(&digest).expect("a real digest"))
        .expect("opened");
    file.set_modified(std::time::UNIX_EPOCH).expect("aged");
    drop(file);
    let loose = noted_during(|| {
        sweep_as_kept(&store, &path, &thumbs);
    });
    assert!(
        loose.contains("0 went by age, 0 by room, 1 blobs"),
        "{loose}"
    );

    std::fs::create_dir_all(&thumbs).expect("a folder");
    let orphan = thumbs.join("999999.png");
    std::fs::write(&orphan, b"nobody's").expect("written");
    std::fs::File::options()
        .write(true)
        .open(&orphan)
        .expect("opened")
        .set_modified(std::time::UNIX_EPOCH)
        .expect("aged");
    let drawings = noted_during(|| {
        sweep_as_kept(&store, &path, &thumbs);
    });
    assert!(drawings.contains("1 thumbnails had no owner"), "{drawings}");
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_refusal_to_read_and_a_question_are_both_told_the_first_time() {
    let mut notice = Notice::default();
    let denied_line = Unreadable::Denied.said();
    let asked_line = Unreadable::Asks.said();
    let first = noted_during(|| notice.unreadable(Some(Unreadable::Denied)));
    assert!(first.contains(denied_line), "{first}");
    let first = noted_during(|| notice.unreadable(Some(Unreadable::Asks)));
    assert!(first.contains(asked_line), "{first}");
}

#[test]
fn private_windows_are_kept_only_where_the_settings_say_so() {
    let wanted = here::data_dir()
        .and_then(|dir| cp_config::read(&cp_config::at(&dir)).ok())
        .is_some_and(|kept| kept.keeps_private_windows);
    assert_eq!(keeps_private(), here::KEEPS_PRIVATE && wanted);
}

#[test]
fn nothing_is_left_out_without_a_kind_or_without_settings() {
    fn skipping() -> Option<cp_config::Config> {
        Some(ruled(vec![keep_rule(Some("ShareX"), Some("text"), "skip")]))
    }
    fn unreadable() -> Option<cp_config::Config> {
        None
    }
    fn default() -> Option<cp_config::Config> {
        Some(cp_config::Config::default())
    }
    let unknown = Item {
        kind: None,
        formats: Vec::new(),
    };
    assert!(!left_out(&unknown, Some("ShareX"), skipping));
    assert!(!left_out(&text("hello"), Some("ShareX"), unreadable));
    assert!(!left_out(&text("hello"), Some("ShareX"), default));
}

#[test]
fn a_kind_left_unsaved_in_3_15_is_stored_again_and_its_filter_stays_hidden() {
    fn from_3_15() -> Option<cp_config::Config> {
        let dir = tempfile::tempdir().expect("a folder");
        let path = cp_config::at(dir.path());
        std::fs::write(
            &path,
            "skipped-kinds = [\"image\"]\n[[rules]]\nkind = \"token\"\nkeep = \"skip\"",
        )
        .expect("writes");
        cp_config::read(&path).ok()
    }
    for kind in [Kind::Image, Kind::Token] {
        assert!(!left_out(&of_kind(kind), Some("ShareX"), from_3_15));
        assert!(!left_out(&of_kind(kind), None, from_3_15));
    }
    assert_eq!(
        from_3_15().expect("reads").hidden_chips,
        vec!["image", "token"]
    );
}

#[test]
fn the_settings_are_the_ones_in_the_history_folder() {
    let wanted = here::data_dir().and_then(|dir| cp_config::read(&cp_config::at(&dir)).ok());
    assert_eq!(settings(), wanted);
}

fn ruled(rules: Vec<cp_config::rules::KeepRule>) -> cp_config::Config {
    cp_config::Config {
        rules,
        ..cp_config::Config::default()
    }
}

fn keep_rule(app: Option<&str>, kind: Option<&str>, keep: &str) -> cp_config::rules::KeepRule {
    cp_config::rules::KeepRule {
        app: app.map(str::to_owned),
        kind: kind.map(str::to_owned),
        keep: keep.to_owned(),
    }
}

#[test]
fn an_app_a_rule_skips_is_left_out_and_told_without_its_name() {
    fn skipping_sharex() -> Option<cp_config::Config> {
        Some(ruled(vec![keep_rule(Some("ShareX"), None, "skip")]))
    }
    let said = noted_during(|| {
        assert!(left_out(
            &of_kind(Kind::Image),
            Some("sharex"),
            skipping_sharex
        ));
    });
    assert!(said.contains("its app is one a rule leaves out"), "{said}");
    assert!(!said.to_lowercase().contains("sharex"), "{said}");
    assert!(!left_out(
        &of_kind(Kind::Image),
        Some("Vivaldi"),
        skipping_sharex
    ));
    assert!(!left_out(&of_kind(Kind::Image), None, skipping_sharex));
}

#[test]
fn an_app_rule_for_one_kind_lets_its_other_kinds_through() {
    fn skipping_images() -> Option<cp_config::Config> {
        Some(ruled(vec![keep_rule(
            Some("Vivaldi"),
            Some("image"),
            "skip",
        )]))
    }
    assert!(left_out(
        &of_kind(Kind::Image),
        Some("Vivaldi"),
        skipping_images
    ));
    assert!(!left_out(&text("hello"), Some("Vivaldi"), skipping_images));
}

#[test]
fn the_rules_reach_the_sweep_and_the_boot_is_asked_only_when_one_needs_it() {
    let spans = ruled(vec![keep_rule(None, Some("image"), "72h")]);
    let policy = policy_of(&spans);
    assert_eq!(policy.rules, spans.keep_rules());
    assert_eq!(policy.booted_at, None);
    let restart = ruled(vec![keep_rule(None, Some("image"), "restart")]);
    assert_eq!(
        policy_of(&restart).booted_at.is_some(),
        here::booted_at().is_some()
    );
}

#[test]
fn an_image_rule_takes_old_images_at_the_sweep_and_leaves_the_text() {
    let store = Store::in_memory().expect("schema");
    store
        .insert_item("uuid-image", &image(), "", 1)
        .expect("image");
    store.insert_text("uuid-text", "hello", 1).expect("text");
    let kept = ruled(vec![keep_rule(None, Some("image"), "1h")]);
    let swept = store
        .sweep(&policy_of(&kept), 3 * cp_core::keeping::AN_HOUR_MS)
        .expect("swept");
    assert_eq!(swept.expired, 1);
    assert_eq!(store.count().expect("counted"), 1);
}

#[test]
fn a_sweep_asked_for_wakes_the_resting_loop_and_answers_once_per_ask() {
    let dir = aside("sweep-asked");
    let store = Store::open(&dir.join("history.db")).expect("a store");
    let rest = Arc::new(Rest::new());
    let asked = Arc::new(Asked::default());
    let thumbs = dir.join("thumbs");
    let serving = {
        let (rest, asked) = (rest.clone(), asked.clone());
        std::thread::spawn(move || {
            serve(
                &store,
                &thumbs,
                &rest,
                &asked,
                Duration::from_secs(60),
                &unseen,
            )
        })
    };
    let (answers, heard) = mpsc::channel();
    let first = answers.clone();
    ask_to_sweep(&asked, &rest, move |gone| {
        let _ = first.send(gone);
    });
    assert_eq!(heard.recv_timeout(Duration::from_secs(20)), Ok(0));
    let asked_at = std::time::Instant::now();
    let second = answers.clone();
    ask_to_sweep(&asked, &rest, move |gone| {
        let _ = second.send(gone + 1);
    });
    assert_eq!(heard.recv_timeout(Duration::from_secs(20)), Ok(1));
    assert!(
        asked_at.elapsed() < Duration::from_secs(20),
        "the loop rests a minute, the ask cannot wait for it"
    );
    assert!(heard.recv_timeout(Duration::from_millis(400)).is_err());
    rest.close();
    serving.join().expect("the loop ended");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_sweep_asked_for_forgets_an_overdue_private_copy_without_waiting_for_the_round() {
    let dir = aside("sweep-private");
    let db = dir.join("history.db");
    let store = Store::open(&db).expect("a store");
    let other = Store::open(&db).expect("another hand on the store");
    let rest = Arc::new(Rest::new());
    let asked = Arc::new(Asked::default());
    let thumbs = dir.join("thumbs");
    let serving = {
        let (rest, asked) = (rest.clone(), asked.clone());
        std::thread::spawn(move || {
            serve(
                &store,
                &thumbs,
                &rest,
                &asked,
                Duration::from_secs(60),
                &unseen,
            )
        })
    };
    let (answers, heard) = mpsc::channel();
    let first = answers.clone();
    ask_to_sweep(&asked, &rest, move |gone| {
        let _ = first.send(gone);
    });
    assert_eq!(heard.recv_timeout(Duration::from_secs(20)), Ok(0));
    let tomorrow = crate::app::now_ms() + A_DAY;
    let id = other
        .insert_private("overdue", &text("overdue"), "overdue", tomorrow, None)
        .expect("stored");
    ask_to_sweep(&asked, &rest, move |gone| {
        let _ = answers.send(gone);
    });
    assert_eq!(heard.recv_timeout(Duration::from_secs(20)), Ok(1));
    assert!(other.item(id).expect("read").is_none());
    rest.close();
    serving.join().expect("the loop ended");
    drop(other);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_sweep_as_the_rules_say_tells_how_many_it_took_and_then_none() {
    let dir = aside("sweep-as-kept");
    let store = Store::open(&dir.join("history.db")).expect("a store");
    let now = crate::app::now_ms();
    let hour = cp_core::keeping::AN_HOUR_MS;
    for side in [4, 5, 6] {
        keep(&store, &drawn(side), now - 5 * hour, None, None).expect("an old picture");
    }
    keep(&store, &drawn(7), now, None, None).expect("a recent picture");
    keep(&store, &text("old words"), now - 5 * hour, None, None).expect("old words");
    let config = dir.join("config.toml");
    let kept = cp_config::Config {
        rules: vec![cp_config::rules::KeepRule {
            app: None,
            kind: Some("image".to_owned()),
            keep: "1h".to_owned(),
        }],
        ..cp_config::Config::default()
    };
    cp_config::write(&config, &kept).expect("written");
    let thumbs = dir.join("thumbs");
    assert_eq!(sweep_as_kept(&store, &config, &thumbs), 3);
    assert_eq!(store.count().expect("counted"), 2);
    assert_eq!(sweep_as_kept(&store, &config, &thumbs), 0);
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_sweep_whose_rules_cannot_be_read_takes_nothing() {
    let dir = aside("sweep-unreadable");
    let store = Store::open(&dir.join("history.db")).expect("a store");
    let now = crate::app::now_ms();
    keep(&store, &text("old words"), now - 90 * A_DAY, None, None).expect("old words");
    let config = dir.join("config.toml");
    std::fs::write(&config, "keeps_days = [").expect("written");
    assert_eq!(sweep_as_kept(&store, &config, &dir.join("thumbs")), 0);
    assert_eq!(store.count().expect("counted"), 1);
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_engine_keeps_the_sweep_it_was_asked_for_until_its_loop_takes_it() {
    let engine = by_hand();
    assert!(engine.asked.lock().expect("free").is_none());
    engine.sweep_now(|_| {});
    assert!(engine.asked.lock().expect("free").is_some());
    let resting = std::time::Instant::now();
    assert!(engine.rest.rest(Duration::from_secs(20)));
    assert!(resting.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_sweep_counts_what_went_for_room_with_what_went_for_age() {
    let dir = aside("sweep-room");
    let store = Store::open(&dir.join("history.db")).expect("a store");
    let now = crate::app::now_ms();
    for (byte, at) in [(1u8, now - 2_000), (2, now - 1_000)] {
        let big = Item {
            kind: Some(Kind::Image),
            formats: vec![Format {
                id: SYNTHETIC_IMAGE.into(),
                payload: Payload::Inline(vec![byte; 700_000]),
            }],
        };
        keep(&store, &big, at, None, None).expect("a big picture");
    }
    let config = dir.join("config.toml");
    let kept = cp_config::Config {
        images_quota_mb: Some(1),
        ..cp_config::Config::default()
    };
    cp_config::write(&config, &kept).expect("written");
    assert_eq!(sweep_as_kept(&store, &config, &dir.join("thumbs")), 1);
    assert_eq!(store.count().expect("counted"), 1);
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_general_time_becomes_the_policy_the_settings_window_also_builds() {
    use cp_core::keeping::{AN_HOUR_MS, Lasts};
    for (lasts, hours, restart) in [
        (Lasts::Hours(1), Some(1), false),
        (Lasts::Hours(36), Some(36), false),
        (Lasts::Hours(48), Some(48), false),
        (Lasts::Hours(720), Some(720), false),
        (Lasts::Restart, None, true),
        (Lasts::Forever, None, false),
    ] {
        let kept = cp_config::Config {
            images_quota_mb: Some(1),
            ..cp_config::Config::default()
        }
        .lasting(lasts);
        let policy = policy_of(&kept);
        assert_eq!(
            policy.keep_for,
            hours.map(|hours| hours * AN_HOUR_MS),
            "{lasts:?}"
        );
        assert_eq!(policy.until_restart, restart, "{lasts:?}");
        assert_eq!(policy.bytes_at_most, Some(1024 * 1024), "{lasts:?}");
        assert!(policy.rules.is_empty(), "{lasts:?}");
        assert_eq!(
            policy.booted_at.is_some(),
            restart && here::booted_at().is_some(),
            "{lasts:?}"
        );
    }
}

#[test]
fn rules_beside_the_general_time_make_the_same_policy_on_both_sides() {
    use cp_core::keeping::{AN_HOUR_MS, Lasts};
    for (lasts, app, kind, keep, keep_for, restart) in [
        (Lasts::Restart, None, Some("image"), "forever", None, true),
        (
            Lasts::Hours(36),
            None,
            Some("text"),
            "restart",
            Some(36),
            false,
        ),
        (Lasts::Forever, Some("Mail"), None, "1h", None, false),
    ] {
        let kept = cp_config::Config {
            images_quota_mb: Some(1),
            rules: vec![cp_config::rules::KeepRule {
                app: app.map(str::to_owned),
                kind: kind.map(str::to_owned),
                keep: keep.to_owned(),
            }],
            ..cp_config::Config::default()
        }
        .lasting(lasts);
        let asks = restart || keep == "restart";
        let policy = policy_of(&kept);
        assert_eq!(
            policy.booted_at.is_some(),
            asks && here::booted_at().is_some()
        );
        assert_eq!(
            policy,
            cp_store::Policy {
                keep_for: keep_for.map(|hours| hours * AN_HOUR_MS),
                until_restart: restart,
                bytes_at_most: Some(1024 * 1024),
                rules: kept.keep_rules(),
                booted_at: policy.booted_at,
                ..cp_store::Policy::default()
            },
            "{lasts:?} with {keep}"
        );
    }
}

#[test]
fn a_copy_too_big_to_keep_is_told_by_its_size_and_not_as_unreadable() {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("a store");
    let one = |id: &str, payload| Format {
        id: id.into(),
        payload,
    };
    let said_of = |formats| {
        let item = Item {
            kind: Some(Kind::Image),
            formats,
        };
        noted_during(|| assert_eq!(keep(&store, &item, 1_000, None, None), None))
    };
    let mb = 1024 * 1024;

    let said = said_of(vec![
        one("CF_DIBV5", Payload::Announced { size: None }),
        one("CF_DIB", Payload::TooBig { size: 300 * mb }),
        one(SYNTHETIC_IMAGE, Payload::TooBig { size: 70 * mb }),
    ]);
    assert!(said.contains("because of its size"), "{said}");
    assert!(said.contains("CF_DIB takes 300 MB"), "{said}");
    assert!(!said.contains("nothing readable"), "{said}");

    let said = said_of(vec![one("CF_DIB", Payload::Absent)]);
    assert!(said.contains("nothing readable"), "{said}");
    assert!(!said.contains("size"), "{said}");
}
