use super::*;
use std::cell::Cell;

thread_local! {
    static PLATFORM: Cell<bool> = const { Cell::new(false) };
}

pub struct Bench {
    pub db: std::path::PathBuf,
    pub panel: Panel,
    pub app: App,
    _room: Room,
}

impl Drop for Bench {
    fn drop(&mut self) {
        // a window still on show keeps its panel, and with it the history, alive
        let _ = self.panel.hide();
    }
}

pub struct Room(pub tempfile::TempDir);

impl Room {
    pub fn path(&self) -> &std::path::Path {
        self.0.path()
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        // the panel's threads let go of the history a moment after it does
        let until = std::time::Instant::now() + Duration::from_secs(5);
        while std::fs::remove_dir_all(self.path()).is_err()
            && self.path().exists()
            && std::time::Instant::now() < until
        {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

pub fn tick(ms: u64) {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(ms));
}

fn bench(count: i64, where_left: bool) -> Bench {
    bench_of(count, where_left, |at| format!("clip {at}"))
}

pub fn bench_of(count: i64, where_left: bool, text: impl Fn(i64) -> String) -> Bench {
    if !PLATFORM.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let dir = tempfile::tempdir().expect("a scratch folder");
    let db = dir.path().join("history.db");
    let store = Store::open(&db).expect("a store");
    for at in 1..=count {
        store
            .insert_text(&format!("u{at}"), &text(at), at)
            .expect("a clip");
    }
    let options = Options {
        db: db.clone(),
        measure: false,
        serve: false,
        signals: None,
        backdrop: String::new(),
        late: false,
    };
    let (panel, app) = App::start(store, options).expect("the panel starts");
    let mut kept = app.state.borrow().kept.get();
    kept.where_left = where_left;
    app.state.borrow().kept.set(kept);
    panel
        .window()
        .set_size(slint::LogicalSize::new(480.0, 620.0));
    panel.show().expect("the panel shows");
    tick(600);
    Bench {
        db,
        panel,
        app,
        _room: Room(dir),
    }
}

pub fn id_at(panel: &Panel, index: i32) -> i32 {
    panel
        .get_cards()
        .row_data(usize::try_from(index).expect("a row"))
        .expect("a card")
        .id
}

pub fn written(bench: &Bench) {
    let began = std::time::Instant::now();
    while !bench.app.state.borrow().writer.idle() {
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "nobody answered what the panel asked"
        );
        std::thread::sleep(Duration::from_millis(5));
        bench.panel.invoke_writes_settled();
    }
}

fn choose(panel: &Panel, index: i32) {
    panel.set_current(index);
    panel.invoke_moved(index);
    tick(600);
}

fn copied(bench: &Bench, text: &str, at: i64) -> i64 {
    let id = Store::open(&bench.db)
        .expect("another hand on the store")
        .insert_text(text, text, at)
        .expect("a new clip");
    bench.panel.invoke_arrived(false);
    tick(100);
    id
}

fn wheel_down(panel: &Panel, notches: usize) {
    let at = slint::LogicalPosition::new(200.0, panel.get_list_top() + 200.0);
    let window = panel.window();
    window.dispatch_event(slint::platform::WindowEvent::PointerMoved { position: at });
    for _ in 0..notches {
        window.dispatch_event(slint::platform::WindowEvent::PointerScrolled {
            position: at,
            delta_x: 0.0,
            delta_y: -120.0,
        });
        tick(30);
    }
    window.dispatch_event(slint::platform::WindowEvent::PointerExited);
    tick(600);
}

fn reopened(bench: &Bench) {
    reopened_after(bench, &[]);
}

fn reopened_after(bench: &Bench, copies: &[&str]) {
    bench.panel.hide().expect("the panel hides");
    tick(100);
    for (at, text) in (1_000..).zip(copies) {
        copied(bench, text, at);
    }
    bench.panel.invoke_fresh_start();
    bench.panel.show().expect("the panel shows");
    tick(600);
}

fn top_in_sight(bench: &Bench) -> bool {
    let state = bench.app.state.borrow();
    let rows = state.rows.as_ref().expect("rows");
    let at = usize::try_from(bench.panel.get_current()).expect("a chosen card");
    let (top, _) = rows.span_of(at).expect("a span");
    let seen = -bench.panel.get_scroll_y();
    top >= seen && top < seen + bench.panel.get_viewport_height()
}

#[test]
fn a_bench_leaves_nothing_behind() {
    let bench = bench(3, false);
    let room = bench._room.path().to_path_buf();
    assert!(room.join("history.db").exists());
    drop(bench);
    assert!(!room.exists());
}

#[test]
fn by_default_the_panel_opens_at_the_newest_whatever_was_chosen() {
    let bench = bench(200, false);
    choose(&bench.panel, 40);
    reopened_after(&bench, &["newer"]);
    assert_eq!(bench.panel.get_current(), 0);
    assert_eq!(bench.panel.get_scroll_y(), 0.0);
    assert!(top_in_sight(&bench), "the newest is out of sight");
}

#[test]
fn where_it_was_left_the_panel_opens_on_the_same_clip_after_new_copies() {
    let bench = bench(200, true);
    choose(&bench.panel, 40);
    let left = id_at(&bench.panel, 40);
    reopened_after(&bench, &["newer", "newest"]);
    assert_eq!(bench.panel.get_current(), 42);
    assert_eq!(id_at(&bench.panel, 42), left);
    assert!(top_in_sight(&bench), "the clip left is out of sight");
}

#[test]
fn where_it_was_left_reaches_a_clip_past_the_first_page() {
    let bench = bench(300, true);
    let deep = 200;
    let _ = bench.panel.get_cards().row_data(250);
    choose(&bench.panel, deep);
    let left = id_at(&bench.panel, deep);
    reopened_after(&bench, &["newer"]);
    assert_eq!(bench.panel.get_current(), deep + 1);
    assert_eq!(id_at(&bench.panel, deep + 1), left);
    assert!(top_in_sight(&bench), "the clip left is out of sight");
}

#[test]
fn where_it_was_left_a_clip_found_by_a_search_is_found_again_in_the_whole_list() {
    let bench = bench(200, true);
    let wanted = id_at(&bench.panel, 50);
    bench.panel.invoke_search("clip 150".into());
    tick(600);
    let cards = bench.panel.get_cards();
    let found = (0..cards.row_count())
        .find(|&at| cards.row_data(at).is_some_and(|card| card.id == wanted))
        .and_then(|at| i32::try_from(at).ok())
        .expect("the search finds the clip");
    assert!(cards.row_count() < 200, "the search narrowed nothing");
    choose(&bench.panel, found);
    let left = id_at(&bench.panel, found);
    reopened(&bench);
    assert_eq!(bench.panel.get_query(), "");
    assert_eq!(bench.panel.get_current(), 50);
    assert_eq!(id_at(&bench.panel, 50), left);
}

#[test]
fn where_it_was_left_a_clip_that_is_gone_opens_at_the_newest() {
    let bench = bench(200, true);
    choose(&bench.panel, 40);
    let left = id_at(&bench.panel, 40);
    Store::open(&bench.db)
        .expect("another hand on the store")
        .mark_deleted(i64::from(left), 1_000)
        .expect("deleted");
    reopened(&bench);
    assert_eq!(bench.panel.get_current(), 0);
    assert_eq!(bench.panel.get_scroll_y(), 0.0);
}

#[test]
fn where_it_was_left_the_first_opening_is_at_the_newest() {
    let bench = bench(50, true);
    bench.panel.set_current(-1);
    reopened(&bench);
    assert_eq!(bench.panel.get_current(), 0);
    assert_eq!(bench.panel.get_scroll_y(), 0.0);
}

#[test]
fn where_it_was_left_after_the_wheel_the_panel_opens_where_the_list_was() {
    let bench = bench(200, true);
    wheel_down(&bench.panel, 12);
    let last = bench.panel.get_last_seen();
    assert!(
        bench.panel.get_first_seen() > 5,
        "the wheel left the list at row {}",
        bench.panel.get_first_seen()
    );
    let left = id_at(&bench.panel, last);
    reopened_after(&bench, &["newer"]);
    assert_eq!(id_at(&bench.panel, bench.panel.get_current()), left);
    assert!(top_in_sight(&bench), "the clip left is out of sight");
}

#[test]
fn a_copy_arriving_while_the_panel_is_open_keeps_the_same_clip_chosen() {
    let bench = bench(200, false);
    choose(&bench.panel, 40);
    let chosen = id_at(&bench.panel, 40);
    copied(&bench, "arrived", 1_000);
    assert_eq!(bench.panel.get_current(), 41);
    assert_eq!(id_at(&bench.panel, 41), chosen);
}

#[test]
fn where_it_was_left_a_search_after_the_wheel_starts_over_from_its_top() {
    let bench = bench(200, true);
    wheel_down(&bench.panel, 12);
    bench.panel.invoke_search("clip".into());
    tick(600);
    let newest = id_at(&bench.panel, 0);
    reopened(&bench);
    assert_eq!(bench.panel.get_current(), 0);
    assert_eq!(id_at(&bench.panel, 0), newest);
}

#[test]
fn the_empty_sheet_says_so_and_any_other_sheet_clears_it() {
    let bench = bench(2, false);
    assert!(!bench.panel.get_sheet_empties());
    ask_to_empty(&bench.panel, &bench.app.state);
    assert!(bench.panel.get_sheet_open());
    assert!(bench.panel.get_sheet_empties());
    open_sheet(&bench.panel, "other", Vec::new());
    assert!(bench.panel.get_sheet_open());
    assert!(!bench.panel.get_sheet_empties());
}

fn loose_now(bench: &Bench) -> crate::emptying::Loose {
    crate::emptying::loose_of(&bench.app.state.borrow().store, now_ms()).expect("the counts")
}

fn dated(bench: &Bench) {
    let store = bench.app.state.borrow().store.clone();
    let now = now_ms();
    store
        .insert_text("recent", "recent", now - 30 * 60 * 1000)
        .expect("a clip");
    store
        .insert_text("days", "days", now - 2 * 86_400_000)
        .expect("a clip");
    store
        .insert_text("weeks", "weeks", now - 10 * 86_400_000)
        .expect("a clip");
}

fn row_keys(bench: &Bench) -> Vec<String> {
    bench
        .panel
        .get_sheet_rows()
        .iter()
        .map(|row| row.key.to_string())
        .collect()
}

#[test]
fn choosing_a_period_asks_again_and_only_the_second_yes_deletes() {
    for (key, gone) in [("hour", 1), ("week", 2), ("month", 3), ("empty", 6)] {
        let bench = bench(3, false);
        dated(&bench);
        let before = loose_now(&bench).all;
        assert_eq!(before, 6);
        ask_to_empty(&bench.panel, &bench.app.state);
        assert!(!bench.panel.get_sheet_sure());
        bench.panel.invoke_sheet_chosen(key.into());
        written(&bench);
        assert_eq!(loose_now(&bench).all, before, "{key} asked, deleted early");
        assert!(bench.panel.get_sheet_open(), "{key}");
        assert!(bench.panel.get_sheet_sure(), "{key}");
        assert!(bench.panel.get_sheet_empties(), "{key}");
        assert_eq!(row_keys(&bench), ["keep", key]);

        tick(300);
        bench.panel.invoke_sheet_chosen("keep".into());
        written(&bench);
        assert_eq!(loose_now(&bench).all, before, "{key} keep deleted");

        ask_to_empty(&bench.panel, &bench.app.state);
        bench.panel.invoke_sheet_chosen(key.into());
        written(&bench);
        assert!(bench.panel.get_sheet_sure(), "{key}");
        tick(300);
        bench.panel.invoke_sheet_chosen(key.into());
        written(&bench);
        assert_eq!(loose_now(&bench).all, before - gone, "{key}");
    }
}

#[test]
fn opening_another_sheet_clears_the_sure_flag() {
    let bench = bench(2, false);
    ask_to_empty(&bench.panel, &bench.app.state);
    bench.panel.invoke_sheet_chosen("empty".into());
    written(&bench);
    assert!(bench.panel.get_sheet_sure());
    open_sheet(&bench.panel, "other", Vec::new());
    assert!(!bench.panel.get_sheet_sure());
    assert!(!bench.panel.get_sheet_empties());
}

#[test]
fn a_period_with_nothing_to_delete_does_not_open_the_confirm_sheet() {
    let bench = bench(2, false);
    ask_to_empty(&bench.panel, &bench.app.state);
    bench.panel.invoke_sheet_chosen("hour".into());
    written(&bench);
    assert!(!bench.panel.get_sheet_sure());
    assert_eq!(loose_now(&bench).all, 2);
    assert_eq!(
        bench.panel.get_count_text().as_str(),
        crate::emptying::cleared(crate::say::current(), 0)
    );
}

#[test]
fn an_order_from_settings_empties_at_once_without_asking() {
    let bench = bench(3, false);
    bench.panel.invoke_emptied("empty".into());
    written(&bench);
    assert_eq!(loose_now(&bench).all, 0);
    assert!(!bench.panel.get_sheet_sure());
}

#[test]
fn an_order_for_one_kind_empties_its_loose_items_and_refreshes_the_list() {
    let bench = bench(3, false);
    let pinned = copied(&bench, "pinned words", 10);
    let link = copied(&bench, "https://example.test/page", 11);
    bench
        .app
        .state
        .borrow()
        .store
        .set_pinned(pinned, true, 12)
        .expect("pinned");
    assert_eq!(bench.panel.get_cards().row_count(), 5);
    bench.panel.invoke_emptied("kind text".into());
    written(&bench);
    tick(600);
    let mut left: Vec<i64> = (0..bench.panel.get_cards().row_count())
        .map(|row| i64::from(id_at(&bench.panel, i32::try_from(row).expect("a row"))))
        .collect();
    left.sort_unstable();
    assert_eq!(left, vec![pinned, link]);
    assert!(!bench.panel.get_sheet_sure());
}

#[test]
fn a_sweep_asked_with_no_engine_does_nothing() {
    let bench = bench(3, false);
    assert!(bench.app.state.borrow().engine.is_none());
    bench.panel.invoke_sweep_asked();
    tick(100);
    assert_eq!(loose_now(&bench).all, 3);
    assert!(!bench.panel.get_sheet_open());
}

#[test]
fn a_second_pick_before_the_confirm_sheet_settles_is_ignored() {
    let bench = bench(2, false);
    ask_to_empty(&bench.panel, &bench.app.state);
    bench.panel.invoke_sheet_chosen("empty".into());
    written(&bench);
    assert!(bench.panel.get_sheet_sure());
    bench.panel.invoke_sheet_chosen("empty".into());
    written(&bench);
    assert!(
        bench.panel.get_sheet_open(),
        "a double click keeps the question open"
    );
    assert_eq!(loose_now(&bench).all, 2, "a double click deletes nothing");
}

#[test]
fn the_pointer_leaving_the_rows_clears_the_hover_at_once_and_for_good() {
    let bench = bench(3, false);
    bench.panel.set_hovered(1);
    bench.panel.invoke_stirred(2);
    bench.panel.invoke_stirred(-1);
    assert_eq!(bench.panel.get_hovered(), -1);
    tick(1_000);
    assert_eq!(bench.panel.get_hovered(), -1);
}

#[test]
fn the_pointer_entering_a_row_marks_it_at_once() {
    let bench = bench(5, false);
    for at in [2, 1, 3] {
        crate::wheel::point(&bench.panel, over_card(&bench, at));
        assert_eq!(bench.panel.get_hovered(), i32::try_from(at).unwrap());
    }
}

fn over_card(bench: &Bench, at: usize) -> slint::LogicalPosition {
    slint::LogicalPosition::new(200.0, card_middle(bench, at) + 8.0)
}

fn under(bench: &Bench, at: slint::LogicalPosition) -> i32 {
    let state = bench.app.state.borrow();
    let rows = state.rows.as_ref().expect("rows");
    let y = at.y - bench.panel.get_list_top() - bench.panel.get_scroll_y();
    (0..rows.loaded())
        .find(|at| {
            rows.span_of(*at)
                .is_some_and(|(top, height)| (top..top + height).contains(&y))
        })
        .and_then(|at| i32::try_from(at).ok())
        .expect("a card under the pointer")
}

#[test]
fn the_mark_stays_on_its_card_while_the_wheel_moves_the_list_and_lands_under_the_pointer() {
    let bench = bench(200, false);
    let at = over_card(&bench, 2);
    crate::wheel::point(&bench.panel, at);
    for turn in 0..12 {
        crate::wheel::notch(&bench.panel, at, -60.0);
        for _ in 0..6 {
            tick(10);
            assert_eq!(bench.panel.get_hovered(), 2, "it jumped at turn {turn}");
        }
        let shaken = slint::LogicalPosition::new(at.x + (turn % 3) as f32 * 4.0, at.y);
        crate::wheel::point(&bench.panel, shaken);
        assert_eq!(bench.panel.get_hovered(), 2, "it jumped at turn {turn}");
    }
    crate::wheel::frames(40);
    let now = under(&bench, at);
    assert!(now > 2, "the list did not move");
    assert_eq!(bench.panel.get_hovered(), now);
}

#[test]
fn fingers_that_pause_on_the_trackpad_leave_the_mark_under_the_pointer() {
    use i_slint_core::input::TouchPhase;
    let bench = bench(200, false);
    let at = over_card(&bench, 2);
    crate::wheel::point(&bench.panel, at);
    crate::wheel::turn(&bench.panel, at, 0.0, TouchPhase::Started);
    for _ in 0..30 {
        crate::wheel::turn(&bench.panel, at, -20.0, TouchPhase::Moved);
        tick(10);
    }
    crate::wheel::frames(40);
    let now = under(&bench, at);
    assert!(now > 2, "the list did not move");
    assert_eq!(bench.panel.get_hovered(), now);
}

#[test]
fn a_key_pressed_while_the_wheel_still_moves_the_list_keeps_its_card_marked() {
    let bench = bench(200, false);
    let at = over_card(&bench, 2);
    crate::wheel::point(&bench.panel, at);
    crate::wheel::notch(&bench.panel, at, -60.0);
    tick(20);
    let down: slint::SharedString = slint::platform::Key::DownArrow.into();
    bench.panel.invoke_focus_search();
    bench
        .panel
        .window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: down });
    crate::wheel::frames(60);
    assert_eq!(bench.panel.get_hovered(), -1);
    assert_eq!(bench.panel.get_marked(), 3);
}

#[test]
fn a_wheel_that_ends_with_the_pointer_gone_marks_the_chosen_card() {
    let bench = bench(200, false);
    let at = over_card(&bench, 2);
    crate::wheel::point(&bench.panel, at);
    crate::wheel::notch(&bench.panel, at, -60.0);
    bench
        .panel
        .window()
        .dispatch_event(slint::platform::WindowEvent::PointerExited);
    crate::wheel::frames(40);
    assert_eq!(bench.panel.get_hovered(), -1);
    assert_eq!(bench.panel.get_marked(), bench.panel.get_current());
}

fn pinned_card(bench: &Bench, at: i32) -> i64 {
    let id = id_at(&bench.panel, at);
    bench.panel.invoke_pin(id, true);
    written(bench);
    tick(300);
    i64::from(id)
}

fn alive(bench: &Bench, id: i64) -> bool {
    Store::open(&bench.db)
        .expect("another hand on the store")
        .item(id)
        .expect("a read")
        .is_some()
}

#[test]
fn removing_a_pinned_item_asks_first_and_deletes_nothing() {
    let bench = bench(3, false);
    let id = pinned_card(&bench, 0);
    assert!(!bench.panel.get_sheet_open());
    bench.panel.invoke_remove(i32::try_from(id).expect("an id"));
    written(&bench);
    assert!(bench.panel.get_sheet_open());
    assert!(bench.panel.get_sheet_sure());
    assert!(bench.panel.get_sheet_empties());
    assert_eq!(row_keys(&bench), ["keep", "remove"]);
    assert!(alive(&bench, id));
}

#[test]
fn cancelling_the_question_keeps_the_pinned_item() {
    let bench = bench(3, false);
    let id = pinned_card(&bench, 0);
    bench.panel.invoke_remove(i32::try_from(id).expect("an id"));
    written(&bench);
    tick(300);
    bench.panel.invoke_sheet_chosen("keep".into());
    written(&bench);
    assert!(!bench.panel.get_sheet_open());
    assert!(alive(&bench, id));
}

#[test]
fn confirming_the_question_deletes_the_pinned_item() {
    let bench = bench(3, false);
    let id = pinned_card(&bench, 0);
    bench.panel.invoke_remove(i32::try_from(id).expect("an id"));
    written(&bench);
    tick(300);
    bench.panel.invoke_sheet_chosen("remove".into());
    written(&bench);
    assert!(!bench.panel.get_sheet_open());
    assert!(!alive(&bench, id));
    assert_eq!(bench.app.state.borrow().store.count().expect("a count"), 2);
}

#[test]
fn an_unknown_key_on_the_remove_question_keeps_the_pinned_item() {
    let bench = bench(3, false);
    let id = pinned_card(&bench, 0);
    bench.panel.invoke_remove(i32::try_from(id).expect("an id"));
    written(&bench);
    tick(300);
    bench.panel.invoke_sheet_chosen("empty".into());
    written(&bench);
    assert!(!bench.panel.get_sheet_open());
    assert!(alive(&bench, id));
}

#[test]
fn a_pick_before_the_remove_sheet_settles_is_ignored() {
    let bench = bench(3, false);
    let id = pinned_card(&bench, 0);
    bench.panel.invoke_remove(i32::try_from(id).expect("an id"));
    written(&bench);
    bench.panel.invoke_sheet_chosen("remove".into());
    written(&bench);
    assert!(
        bench.panel.get_sheet_open(),
        "a double click keeps the question open"
    );
    assert!(alive(&bench, id), "a double click deletes nothing");
    tick(300);
    bench.panel.invoke_sheet_chosen("remove".into());
    written(&bench);
    assert!(!alive(&bench, id));
}

#[test]
fn removing_an_unpinned_item_deletes_it_at_once_without_asking() {
    let bench = bench(3, false);
    let id = id_at(&bench.panel, 1);
    bench.panel.invoke_remove(id);
    written(&bench);
    assert!(!bench.panel.get_sheet_open());
    assert!(!bench.panel.get_sheet_sure());
    assert!(!alive(&bench, i64::from(id)));
}

#[test]
fn removing_an_unknown_item_asks_nothing_and_deletes_nothing() {
    let bench = bench(3, false);
    bench.panel.invoke_remove(9_999);
    written(&bench);
    assert!(!bench.panel.get_sheet_open());
    assert_eq!(bench.app.state.borrow().store.count().expect("a count"), 3);
}

fn refuse_writes_to(bench: &Bench, column: &str) {
    rusqlite::Connection::open(&bench.db)
        .expect("another hand on the store")
        .execute_batch(&format!(
            "CREATE TRIGGER refused_{column} BEFORE UPDATE OF {column} ON items \
             BEGIN SELECT RAISE(ABORT, 'refused'); END;"
        ))
        .expect("a trigger that refuses");
}

fn pinned_in_store(bench: &Bench, id: i64) -> bool {
    Store::open(&bench.db)
        .expect("another hand on the store")
        .pinned_of(id)
        .expect("a read")
        .expect("the item")
}

fn pinned_on_card(bench: &Bench, id: i64) -> bool {
    let wanted = i32::try_from(id).expect("an id");
    bench
        .panel
        .get_cards()
        .iter()
        .find(|card| card.id == wanted)
        .expect("the card")
        .pinned
}

#[test]
fn a_pin_that_fails_leaves_the_item_unpinned_and_says_so() {
    let bench = bench(3, false);
    let id = i64::from(id_at(&bench.panel, 0));
    refuse_writes_to(&bench, "pinned");
    bench
        .panel
        .invoke_pin(i32::try_from(id).expect("an id"), true);
    written(&bench);
    tick(300);
    assert!(!pinned_in_store(&bench, id));
    assert!(!pinned_on_card(&bench, id));
    assert!(bench.panel.get_complaining());
    assert_eq!(
        bench.panel.get_count_text().to_string(),
        crate::excuse::cannot_pin(true)
    );
}

#[test]
fn an_unpin_that_fails_keeps_the_item_pinned_and_still_asks_before_removing() {
    let bench = bench(3, false);
    let id = pinned_card(&bench, 0);
    refuse_writes_to(&bench, "pinned");
    bench
        .panel
        .invoke_pin(i32::try_from(id).expect("an id"), false);
    written(&bench);
    tick(300);
    assert!(pinned_in_store(&bench, id));
    assert!(pinned_on_card(&bench, id));
    assert!(bench.panel.get_complaining());
    assert_eq!(
        bench.panel.get_count_text().to_string(),
        crate::excuse::cannot_pin(false)
    );
    bench.panel.invoke_remove(i32::try_from(id).expect("an id"));
    written(&bench);
    assert!(bench.panel.get_sheet_open());
    assert!(bench.panel.get_sheet_sure());
    assert!(alive(&bench, id));
}

#[test]
fn removing_asks_when_the_store_says_pinned_though_the_card_does_not() {
    let bench = bench(3, false);
    let id = i64::from(id_at(&bench.panel, 1));
    Store::open(&bench.db)
        .expect("another hand on the store")
        .set_pinned(id, true, 10_000)
        .expect("a pin");
    assert!(!pinned_on_card(&bench, id));
    bench.panel.invoke_remove(i32::try_from(id).expect("an id"));
    written(&bench);
    assert!(bench.panel.get_sheet_open());
    assert!(alive(&bench, id));
}

#[test]
fn removing_a_pinned_item_the_panel_has_not_loaded_asks_too() {
    let bench = bench(3, false);
    let other = Store::open(&bench.db).expect("another hand on the store");
    let id = other.insert_text("u9", "clip 9", 9).expect("a new clip");
    other.set_pinned(id, true, 10_000).expect("a pin");
    bench.panel.invoke_remove(i32::try_from(id).expect("an id"));
    written(&bench);
    assert!(bench.panel.get_sheet_open());
    assert!(alive(&bench, id));
}

#[test]
fn a_delete_that_fails_keeps_the_item_and_says_so() {
    let bench = bench(3, false);
    let id = id_at(&bench.panel, 1);
    refuse_writes_to(&bench, "deleted_at");
    bench.panel.invoke_remove(id);
    written(&bench);
    assert!(alive(&bench, i64::from(id)));
    assert!(bench.panel.get_complaining());
    assert_eq!(
        bench.panel.get_count_text().to_string(),
        crate::excuse::cannot_remove()
    );
}

#[test]
fn a_complaint_ending_does_not_close_a_question_opened_after_it() {
    let bench = bench(3, false);
    let id = pinned_card(&bench, 0);
    refuse_writes_to(&bench, "pinned");
    let shown = i32::try_from(id).expect("an id");
    bench.panel.invoke_pin(shown, false);
    written(&bench);
    tick(300);
    bench.panel.invoke_remove(shown);
    written(&bench);
    assert!(bench.panel.get_sheet_open());
    tick(2_500);
    assert!(bench.panel.get_sheet_open());
    assert!(!bench.panel.get_complaining());
    assert!(alive(&bench, id));
}

#[test]
fn a_complaint_ending_with_no_question_open_goes_quiet_and_keeps_the_cards() {
    let bench = bench(3, false);
    let id = pinned_card(&bench, 0);
    refuse_writes_to(&bench, "pinned");
    bench
        .panel
        .invoke_pin(i32::try_from(id).expect("an id"), false);
    written(&bench);
    tick(300);
    assert!(bench.panel.get_complaining());
    tick(2_500);
    assert!(!bench.panel.get_complaining());
    assert_eq!(bench.panel.get_cards().row_count(), 3);
}

#[test]
fn removing_a_pinned_item_the_search_filters_out_asks_nothing_and_deletes_nothing() {
    let bench = bench(3, false);
    let hidden = i64::from(id_at(&bench.panel, 0));
    bench.panel.invoke_search("clip 1".into());
    tick(600);
    let shown = bench.panel.get_cards();
    assert!(
        shown.iter().all(|card| i64::from(card.id) != hidden),
        "the search kept the clip"
    );
    Store::open(&bench.db)
        .expect("another hand on the store")
        .set_pinned(hidden, true, 10_000)
        .expect("a pin");
    bench
        .panel
        .invoke_remove(i32::try_from(hidden).expect("an id"));
    written(&bench);
    assert!(!bench.panel.get_sheet_open());
    assert!(alive(&bench, hidden));
}

#[test]
fn a_remove_that_cannot_look_the_item_up_says_so_and_deletes_nothing() {
    let bench = bench(3, false);
    let id = id_at(&bench.panel, 1);
    rusqlite::Connection::open(&bench.db)
        .expect("another hand on the store")
        .execute_batch("ALTER TABLE items RENAME TO items_away;")
        .expect("a table out of reach");
    bench.panel.invoke_remove(id);
    written(&bench);
    assert!(!bench.panel.get_sheet_open());
    assert!(bench.panel.get_complaining());
    assert_eq!(
        bench.panel.get_count_text().to_string(),
        crate::excuse::cannot_remove()
    );
    let left: i64 = rusqlite::Connection::open(&bench.db)
        .expect("another hand on the store")
        .query_row(
            "SELECT COUNT(*) FROM items_away WHERE id = ?1 AND deleted_at IS NULL",
            [id],
            |row| row.get(0),
        )
        .expect("a count");
    assert_eq!(left, 1);
}

#[test]
fn removing_a_pinned_card_that_is_not_current_moves_the_current_to_it() {
    let bench = bench(4, false);
    let id = pinned_card(&bench, 2);
    let at = bench
        .app
        .state
        .borrow()
        .rows
        .as_ref()
        .and_then(|rows| rows.index_of(id))
        .expect("the pinned row");
    let at = i32::try_from(at).expect("an index");
    choose(&bench.panel, if at == 0 { 1 } else { 0 });
    assert_ne!(bench.panel.get_current(), at);
    bench.panel.invoke_remove(i32::try_from(id).expect("an id"));
    written(&bench);
    assert_eq!(bench.panel.get_current(), at);
    assert!(bench.panel.get_sheet_open());
    assert!(alive(&bench, id));
}

fn row_names(panel: &Panel) -> Vec<String> {
    panel
        .get_tags_rows()
        .iter()
        .map(|row| row.name.to_string())
        .collect()
}

fn row_on(panel: &Panel, name: &str) -> bool {
    panel
        .get_tags_rows()
        .iter()
        .find(|row| row.name == name)
        .is_some_and(|row| row.on)
}

fn mine(bench: &Bench, id: i64) -> Vec<String> {
    bench
        .app
        .state
        .borrow()
        .store
        .tags_of(id)
        .expect("the tags")
}

fn tagging(bench: &Bench, at: i32) -> (i32, i64) {
    let id = id_at(&bench.panel, at);
    bench.panel.invoke_ask_tags(id);
    (id, i64::from(id))
}

fn type_tag(bench: &Bench, text: &str) {
    bench.panel.set_tags_text(text.into());
    bench.panel.invoke_tags_typed(text.into());
}

#[test]
fn asking_for_tags_opens_the_sheet_for_that_card_with_its_own_tags_checked() {
    let bench = bench(3, false);
    let store = bench.app.state.borrow().store.clone();
    let (id, key) = tagging(&bench, 0);
    bench.panel.invoke_ask_tags(id);
    store.add_tag(key, "work", 10).expect("a tag");
    store
        .add_tag(i64::from(id_at(&bench.panel, 1)), "home", 11)
        .expect("a tag");
    bench.panel.set_tags_text("stale".into());
    bench.panel.invoke_ask_tags(id);
    let card = bench.panel.get_cards().row_data(0).expect("a card");
    assert!(bench.panel.get_tags_open());
    assert_eq!(bench.panel.get_tags_kind(), card.kind);
    assert_eq!(bench.panel.get_tags_made(), card.title);
    assert!(bench.panel.get_tags_subject().contains(card.title.as_str()));
    assert_eq!(bench.panel.get_tags_text(), "");
    assert_eq!(bench.panel.get_tags_current(), 0);
    assert!(row_on(&bench.panel, "work"));
    assert!(!row_on(&bench.panel, "home"));
    assert!(row_names(&bench.panel).contains(&"home".to_owned()));
}

#[test]
fn asking_for_tags_of_an_unknown_card_still_opens_an_empty_sheet() {
    let bench = bench(2, false);
    bench.panel.invoke_ask_tags(9_999);
    assert!(bench.panel.get_tags_open());
    assert!(row_names(&bench.panel).is_empty());
}

#[test]
fn typing_a_new_name_shows_the_create_row_and_picking_it_tags_the_item() {
    let bench = bench(3, false);
    let (_, key) = tagging(&bench, 0);
    assert_eq!(bench.panel.get_tags_create(), "");
    type_tag(&bench, "Fresh");
    assert!(!bench.panel.get_tags_create().is_empty());
    bench.panel.invoke_tags_picked(0);
    written(&bench);
    assert_eq!(mine(&bench, key), ["Fresh"]);
    assert_eq!(bench.panel.get_tags_text(), "");
    assert_eq!(bench.panel.get_tags_create(), "");
    assert!(row_on(&bench.panel, "Fresh"));
    assert_eq!(bench.panel.get_tags_current(), 0);
}

#[test]
fn picking_a_checked_row_removes_the_tag_and_an_unchecked_one_adds_it() {
    let bench = bench(3, false);
    let store = bench.app.state.borrow().store.clone();
    let (_, key) = tagging(&bench, 0);
    store.add_tag(key, "work", 10).expect("a tag");
    store
        .add_tag(i64::from(id_at(&bench.panel, 1)), "home", 11)
        .expect("a tag");
    bench.panel.invoke_ask_tags(id_at(&bench.panel, 0));
    let at = i32::try_from(
        row_names(&bench.panel)
            .iter()
            .position(|name| name == "work")
            .expect("the row"),
    )
    .expect("an index");
    bench.panel.invoke_tags_picked(at);
    written(&bench);
    assert!(mine(&bench, key).is_empty());
    assert!(!row_on(&bench.panel, "work"));
    let at = i32::try_from(
        row_names(&bench.panel)
            .iter()
            .position(|name| name == "home")
            .expect("the row"),
    )
    .expect("an index");
    bench.panel.invoke_tags_picked(at);
    written(&bench);
    assert_eq!(mine(&bench, key), ["home"]);
    assert!(row_on(&bench.panel, "home"));
}

#[test]
fn the_current_row_follows_the_picked_tag_after_the_list_re_sorts() {
    let bench = bench(3, false);
    let store = bench.app.state.borrow().store.clone();
    let (_, key) = tagging(&bench, 0);
    for (at, tag) in [(10, "alpha"), (11, "beta"), (12, "gamma")] {
        store
            .add_tag(i64::from(id_at(&bench.panel, 1)), tag, at)
            .expect("a tag");
    }
    store
        .add_tag(i64::from(id_at(&bench.panel, 2)), "gamma", 13)
        .expect("a tag");
    bench.panel.invoke_ask_tags(id_at(&bench.panel, 0));
    let before = row_names(&bench.panel);
    let at = i32::try_from(
        before
            .iter()
            .position(|name| name == "beta")
            .expect("the row"),
    )
    .expect("an index");
    bench.panel.invoke_tags_picked(at);
    written(&bench);
    assert_eq!(mine(&bench, key), ["beta"]);
    let after = row_names(&bench.panel);
    let now = usize::try_from(bench.panel.get_tags_current()).expect("an index");
    assert_eq!(after[now], "beta");
}

#[test]
fn a_row_the_pointer_chose_is_still_the_current_one_after_the_list_re_sorts() {
    let bench = bench(3, false);
    let store = bench.app.state.borrow().store.clone();
    let (_, key) = tagging(&bench, 0);
    for (at, tag) in [(10, "alpha"), (11, "beta"), (12, "gamma")] {
        store
            .add_tag(i64::from(id_at(&bench.panel, 1)), tag, at)
            .expect("a tag");
    }
    store
        .add_tag(i64::from(id_at(&bench.panel, 2)), "gamma", 13)
        .expect("a tag");
    bench.panel.invoke_ask_tags(id_at(&bench.panel, 0));
    let at = i32::try_from(
        row_names(&bench.panel)
            .iter()
            .position(|name| name == "beta")
            .expect("the row"),
    )
    .expect("an index");
    bench.panel.set_tags_current(at);
    bench.panel.invoke_tags_picked(at);
    written(&bench);
    assert_eq!(mine(&bench, key), ["beta"]);
    let now = usize::try_from(bench.panel.get_tags_current()).expect("an index");
    assert_eq!(row_names(&bench.panel)[now], "beta");
}

#[test]
fn creating_a_tag_with_a_refused_name_adds_nothing_and_complains() {
    for refused in ["link", "red"] {
        let bench = bench(3, false);
        let (_, key) = tagging(&bench, 0);
        type_tag(&bench, refused);
        bench.panel.invoke_tags_picked(0);
        written(&bench);
        assert!(mine(&bench, key).is_empty(), "{refused} must not stick");
        assert!(bench.panel.get_complaining());
        assert!(
            bench.panel.get_count_text().contains(refused),
            "the complaint names {refused}"
        );
        assert_eq!(bench.panel.get_tags_text(), refused);
    }
}

#[test]
fn tag_callbacks_do_nothing_when_the_panel_is_not_asking_for_tags() {
    let bench = bench(3, false);
    let (_, key) = tagging(&bench, 0);
    bench.app.state.borrow_mut().asking = Asking::Kinds;
    type_tag(&bench, "ghost");
    bench.panel.invoke_tags_picked(0);
    written(&bench);
    assert!(mine(&bench, key).is_empty());
    assert_eq!(bench.panel.get_tags_create(), "");
    assert!(row_names(&bench.panel).is_empty());
}

#[test]
fn picking_an_index_past_the_rows_changes_nothing() {
    let bench = bench(3, false);
    let (_, key) = tagging(&bench, 0);
    bench.panel.invoke_tags_picked(40);
    written(&bench);
    bench.panel.invoke_tags_picked(-1);
    written(&bench);
    assert!(mine(&bench, key).is_empty());
}

#[test]
fn a_selected_tag_chip_shows_as_an_own_chip_and_the_tagless_filter_keeps_the_kinds() {
    let bench = bench(3, false);
    {
        let mut state = bench.app.state.borrow_mut();
        state.tags = vec!["link".to_owned(), "#work".to_owned(), "bogus".to_owned()];
    }
    let state = bench.app.state.borrow();
    let chips = tags_of(&state);
    assert_eq!(chips.len(), 2);
    assert!(!chips[0].own);
    assert!(chips[1].own);
    assert_eq!(chips[1].key, "#work");
    assert_eq!(chips[1].label, "#work");
    assert!(chips.iter().all(|chip| chip.selected));
    let full = filter_of(&state);
    assert_eq!(full.tags, ["work"]);
    assert_eq!(keys_of(&full), ["link", "#work"]);
    let bare = tagless_filter_of(&state);
    assert!(bare.tags.is_empty());
    assert_eq!(bare.kinds, full.kinds);
    assert_eq!(keys_of(&bare), ["link"]);
}

#[test]
fn tagging_an_item_while_a_tag_chip_is_selected_recounts_without_trouble() {
    let bench = bench(3, false);
    bench.app.state.borrow_mut().tags = vec!["#work".to_owned()];
    let (_, key) = tagging(&bench, 0);
    type_tag(&bench, "work");
    bench.panel.invoke_tags_picked(0);
    written(&bench);
    assert_eq!(mine(&bench, key), ["work"]);
}

fn click_at(panel: &Panel, x: f32, y: f32) {
    let at = slint::LogicalPosition::new(x, y);
    let window = panel.window();
    window.dispatch_event(slint::platform::WindowEvent::PointerMoved { position: at });
    window.dispatch_event(slint::platform::WindowEvent::PointerPressed {
        position: at,
        button: slint::platform::PointerEventButton::Left,
    });
    tick(30);
    window.dispatch_event(slint::platform::WindowEvent::PointerReleased {
        position: at,
        button: slint::platform::PointerEventButton::Left,
    });
    window.dispatch_event(slint::platform::WindowEvent::PointerExited);
    tick(300);
}

fn sheet_top(panel: &Panel) -> f32 {
    let raw = panel.get_list_top()
        + panel.get_sheet_anchor()
        + panel.get_sheet_span()
        + panel.get_scroll_y()
        + 4.0;
    raw.max(10.0)
}

fn watching_pastes(panel: &Panel) -> std::rc::Rc<std::cell::RefCell<Vec<i32>>> {
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let tapped = seen.clone();
    panel.on_paste_clicked(move |id, _| tapped.borrow_mut().push(id));
    let keyed = seen.clone();
    panel.on_paste(move |id| keyed.borrow_mut().push(id));
    seen
}

fn card_middle(bench: &Bench, at: usize) -> f32 {
    let state = bench.app.state.borrow();
    let rows = state.rows.as_ref().expect("rows");
    let (top, height) = rows.span_of(at).expect("a span");
    bench.panel.get_list_top() + bench.panel.get_scroll_y() + top + height / 2.0
}

fn wheel_over(panel: &Panel, at: slint::LogicalPosition, notches: usize) {
    let window = panel.window();
    window.dispatch_event(slint::platform::WindowEvent::PointerMoved { position: at });
    for _ in 0..notches {
        window.dispatch_event(slint::platform::WindowEvent::PointerScrolled {
            position: at,
            delta_x: 0.0,
            delta_y: -120.0,
        });
        tick(30);
    }
    window.dispatch_event(slint::platform::WindowEvent::PointerExited);
    tick(600);
}

#[test]
fn clicking_a_blank_part_of_the_tag_sheet_keeps_it_open_and_pastes_nothing() {
    let bench = bench(3, false);
    let seen = watching_pastes(&bench.panel);
    let id = id_at(&bench.panel, 0);
    bench.panel.invoke_ask_tags(id);
    tick(600);
    let current = bench.panel.get_current();
    click_at(&bench.panel, 240.0, sheet_top(&bench.panel) + 8.0);
    assert!(bench.panel.get_tags_open());
    assert!(seen.borrow().is_empty());
    assert_eq!(bench.panel.get_current(), current);
}

#[test]
fn clicking_a_card_outside_the_tag_sheet_closes_it_without_pasting() {
    let bench = bench(3, false);
    let seen = watching_pastes(&bench.panel);
    let id = id_at(&bench.panel, 0);
    bench.panel.invoke_ask_tags(id);
    tick(600);
    let current = bench.panel.get_current();
    assert!(card_middle(&bench, 0) < sheet_top(&bench.panel));
    click_at(&bench.panel, 240.0, card_middle(&bench, 0));
    assert!(!bench.panel.get_tags_open());
    assert!(seen.borrow().is_empty());
    assert_eq!(bench.panel.get_current(), current);
}

#[test]
fn clicking_the_empty_panel_outside_the_tag_sheet_closes_it_without_pasting() {
    let bench = bench(3, false);
    let seen = watching_pastes(&bench.panel);
    let id = id_at(&bench.panel, 0);
    bench.panel.invoke_ask_tags(id);
    tick(600);
    let current = bench.panel.get_current();
    click_at(&bench.panel, 240.0, 600.0);
    assert!(!bench.panel.get_tags_open());
    assert!(seen.borrow().is_empty());
    assert_eq!(bench.panel.get_current(), current);
}

#[test]
fn scrolling_over_or_around_the_open_tag_sheet_does_not_move_the_list() {
    let bench = bench(200, false);
    let id = id_at(&bench.panel, 0);
    bench.panel.invoke_ask_tags(id);
    tick(600);
    let before = bench.panel.get_scroll_y();
    let over = slint::LogicalPosition::new(240.0, sheet_top(&bench.panel) + 8.0);
    wheel_over(&bench.panel, over, 12);
    assert!(bench.panel.get_tags_open());
    assert_eq!(bench.panel.get_scroll_y(), before);
    let list_top = bench.panel.get_list_top();
    let above = slint::LogicalPosition::new(240.0, list_top + 20.0);
    let below = slint::LogicalPosition::new(240.0, list_top + 300.0);
    for around in [above, below] {
        wheel_over(&bench.panel, around, 12);
        assert!(bench.panel.get_tags_open());
        assert_eq!(bench.panel.get_scroll_y(), before);
    }
    bench.panel.set_tags_open(false);
    wheel_over(&bench.panel, below, 12);
    assert_ne!(bench.panel.get_scroll_y(), before);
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
    let id = Store::open(&bench.db)
        .expect("another hand on the store")
        .insert_item("large", &item, "", 9_000)
        .expect("a large clip");
    bench.panel.invoke_arrived(false);
    tick(100);
    bench
        .panel
        .invoke_ask_forms(i32::try_from(id).expect("a small id"));
    assert!(bench.panel.get_sheet_open());
    id
}

fn making(bench: &Bench) -> crate::forming::Ticket {
    bench
        .app
        .state
        .borrow()
        .making
        .as_ref()
        .expect("a form is being made")
        .ticket
}

fn formed(bench: &Bench, id: i64, moved: i64) -> crate::forming::Formed {
    let stamp = bench
        .app
        .state
        .borrow()
        .store
        .content_stamp(id)
        .expect("read")
        .expect("there");
    crate::forming::Formed::of(
        crate::forming::What::of(
            id,
            cp_core::paste_as::Form::JsonPretty,
            (stamp.0 + moved, stamp.1),
            None,
        ),
        Some(cp_core::paste_as::Rendered::Text("made before".into())),
    )
}

#[test]
fn a_large_form_is_made_aside_while_its_menu_waits_and_can_be_given_up() {
    let bench = bench(2, false);
    large_json(&bench);
    bench.panel.invoke_sheet_chosen("json-pretty".into());
    written(&bench);
    assert_eq!(bench.panel.get_sheet_making(), "json-pretty");
    assert!(bench.panel.get_sheet_open(), "the menu waits for its form");
    let first = making(&bench);
    bench.panel.invoke_sheet_chosen("json-minified".into());
    written(&bench);
    assert_eq!(bench.panel.get_sheet_making(), "json-pretty");
    assert_eq!(making(&bench), first, "one form at a time");
    std::thread::sleep(crate::forming::SHOWS_WORK_AFTER + Duration::from_millis(80));
    tick(150);
    assert!(bench.panel.get_sheet_busy());
    bench.panel.invoke_sheet_cancel();
    assert_eq!(bench.panel.get_sheet_making(), "");
    assert!(!bench.panel.get_sheet_busy());
    assert!(bench.app.state.borrow().making.is_none());
    assert!(
        bench.panel.get_sheet_open(),
        "giving up the form keeps the menu"
    );
    bench.panel.invoke_sheet_chosen("json-pretty".into());
    written(&bench);
    assert_eq!(
        making(&bench),
        first,
        "what is still being made is waited for again"
    );
    open_sheet(&bench.panel, "other", Vec::new());
    assert_eq!(bench.panel.get_sheet_making(), "");
    assert!(bench.app.state.borrow().making.is_none());
}

#[test]
fn a_form_that_lands_after_its_clip_changed_closes_the_menu_and_says_it_was_not_made() {
    let bench = bench(2, false);
    let id = large_json(&bench);
    bench.panel.invoke_sheet_chosen("json-pretty".into());
    written(&bench);
    crate::forming::landed_for(making(&bench), formed(&bench, id, 1));
    assert_eq!(bench.panel.get_sheet_making(), "");
    assert!(bench.app.state.borrow().making.is_none());
    assert!(!bench.panel.get_sheet_open());
    assert!(bench.panel.get_complaining());
}

#[test]
fn a_form_that_lands_after_its_menu_turned_to_something_else_is_dropped() {
    let bench = bench(2, false);
    let id = large_json(&bench);
    bench.panel.invoke_sheet_chosen("json-pretty".into());
    written(&bench);
    let ticket = making(&bench);
    bench.app.state.borrow_mut().asking = Asking::Kinds;
    crate::forming::landed_for(ticket, formed(&bench, id, 0));
    assert_eq!(bench.panel.get_sheet_making(), "");
    assert!(bench.app.state.borrow().making.is_none());
    assert!(bench.panel.get_sheet_open());
    assert!(!bench.panel.get_complaining());
}

#[test]
fn the_menu_hears_that_its_clip_was_prepared_and_keeps_the_way_it_was_on() {
    let bench = bench(2, false);
    let id = large_json(&bench);
    let ways = bench.panel.get_sheet_rows().row_count();
    assert!(ways >= 5);
    bench.panel.set_sheet_current(2);
    crate::forming::heard(id + 1);
    crate::forming::heard(id);
    assert_eq!(bench.panel.get_sheet_rows().row_count(), ways);
    assert_eq!(bench.panel.get_sheet_current(), 2);
    let on = bench.panel.get_sheet_rows().row_data(2).expect("a way").key;
    let fewer: Vec<FormRow> = bench.panel.get_sheet_rows().iter().skip(1).collect();
    bench
        .panel
        .set_sheet_rows(ModelRc::from(Rc::new(slint::VecModel::from(fewer))));
    bench.panel.set_sheet_current(1);
    crate::forming::heard(id);
    assert_eq!(bench.panel.get_sheet_rows().row_count(), ways);
    assert_eq!(bench.panel.get_sheet_current(), 2);
    assert_eq!(
        bench.panel.get_sheet_rows().row_data(2).expect("a way").key,
        on
    );
    bench.panel.set_sheet_open(false);
    crate::forming::heard(id);
    assert_eq!(bench.panel.get_sheet_rows().row_count(), ways);
}
