use super::*;
use cp_core::item::Item;
use cp_win::restore::{UNRECORDED, UNWATCHED, WORN};
use cp_win_sys::clipboard::Clipboard;
use cp_win_sys::formats::{CF_UNICODETEXT, id_of};

const WORDS: &str = "some words";

static ON_THE_CLIPBOARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn on_the_clipboard(name: &str) -> Option<Vec<u8>> {
    let clipboard = Clipboard::open().expect("the clipboard opens");
    clipboard.bytes(id_of(name).expect("a format the system registers"))
}

fn pasted(store: &Store, id: i64, key: &str) {
    let landed = paste_as(store, By::default(), id, key, Towards::Elsewhere);
    assert!(landed.is_ok(), "{key} reached the clipboard");
    let clipboard = Clipboard::open().expect("the clipboard opens");
    let text = clipboard.bytes(CF_UNICODETEXT);
    assert!(text.is_some_and(|bytes| !bytes.is_empty()), "{key} is text");
}

#[test]
fn a_private_clip_stays_out_of_the_history_in_whatever_form_it_is_pasted() {
    let _turn = ON_THE_CLIPBOARD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let store = Store::in_memory().expect("a store");
    let id = store
        .insert_private("p", &Item::plain(WORDS), WORDS, 1, None)
        .expect("kept");
    for key in [AS_IS, PLAIN] {
        pasted(&store, id, key);
        for name in UNRECORDED {
            assert_eq!(
                on_the_clipboard(name).as_deref(),
                Some(&0u32.to_le_bytes()[..]),
                "{key}: {name}"
            );
        }
    }
}

#[test]
fn a_regular_clip_is_pasted_with_none_of_the_marks() {
    let _turn = ON_THE_CLIPBOARD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let store = Store::in_memory().expect("a store");
    let id = store
        .insert_item("o", &Item::plain(WORDS), WORDS, 1)
        .expect("kept");
    for key in [AS_IS, PLAIN] {
        pasted(&store, id, key);
        for name in UNRECORDED.iter().chain([&UNWATCHED, &WORN]) {
            assert_eq!(on_the_clipboard(name), None, "{key}: {name}");
        }
    }
}
