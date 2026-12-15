use super::*;
use crate::dressing::Closet;
use cp_core::item::{Format, Item, Payload};
use cp_core::paste_as::Rendered;

fn text(words: &str) -> Option<Rendered> {
    Some(Rendered::Text(words.into()))
}

#[test]
fn nothing_rendered_shows_nothing() {
    assert_eq!(glimpse(None), "");
}

#[test]
fn a_picture_shows_its_weight_in_kilobytes() {
    assert_eq!(
        glimpse(Some(Rendered::Jpeg(vec![0; 3 * 1024 + 10]))),
        "3 KB"
    );
}

#[test]
fn a_glimpse_folds_every_space_and_control_into_one_space() {
    assert_eq!(glimpse(text("  one\ttwo\r\n\nthree  ")), "one two three");
}

#[test]
fn a_glimpse_just_as_long_as_it_shows_is_kept_whole() {
    let whole = "a".repeat(22);
    assert_eq!(glimpse(text(&whole)), whole);
}

#[test]
fn a_longer_glimpse_is_cut_and_ends_in_an_ellipsis() {
    let long = "b".repeat(23);
    assert_eq!(glimpse(text(&long)), format!("{}…", "b".repeat(22)));
}

#[test]
fn a_cut_glimpse_drops_the_space_before_its_ellipsis() {
    let long = format!("{} {}", "c".repeat(21), "d".repeat(10));
    assert_eq!(glimpse(text(&long)), format!("{}…", "c".repeat(21)));
}

#[test]
fn only_a_write_that_landed_nothing_is_short_of_a_paste() {
    assert!(!short_of(1, here::Landed::Nothing));
    assert!(short_of(1, here::Landed::Whole));
    assert!(short_of(
        1,
        here::Landed::Short {
            placed: 1,
            wanted: 3
        }
    ));
}

#[test]
fn every_refusal_says_its_own_words() {
    assert_eq!(
        Refused::Textless.said(),
        crate::say::say(cp_core::words::panel::TEXTLESS)
    );
    assert_eq!(
        Refused::Unmade.said(),
        crate::say::say(cp_core::words::panel::UNMADE)
    );
    assert_eq!(Refused::Failed.said(), crate::app::busy());
}

fn some_paths(dir: &tempfile::TempDir) -> Vec<String> {
    ["one.txt", "two.txt", "three.txt"]
        .iter()
        .map(|name| {
            let path = dir.path().join(name);
            std::fs::write(&path, name).expect("a file");
            path.to_string_lossy().into_owned()
        })
        .collect()
}

fn paths_of(item: &Item) -> Vec<String> {
    here::content_of(item, None).paths
}

#[cfg(windows)]
fn files_item(paths: &[String]) -> Item {
    Item {
        kind: Some(cp_core::kind::Kind::File),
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
        kind: Some(cp_core::kind::Kind::File),
        formats: vec![Format {
            id: "public.file-url".into(),
            payload: Payload::Inline(urls.join("\n").into_bytes()),
        }],
    }
}

#[test]
fn a_pick_narrows_a_group_of_files_to_the_ones_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    let paths = some_paths(&dir);
    let kept = vec![paths[1].clone()];
    let narrowed = narrowed_to(files_item(&paths), Some(&kept));
    assert_eq!(paths_of(&narrowed), kept);
}

#[test]
fn no_pick_or_an_empty_one_leaves_the_item_whole() {
    let dir = tempfile::tempdir().expect("a folder");
    let paths = some_paths(&dir);
    assert_eq!(paths_of(&narrowed_to(files_item(&paths), None)), paths);
    assert_eq!(paths_of(&narrowed_to(files_item(&paths), Some(&[]))), paths);
    let plain = narrowed_to(Item::plain("kept as it was"), Some(&[]));
    assert_eq!(
        here::content_of(&plain, None).text.as_deref(),
        Some("kept as it was")
    );
}

fn stored(item: &Item) -> (Store, i64) {
    let store = Store::in_memory().expect("a store");
    let id = store.insert_item("u1", item, "", 1).expect("kept");
    (store, id)
}

#[test]
fn a_landing_elsewhere_carries_no_files() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, id) = stored(&files_item(&some_paths(&dir)));
    let item = store.item(id).expect("read").expect("there");
    let landing = landing_for(&store, &item, id, Towards::Elsewhere);
    assert_eq!(landing.towards, Towards::Elsewhere);
    assert!(landing.files.is_empty());
}

#[test]
fn a_landing_in_a_terminal_keeps_where_it_goes() {
    let (store, id) = stored(&Item::plain("echo"));
    let item = store.item(id).expect("read").expect("there");
    let landing = landing_for(&store, &item, id, Towards::Terminal);
    assert_eq!(landing.towards, Towards::Terminal);
    assert_eq!(landing.only_over, None);
}

#[test]
fn the_forms_of_a_clip_start_with_it_as_it_is() {
    let (store, id) = stored(&Item::plain("hello there"));
    let rows = forms_of(&store, id);
    let kind = store.item(id).expect("read").expect("there").kind;
    let first = rows.first().expect("one row at least");
    assert_eq!(first.key.as_str(), AS_IS);
    assert_eq!(first.label.as_str(), as_is_label(kind));
    assert_eq!(first.preview.as_str(), "hello there");
}

#[test]
fn a_clip_no_longer_kept_has_no_forms() {
    let store = Store::in_memory().expect("a store");
    assert!(forms_of(&store, 42).is_empty());
}

#[test]
fn a_form_nobody_knows_is_refused_as_unmade() {
    let (store, id) = stored(&Item::plain("some words"));
    assert_eq!(
        paste_as(&store, None, id, "no-such-form", Towards::Elsewhere),
        Err(Refused::Unmade)
    );
}

#[test]
fn a_plain_paste_of_a_clip_without_text_is_refused_as_textless() {
    let picture = Item {
        kind: Some(cp_core::kind::Kind::Image),
        formats: vec![Format {
            id: "PNG".into(),
            payload: Payload::stored(vec![1; 64]),
        }],
    };
    let (store, id) = stored(&picture);
    assert_eq!(
        paste_as(&store, None, id, PLAIN, Towards::Elsewhere),
        Err(Refused::Textless)
    );
}

#[test]
fn a_paste_of_a_clip_no_longer_kept_fails() {
    let store = Store::in_memory().expect("a store");
    assert_eq!(
        paste_as(&store, None, 42, "markdown", Towards::Elsewhere),
        Err(Refused::Failed)
    );
    assert!(!hand_over(&store, None, 42, Towards::Elsewhere));
}

fn shelves() -> (Shelves, tempfile::TempDir) {
    let dir = tempfile::tempdir().expect("a folder to work in");
    let engine = crate::engine::Engine::start(&dir.path().join("history.db"), |_, _| {}, |_| {})
        .expect("an engine");
    let shelves = Shelves {
        store: std::rc::Rc::new(Store::in_memory().expect("a store")),
        engine: std::rc::Rc::new(engine),
    };
    (shelves, dir)
}

#[test]
fn the_shelves_place_nothing_that_is_no_longer_kept() {
    let (shelves, _dir) = shelves();
    assert_eq!(shelves.place(42, Towards::Elsewhere, 1), None);
    assert_eq!(shelves.place(42, Towards::Terminal, 1), None);
}

#[test]
fn the_shelves_read_the_window_up_front_and_the_clipboard_as_they_are() {
    let (shelves, _dir) = shelves();
    let before = here::sequence();
    let now = shelves.sequence();
    let after = here::sequence();
    assert!(
        before <= now && now <= after,
        "{before:?} {now:?} {after:?}"
    );
    let before = here::front();
    let front = shelves.front();
    let after = here::front();
    assert!(
        front == before || front == after,
        "{before} {front} {after}"
    );
    assert_eq!(
        shelves.terminal(front),
        here::towards(front) == Towards::Terminal
    );
}
