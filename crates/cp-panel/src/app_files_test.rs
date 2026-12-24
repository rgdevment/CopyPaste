use super::*;
use cp_core::item::{Format, Item, Payload};
use std::cell::Cell;

const SIDE: u32 = 128;

thread_local! {
    static PLATFORM: Cell<bool> = const { Cell::new(false) };
}

pub struct Bench {
    pub panel: Panel,
    pub app: App,
    pub paths: Vec<String>,
    dir: crate::app::tests::Room,
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = self.panel.hide();
        let state = self.app.state.borrow();
        state.spreading.fetch_add(1, Ordering::SeqCst);
        nobody_draws(&state.spreading);
    }
}

// a process that ends with a thread inside the Windows shell can wait for ever to unload it
fn nobody_draws(spreading: &Arc<AtomicU64>) {
    let began = Instant::now();
    while Arc::strong_count(spreading) > 1 {
        if began.elapsed() > Duration::from_secs(30) {
            assert!(
                std::thread::panicking(),
                "a thread is still drawing the files of a group after 30 s"
            );
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[cfg(windows)]
fn files_item(paths: &[String]) -> Item {
    Item {
        kind: Some(cp_core::kind::Kind::Image),
        formats: vec![Format {
            id: "CF_HDROP".into(),
            payload: Payload::Inline(cp_win::drop::drop_of(paths)),
        }],
    }
}

#[cfg(target_os = "macos")]
fn files_item(paths: &[String]) -> Item {
    let urls: Vec<String> = paths.iter().map(|one| format!("file://{one}")).collect();
    Item {
        kind: Some(cp_core::kind::Kind::Image),
        formats: vec![Format {
            id: "public.file-url".into(),
            payload: Payload::Inline(urls.join("\n").into_bytes()),
        }],
    }
}

fn picture(at: &std::path::Path) {
    image::RgbImage::from_pixel(8, 6, image::Rgb([200, 40, 90]))
        .save(at)
        .expect("a picture");
}

pub fn bench() -> Bench {
    if !PLATFORM.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let dir = tempfile::tempdir().expect("a scratch folder");
    let files = dir.path().join("files");
    std::fs::create_dir_all(files.join("inner")).expect("a folder of files");
    picture(&files.join("one.png"));
    std::fs::write(files.join("two.txt"), "two").expect("a text file");
    picture(&files.join("three.png"));
    let paths: Vec<String> = ["one.png", "two.txt", "three.png", "inner"]
        .iter()
        .map(|name| files.join(name).to_string_lossy().into_owned())
        .collect();
    let db = dir.path().join("history.db");
    let store = Store::open(&db).expect("a store");
    store.insert_text("u1", "a loose clip", 1).expect("a clip");
    let preview = paths.join("\n");
    let id = store
        .insert_item("u2", &files_item(&paths), &preview, 2)
        .expect("a group of files");
    store.set_files(id, 4).expect("counted");
    let options = Options {
        db,
        measure: false,
        serve: false,
        signals: None,
        backdrop: String::new(),
        late: false,
    };
    let (panel, app) = App::start(store, options).expect("the panel starts");
    panel
        .window()
        .set_size(slint::LogicalSize::new(480.0, 620.0));
    panel.show().expect("the panel shows");
    Bench {
        panel,
        app,
        paths,
        dir: crate::app::tests::Room(dir),
    }
}

pub fn group_at(panel: &Panel) -> i32 {
    (0..panel.get_cards().row_count())
        .find(|at| {
            panel
                .get_cards()
                .row_data(*at)
                .is_some_and(|card| !card.files_show.is_empty())
        })
        .and_then(|at| i32::try_from(at).ok())
        .expect("the group is listed")
}

pub fn opened(bench: &Bench) -> i64 {
    let at = group_at(&bench.panel);
    bench.panel.set_current(at);
    bench.panel.set_opened(true);
    follow(&bench.panel, &bench.app.state);
    i64::from(bench.panel.get_spread())
}

pub fn names(panel: &Panel) -> Vec<String> {
    let spots = panel.get_spots();
    (0..spots.row_count())
        .filter_map(|at| spots.row_data(at))
        .map(|spot| spot.name.to_string())
        .collect()
}

pub fn paths_kept(bench: &Bench, id: i64) -> Vec<String> {
    let store = bench.app.state.borrow().store.clone();
    let item = store.item(id).expect("read").expect("still there");
    here::content_of(&item, None).paths
}

pub fn settled(bench: &Bench) {
    let began = Instant::now();
    while !bench.app.state.borrow().writer.idle() {
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "nobody answered about the file"
        );
        std::thread::sleep(Duration::from_millis(5));
        bench.panel.invoke_writes_settled();
    }
}

pub fn taken_out(bench: &Bench, at: i32) {
    bench.panel.invoke_spot_drop(at);
    settled(bench);
}

#[test]
fn opening_a_group_spreads_every_file_by_name() {
    let bench = bench();
    let id = opened(&bench);

    assert!(id > 0, "the open group is the one spread");
    assert_eq!(
        names(&bench.panel),
        ["one.png", "two.txt", "three.png", "inner"]
    );
    assert_eq!(bench.panel.get_spot_at(), 0);
    assert_eq!(
        bench.panel.get_spread_paste().as_str(),
        crate::spread::paste_said(crate::say::current(), 0, 4)
    );
    let kinds: Vec<String> = (0..4)
        .filter_map(|at| bench.panel.get_spots().row_data(at))
        .map(|spot| spot.kind.to_string())
        .collect();
    assert_eq!(kinds, ["image", "file", "image", "file"]);
}

#[test]
fn opening_the_same_group_again_keeps_its_marks() {
    let bench = bench();
    opened(&bench);
    bench.panel.invoke_spot_marked(1);

    follow(&bench.panel, &bench.app.state);

    let spread = bench.app.state.borrow().spread.clone().expect("spread");
    assert_eq!(spread.marked_count(), 1, "a second check changes nothing");
}

#[test]
fn marking_files_narrows_what_is_pasted_and_says_so() {
    let bench = bench();
    let id = opened(&bench);

    bench.panel.invoke_spot_marked(2);
    bench.panel.invoke_spot_marked(0);

    assert_eq!(
        picked_now(&bench.app.state, id),
        Some(vec![bench.paths[0].clone(), bench.paths[2].clone()])
    );
    assert_eq!(picked_now(&bench.app.state, id + 1), None);
    assert_eq!(bench.panel.get_spot_at(), 0);
    let marks: Vec<bool> = (0..4)
        .filter_map(|at| bench.panel.get_spots().row_data(at))
        .map(|spot| spot.marked)
        .collect();
    assert_eq!(marks, [true, false, true, false]);
    assert_eq!(
        bench.panel.get_spread_paste().as_str(),
        crate::spread::paste_said(crate::say::current(), 2, 4)
    );
    assert!(!forms_now(&bench.app.state, id).is_empty());

    bench.panel.invoke_spot_marked(2);
    assert_eq!(
        picked_now(&bench.app.state, id),
        Some(vec![bench.paths[0].clone()])
    );
}

#[test]
fn the_forms_offered_follow_the_marks() {
    let bench = bench();
    let id = opened(&bench);
    let store = bench.app.state.borrow().store.clone();
    let whole = crate::handing::forms_of_picked(&store, id, None);
    assert!(!whole.is_empty());
    assert_eq!(forms_now(&bench.app.state, id), whole);

    bench.panel.invoke_spot_marked(1);
    let one = [bench.paths[1].clone()];
    assert_eq!(
        forms_now(&bench.app.state, id),
        crate::handing::forms_of_picked(&store, id, Some(&one))
    );
    assert!(
        forms_now(&bench.app.state, id)
            .iter()
            .all(|form| !form.key.is_empty() && !form.label.is_empty())
    );
}

#[test]
fn the_words_of_a_spread_are_dressed() {
    let bench = bench();
    let words = bench.panel.global::<crate::Words>();
    let said = |key| crate::say::say(key);
    assert_eq!(
        words.get_footer_spread().as_str(),
        said(panel::FOOTER_SPREAD)
    );
    assert_eq!(words.get_spot_copy().as_str(), said(panel::SPOT_COPY));
    assert_eq!(words.get_spot_drop().as_str(), said(panel::SPOT_DROP));
    assert_eq!(words.get_spot_mark().as_str(), said(panel::SPOT_MARK));
    assert!(!words.get_footer_spread().is_empty());
}

#[test]
fn folding_with_nothing_spread_leaves_the_grid_alone() {
    let bench = bench();
    assert_eq!(bench.panel.get_spread(), -1);
    bench.panel.set_spot_at(3);

    fold(&bench.panel, &bench.app.state);

    assert_eq!(bench.panel.get_spot_at(), 3);
    assert_eq!(bench.panel.get_spread(), -1);
}

#[test]
fn a_mark_out_of_reach_or_without_a_spread_changes_nothing() {
    let bench = bench();
    bench.panel.invoke_spot_marked(0);
    assert!(bench.app.state.borrow().spread.is_none());

    opened(&bench);
    bench.panel.invoke_spot_marked(-1);
    bench.panel.invoke_spot_marked(9);
    let spread = bench.app.state.borrow().spread.clone().expect("spread");
    assert_eq!(spread.marked_count(), 0);
}

#[test]
fn folding_forgets_the_spread_and_its_marks() {
    let bench = bench();
    opened(&bench);
    bench.panel.invoke_spot_marked(1);

    bench.panel.set_opened(false);
    follow(&bench.panel, &bench.app.state);

    assert_eq!(bench.panel.get_spread(), -1);
    assert_eq!(bench.panel.get_spots().row_count(), 0);
    assert!(bench.app.state.borrow().spread.is_none());

    let again = opened(&bench);
    assert_eq!(
        picked_now(&bench.app.state, again),
        None,
        "marks start over"
    );
}

#[test]
fn a_loose_clip_never_spreads() {
    let bench = bench();
    let loose = (0..bench.panel.get_cards().row_count())
        .find(|at| {
            bench
                .panel
                .get_cards()
                .row_data(*at)
                .is_some_and(|card| card.files_show.is_empty())
        })
        .expect("the loose clip");
    bench
        .panel
        .set_current(i32::try_from(loose).expect("a row"));
    bench.panel.set_opened(true);
    follow(&bench.panel, &bench.app.state);
    assert_eq!(bench.panel.get_spread(), -1);
}

#[test]
fn the_spread_check_callback_follows_the_panel() {
    let bench = bench();
    bench.panel.set_current(group_at(&bench.panel));
    bench.panel.set_expanded(true);
    bench.panel.invoke_spread_check();
    assert_eq!(names(&bench.panel).len(), 4, "the wide view spreads too");
}

#[test]
fn a_group_gone_from_the_store_spreads_nothing() {
    let bench = bench();
    let at = group_at(&bench.panel);
    let id = bench
        .panel
        .get_cards()
        .row_data(usize::try_from(at).expect("a row"))
        .expect("a card")
        .id;
    bench
        .app
        .state
        .borrow()
        .store
        .mark_deleted(i64::from(id), 3)
        .expect("deleted");
    bench.panel.set_current(at);
    bench.panel.set_opened(true);
    follow(&bench.panel, &bench.app.state);

    assert_eq!(
        bench.panel.get_spread(),
        id,
        "the card still says it is open"
    );
    assert_eq!(bench.panel.get_spots().row_count(), 0);
    assert!(bench.app.state.borrow().spread.is_none());
}

#[test]
fn taking_a_file_out_keeps_the_group_open_with_the_rest() {
    let bench = bench();
    let id = opened(&bench);
    bench.panel.invoke_spot_marked(3);

    taken_out(&bench, 1);

    assert_eq!(
        paths_kept(&bench, id),
        [
            bench.paths[0].clone(),
            bench.paths[2].clone(),
            bench.paths[3].clone()
        ]
    );
    assert_eq!(names(&bench.panel), ["one.png", "three.png", "inner"]);
    assert_eq!(i64::from(bench.panel.get_spread()), id);
    let card = bench
        .panel
        .get_cards()
        .row_data(usize::try_from(bench.panel.get_current()).expect("a row"))
        .expect("a card");
    assert_eq!(card.files_count, 3);
}

#[test]
fn taking_out_the_first_file_queues_its_picture_again() {
    let bench = bench();
    let id = opened(&bench);
    taken_out(&bench, 1);

    taken_out(&bench, 0);

    assert_eq!(paths_kept(&bench, id).len(), 2);
    let waiting = bench
        .app
        .state
        .borrow()
        .store
        .take_pending("thumb", i64::MAX, 5)
        .expect("the queue");
    assert!(waiting.contains(&id), "the new first file gets a thumbnail");
}

#[test]
fn taking_out_the_first_file_turns_the_card_into_the_kind_of_the_next_and_counts_again() {
    let bench = bench();
    opened(&bench);
    let at = usize::try_from(bench.panel.get_current()).expect("a row");
    let kind = || bench.panel.get_cards().row_data(at).map(|card| card.kind);
    let counts = || {
        let state = bench.app.state.borrow();
        state.generation.load(Ordering::SeqCst)
    };
    let before = counts();

    taken_out(&bench, 3);
    assert_eq!(kind().as_deref(), Some("image"));
    assert_eq!(counts(), before, "the kinds are the same");

    taken_out(&bench, 0);
    assert_eq!(kind().as_deref(), Some("file"));
    assert!(counts() > before);
}

#[test]
fn a_group_left_with_one_file_folds() {
    let bench = bench();
    let id = opened(&bench);
    for _ in 0..3 {
        taken_out(&bench, 0);
    }

    assert_eq!(paths_kept(&bench, id), [bench.paths[3].clone()]);
    assert!(!bench.panel.get_opened());
    assert_eq!(bench.panel.get_spread(), -1);
    assert!(bench.app.state.borrow().spread.is_none());
}

#[test]
fn a_drop_out_of_reach_or_without_a_spread_changes_nothing() {
    let bench = bench();
    bench.panel.invoke_spot_drop(0);
    let id = opened(&bench);
    bench.panel.invoke_spot_drop(-1);
    bench.panel.invoke_spot_drop(7);
    assert_eq!(paths_kept(&bench, id).len(), 4);
}

#[test]
fn a_drop_after_the_group_left_the_store_says_it_failed() {
    let bench = bench();
    let id = opened(&bench);
    bench
        .app
        .state
        .borrow()
        .store
        .mark_deleted(id, 3)
        .expect("deleted");

    taken_out(&bench, 1);

    assert_eq!(names(&bench.panel).len(), 4, "the spread stays as it was");
}

#[test]
fn opening_or_copying_a_file_out_of_reach_does_nothing() {
    let bench = bench();
    bench.panel.invoke_spot_open(0);
    bench.panel.invoke_spot_copy(0);
    opened(&bench);
    bench.panel.invoke_spot_open(-1);
    bench.panel.invoke_spot_copy(12);
    assert_eq!(path_at(&bench.app.state, 12), None);
    assert_eq!(
        path_at(&bench.app.state, 1).map(|(_, path)| path),
        Some(bench.paths[1].clone())
    );
}

#[test]
fn a_picture_is_drawn_once_and_found_again() {
    let bench = bench();
    let thumbs = bench.dir.path().join("thumbs");
    let picture = Path::new(&bench.paths[0]);

    let meta = std::fs::metadata(picture).expect("the picture is there");

    let landed = thumb_for(picture, &meta, &thumbs, SIDE).expect("a thumbnail for a picture");
    assert!(landed.is_file());
    let name = landed
        .file_name()
        .and_then(|name| name.to_str())
        .expect("a name");
    assert!(name.starts_with("spot-"));
    assert_eq!(
        thumb_for(picture, &meta, &thumbs, SIDE),
        Some(landed.clone()),
        "the same file finds its thumbnail"
    );
    assert_ne!(
        thumb_for(picture, &meta, &thumbs, SIDE * 2),
        Some(landed),
        "another quality draws its own"
    );

    let drawn = drawn_for(picture, &thumbs, SIDE);
    assert!(!drawn.folder);
    let pixels = drawn.thumb.expect("pixels read off the thumbnail");
    assert!(pixels.width() > 0 && pixels.height() > 0);
}

#[test]
fn a_folder_is_marked_as_one_and_a_missing_file_draws_nothing() {
    let bench = bench();
    let thumbs = bench.dir.path().join("thumbs");

    let folder = drawn_for(Path::new(&bench.paths[3]), &thumbs, SIDE);
    assert!(folder.folder);
    assert!(folder.thumb.is_none());

    let gone = drawn_for(&bench.dir.path().join("gone.png"), &thumbs, SIDE);
    assert!(!gone.folder);
    assert!(gone.thumb.is_none());
}

#[test]
fn only_pictures_small_enough_are_decoded() {
    let bench = bench();
    let text = Path::new(&bench.paths[1]);
    if !here::THUMBNAILS_FILES {
        assert_eq!(picture_of(text, 3, SIDE), None, "text is not decoded");
    }
    let picture = Path::new(&bench.paths[0]);
    if !here::THUMBNAILS_FILES {
        assert_eq!(
            picture_of(picture, crate::spread::BIGGEST_DECODED + 1, SIDE),
            None,
            "too big to decode"
        );
    }
    assert!(picture_of(picture, 10, SIDE).is_some());
}

#[test]
fn a_drawn_picture_lands_on_its_spot() {
    let bench = bench();
    opened(&bench);
    let thumbs = bench.dir.path().join("thumbs");
    let picture = drawn_for(Path::new(&bench.paths[0]), &thumbs, SIDE);

    shown(&bench.panel, 0, picture);
    shown(
        &bench.panel,
        3,
        Drawn {
            folder: true,
            thumb: None,
        },
    );
    shown(
        &bench.panel,
        40,
        Drawn {
            folder: true,
            thumb: None,
        },
    );

    let first = bench.panel.get_spots().row_data(0).expect("a spot");
    assert!(first.has_thumb);
    let folder = bench.panel.get_spots().row_data(3).expect("a spot");
    assert_eq!(folder.kind.as_str(), "folder");
    assert!(!folder.has_thumb);
}

#[test]
fn the_drawing_thread_stops_when_nothing_listens() {
    let bench = bench();
    let spreading = Arc::new(AtomicU64::new(3));
    draw(
        bench.panel.as_weak(),
        (spreading.clone(), 3),
        bench.paths.clone(),
        bench.dir.path().join("thumbs"),
        SIDE,
    );
    draw(
        bench.panel.as_weak(),
        (spreading.clone(), 2),
        bench.paths.clone(),
        bench.dir.path().join("thumbs"),
        SIDE,
    );
    nobody_draws(&spreading);
    assert_eq!(names(&bench.panel).len(), 0, "nothing was spread meanwhile");
}

#[test]
fn a_bench_is_not_let_go_while_a_thread_draws() {
    let bench = bench();
    let spreading = bench.app.state.borrow().spreading.clone();
    let turn = spreading.load(Ordering::SeqCst);
    let left = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let leaves = left.clone();
    std::thread::spawn(move || {
        while spreading.load(Ordering::SeqCst) == turn {
            std::thread::sleep(Duration::from_millis(1));
        }
        std::thread::sleep(Duration::from_millis(50));
        leaves.store(true, Ordering::SeqCst);
        drop(spreading);
    });
    drop(bench);
    assert!(left.load(Ordering::SeqCst), "a thread was still drawing");
}
