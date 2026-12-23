use super::*;
use cp_core::item::{Format, Payload};
use cp_core::paste_as::Form;
use slint::Model;
use std::cell::Cell;
use std::rc::Rc;

fn made_of(stamp: Stamp, glimpse_len: usize) -> Made {
    Made {
        stamp,
        kind: Some(Kind::Text),
        shown: vec![Shown {
            form: None,
            glimpse: Glimpse::Ready("x".repeat(glimpse_len)),
        }],
    }
}

#[test]
fn a_made_menu_weighs_its_glimpses_and_a_row_for_each() {
    assert_eq!(made_of((1, 0), 10).bytes(), 10 + ROW_BYTES);
    let later = Made {
        stamp: (1, 0),
        kind: None,
        shown: vec![Shown {
            form: Some(Form::JsonPretty),
            glimpse: Glimpse::Later { ms: 5.0 },
        }],
    };
    assert_eq!(later.bytes(), ROW_BYTES);
}

#[test]
fn the_shelf_gives_back_what_was_kept_for_the_same_stamp() {
    let mut shelf = Shelf::new(1_000);
    assert_eq!(shelf.get(1, (1, 0)), None);
    shelf.put(1, made_of((1, 0), 10));
    assert_eq!(shelf.get(1, (1, 0)), Some(made_of((1, 0), 10)));
    assert_eq!(shelf.get(2, (1, 0)), None);
    assert_eq!(shelf.bytes(), 10 + ROW_BYTES);
}

#[test]
fn a_stale_stamp_misses_and_evicts_the_entry() {
    let mut shelf = Shelf::new(1_000);
    shelf.put(1, made_of((1, 0), 10));
    assert_eq!(shelf.get(1, (2, 0)), None);
    assert_eq!(shelf.bytes(), 0);
    assert_eq!(shelf.get(1, (1, 0)), None, "the old one is gone for good");
    shelf.put(2, made_of((1, 0), 10));
    assert_eq!(
        shelf.get(2, (1, 5)),
        None,
        "the ocr length is part of the stamp"
    );
}

#[test]
fn the_least_recently_used_entry_goes_first_when_the_room_runs_out() {
    let mut shelf = Shelf::new(200);
    shelf.put(1, made_of((1, 0), 100 - ROW_BYTES));
    shelf.put(2, made_of((2, 0), 100 - ROW_BYTES));
    assert!(shelf.get(1, (1, 0)).is_some());
    shelf.put(3, made_of((3, 0), 100 - ROW_BYTES));
    assert_eq!(shelf.get(2, (2, 0)), None, "nobody looked at it since");
    assert!(shelf.get(1, (1, 0)).is_some());
    assert!(shelf.get(3, (3, 0)).is_some());
    assert_eq!(shelf.bytes(), 200);
}

#[test]
fn several_entries_may_go_to_make_room_for_a_big_one() {
    let mut shelf = Shelf::new(300);
    for id in 1..=3 {
        shelf.put(id, made_of((id, 0), 100 - ROW_BYTES));
    }
    assert_eq!(shelf.bytes(), 300);
    shelf.put(4, made_of((4, 0), 250 - ROW_BYTES));
    assert_eq!(shelf.get(1, (1, 0)), None);
    assert_eq!(shelf.get(2, (2, 0)), None);
    assert!(shelf.get(4, (4, 0)).is_some());
    assert!(shelf.bytes() <= 300);
}

#[test]
fn an_entry_larger_than_the_whole_room_is_not_kept() {
    let mut shelf = Shelf::new(100);
    shelf.put(1, made_of((1, 0), 500));
    assert_eq!(shelf.get(1, (1, 0)), None);
    assert_eq!(shelf.bytes(), 0);
    shelf.put(2, made_of((1, 0), 10));
    shelf.put(2, made_of((2, 0), 500));
    assert_eq!(shelf.get(2, (2, 0)), None);
    assert_eq!(
        shelf.get(2, (1, 0)),
        None,
        "the old one was replaced by nothing"
    );
    assert_eq!(shelf.bytes(), 0);
}

#[test]
fn putting_an_entry_again_replaces_it_without_counting_it_twice() {
    let mut shelf = Shelf::new(1_000);
    shelf.put(1, made_of((1, 0), 10));
    shelf.put(1, made_of((2, 0), 20));
    assert_eq!(shelf.bytes(), 20 + ROW_BYTES);
    assert_eq!(shelf.get(1, (1, 0)), None);
}

#[test]
fn forgetting_an_entry_gives_its_room_back() {
    let mut shelf = Shelf::new(1_000);
    shelf.put(1, made_of((1, 0), 10));
    shelf.put(2, made_of((1, 0), 10));
    shelf.forget(1);
    assert_eq!(shelf.bytes(), 10 + ROW_BYTES);
    assert_eq!(shelf.get(1, (1, 0)), None);
    shelf.forget(1);
    shelf.forget(99);
    assert_eq!(shelf.bytes(), 10 + ROW_BYTES);
    assert!(shelf.get(2, (1, 0)).is_some());
}

fn near(left: f64, right: f64) {
    assert!((left - right).abs() < 1e-6, "{left} is not {right}");
}

fn took(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

#[test]
fn a_new_pace_trusts_the_guess_as_it_is() {
    near(Pace::new().of(100.0), 100.0);
    assert_eq!(Pace::default(), Pace::new());
}

#[test]
fn the_pace_learns_toward_the_ratio_of_what_happened_to_what_was_guessed() {
    let mut pace = Pace::new();
    pace.learn(100.0, took(200));
    near(pace.of(100.0), 130.0);
    for _ in 0..60 {
        pace.learn(100.0, took(200));
    }
    near(pace.of(100.0), 200.0);
    for _ in 0..120 {
        pace.learn(100.0, took(100));
    }
    near(pace.of(100.0), 100.0);
}

#[test]
fn the_pace_never_runs_away_from_a_wild_measurement() {
    let mut slow = Pace::new();
    for _ in 0..200 {
        slow.learn(100.0, took(60_000));
    }
    near(slow.of(1.0), Pace::SLOWEST);
    let mut fast = Pace::new();
    for _ in 0..200 {
        fast.learn(100.0, took(0));
    }
    near(fast.of(1.0), Pace::FASTEST);
}

#[test]
fn the_pace_ignores_guesses_too_small_to_measure() {
    let mut pace = Pace::new();
    pace.learn(4.9, took(5_000));
    pace.learn(0.0, took(5_000));
    assert_eq!(pace, Pace::new());
    pace.learn(5.0, took(50));
    assert_ne!(pace, Pace::new());
}

#[test]
fn reading_costs_a_fixed_pace_per_megabyte() {
    near(read_ms(1024 * 1024), READ_MS_PER_MB);
    near(read_ms(0), 0.0);
    near(read_ms(2 * 1024 * 1024), 2.0 * READ_MS_PER_MB);
}

fn ids(of: Vec<(i64, bool)>) -> Vec<i64> {
    of.into_iter().map(|(id, _)| id).collect()
}

#[test]
fn the_newest_ask_is_served_first() {
    let order = newest_first((1, false), [(2, false), (3, false)].into_iter());
    assert_eq!(ids(order), vec![3, 2, 1]);
    assert_eq!(newest_first((7, true), std::iter::empty()), vec![(7, true)]);
}

#[test]
fn an_item_asked_twice_is_made_once_at_its_newest_place() {
    let order = newest_first((1, false), [(2, false), (1, false), (3, false)].into_iter());
    assert_eq!(ids(order), vec![3, 1, 2]);
}

#[test]
fn an_ask_that_must_be_kept_wins_over_one_that_may_not() {
    assert_eq!(
        newest_first((1, true), [(2, false), (1, false)].into_iter()),
        vec![(1, true), (2, false)]
    );
    assert_eq!(
        newest_first((1, false), [(2, false), (1, true)].into_iter()),
        vec![(1, true), (2, false)]
    );
    assert_eq!(
        newest_first((1, false), [(1, false)].into_iter()),
        vec![(1, false)]
    );
}

fn at(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

#[test]
fn a_wait_shorter_than_two_hundred_milliseconds_shows_nothing() {
    let look = look_at(at(199), None);
    assert!(!look.busy);
    assert!(!look.slow);
    assert_eq!(look.left, None);
    assert!(!look_at(at(0), None).busy);
}

#[test]
fn a_wait_of_two_hundred_milliseconds_is_busy_and_of_a_second_is_slow() {
    let busy = look_at(at(200), None);
    assert!(busy.busy);
    assert!(!busy.slow);
    assert!(look_at(at(999), None).busy);
    assert!(!look_at(at(999), None).slow);
    assert!(look_at(at(1_000), None).slow);
    assert!(look_at(at(5_000), Some(100.0)).slow);
}

#[test]
fn a_long_guess_is_slow_as_soon_as_it_is_busy() {
    assert!(look_at(at(200), Some(1_000.0)).slow);
    assert!(look_at(at(200), Some(30_000.0)).slow);
    assert!(!look_at(at(200), Some(999.0)).slow);
    assert!(
        !look_at(at(100), Some(30_000.0)).slow,
        "nothing shows before it is busy"
    );
}

#[test]
fn the_progress_follows_the_guess_and_stops_short_of_done() {
    let half = look_at(at(500), Some(1_000.0));
    assert!((half.progress - 0.5).abs() < 1e-6);
    near(half.left.expect("a guess"), 500.0);
    let over = look_at(at(5_000), Some(1_000.0));
    assert!((over.progress - 0.95).abs() < 1e-6);
    near(over.left.expect("a guess"), 0.0);
    let start = look_at(at(0), Some(1_000.0));
    assert!(start.progress.abs() < 1e-6);
    near(start.left.expect("a guess"), 1_000.0);
}

#[test]
fn without_a_guess_the_progress_creeps_but_never_reaches_done() {
    let one = look_at(at(1_000), None);
    assert!((one.progress - 0.475).abs() < 1e-6);
    let mut last = 0.0;
    for seconds in [0, 1, 5, 30, 600, 100_000] {
        let progress = look_at(Duration::from_secs(seconds), None).progress;
        assert!(progress >= last && progress < 0.95, "{progress}");
        last = progress;
    }
}

#[test]
fn a_guess_of_nothing_is_no_guess() {
    let look = look_at(at(1_000), Some(0.0));
    assert_eq!(look.left, None);
    assert!((look.progress - 0.475).abs() < 1e-6);
    assert_eq!(look_at(at(1_000), Some(-5.0)).left, None);
}

#[test]
fn the_wait_says_the_seconds_left_or_nothing() {
    assert_eq!(wait_said(None), "");
    let language = crate::say::current();
    let expected = language.fill(
        cp_core::words::panel::FORM_MAKING,
        &[("seconds", &crate::handing::seconds_of(2_500.0))],
    );
    assert_eq!(wait_said(Some(2_500.0)), expected);
    assert!(wait_said(Some(2_500.0)).contains('3'));
    assert!(wait_said(Some(0.0)).contains('1'));
    assert!(wait_said(Some(20_000.0)).contains("20"));
}

fn row(key: &str, label: &str) -> crate::FormRow {
    crate::FormRow {
        key: key.into(),
        label: label.into(),
        preview: "".into(),
    }
}

fn shown_rows(rows: Vec<crate::FormRow>) -> slint::ModelRc<crate::FormRow> {
    slint::ModelRc::new(slint::VecModel::from(rows))
}

#[test]
fn rows_with_the_same_keys_are_renewed_in_place() {
    let shown = shown_rows(vec![row("a", "one"), row("b", "two")]);
    let renewed = renew_rows(&shown, vec![row("a", "uno"), row("b", "two")]);
    assert_eq!(renewed, Some(()));
    assert_eq!(shown.row_count(), 2);
    assert_eq!(shown.row_data(0).expect("a row").label.as_str(), "uno");
    assert_eq!(shown.row_data(1).expect("a row").label.as_str(), "two");
}

#[test]
fn rows_with_other_keys_or_another_count_are_not_renewed() {
    let shown = shown_rows(vec![row("a", "one"), row("b", "two")]);
    assert_eq!(renew_rows(&shown, vec![row("a", "x"), row("c", "y")]), None);
    assert_eq!(renew_rows(&shown, vec![row("a", "x")]), None);
    assert_eq!(
        renew_rows(&shown, vec![row("a", "x"), row("b", "y"), row("c", "z")]),
        None
    );
    assert_eq!(renew_rows(&shown, vec![row("b", "x"), row("a", "y")]), None);
    assert_eq!(shown.row_data(0).expect("a row").label.as_str(), "one");
    assert_eq!(shown.row_data(1).expect("a row").label.as_str(), "two");
    let empty = shown_rows(Vec::new());
    assert_eq!(renew_rows(&empty, Vec::new()), Some(()));
}

#[test]
fn a_ticket_nobody_waits_for_cannot_be_cancelled() {
    assert!(!cancel(Ticket(u64::MAX)));
    guessed_for(Ticket(u64::MAX), 5.0);
    landed_for(Ticket(u64::MAX), nothing(1, Form::JsonPretty));
}

fn waiting(ticket: Ticket) -> (Rc<Cell<f64>>, Rc<Cell<u32>>) {
    let guessed = Rc::new(Cell::new(0.0));
    let landed = Rc::new(Cell::new(0));
    let (said, came) = (guessed.clone(), landed.clone());
    WAITING.with(|waiting| {
        waiting.borrow_mut().insert(
            ticket.0,
            Waiter {
                guessed: Rc::new(move |ms| said.set(ms)),
                landed: Box::new(move |_| came.set(came.get() + 1)),
            },
        );
    });
    (guessed, landed)
}

#[test]
fn a_waiting_ticket_hears_the_guess_and_lands_once() {
    let ticket = Ticket(u64::MAX - 1);
    let (guessed, landed) = waiting(ticket);
    guessed_for(ticket, 42.0);
    near(guessed.get(), 42.0);
    assert_eq!(landed.get(), 0);
    landed_for(
        ticket,
        Formed::of(what(1, Form::JsonPretty), Some(Rendered::Text("x".into()))),
    );
    assert_eq!(landed.get(), 1);
    landed_for(ticket, nothing(1, Form::JsonPretty));
    assert_eq!(landed.get(), 1, "a ticket lands only once");
    assert!(!cancel(ticket));
}

#[test]
fn a_cancelled_ticket_hears_nothing_when_its_form_lands_late() {
    let ticket = Ticket(u64::MAX - 2);
    let (guessed, landed) = waiting(ticket);
    assert!(cancel(ticket));
    assert!(!cancel(ticket));
    guessed_for(ticket, 9.0);
    landed_for(ticket, nothing(1, Form::JsonPretty));
    near(guessed.get(), 0.0);
    assert_eq!(landed.get(), 0);
}

#[test]
fn a_listener_hears_every_clip_that_was_prepared() {
    let heard_ids = Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = heard_ids.clone();
    listen(move |id| sink.borrow_mut().push(id));
    let other = Rc::new(Cell::new(0));
    let count = other.clone();
    listen(move |_| count.set(count.get() + 1));
    heard(7);
    heard(9);
    assert_eq!(*heard_ids.borrow(), vec![7, 9]);
    assert_eq!(other.get(), 2);
}

#[test]
fn only_what_is_stored_in_a_clip_counts_as_its_size() {
    let item = Item {
        kind: None,
        formats: vec![
            Format {
                id: "a".into(),
                payload: Payload::Inline(vec![0; 10]),
            },
            Format {
                id: "b".into(),
                payload: Payload::Blob(vec![0; 5]),
            },
            Format {
                id: "c".into(),
                payload: Payload::TooBig { size: 1_000_000 },
            },
            Format {
                id: "d".into(),
                payload: Payload::Absent,
            },
        ],
    };
    assert_eq!(item_bytes(&item), 15);
}

#[cfg(windows)]
fn json_rows(size: usize) -> String {
    let mut out = String::from("[");
    let mut at = 0;
    while out.len() + 100 < size {
        if at > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            r#"{{"id":{at},"name":"user {at}","email":"u{at}@example.com","on":true}}"#
        ));
        at += 1;
    }
    out.push(']');
    out
}

#[cfg(windows)]
fn unicode_item(text: &str) -> Item {
    Item {
        kind: Some(cp_core::kind::classify_text(text)),
        formats: vec![Format {
            id: "CF_UNICODETEXT".into(),
            payload: Payload::stored(
                text.encode_utf16()
                    .chain([0])
                    .flat_map(u16::to_le_bytes)
                    .collect(),
            ),
        }],
    }
}

fn store_at(first: i64) -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("forming.db")).expect("a store");
    for at in 1..first {
        store
            .insert_text(&format!("pad-{at}"), "pad", at)
            .expect("a pad");
    }
    (dir, store)
}

#[test]
fn a_clip_that_is_gone_is_not_prepared() {
    let (_dir, store) = store_at(1);
    assert!(!prepared(&store, 4_242, true));
    assert!(!prepared(&store, 4_242, false));
}

#[test]
fn a_small_clip_is_kept_only_when_it_was_asked_for() {
    let (_dir, store) = store_at(1_100);
    let id = store.insert_text("small", "hello world", 5).expect("kept");
    assert!(id >= 1_100);
    forget(id);
    let stamp = store.content_stamp(id).expect("read").expect("there");
    assert!(
        !prepared(&store, id, false),
        "it is quick enough made as it is picked"
    );
    assert_eq!(kept(id, stamp), None);
    assert!(prepared(&store, id, true));
    let made = kept(id, stamp).expect("kept now");
    assert_eq!(made.stamp, stamp);
    assert!(made.shown.first().is_some_and(|row| row.form.is_none()));
    assert!(!prepared(&store, id, true), "it is already on the shelf");
    forget(id);
    assert_eq!(kept(id, stamp), None);
}

#[cfg(windows)]
#[test]
fn a_large_clip_is_prepared_kept_and_goes_stale_when_it_changes() {
    let (_dir, store) = store_at(1_200);
    let text = json_rows(4 * 1024 * 1024 + 4_096);
    let id = store
        .insert_item("big", &unicode_item(&text), "", 7)
        .expect("kept");
    forget(id);
    let stamp = store.content_stamp(id).expect("read").expect("there");
    assert_eq!(kept(id, stamp), None);
    assert!(
        prepared(&store, id, false),
        "ten megabytes of json is worth keeping"
    );
    let made = kept(id, stamp).expect("on the shelf");
    assert_eq!(made.kind, Some(Kind::Json));
    let forms: Vec<Option<Form>> = made.shown.iter().map(|row| row.form).collect();
    assert_eq!(
        forms,
        vec![
            None,
            Some(Form::JsonPretty),
            Some(Form::JsonMinified),
            Some(Form::JsonKeys),
            Some(Form::JsonTable)
        ]
    );
    assert!(
        made.shown
            .iter()
            .all(|row| matches!(row.glimpse, Glimpse::Ready(_)))
    );
    assert_eq!(
        kept(id, (stamp.0, stamp.1 + 1)),
        None,
        "a stale stamp misses"
    );
    assert_eq!(kept(id, stamp), None, "and the stale one is gone");
    assert!(prepared(&store, id, false));
    assert!(kept(id, stamp).is_some());
    store.set_ocr_text(id, "now it has words", 8).expect("read");
    let newer = store.content_stamp(id).expect("read").expect("there");
    assert_ne!(newer, stamp);
    assert!(prepared(&store, id, false), "a new stamp is prepared again");
    assert!(kept(id, newer).is_some());
    forget(id);
}

#[test]
fn a_private_clip_is_never_kept_even_when_asked_for() {
    let (_dir, store) = store_at(1_300);
    let id = store
        .insert_private("secret", &Item::plain("a private note"), "", 9, None)
        .expect("kept");
    forget(id);
    let stamp = store.content_stamp(id).expect("read").expect("there");
    assert!(!prepared(&store, id, true));
    assert_eq!(kept(id, stamp), None);
}

#[test]
fn a_picture_is_prepared_only_when_its_menu_asks_for_it() {
    let (_dir, store) = store_at(1_400);
    let picture = image::RgbImage::from_fn(2_400, 1_600, |x, y| {
        image::Rgb([(x % 251) as u8, (y % 241) as u8, ((x * y) % 239) as u8])
    });
    let mut png = std::io::Cursor::new(Vec::new());
    picture
        .write_to(&mut png, image::ImageFormat::Png)
        .expect("encoded");
    let item = Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: cp_core::item::SYNTHETIC_IMAGE.into(),
            payload: Payload::stored(png.into_inner()),
        }],
    };
    let id = store.insert_item("picture", &item, "", 11).expect("kept");
    forget(id);
    let stamp = store.content_stamp(id).expect("read").expect("there");
    assert!(
        !prepared(&store, id, false),
        "copying a picture does not encode it"
    );
    assert_eq!(kept(id, stamp), None);
    assert!(prepared(&store, id, true));
    assert!(kept(id, stamp).is_some());
    forget(id);
}

fn what(id: i64, form: Form) -> What {
    What::of(id, form, (11, 0), None)
}

fn nothing(id: i64, form: Form) -> Formed {
    Formed::of(what(id, form), None)
}

fn running(id: i64, form: Form, ticket: Ticket) {
    running_what(what(id, form), ticket);
}

fn running_what(what: What, ticket: Ticket) {
    RUNNING.with(|running| {
        running.borrow_mut().insert(
            what,
            Running {
                ticket,
                guessed: None,
            },
        );
    });
}

fn quiet_waiter(landed: Rc<Cell<u32>>) -> Waiter {
    Waiter {
        guessed: Rc::new(|_| {}),
        landed: Box::new(move |_| landed.set(landed.get() + 1)),
    }
}

#[test]
fn a_render_given_up_but_still_running_is_waited_for_again_instead_of_started_twice() {
    let ticket = Ticket(9_001);
    running(77, Form::JsonPretty, ticket);
    let landed = Rc::new(Cell::new(0));
    let again = rejoined(&what(77, Form::JsonPretty), quiet_waiter(landed.clone()));
    assert_eq!(again.ok(), Some(ticket));
    landed_for(ticket, nothing(77, Form::JsonPretty));
    assert_eq!(landed.get(), 1, "the new waiter hears the old render land");
    assert!(
        rejoined(&what(77, Form::JsonPretty), quiet_waiter(landed.clone())).is_err(),
        "once it landed nothing is left running to wait for"
    );
}

#[test]
fn a_render_someone_still_waits_for_is_not_taken_over() {
    let ticket = Ticket(9_002);
    running(78, Form::JsonPretty, ticket);
    let (_, first) = waiting(ticket);
    let landed = Rc::new(Cell::new(0));
    assert!(rejoined(&what(78, Form::JsonPretty), quiet_waiter(landed.clone())).is_err());
    assert!(
        rejoined(&what(78, Form::JsonMinified), quiet_waiter(landed.clone())).is_err(),
        "another form of the same clip is another render"
    );
    landed_for(ticket, nothing(78, Form::JsonPretty));
    assert_eq!(first.get(), 1);
    assert_eq!(landed.get(), 0);
}

#[test]
fn a_guess_heard_while_running_is_kept_for_whoever_waits_again() {
    let ticket = Ticket(9_003);
    running(79, Form::TokenClaims, ticket);
    guessed_for(ticket, 2_500.0);
    let kept = RUNNING.with(|running| {
        running
            .borrow()
            .get(&what(79, Form::TokenClaims))
            .and_then(|one| one.guessed)
    });
    assert_eq!(kept, Some(2_500.0));
    landed_for(ticket, nothing(79, Form::TokenClaims));
}

#[test]
fn closing_lets_go_of_what_the_window_thread_held_before_it_ends() {
    let held = Rc::new(Cell::new(0_u32));
    let counted = held.clone();
    listen(move |_| counted.set(counted.get() + 1));
    let landed = Rc::new(Cell::new(0));
    WAITING.with(|waiting| {
        waiting
            .borrow_mut()
            .insert(9_002, quiet_waiter(landed.clone()))
    });
    running(78, Form::JsonPretty, Ticket(9_002));
    close();
    heard(78);
    assert_eq!(held.get(), 0);
    assert_eq!(Rc::strong_count(&held), 1);
    assert_eq!(Rc::strong_count(&landed), 1);
    assert!(RUNNING.with(|running| running.borrow().is_empty()));
}

#[test]
fn a_render_of_what_the_clip_held_before_is_not_waited_for_again() {
    let ticket = Ticket(9_004);
    running_what(What::of(80, Form::JsonPretty, (11, 0), None), ticket);
    let landed = Rc::new(Cell::new(0));
    assert!(
        rejoined(
            &What::of(80, Form::JsonPretty, (12, 0), None),
            quiet_waiter(landed.clone())
        )
        .is_err(),
        "the clip was edited, so the old render is not what was picked"
    );
    assert!(
        rejoined(
            &What::of(80, Form::JsonPretty, (11, 40), None),
            quiet_waiter(landed.clone())
        )
        .is_err(),
        "the text read in the picture arrived since"
    );
    let some = ["a.txt".to_owned()];
    assert!(
        rejoined(
            &What::of(80, Form::JsonPretty, (11, 0), Some(&some)),
            quiet_waiter(landed.clone())
        )
        .is_err(),
        "only some of its files were picked this time"
    );
    assert_eq!(
        rejoined(
            &What::of(80, Form::JsonPretty, (11, 0), None),
            quiet_waiter(landed.clone())
        )
        .ok(),
        Some(ticket)
    );
    landed_for(ticket, nothing(80, Form::JsonPretty));
    assert_eq!(landed.get(), 1);
}

#[test]
fn a_form_is_handed_over_only_while_the_clip_still_holds_what_it_was_made_from() {
    let formed = || {
        Formed::of(
            What::of(81, Form::JsonPretty, (11, 0), None),
            Some(Rendered::Text("made".into())),
        )
    };
    assert_eq!(formed().id(), 81);
    assert_eq!(
        formed().while_it_holds(Some((11, 0))),
        Some(Some(Rendered::Text("made".into())))
    );
    assert_eq!(formed().while_it_holds(Some((12, 0))), None, "edited");
    assert_eq!(formed().while_it_holds(Some((11, 40))), None, "read since");
    assert_eq!(formed().while_it_holds(None), None, "taken out");
    assert_eq!(
        Formed::of(What::of(81, Form::JsonPretty, (11, 0), None), None)
            .while_it_holds(Some((11, 0))),
        Some(None),
        "a form that gave nothing is still said to have given nothing"
    );
}

#[test]
fn a_jpeg_holds_when_only_the_text_read_in_its_picture_arrived() {
    let jpeg = What::of(82, Form::ImageJpeg, (11, 0), None);
    assert!(jpeg.holds(Some((11, 40))));
    assert!(!jpeg.holds(Some((12, 40))), "another picture");
    assert_eq!(jpeg, What::of(82, Form::ImageJpeg, (11, 40), None));
    let read = What::of(82, Form::ImageOcr, (11, 0), None);
    assert!(!read.holds(Some((11, 40))));
}

#[test]
fn a_menu_is_owed_an_answer_from_when_it_is_taken_until_it_is_settled() {
    let mut owed = Owed::default();
    assert!(!owed.taken(5, || false), "nobody took the question");
    assert!(!owed.settled(5));
    assert!(owed.taken(5, || true));
    assert!(owed.taken(5, || true), "asked again while still owed");
    assert!(owed.settled(5));
    assert!(!owed.settled(5), "it is answered once");
    assert!(!owed.gone());
}

#[test]
fn whoever_leaves_says_which_menus_were_left_without_an_answer_and_takes_no_more() {
    let mut owed = Owed::default();
    assert!(owed.taken(5, || true));
    assert!(owed.taken(6, || true));
    assert!(owed.settled(6));
    assert_eq!(owed.left(), vec![5]);
    assert!(owed.gone());
    let asked = Cell::new(false);
    assert!(!owed.taken(7, || {
        asked.set(true);
        true
    }));
    assert!(!asked.get(), "nobody is there to be asked");
    assert!(owed.left().is_empty());
}

#[test]
fn a_question_nobody_hears_is_not_taken() {
    let (asking, heard) = Asking::new();
    drop(heard);
    assert!(!asking.ask_now(5));
    asking.ask(5);
    assert!(asking.left().is_empty());
}

#[test]
fn a_closed_worker_takes_no_more_questions() {
    let (asking, heard) = Asking::new();
    assert!(asking.ask_now(5));
    asking.close();
    assert!(!asking.ask_now(6));
    assert_eq!(heard.try_iter().collect::<Vec<_>>(), vec![(5, true)]);
}

#[test]
fn a_menu_that_was_taken_is_answered_even_when_its_clip_cannot_be_prepared() {
    let (_dir, store) = store_at(1);
    let (asking, _heard) = Asking::new();
    assert!(asking.ask_now(4_243));
    assert!(
        asking.answered(&store, 4_243, true),
        "the clip is gone, and its menu still hears so"
    );
    assert!(!asking.answered(&store, 4_243, true), "it was answered");
    assert!(!asking.answered(&store, 4_244, false), "nobody asked");
}

#[test]
fn a_worker_answers_what_it_is_asked_and_takes_no_more_once_it_left() {
    let (_dir, store) = store_at(1_600);
    let id = store.insert_text("asked", "hello there", 5).expect("kept");
    let stamp = store.content_stamp(id).expect("read").expect("there");
    forget(id);
    let (asking, heard) = Asking::new();
    assert!(asking.ask_now(id));
    let told = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        let (asked, heard_of) = (&asking, &told);
        scope.spawn(move || {
            let tell = |id| heard_of.lock().expect("told").push(id);
            work(asked, &store, &heard, &tell);
        });
        let began = Instant::now();
        while told.lock().expect("told").is_empty() && began.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(asking.ask_now(9_999_001), "it is still there to be asked");
        asking.close();
    });
    let told = told.into_inner().expect("told");
    assert_eq!(told.first(), Some(&id));
    assert!(kept(id, stamp).is_some());
    forget(id);
    assert!(!asking.ask_now(id), "it left");
    assert!(asking.left().is_empty(), "nothing is owed twice");
}

#[test]
fn a_worker_that_dies_answers_every_menu_it_owed_and_takes_no_more() {
    let (asking, _heard) = Asking::new();
    assert!(asking.ask_now(5));
    assert!(asking.ask_now(6));
    let told = std::sync::Mutex::new(Vec::new());
    let died = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name(crate::note::FORMING.to_owned())
            .spawn_scoped(scope, || {
                let tell = |id| told.lock().expect("told").push(id);
                let _leaving = Leaving {
                    asking: &asking,
                    tell: &tell,
                };
                panic!("a worker broke on purpose");
            })
            .expect("a thread")
            .join()
    });
    assert!(died.is_err());
    let mut told = told.into_inner().expect("told");
    told.sort_unstable();
    assert_eq!(told, vec![5, 6]);
    assert!(!asking.ask_now(7), "the next menu is made as it opens");
}

#[test]
fn a_clip_that_changes_while_it_is_prepared_is_read_again_and_kept_as_it_is_now() {
    let (_dir, store) = store_at(1_700);
    let id = store.insert_text("moving", "hello there", 5).expect("kept");
    forget(id);
    let now = store.content_stamp(id).expect("read").expect("there");
    let before = (now.0 + 1, now.1);
    let mut reads = 0;
    let mut stamped = || {
        reads += 1;
        Some(if reads == 1 { before } else { now })
    };
    assert!(prepared_as(&store, id, true, &mut stamped));
    assert_eq!(reads, 4, "read before and after, twice");
    assert_eq!(kept(id, now).map(|made| made.stamp), Some(now));
    assert_eq!(
        kept(id, before),
        None,
        "what it held before is not answered"
    );
    assert_eq!(kept(id, now), None, "and asking so lets go of it");
}

#[test]
fn a_clip_that_never_stops_changing_is_given_up_and_never_kept() {
    let (_dir, store) = store_at(1_800);
    let id = store
        .insert_text("restless", "hello there", 5)
        .expect("kept");
    forget(id);
    let now = store.content_stamp(id).expect("read").expect("there");
    let mut reads = 0;
    let mut stamped = || {
        reads += 1;
        Some((now.0 + reads, now.1))
    };
    assert!(!prepared_as(&store, id, true, &mut stamped));
    assert_eq!(reads, 6);
    assert_eq!(kept(id, now), None);
    assert_eq!(kept(id, (now.0 + 6, now.1)), None);
}
