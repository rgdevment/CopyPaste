use super::*;
use cp_core::kind::Kind;
use slint::Model;
use slint::platform::{Key, WindowEvent};

thread_local! {
    static PLATFORM: Cell<bool> = const { Cell::new(false) };
}

fn listed(kind: Kind, preview: &str, label: Option<&str>) -> Listed {
    Listed {
        id: 1,
        modified_at: 0,
        created_at: 0,
        kind: Some(kind),
        preview: preview.into(),
        app: None,
        label: label.map(str::to_owned),
        color: 0,
        thumb_path: None,
        paste_count: 0,
        last_used_at: None,
        broken_since: None,
        pinned: false,
        group: String::new(),
        files: None,
        snippet: None,
    }
}

struct Bench {
    quick: Rc<Quick>,
    store: Rc<Store>,
    ahead: Arc<AtomicIsize>,
}

fn bench(copied: &[&str]) -> Bench {
    if !PLATFORM.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let store = Rc::new(Store::in_memory().expect("a store in memory"));
    for (at, text) in copied.iter().enumerate() {
        store
            .insert_text(&format!("copy-{at}"), text, 1_000 + at as i64)
            .expect("the copy is kept");
    }
    let ahead = Arc::new(AtomicIsize::new(0));
    let held = store.clone();
    let writer = Rc::new(crate::writer::Writer::start(
        "nowhere/history.db".into(),
        || {},
    ));
    let quick = Quick::new(
        Rc::new(move || Aim {
            store: held.clone(),
            engine: None,
            writer: writer.clone(),
            kept: crate::kept::resolve(
                None,
                &cp_config::look::choices(
                    &cp_config::look::fonts_here(),
                    &cp_config::look::Installed::default(),
                    std::path::Path::new("/fonts"),
                    &|_: &std::path::Path| false,
                ),
            ),
        }),
        ahead.clone(),
    );
    Bench {
        quick,
        store,
        ahead,
    }
}

fn card(bench: &Bench) -> Chooser {
    bench
        .quick
        .chooser
        .get()
        .map(ComponentHandle::clone_strong)
        .expect("the card was drawn")
}

fn press(chooser: &Chooser, text: impl Into<slint::SharedString>) {
    let text = text.into();
    chooser
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    chooser
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
}

fn tick(ms: u64) {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(ms));
}

#[test]
fn the_card_is_headed_by_the_name_it_was_given() {
    let row = listed(Kind::Json, "{\"a\":1}", Some("  config  "));
    assert_eq!(subject_of(&row), "config");
}

#[test]
fn without_a_name_the_card_is_headed_by_what_was_copied_on_one_line() {
    let row = listed(Kind::Text, "hola\n   mundo  ", Some("   "));
    assert_eq!(subject_of(&row), "hola mundo");
}

#[test]
fn a_file_is_headed_by_its_name_as_the_panel_heads_it() {
    let row = listed(
        Kind::File,
        "C:\\Users\\ana\\Documents\\informe-final.docx",
        None,
    );
    let body = crate::view::body_of(&row);
    let folder = crate::folder::parts_of(&row.preview);
    assert_eq!(
        subject_of(&row),
        crate::view::headline_of(&row, &body, folder.as_ref())
    );
    assert!(
        !subject_of(&row).contains("Documents"),
        "{}",
        subject_of(&row)
    );
}

#[test]
fn an_empty_history_draws_the_card_but_never_shows_it() {
    let bench = bench(&[]);
    bench.quick.choose();
    assert!(!card(&bench).window().is_visible());
}

#[test]
fn the_card_speaks_a_moment_after_it_opens() {
    let bench = bench(&["older", "newest"]);
    bench.quick.choose();
    let chooser = card(&bench);
    assert!(!chooser.get_telling());
    i_slint_backend_testing::mock_elapsed_time(crate::showing::TELLS_AFTER);
    assert!(chooser.get_telling());
    bench.quick.choose();
    assert!(!chooser.get_telling());
}

#[test]
fn the_card_takes_its_spoken_words_again_each_time_it_opens() {
    let bench = bench(&["older", "newest"]);
    bench.quick.choose();
    let chooser = card(&bench);
    let words = chooser.global::<crate::Words>();
    words.set_previous("the one before".into());
    words.set_next("the one after".into());

    bench.quick.choose();
    let told = |label: &str| {
        i_slint_backend_testing::ElementHandle::find_by_accessible_label(&chooser, label)
            .next()
            .is_some()
    };
    assert!(told(crate::say::say(cp_core::words::panel::PREVIOUS)));
    assert!(told(crate::say::say(cp_core::words::panel::NEXT)));
    assert!(!told("the one before") && !told("the one after"));
}

#[test]
fn the_card_opens_on_the_newest_copy_with_every_way_to_paste_it() {
    let bench = bench(&["older", "newest"]);
    bench.quick.choose();
    let chooser = card(&bench);
    assert!(chooser.window().is_visible());
    assert_eq!(chooser.get_subject(), "newest");
    assert_eq!(chooser.get_kind(), "text");
    assert_eq!(chooser.get_current(), 0);
    assert!(chooser.get_older());
    assert!(!chooser.get_newer());
    assert!(chooser.get_rows().row_count() > 0);
    assert_eq!(chooser.get_complaint(), "");
    assert!(!chooser.get_hints().is_empty());
    assert!(chooser.get_tall() > 0.0);
}

#[test]
fn the_arrows_walk_back_through_the_history_and_stop_at_both_ends() {
    let bench = bench(&["older", "newest"]);
    bench.quick.choose();
    let chooser = card(&bench);
    let at = chooser.window().position();
    press(&chooser, Key::LeftArrow);
    assert_eq!(chooser.get_subject(), "older");
    assert_eq!(chooser.get_spoken(), "Texto, older");
    assert_eq!(
        chooser.window().position(),
        at,
        "the card stays where it opened"
    );
    assert!(chooser.get_newer());
    assert!(!chooser.get_older());
    press(&chooser, Key::LeftArrow);
    assert_eq!(chooser.get_subject(), "older");
    bench.quick.step(&chooser, 1);
    assert_eq!(
        chooser.get_subject(),
        "older",
        "past the oldest it stays put"
    );
    press(&chooser, Key::RightArrow);
    assert_eq!(chooser.get_subject(), "newest");
    bench.quick.step(&chooser, -1);
    assert_eq!(
        chooser.get_subject(),
        "newest",
        "before the newest it stays put"
    );
}

#[test]
fn up_and_down_move_through_the_ways_without_leaving_them() {
    let bench = bench(&["newest"]);
    bench.quick.choose();
    let chooser = card(&bench);
    let last = chooser.get_rows().row_count() as i32 - 1;
    press(&chooser, Key::UpArrow);
    assert_eq!(chooser.get_current(), 0);
    for _ in 0..=last + 2 {
        press(&chooser, Key::DownArrow);
    }
    assert_eq!(chooser.get_current(), last);
}

#[test]
fn escape_closes_the_card_and_forgets_where_it_was_going() {
    let bench = bench(&["newest"]);
    bench.ahead.store(0, Ordering::Relaxed);
    bench.quick.choose();
    let chooser = card(&bench);
    press(&chooser, Key::Escape);
    assert!(!chooser.window().is_visible());
    assert_eq!(bench.ahead.load(Ordering::Relaxed), 0);
}

#[test]
fn a_way_that_cannot_be_pasted_is_told_on_the_card_and_then_let_go() {
    let bench = bench(&["newest"]);
    bench.quick.choose();
    let chooser = card(&bench);
    let showing = bench.quick.showing.get().expect("a copy is showing");
    bench
        .store
        .mark_deleted(showing, 5_000)
        .expect("the copy is gone");
    press(&chooser, "1");
    assert!(chooser.window().is_visible());
    assert_ne!(chooser.get_complaint(), "");
    tick(COMPLAINS_FOR.as_millis() as u64 + 50);
    assert_eq!(chooser.get_complaint(), "");
}

#[test]
fn enter_and_a_number_take_the_way_they_point_at() {
    let bench = bench(&["newest"]);
    bench.quick.choose();
    let chooser = card(&bench);
    let showing = bench.quick.showing.get().expect("a copy is showing");
    bench
        .store
        .mark_deleted(showing, 5_000)
        .expect("the copy is gone");
    press(&chooser, Key::Return);
    assert_ne!(chooser.get_complaint(), "");
    chooser.set_complaint(Default::default());
    press(&chooser, "9");
    assert_eq!(chooser.get_complaint(), "", "there is no ninth way");
}

#[test]
fn plain_with_no_window_behind_pastes_nothing_and_closes_the_card() {
    let bench = bench(&["newest"]);
    bench.quick.choose();
    let chooser = card(&bench);
    bench.quick.plain();
    assert!(!chooser.window().is_visible());
}

#[test]
fn plain_over_an_empty_history_leaves_the_target_untouched_by_no_card() {
    let bench = bench(&[]);
    bench.ahead.store(42, Ordering::Relaxed);
    bench.quick.plain();
    assert!(bench.quick.chooser.get().is_none());
}

#[test]
fn plain_that_finds_no_text_opens_the_card_and_says_why() {
    let bench = bench(&[""]);
    bench.ahead.store(42, Ordering::Relaxed);
    bench.quick.plain();
    let chooser = card(&bench);
    assert!(chooser.window().is_visible());
    assert_ne!(chooser.get_complaint(), "");
    assert_eq!(bench.ahead.load(Ordering::Relaxed), 42);
}

#[test]
fn a_paste_that_never_landed_brings_the_card_back_with_the_reason() {
    let bench = bench(&["newest"]);
    bench.quick.choose();
    let chooser = card(&bench);
    let _ = chooser.hide();
    delivered(
        &Rc::downgrade(&bench.quick),
        42,
        here::Sent::Degraded(cp_core::paste::Failure::TargetElevated),
    );
    assert!(chooser.window().is_visible());
    assert_ne!(chooser.get_complaint(), "");
    assert_eq!(bench.ahead.load(Ordering::Relaxed), 42);
}

#[test]
fn a_paste_with_nowhere_to_go_closes_the_card() {
    let bench = bench(&["newest"]);
    bench.quick.choose();
    let chooser = card(&bench);
    delivered(&Rc::downgrade(&bench.quick), 42, here::Sent::Nobody);
    assert!(!chooser.window().is_visible());
    bench.quick.choose();
    delivered(&Rc::downgrade(&bench.quick), 42, here::Sent::Done);
    assert!(chooser.window().is_visible());
}

#[test]
fn a_finished_paste_for_a_card_that_is_gone_is_ignored() {
    let gone = {
        let bench = bench(&["newest"]);
        Rc::downgrade(&bench.quick)
    };
    delivered(&gone, 42, here::Sent::Nobody);
    let never_drawn = bench(&["newest"]);
    delivered(&Rc::downgrade(&never_drawn.quick), 42, here::Sent::Nobody);
    assert!(never_drawn.quick.chooser.get().is_none());
}

#[test]
fn losing_the_focus_puts_the_card_away_on_the_next_turn() {
    let bench = bench(&["newest"]);
    bench.quick.choose();
    let chooser = card(&bench);
    bench.ahead.store(42, Ordering::Relaxed);
    left(&chooser, bench.ahead.clone(), || false);
    assert!(
        chooser.window().is_visible(),
        "not in the middle of the event"
    );
    tick(1);
    assert_eq!(
        bench.ahead.load(Ordering::Relaxed),
        0,
        "clicking elsewhere forgets where it was going, once the switch is over"
    );
    assert!(!chooser.window().is_visible());
    bench.ahead.store(42, Ordering::Relaxed);
    left(&chooser, bench.ahead.clone(), || false);
    tick(1);
    assert!(!chooser.window().is_visible());
    assert_eq!(
        bench.ahead.load(Ordering::Relaxed),
        42,
        "a card already put away by us keeps the target for the paste in flight"
    );
}

#[test]
fn putting_the_card_down_on_quitting_is_safe_drawn_or_not() {
    let never_drawn = bench(&[]);
    never_drawn.quick.ground();
    let drawn = bench(&["newest"]);
    drawn.quick.choose();
    drawn.quick.ground();
}

#[test]
fn the_card_is_drawn_before_it_is_ever_asked_for_and_stays_hidden() {
    let bench = bench(&["newest"]);
    assert!(bench.quick.chooser.get().is_none());
    assert!(bench.quick.draw());
    let chooser = card(&bench);
    assert!(!chooser.window().is_visible(), "drawn, not shown");
    assert!(bench.quick.draw(), "drawing twice keeps the same card");
    bench.quick.choose();
    assert!(card(&bench).window().is_visible());
}

#[test]
fn the_card_comes_forward_in_the_same_turn_it_shows() {
    let bench = bench(&["newest"]);
    bench.quick.draw();
    bench.quick.choose();
    let chooser = card(&bench);
    assert!(chooser.window().is_visible());
    assert_eq!(chooser.get_current(), 0, "ready for the keys right away");
}

#[test]
fn leaving_the_card_for_a_window_of_our_own_keeps_where_it_was_going() {
    let bench = bench(&["newest"]);
    bench.quick.choose();
    let chooser = card(&bench);
    bench.ahead.store(42, Ordering::Relaxed);
    left(&chooser, bench.ahead.clone(), || true);
    assert_eq!(
        bench.ahead.load(Ordering::Relaxed),
        42,
        "the panel opened over the card still pastes where the user was"
    );
    tick(1);
    assert!(!chooser.window().is_visible());
}

#[test]
fn the_card_is_as_big_as_it_draws_times_the_zoom_it_keeps() {
    let bench = bench(&["one"]);
    assert!(bench.quick.draw());
    let chooser = card(&bench);
    chooser.global::<crate::Theme>().set_zoom(1.25);
    assert_eq!(kept_zoom(&chooser), 1.25);
    let (wide, tall) = size_of(&chooser);
    assert!(chooser.get_wide() > 0.0 && chooser.get_tall() > 0.0);
    assert_eq!(wide, f64::from(chooser.get_wide()) * 1.25);
    assert_eq!(tall, f64::from(chooser.get_tall()) * 1.25);
}

fn large_json(bench: &Bench) -> i64 {
    let mut text = String::from("[");
    while text.len() < 300 * 1024 {
        text.push_str("{\"name\":\"row\",\"count\":12},");
    }
    text.push_str("{\"last\":true}]");
    let item = cp_core::item::Item {
        kind: Some(cp_core::kind::classify_text(&text)),
        formats: vec![cp_core::item::Format {
            id: cp_core::item::SYNTHETIC_TEXT.into(),
            payload: cp_core::item::Payload::Inline(text.into_bytes()),
        }],
    };
    bench
        .store
        .insert_item("large", &item, "", 9_000)
        .expect("the large copy is kept")
}

fn making(bench: &Bench) -> Ticket {
    bench
        .quick
        .making
        .borrow()
        .as_ref()
        .expect("a form is being made")
        .ticket
}

fn formed(bench: &Bench, id: i64, moved: i64) -> forming::Formed {
    let stamp = bench.store.content_stamp(id).expect("read").expect("there");
    forming::Formed::of(
        forming::What::of(
            id,
            cp_core::paste_as::Form::JsonPretty,
            (stamp.0 + moved, stamp.1),
            None,
        ),
        Some(cp_core::paste_as::Rendered::Text("made before".into())),
    )
}

#[test]
fn a_large_form_is_made_aside_while_the_card_waits_and_escape_gives_it_up() {
    let bench = bench(&["older"]);
    let id = large_json(&bench);
    bench.quick.choose();
    let chooser = card(&bench);
    assert_eq!(bench.quick.showing.get(), Some(id));
    press(&chooser, "2");
    assert_eq!(chooser.get_making(), "json-pretty");
    assert!(chooser.window().is_visible(), "the card waits for its form");
    let first = making(&bench);
    press(&chooser, "3");
    press(&chooser, Key::LeftArrow);
    assert_eq!(chooser.get_making(), "json-pretty", "one form at a time");
    assert_eq!(bench.quick.showing.get(), Some(id));
    std::thread::sleep(forming::SHOWS_WORK_AFTER + Duration::from_millis(80));
    tick(150);
    assert!(chooser.get_busy());
    press(&chooser, Key::Escape);
    assert_eq!(chooser.get_making(), "");
    assert!(!chooser.get_busy());
    assert!(bench.quick.making.borrow().is_none());
    assert!(
        chooser.window().is_visible(),
        "escape gives up the form, not the card"
    );
    press(&chooser, "2");
    assert_eq!(
        making(&bench),
        first,
        "what is still being made is waited for again"
    );
    chooser.invoke_cancel();
    assert_eq!(chooser.get_making(), "");
}

#[test]
fn stepping_to_another_copy_gives_up_the_form_that_was_being_made() {
    let bench = bench(&["older"]);
    let id = large_json(&bench);
    bench.quick.choose();
    let chooser = card(&bench);
    press(&chooser, "2");
    let ticket = making(&bench);
    chooser.invoke_step(1);
    assert_eq!(chooser.get_making(), "");
    assert_ne!(bench.quick.showing.get(), Some(id));
    assert_eq!(chooser.get_subject(), "older");
    forming::landed_for(ticket, formed(&bench, id, 0));
    assert!(
        chooser.window().is_visible(),
        "nothing was pasted from the copy left behind"
    );
    assert_eq!(chooser.get_complaint(), "");
}

#[test]
fn a_form_that_lands_after_its_copy_changed_is_refused_on_the_card() {
    let bench = bench(&["older"]);
    let id = large_json(&bench);
    bench.quick.choose();
    let chooser = card(&bench);
    press(&chooser, "2");
    forming::landed_for(making(&bench), formed(&bench, id, 1));
    assert_eq!(chooser.get_making(), "");
    assert!(bench.quick.making.borrow().is_none());
    assert!(chooser.window().is_visible());
    assert_ne!(chooser.get_complaint(), "");
}

#[test]
fn a_form_that_lands_for_a_card_showing_another_copy_is_dropped() {
    let bench = bench(&["older"]);
    let id = large_json(&bench);
    bench.quick.choose();
    let chooser = card(&bench);
    press(&chooser, "2");
    let ticket = making(&bench);
    bench.quick.showing.set(Some(id + 1));
    forming::landed_for(ticket, formed(&bench, id, 0));
    assert_eq!(chooser.get_making(), "");
    assert_eq!(chooser.get_complaint(), "");
    assert!(chooser.window().is_visible());
}

#[test]
fn the_card_hears_that_its_copy_was_prepared_and_keeps_the_way_it_was_on() {
    let bench = bench(&["older"]);
    let id = large_json(&bench);
    bench.quick.choose();
    let chooser = card(&bench);
    let ways = chooser.get_rows().row_count();
    assert!(ways >= 5);
    chooser.set_current(2);
    forming::heard(id + 1);
    forming::heard(id);
    assert_eq!(chooser.get_rows().row_count(), ways);
    assert_eq!(chooser.get_current(), 2);
    let on = chooser.get_rows().row_data(2).expect("a way").key;
    let fewer: Vec<crate::FormRow> = chooser.get_rows().iter().skip(1).collect();
    chooser.set_rows(ModelRc::from(Rc::new(slint::VecModel::from(fewer))));
    chooser.set_current(1);
    forming::heard(id);
    assert_eq!(chooser.get_rows().row_count(), ways);
    assert_eq!(chooser.get_current(), 2);
    assert_eq!(chooser.get_rows().row_data(2).expect("a way").key, on);
    bench.quick.hide();
    forming::heard(id);
    assert!(!chooser.window().is_visible());
}

#[test]
fn the_newest_offered_to_paste_as_skips_a_private_copy_past_its_time() {
    let bench = bench(&["older"]);
    bench
        .store
        .insert_private(
            "secret",
            &cp_core::item::Item::plain("secret"),
            "secret",
            crate::app::now_ms() - 13 * 60 * 60 * 1_000,
            None,
        )
        .expect("a private copy");
    let mut aim = (bench.quick.reach)();
    aim.kept.private_for = cp_config::PrivateFor::TwelveHours;

    let (row, older) = aim.newest(0).expect("something to offer");

    assert_eq!(row.preview, "older");
    assert!(!older);
    assert!(aim.newest(1).is_none());
}

fn denied(copied: &[&str]) -> (Bench, Chooser) {
    let bench = bench(copied);
    crate::granting::without_permission();
    bench.quick.choose();
    let chooser = card(&bench);
    delivered(
        &Rc::downgrade(&bench.quick),
        42,
        here::Sent::Degraded(Failure::SendDenied),
    );
    tick(300);
    (bench, chooser)
}

fn offers(chooser: &Chooser) -> bool {
    !chooser.get_grant().line.is_empty()
}

#[test]
fn a_chosen_paste_without_the_permission_offers_to_grant_it_on_the_card() {
    let (bench, chooser) = denied(&["newest"]);
    assert!(offers(&chooser));
    assert_eq!(chooser.get_complaint(), "");
    tick(60_000);
    assert!(offers(&chooser));
    press(&chooser, Key::UpArrow);
    press(&chooser, Key::Return);
    assert_eq!(crate::granting::asked_and_opened(), (1, 0));
    assert!(!chooser.window().is_visible());
    bench.quick.choose();
    assert!(offers(&chooser));
    assert_eq!(chooser.get_notice_at(), -1);
    press(&chooser, Key::UpArrow);
    press(&chooser, Key::Return);
    assert_eq!(crate::granting::asked_and_opened(), (1, 1));
    assert!(!chooser.window().is_visible());
}

#[test]
fn a_plain_paste_without_the_permission_offers_to_grant_it_on_the_card() {
    let bench = bench(&["newest"]);
    crate::granting::without_permission();
    bench.quick.excuse(Failure::SendDenied, "it stays copied");
    assert!(offers(&card(&bench)));
}

#[test]
fn escape_puts_the_offer_away_before_it_closes_the_card() {
    let (_bench, chooser) = denied(&["newest"]);
    press(&chooser, Key::UpArrow);
    press(&chooser, Key::Escape);
    assert!(!offers(&chooser));
    assert!(chooser.window().is_visible());
    press(&chooser, Key::Escape);
    assert!(!chooser.window().is_visible());
}

#[test]
fn the_card_reaches_the_offer_past_its_last_row_and_leaves_it_with_up() {
    let (_bench, chooser) = denied(&["newest"]);
    assert_eq!(chooser.get_notice_at(), -1);
    press(&chooser, Key::UpArrow);
    assert_eq!(chooser.get_notice_at(), 1);
    press(&chooser, Key::UpArrow);
    assert_eq!(chooser.get_notice_at(), -1);
    let rows = i32::try_from(chooser.get_rows().row_count()).expect("a few rows");
    chooser.set_current(rows - 1);
    press(&chooser, Key::DownArrow);
    assert_eq!(chooser.get_notice_at(), 1);
    assert_eq!(chooser.get_current(), rows - 1);
}

#[test]
fn the_card_grows_to_hold_the_offer_and_shrinks_when_it_goes() {
    let (_bench, chooser) = denied(&["newest"]);
    let tall = chooser.get_tall();
    press(&chooser, Key::UpArrow);
    press(&chooser, Key::Escape);
    tick(100);
    assert!(chooser.get_tall() < tall);
}

#[test]
fn the_card_says_the_offer_at_once_and_its_key_when_marked() {
    let (_bench, chooser) = denied(&["newest"]);
    let says = |said: &str| {
        for _ in 0..10 {
            tick(300);
        }
        i_slint_backend_testing::ElementHandle::find_by_element_type_name(&chooser, "Spoken")
            .filter_map(|one| one.accessible_label())
            .any(|label| label.starts_with(said))
    };
    let grant = chooser.get_grant();
    let offer = format!("{}, {}, ", grant.line, grant.take);
    assert!(says(&offer));
    assert!(!says(&format!("{offer}{}", grant.key)));
    press(&chooser, Key::UpArrow);
    assert!(says(&format!("{offer}{}", grant.key)));
}

#[test]
fn whoever_goes_on_typing_does_not_ask_from_the_card() {
    let (_bench, chooser) = denied(&["newest"]);
    press(&chooser, " ");
    press(&chooser, Key::Return);
    tick(300);
    assert_eq!(crate::granting::asked_and_opened(), (0, 0));
}

#[test]
fn the_card_is_placed_with_the_room_the_offer_takes() {
    let bench = bench(&["newest"]);
    crate::granting::without_permission();
    bench.quick.choose();
    let chooser = card(&bench);
    let before = size_of(&chooser).1;
    excuse(&chooser, Failure::SendDenied, "it stays copied");
    tick(16);
    assert!(size_of(&chooser).1 > before);
}
