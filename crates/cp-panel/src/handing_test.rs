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
        paste_as(
            &store,
            By::default(),
            id,
            "no-such-form",
            Towards::Elsewhere
        ),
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
        paste_as(&store, By::default(), id, PLAIN, Towards::Elsewhere),
        Err(Refused::Textless)
    );
}

#[test]
fn a_paste_of_a_clip_no_longer_kept_fails() {
    let store = Store::in_memory().expect("a store");
    assert_eq!(
        paste_as(&store, By::default(), 42, "markdown", Towards::Elsewhere),
        Err(Refused::Failed)
    );
    assert!(!hand_over(&store, By::default(), 42, Towards::Elsewhere));
}

fn shelves() -> (tempfile::TempDir, Shelves) {
    let dir = tempfile::tempdir().expect("a folder to work in");
    let engine = crate::engine::Engine::start(&dir.path().join("history.db"), |_, _, _| {}, |_| {})
        .expect("an engine");
    let shelves = Shelves {
        store: std::rc::Rc::new(Store::in_memory().expect("a store")),
        engine: std::rc::Rc::new(engine),
    };
    (dir, shelves)
}

#[test]
fn the_shelves_place_nothing_that_is_no_longer_kept() {
    let (_dir, shelves) = shelves();
    assert_eq!(shelves.place(42, Towards::Elsewhere, 1), None);
    assert_eq!(shelves.place(42, Towards::Terminal, 1), None);
}

#[test]
fn the_shelves_read_the_window_up_front_and_the_clipboard_as_they_are() {
    let (_dir, shelves) = shelves();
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

fn old_glimpse(text: &str) -> String {
    const SHOWN: usize = 22;
    let flat: String = text
        .chars()
        .map(|one| if one.is_control() { ' ' } else { one })
        .collect();
    let trimmed = flat.split_whitespace().collect::<Vec<_>>().join(" ");
    if trimmed.chars().count() <= SHOWN {
        return trimmed;
    }
    let kept: String = trimmed.chars().take(SHOWN).collect();
    format!("{}…", kept.trim_end())
}

#[test]
fn a_glimpse_reads_as_it_always_has() {
    for text in [
        "",
        " ",
        "short",
        "  one\ttwo\r\n\nthree  ",
        "a\u{0}b\u{7}c\u{1b}[0m",
        &"a".repeat(22),
        &"a".repeat(23),
        &format!("{} {}", "a".repeat(21), "b".repeat(10)),
        &format!("{} {}", "a".repeat(22), "b"),
        &format!("{}  ", "a".repeat(22)),
        &format!("{}\u{7}b", "a".repeat(22)),
        &format!("{}\u{7}\u{7}", "a".repeat(21)),
        "ñandú 日本語 😀 más palabras que caben",
        "\u{a0}non\u{a0}breaking\u{a0}spaces\u{a0}here\u{a0}and\u{a0}there",
        "\n\n\n\n",
    ] {
        assert_eq!(glimpse_of(text), old_glimpse(text), "{text:?}");
    }
}

#[test]
fn a_glimpse_reads_as_it_always_has_on_any_mix_of_blanks_controls_and_letters() {
    let alphabet = [
        'a', 'b', ' ', '\t', '\n', '\u{7}', 'ñ', '日', '\u{a0}', '😀', '\r',
    ];
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    for _ in 0..4_000 {
        let mut text = String::new();
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let mut walk = seed;
        for _ in 0..(walk % 48) {
            walk = walk
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            text.push(alphabet[(walk >> 33) as usize % alphabet.len()]);
        }
        assert_eq!(glimpse_of(&text), old_glimpse(&text), "{text:?}");
    }
}

#[test]
fn a_glimpse_of_a_huge_text_is_the_same_as_of_its_start() {
    let huge = format!("{}{}", "word ".repeat(2_000_000), "\u{7}end");
    assert_eq!(glimpse_of(&huge), "word word word word wo…");
    assert_eq!(glimpse_of(&huge), old_glimpse(&huge));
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

fn ready(form: Option<cp_core::paste_as::Form>, said: &str) -> Shown {
    Shown {
        form,
        glimpse: Glimpse::Ready(said.into()),
    }
}

fn later(form: cp_core::paste_as::Form, ms: f64) -> Shown {
    Shown {
        form: Some(form),
        glimpse: Glimpse::Later { ms },
    }
}

#[test]
fn a_promise_says_how_long_the_form_will_take_to_make() {
    let language = crate::say::current();
    assert_eq!(
        promise(0.0),
        language.say(cp_core::words::panel::FORM_LATER_SOON)
    );
    assert_eq!(
        promise(999.0),
        language.say(cp_core::words::panel::FORM_LATER_SOON)
    );
    assert_eq!(
        promise(1_000.0),
        language.fill(cp_core::words::panel::FORM_LATER, &[("seconds", &"1")])
    );
    assert_eq!(
        promise(12_400.0),
        language.fill(cp_core::words::panel::FORM_LATER, &[("seconds", &"12")])
    );
    assert!(promise(12_400.0).contains("12"));
    assert!(!promise(12_400.0).contains("{{"));
}

#[test]
fn the_seconds_are_rounded_and_never_fewer_than_one() {
    assert_eq!(seconds_of(0.0), "1");
    assert_eq!(seconds_of(499.0), "1");
    assert_eq!(seconds_of(1_000.0), "1");
    assert_eq!(seconds_of(1_499.0), "1");
    assert_eq!(seconds_of(1_500.0), "2");
    assert_eq!(seconds_of(2_500.0), "3");
    assert_eq!(seconds_of(10_000.0), "10");
    assert_eq!(seconds_of(-50.0), "1");
}

#[test]
fn the_row_of_a_clip_as_it_is_says_its_preview_under_its_own_label() {
    let kind = Some(cp_core::kind::Kind::Text);
    let rows = rows_of(kind, &[ready(None, "hello")]);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].key.as_str(), AS_IS);
    assert_eq!(rows[0].label.as_str(), as_is_label(kind));
    assert_eq!(rows[0].preview.as_str(), "hello");
}

#[test]
fn a_form_that_is_not_made_yet_shows_its_promise_under_its_label() {
    use cp_core::paste_as::Form;
    let rows = rows_of(
        None,
        &[ready(None, "[1,2]"), later(Form::JsonPretty, 2_500.0)],
    );
    assert_eq!(rows[1].key.as_str(), Form::JsonPretty.as_str());
    assert_eq!(rows[1].label.as_str(), label_of_form(Form::JsonPretty));
    assert_eq!(rows[1].preview.as_str(), promise(2_500.0));
}

#[test]
fn a_ready_form_shows_what_it_made_under_its_label() {
    use cp_core::paste_as::Form;
    let rows = rows_of(None, &[ready(Some(Form::JsonMinified), "[1,2]")]);
    assert_eq!(rows[0].key.as_str(), Form::JsonMinified.as_str());
    assert_eq!(rows[0].label.as_str(), label_of_form(Form::JsonMinified));
    assert_eq!(rows[0].preview.as_str(), "[1,2]");
}

#[test]
fn a_color_swaps_its_shorthand_only_when_it_is_ready() {
    use cp_core::paste_as::Form;
    let done = rows_of(None, &[ready(Some(Form::ColorHex), "#ff0000")]);
    assert_eq!(done[0].label.as_str(), "#ff0000");
    assert_eq!(done[0].preview.as_str(), "hex");
    let waiting = rows_of(None, &[later(Form::ColorHex, 3_000.0)]);
    assert_eq!(waiting[0].label.as_str(), label_of_form(Form::ColorHex));
    assert_eq!(waiting[0].preview.as_str(), promise(3_000.0));
}

#[test]
fn a_menu_made_at_once_reads_the_same_in_a_hasty_one_when_the_clip_is_small() {
    let item = Item::plain("{\"a\":1,\"b\":[1,2]}");
    let content = here::content_of(&item, None);
    let fast = hasty(&content);
    let whole = made(&content);
    assert_eq!(fast, whole);
    assert!(
        fast.iter()
            .all(|one| matches!(one.glimpse, Glimpse::Ready(_)))
    );
    assert!(fast[0].form.is_none());
}

#[test]
fn a_menu_made_for_a_small_json_has_every_json_form_ready() {
    let item = Item {
        kind: Some(cp_core::kind::Kind::Json),
        ..Item::plain("{\"a\":1,\"b\":[1,2]}")
    };
    let content = here::content_of(&item, None);
    let shown = made(&content);
    let forms: Vec<_> = shown.iter().map(|one| one.form).collect();
    assert_eq!(
        forms,
        [None]
            .into_iter()
            .chain(cp_core::paste_as::forms_for(&content).into_iter().map(Some))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        shown[0].glimpse,
        Glimpse::Ready("{\"a\":1,\"b\":[1,2]}".into())
    );
}

#[test]
fn a_clip_taken_out_of_the_store_has_no_menu() {
    let (store, id) = stored(&Item::plain("some words"));
    assert!(shown_for(&store, id, None, Menu::Opening).is_some());
    store.mark_deleted(id, 9).expect("removed");
    assert_eq!(shown_for(&store, id, None, Menu::Opening), None);
    assert_eq!(shown_for(&store, id, None, Menu::Answered), None);
    assert!(forms_of(&store, id).is_empty());
}

#[test]
fn a_small_clip_is_shown_whole_at_once_and_is_never_kept() {
    let (store, id) = stored(&Item::plain("a few words"));
    let stamp = store.content_stamp(id).expect("read").expect("there");
    let (kind, shown) = shown_for(&store, id, None, Menu::Opening).expect("a menu");
    assert_eq!(kind, store.item(id).expect("read").expect("there").kind);
    assert!(
        shown
            .iter()
            .all(|one| matches!(one.glimpse, Glimpse::Ready(_)))
    );
    assert_eq!(forming::kept(id, stamp), None);
}

#[test]
fn a_form_that_gives_nothing_back_is_refused_as_unmade() {
    let (store, id) = stored(&Item::plain("words"));
    assert_eq!(
        paste_made(&store, By::default(), (id, "json-pretty"), None),
        Err(Refused::Unmade)
    );
}

fn awaited() -> Awaited {
    Awaited {
        guessed: Box::new(|_| {}),
        landed: Box::new(|_| {}),
    }
}

#[test]
fn a_small_clip_is_pasted_at_once_and_never_made_aside() {
    let (store, id) = stored(&Item::plain("some words"));
    let asked = paste_as_soon(
        &store,
        By::default(),
        (id, "color-hex"),
        Towards::Elsewhere,
        None,
        awaited(),
    );
    assert!(matches!(asked, Asked::Done(Err(Refused::Unmade))));
    let asked = paste_as_soon(
        &store,
        By::default(),
        (id, "no-such-form"),
        Towards::Elsewhere,
        None,
        awaited(),
    );
    assert!(matches!(asked, Asked::Done(Err(Refused::Unmade))));
    let asked = paste_as_soon(
        &store,
        By::default(),
        (42, "markdown"),
        Towards::Elsewhere,
        None,
        awaited(),
    );
    assert!(matches!(asked, Asked::Done(Err(Refused::Failed))));
}

#[test]
fn a_plain_paste_is_done_at_once_even_for_a_huge_clip() {
    let picture = Item {
        kind: Some(cp_core::kind::Kind::Image),
        formats: vec![Format {
            id: "PNG".into(),
            payload: Payload::stored(vec![1; 300 * 1024]),
        }],
    };
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("plain.db")).expect("a store");
    let id = store.insert_item("u-pic", &picture, "", 1).expect("kept");
    let asked = paste_as_soon(
        &store,
        By::default(),
        (id, PLAIN),
        Towards::Elsewhere,
        None,
        awaited(),
    );
    assert!(matches!(asked, Asked::Done(Err(Refused::Textless))));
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

#[cfg(windows)]
#[test]
fn a_large_json_clip_shows_promises_until_it_is_prepared_and_then_what_it_made() {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("handing.db")).expect("a store");
    for at in 1..2_300 {
        store
            .insert_text(&format!("pad-{at}"), "pad", at)
            .expect("a pad");
    }
    let text = json_rows(4 * 1024 * 1024 + 4_096);
    let id = store
        .insert_item("big", &unicode_item(&text), "", 7)
        .expect("kept");
    assert!(id >= 2_300);
    forming::forget(id);
    let asked = std::cell::Cell::new(None);
    let (kind, shown) = shown_if(&store, id, None, Menu::Opening, |id| {
        asked.set(Some(id));
        true
    })
    .expect("a menu");
    assert_eq!(asked.get(), Some(id));
    assert_eq!(kind, Some(cp_core::kind::Kind::Json));
    assert_eq!(shown.len(), 5);
    assert!(matches!(shown[0].glimpse, Glimpse::Ready(_)));
    assert!(
        shown[1..]
            .iter()
            .all(|one| matches!(one.glimpse, Glimpse::Later { .. })),
        "{shown:?}"
    );
    let rows = rows_of(kind, &shown);
    assert_eq!(rows.len(), 5);
    for (row, one) in rows.iter().zip(&shown).skip(1) {
        let Glimpse::Later { ms } = one.glimpse else {
            panic!("not later");
        };
        assert_eq!(row.preview.as_str(), promise(ms));
    }
    assert!(forming::prepared(&store, id, true));
    let (kind, cached) = shown_if(&store, id, None, Menu::Opening, |_| {
        panic!("what is on the shelf is not asked for again")
    })
    .expect("a menu");
    assert_eq!(kind, Some(cp_core::kind::Kind::Json));
    assert_eq!(cached.len(), 5);
    assert!(
        cached
            .iter()
            .all(|one| matches!(one.glimpse, Glimpse::Ready(_))),
        "{cached:?}"
    );
    let stamp = store.content_stamp(id).expect("read").expect("there");
    assert_eq!(forming::kept(id, stamp).expect("kept").shown, cached);
    let rows = forms_of(&store, id);
    assert_eq!(rows[0].key.as_str(), AS_IS);
    assert_eq!(rows[1].key.as_str(), "json-pretty");
    forming::forget(id);
}

#[cfg(windows)]
#[test]
fn a_large_private_clip_shows_every_preview_at_once_and_is_never_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("handing.db")).expect("a store");
    for at in 1..2_400 {
        store
            .insert_text(&format!("pad-{at}"), "pad", at)
            .expect("a pad");
    }
    let text = json_rows(4 * 1024 * 1024 + 4_096);
    let id = store
        .insert_private("secret", &unicode_item(&text), "", 7, None)
        .expect("kept");
    forming::forget(id);
    let (_, shown) = shown_if(&store, id, None, Menu::Opening, |_| {
        panic!("a private clip is never asked for aside")
    })
    .expect("a menu");
    assert_eq!(shown.len(), 5);
    assert!(
        shown
            .iter()
            .all(|one| matches!(one.glimpse, Glimpse::Ready(_))),
        "{shown:?}"
    );
    let stamp = store.content_stamp(id).expect("read").expect("there");
    assert_eq!(forming::kept(id, stamp), None);
}

#[cfg(windows)]
fn large_json() -> (tempfile::TempDir, Store, i64) {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("handing.db")).expect("a store");
    let text = json_rows(4 * 1024 * 1024 + 4_096);
    let id = store
        .insert_item("big", &unicode_item(&text), "", 7)
        .expect("kept");
    (dir, store, id)
}

#[cfg(windows)]
fn all_ready(shown: &[Shown]) -> bool {
    shown
        .iter()
        .all(|one| matches!(one.glimpse, Glimpse::Ready(_)))
}

#[cfg(windows)]
#[test]
fn a_large_clip_nobody_can_prepare_is_made_whole_as_its_menu_opens() {
    let (_dir, store, id) = large_json();
    let (_, unheard) = shown_if(&store, id, None, Menu::Opening, |_| false).expect("a menu");
    assert_eq!(unheard.len(), 5);
    assert!(all_ready(&unheard), "{unheard:?}");
    let rows = forms_of(&store, id);
    assert_eq!(rows.len(), 5, "no worker runs here, so nothing is promised");
    assert!(
        rows.iter().all(|row| !row.preview.contains('≈')),
        "{rows:?}"
    );
}

#[cfg(windows)]
#[test]
fn a_menu_that_was_answered_never_promises_again() {
    let (_dir, store, id) = large_json();
    let (_, promised) = shown_if(&store, id, None, Menu::Opening, |_| true).expect("a menu");
    assert!(!all_ready(&promised), "{promised:?}");
    let (_, answered) = shown_if(&store, id, None, Menu::Answered, |_| {
        panic!("an answered menu asks nobody")
    })
    .expect("a menu");
    assert!(all_ready(&answered), "{answered:?}");
    assert_eq!(answered.len(), promised.len());
}

#[test]
fn a_form_made_from_what_the_clip_no_longer_holds_is_refused_and_not_pasted() {
    let (store, id) = stored(&Item::plain("{\"a\": 1}"));
    let stamp = store.content_stamp(id).expect("read").expect("there");
    let made = || Some(Rendered::Text("made before".into()));
    let form = cp_core::paste_as::Form::JsonPretty;
    let edited = forming::Formed::of(
        forming::What::of(id, form, (stamp.0 + 1, stamp.1), None),
        made(),
    );
    assert_eq!(
        paste_formed(&store, By::default(), "json-pretty", edited),
        Err(Refused::Unmade)
    );
    let read_since = forming::Formed::of(
        forming::What::of(id, form, (stamp.0, stamp.1 + 9), None),
        made(),
    );
    assert_eq!(
        paste_formed(&store, By::default(), "json-pretty", read_since),
        Err(Refused::Unmade)
    );
    let current = || forming::Formed::of(forming::What::of(id, form, stamp, None), None);
    assert_eq!(
        paste_formed(&store, By::default(), "json-pretty", current()),
        Err(Refused::Unmade),
        "it still holds, and the form gave nothing"
    );
    store.mark_deleted(id, 9).expect("removed");
    let gone = forming::Formed::of(forming::What::of(id, form, stamp, None), made());
    assert_eq!(
        paste_formed(&store, By::default(), "json-pretty", gone),
        Err(Refused::Unmade)
    );
    assert_eq!(store.item(id).expect("read").map(|_| ()), None);
}

#[test]
fn a_use_is_asked_of_the_writer_without_waiting_for_a_held_history() {
    let dir = tempfile::tempdir().expect("a folder");
    let db = dir.path().join("history.db");
    let store = Store::open(&db).expect("a store");
    let id = store.insert_text("u1", "words", 1).expect("kept");
    let writer = crate::writer::Writer::start(db.clone(), || {});
    let other = rusqlite::Connection::open(&db).expect("another connection");
    other
        .execute_batch("BEGIN IMMEDIATE;")
        .expect("the write lock is taken");
    let by = By {
        engine: None,
        writer: Some(&writer),
    };
    let began = std::time::Instant::now();

    by.used(&store, id);
    by.used(&store, id + 1);

    assert!(began.elapsed() < std::time::Duration::from_millis(150));
    assert!(!writer.idle());
    other.execute_batch("ROLLBACK;").expect("let go");
    while !writer.idle() {
        assert!(began.elapsed() < std::time::Duration::from_secs(20));
        std::thread::sleep(std::time::Duration::from_millis(5));
        let _ = writer.next_settled();
    }
    let used: i64 = other
        .query_row("SELECT paste_count FROM items WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .expect("a count");
    assert_eq!(used, 1);
    writer.close();
    drop(other);
    drop(store);
}

#[test]
fn a_use_with_nobody_to_write_it_is_let_go() {
    let (store, id) = stored(&Item::plain("words"));

    By::default().used(&store, id);

    assert_eq!(store.seen_of(id).expect("read").map(|one| one.id), Some(id));
}

#[test]
fn a_form_of_a_private_clip_lands_as_private_as_the_clip() {
    let store = Store::in_memory().expect("a store");
    let private = store
        .insert_private("p", &Item::plain("a secret"), "a secret", 1, None)
        .expect("kept");
    let open = store
        .insert_item("o", &Item::plain("some words"), "some words", 2)
        .expect("kept");
    let made = |id| {
        let rendered = text("made").expect("a form");
        made_to_land(&store, id, rendered).1
    };

    assert!(made(private).private);
    assert!(!made(open).private);
}

#[test]
fn a_clip_that_went_while_it_was_pasted_lands_as_private() {
    let (store, id) = stored(&Item::plain("some words"));
    let item = store.item(id).expect("read").expect("there");
    store.mark_deleted(id, 2).expect("deleted");
    for gone in [id, id + 1] {
        assert!(landing_for(&store, &item, gone, Towards::Elsewhere).private);
    }
}

#[test]
fn some_files_of_a_private_clip_land_as_private_as_all_of_them() {
    let dir = tempfile::tempdir().expect("a folder");
    let paths = some_paths(&dir);
    let store = Store::in_memory().expect("a store");
    let id = store
        .insert_private("p", &files_item(&paths), "", 1, None)
        .expect("kept");
    let item = store.item(id).expect("read").expect("there");
    let picked = narrowed_to(item, Some(&paths[..1]));
    assert!(landing_for(&store, &picked, id, Towards::Elsewhere).private);
}
