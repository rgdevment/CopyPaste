use super::*;
use cp_core::item::{Format, Payload, SYNTHETIC_IMAGE};
use cp_core::ocr_lines::Unread;
use std::sync::Mutex;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

type Answer = Result<Option<String>, Unread>;

fn picture(side: u32) -> Item {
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

fn somewhere() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("opened");
    (dir, store)
}

fn kept(store: &Store, side: u32) -> i64 {
    keep(store, &picture(side), i64::from(side), None, None)
        .expect("stored")
        .id
}

fn held() -> (Sender<Answer>, Reader) {
    let (release, gate) = channel::<Answer>();
    let gate = Mutex::new(gate);
    let reader = Reader::new(
        move |_| gate.lock().expect("the gate").recv().unwrap_or(Err(Unread)),
        GIVES_UP_AFTER,
    );
    (release, reader)
}

fn begun(store: &Store, id: i64, reader: &mut Reader) {
    let (was, _) = store
        .content_stamp(id)
        .expect("the stamp")
        .expect("is here");
    reader.begin(id, was, vec![1]);
}

fn run_dry(store: &Store, thumbs: &Path, reader: &mut Reader) {
    let quiet = (0..32).any(|_| !errand_sized(store, thumbs, &|_| {}, SIDE, reader));
    assert!(quiet, "the errands never went quiet");
}

fn run_until_landed(store: &Store, thumbs: &Path, reader: &mut Reader) {
    let limit = Instant::now() + Duration::from_secs(5);
    while !reader.free() {
        assert!(Instant::now() < limit, "the reading never landed");
        errand_sized(store, thumbs, &|_| {}, SIDE, reader);
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn due_now(store: &Store) -> Vec<i64> {
    store
        .take_pending("ocr", crate::app::now_ms(), 10)
        .expect("the queue")
}

fn queued(store: &Store) -> Vec<i64> {
    store
        .take_pending("ocr", crate::app::now_ms() + LATER * 1_000, 10)
        .expect("the queue")
}

fn round_of(store: &Store, id: i64) -> Option<String> {
    store.meta(id, cp_store::OCR_ROUND).expect("meta")
}

fn found_by(store: &Store, words: &str) -> Vec<i64> {
    let filter = cp_store::Filter {
        query: Some(words.into()),
        ..cp_store::Filter::default()
    };
    let page = store.list(&filter, 10, None).expect("listed");
    page.rows.iter().map(|row| row.id).collect()
}

#[test]
fn a_reading_that_outlasts_the_wait_is_not_stamped_and_its_text_is_kept_when_it_lands() {
    if !here::ocr_available() {
        return;
    }
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let id = kept(&store, 32);
    let (release, mut reader) = held();

    let started = Instant::now();
    run_dry(&store, &thumbs, &mut reader);

    assert!(started.elapsed() >= READS_FOR);
    assert!(!reader.free());
    assert_eq!(round_of(&store, id), None);
    assert_eq!(due_now(&store), [id]);

    release.send(Ok(Some("harbor".into()))).expect("listening");
    run_until_landed(&store, &thumbs, &mut reader);

    assert_eq!(found_by(&store, "harbor"), [id]);
    assert_eq!(round_of(&store, id).as_deref(), Some(OCR_ROUND));
    assert!(queued(&store).is_empty());
}

#[test]
fn what_waits_behind_a_hung_reading_is_left_alone_while_the_rest_goes_on() {
    if !here::ocr_available() {
        return;
    }
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let first = kept(&store, 32);
    let (release, mut reader) = held();
    begun(&store, first, &mut reader);
    let second = kept(&store, 40);

    run_dry(&store, &thumbs, &mut reader);

    assert!(store.thumb_path(second).expect("read").is_some());
    assert_eq!(round_of(&store, second), None);
    assert_eq!(due_now(&store), [second, first]);
    assert!(!errand_sized(&store, &thumbs, &|_| {}, SIDE, &mut reader));

    release.send(Ok(Some("harbor".into()))).expect("listening");
    release.send(Ok(Some("lantern".into()))).expect("listening");
    run_until_landed(&store, &thumbs, &mut reader);
    run_dry(&store, &thumbs, &mut reader);
    run_until_landed(&store, &thumbs, &mut reader);

    assert_eq!(found_by(&store, "harbor"), [first]);
    assert_eq!(found_by(&store, "lantern"), [second]);
    assert!(queued(&store).is_empty());
}

#[test]
fn a_failed_reading_is_tried_again_and_left_unstamped_for_the_next_launch() {
    if !here::ocr_available() {
        return;
    }
    let (_dir, store) = somewhere();
    let id = kept(&store, 32);
    let mut reader = Reader::new(|_| Err(Unread), GIVES_UP_AFTER);

    for attempt in 1..Store::MAX_ATTEMPTS {
        assert!(read_out(&store, id, crate::app::now_ms(), &mut reader));
        assert!(due_now(&store).is_empty(), "attempt {attempt} waits");
        assert_eq!(queued(&store), [id], "attempt {attempt} is retried");
    }
    assert!(read_out(&store, id, crate::app::now_ms(), &mut reader));

    assert!(queued(&store).is_empty());
    assert_eq!(round_of(&store, id), None);
    unread_again(&store);
    assert_eq!(due_now(&store), [id]);
}

#[test]
fn an_image_without_text_is_stamped_and_not_queued_again() {
    if !here::ocr_available() {
        return;
    }
    let (_dir, store) = somewhere();
    let id = kept(&store, 32);
    let mut reader = Reader::new(|_| Ok(None), GIVES_UP_AFTER);

    assert!(read_out(&store, id, 1_000, &mut reader));

    assert_eq!(round_of(&store, id).as_deref(), Some(OCR_ROUND));
    unread_again(&store);
    assert!(queued(&store).is_empty());
}

#[test]
fn a_stamp_from_the_round_before_is_read_once_more() {
    if !here::ocr_available() {
        return;
    }
    let (_dir, store) = somewhere();
    let id = kept(&store, 32);
    store
        .set_meta(id, cp_store::OCR_ROUND, "1")
        .expect("stamped");
    store.work_done(id, "ocr").expect("taken off");
    let mut reader = Reader::new(|_| Ok(None), GIVES_UP_AFTER);

    unread_again(&store);
    assert_eq!(queued(&store), [id]);
    assert!(read_out(&store, id, 1_000, &mut reader));
    unread_again(&store);

    assert!(queued(&store).is_empty());
}

#[test]
fn an_image_deleted_while_it_is_read_stays_gone() {
    if !here::ocr_available() {
        return;
    }
    let (dir, store) = somewhere();
    let thumbs = dir.path().join("thumbs");
    let id = kept(&store, 32);
    let (release, mut reader) = held();
    begun(&store, id, &mut reader);

    store.mark_deleted(id, 2_000).expect("deleted");
    release.send(Ok(Some("harbor".into()))).expect("listening");
    run_until_landed(&store, &thumbs, &mut reader);

    assert!(found_by(&store, "harbor").is_empty());
    assert!(
        store
            .item(id)
            .expect("read")
            .is_none_or(|it| it.formats.is_empty())
    );
    assert_eq!(round_of(&store, id), None);
    assert!(queued(&store).is_empty());
}

#[test]
fn the_text_of_what_an_item_no_longer_holds_is_not_written() {
    if !here::ocr_available() {
        return;
    }
    let (_dir, store) = somewhere();
    let id = kept(&store, 32);
    let (release, mut reader) = held();
    begun(&store, id, &mut reader);

    store.restyle(id, &picture(40), 2_000).expect("changed");
    release.send(Ok(Some("harbor".into()))).expect("listening");
    let landed = reader.landed(Duration::from_secs(5)).expect("landed");
    assert!(read_landed(&store, landed, 3_000));

    assert!(found_by(&store, "harbor").is_empty());
    assert_eq!(round_of(&store, id), None);
    assert_eq!(due_now(&store), [id]);
}
