use super::*;
use std::cell::Cell;

thread_local! {
    static PLATFORM: Cell<bool> = const { Cell::new(false) };
}

struct Bench {
    _dir: tempfile::TempDir,
    db: std::path::PathBuf,
    panel: Panel,
    app: App,
}

fn tick(ms: u64) {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(ms));
}

fn bench(count: i64, where_left: bool) -> Bench {
    if !PLATFORM.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let dir = tempfile::tempdir().expect("a scratch folder");
    let db = dir.path().join("history.db");
    let store = Store::open(&db).expect("a store");
    for at in 1..=count {
        store
            .insert_text(&format!("u{at}"), &format!("clip {at}"), at)
            .expect("a clip");
    }
    let options = Options {
        db: db.clone(),
        measure: false,
        serve: false,
        signals: None,
        backdrop: String::new(),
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
        _dir: dir,
        db,
        panel,
        app,
    }
}

fn id_at(panel: &Panel, index: i32) -> i32 {
    panel
        .get_cards()
        .row_data(usize::try_from(index).expect("a row"))
        .expect("a card")
        .id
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
    bench.panel.invoke_arrived();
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
