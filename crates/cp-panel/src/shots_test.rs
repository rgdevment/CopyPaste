use super::*;
use cp_core::item::{Format, Payload};
use cp_core::kind::Kind;
use std::cell::Cell;
use std::path::PathBuf;

struct Scene {
    wanted: Cell<bool>,
    folder: std::cell::RefCell<Option<PathBuf>>,
    marked: Cell<bool>,
}

impl Scene {
    fn in_folder(folder: &Path) -> Self {
        Scene {
            wanted: Cell::new(true),
            folder: std::cell::RefCell::new(Some(folder.to_path_buf())),
            marked: Cell::new(true),
        }
    }
}

fn let_the_file_clock_catch_up() {
    std::thread::sleep(std::time::Duration::from_millis(50));
}

struct Watch {
    arrivals: Arrivals,
    told: Told,
    taken: Vec<Item>,
}

impl Watch {
    fn new() -> Self {
        Watch {
            arrivals: Arrivals::new(),
            told: Told::default(),
            taken: Vec::new(),
        }
    }

    fn pass(&mut self, scene: &Scene) {
        let wanted = || scene.wanted.get();
        let folder = || scene.folder.borrow().clone();
        let marked = |_: &Path| scene.marked.get();
        let sight = Sight {
            wanted: &wanted,
            folder: &folder,
            marked: &marked,
        };
        let taken = &mut self.taken;
        pass(&mut self.arrivals, &mut self.told, &sight, &mut |item| {
            taken.push(item)
        });
    }
}

fn png_of(tint: u8) -> Vec<u8> {
    let square = image::RgbaImage::from_pixel(8, 8, image::Rgba([tint, 20, 140, 255]));
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(square)
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("drawn");
    out.into_inner()
}

fn pasteboard_copy_of(bytes: Vec<u8>) -> Item {
    Item {
        kind: Some(Kind::Image),
        formats: vec![
            Format {
                id: "public.png".into(),
                payload: Payload::stored(bytes),
            },
            Format {
                id: "public.tiff".into(),
                payload: Payload::Announced { size: None },
            },
        ],
    }
}

#[test]
fn nothing_is_taken_or_watched_when_screenshots_are_not_wanted() {
    let dir = tempfile::tempdir().expect("a folder");
    let scene = Scene::in_folder(dir.path());
    scene.wanted.set(false);
    let mut watch = Watch::new();
    std::fs::write(dir.path().join("a.png"), png_of(1)).expect("written");
    for _ in 0..4 {
        watch.pass(&scene);
    }
    assert!(watch.taken.is_empty());
    assert_eq!(watch.arrivals.watching(), None);
}

#[test]
fn the_first_wanted_pass_only_sets_the_baseline() {
    let dir = tempfile::tempdir().expect("a folder");
    std::fs::write(dir.path().join("old.png"), png_of(1)).expect("written");
    let scene = Scene::in_folder(dir.path());
    let mut watch = Watch::new();
    for _ in 0..4 {
        watch.pass(&scene);
    }
    assert!(watch.taken.is_empty());
    assert_eq!(watch.arrivals.watching(), Some(dir.path()));
}

#[test]
fn a_png_written_after_the_baseline_is_taken_once_it_holds_steady() {
    let dir = tempfile::tempdir().expect("a folder");
    let scene = Scene::in_folder(dir.path());
    let mut watch = Watch::new();
    watch.pass(&scene);
    let_the_file_clock_catch_up();
    let bytes = png_of(7);
    std::fs::write(dir.path().join("Screenshot.png"), &bytes).expect("written");
    watch.pass(&scene);
    assert!(watch.taken.is_empty());
    watch.pass(&scene);
    assert_eq!(watch.taken.len(), 1);
    assert_eq!(watch.taken[0].kind, Some(Kind::Image));
    assert_eq!(watch.taken[0].formats[0].id, "public.png");
    assert_eq!(watch.taken[0].formats[0].payload, Payload::Inline(bytes));
    for _ in 0..4 {
        watch.pass(&scene);
    }
    assert_eq!(watch.taken.len(), 1);
}

#[test]
fn a_png_that_is_not_marked_as_a_capture_is_never_taken() {
    let dir = tempfile::tempdir().expect("a folder");
    let scene = Scene::in_folder(dir.path());
    scene.marked.set(false);
    let mut watch = Watch::new();
    watch.pass(&scene);
    let_the_file_clock_catch_up();
    std::fs::write(dir.path().join("photo.png"), png_of(3)).expect("written");
    for _ in 0..(cp_core::shots::UNMARKED_PATIENCE as usize + 6) {
        watch.pass(&scene);
    }
    assert!(watch.taken.is_empty());
}

#[test]
fn a_folder_that_is_not_there_gives_nothing() {
    let dir = tempfile::tempdir().expect("a folder");
    let scene = Scene::in_folder(&dir.path().join("gone"));
    let mut watch = Watch::new();
    for _ in 0..4 {
        watch.pass(&scene);
    }
    assert!(watch.taken.is_empty());
    assert_eq!(watch.arrivals.watching(), None);
}

#[test]
fn no_folder_at_all_gives_nothing() {
    let dir = tempfile::tempdir().expect("a folder");
    let scene = Scene::in_folder(dir.path());
    *scene.folder.borrow_mut() = None;
    let mut watch = Watch::new();
    for _ in 0..3 {
        watch.pass(&scene);
    }
    assert!(watch.taken.is_empty());
    assert_eq!(watch.arrivals.watching(), None);
}

#[test]
fn another_folder_starts_a_fresh_baseline_there() {
    let first = tempfile::tempdir().expect("a folder");
    let second = tempfile::tempdir().expect("a folder");
    std::fs::write(second.path().join("there.png"), png_of(2)).expect("written");
    let scene = Scene::in_folder(first.path());
    let mut watch = Watch::new();
    watch.pass(&scene);
    *scene.folder.borrow_mut() = Some(second.path().to_path_buf());
    for _ in 0..4 {
        watch.pass(&scene);
    }
    assert!(watch.taken.is_empty());
    assert_eq!(watch.arrivals.watching(), Some(second.path()));
}

#[test]
fn turning_it_off_and_on_again_sets_the_baseline_anew() {
    let dir = tempfile::tempdir().expect("a folder");
    let scene = Scene::in_folder(dir.path());
    let mut watch = Watch::new();
    watch.pass(&scene);
    scene.wanted.set(false);
    watch.pass(&scene);
    assert_eq!(watch.arrivals.watching(), None);
    std::fs::write(dir.path().join("while-off.png"), png_of(5)).expect("written");
    scene.wanted.set(true);
    for _ in 0..4 {
        watch.pass(&scene);
    }
    assert!(watch.taken.is_empty());
}

#[test]
fn a_screenshot_file_is_found_as_the_same_item_the_store_already_keeps() {
    let dir = tempfile::tempdir().expect("a folder");
    let store = cp_store::Store::open(&dir.path().join("history.db")).expect("opened");
    let bytes = png_of(90);
    let id = store
        .insert_item("uuid-1", &pasteboard_copy_of(bytes.clone()), "image", 1_000)
        .expect("stored");
    let from_file = cp_core::shots::item_of("Screenshot.png", bytes).expect("an item");
    let found = store.find_kept(&from_file).expect("looked").expect("found");
    assert_eq!(found.id, id);
    let other = cp_core::shots::item_of("Screenshot.png", png_of(91)).expect("an item");
    assert!(store.find_kept(&other).expect("looked").is_none());
}

#[test]
fn a_told_that_has_heard_nothing_does_not_wait() {
    assert!(!Told::default().waits());
}

#[test]
fn a_told_waits_after_anything_but_granted() {
    for access in [Access::Denied, Access::Missing, Access::Unreadable] {
        let mut told = Told::default();
        told.heard(access);
        assert!(told.waits(), "{access:?}");
    }
}

#[test]
fn a_told_stops_waiting_once_granted_and_after_forgetting() {
    let mut told = Told::default();
    told.heard(Access::Denied);
    told.heard(Access::Granted);
    assert!(!told.waits());
    told.heard(Access::Denied);
    told.forget();
    assert!(!told.waits());
}

#[test]
fn the_folder_is_looked_up_again_only_every_few_turns() {
    let recall = Recall::default();
    let asked = std::cell::Cell::new(0);
    let look = || {
        asked.set(asked.get() + 1);
        Some(PathBuf::from("/shots"))
    };
    for _ in 0..FOLDER_EVERY {
        assert_eq!(recall.folder(look), Some(PathBuf::from("/shots")));
    }
    assert_eq!(asked.get(), 1);
    recall.folder(look);
    assert_eq!(asked.get(), 2);
}

#[test]
fn a_folder_not_found_is_looked_up_again_on_the_next_turn() {
    let recall = Recall::default();
    let asked = std::cell::Cell::new(0);
    let look = || {
        asked.set(asked.get() + 1);
        None
    };
    recall.folder(look);
    recall.folder(look);
    assert_eq!(asked.get(), 2);
}

#[test]
fn a_png_still_cut_short_waits_and_is_taken_once_it_is_whole() {
    let dir = tempfile::tempdir().expect("a folder");
    let scene = Scene::in_folder(dir.path());
    let mut watch = Watch::new();
    watch.pass(&scene);
    let_the_file_clock_catch_up();
    let whole = png_of(30);
    let path = dir.path().join("Screenshot.png");
    std::fs::write(&path, &whole[..whole.len() - 4]).expect("written");
    watch.pass(&scene);
    watch.pass(&scene);
    assert!(watch.taken.is_empty());
    std::fs::write(&path, &whole).expect("written");
    watch.pass(&scene);
    watch.pass(&scene);
    assert_eq!(watch.taken.len(), 1);
}
