use super::*;
use crate::Card;
use cp_core::item::{Format, Item, Payload};
use slint::{ComponentHandle, VecModel};
use std::cell::Cell;
use std::rc::Rc;

thread_local! {
    static PLATFORM: Cell<bool> = const { Cell::new(false) };
}

fn panel_of(ids: &[i32]) -> crate::Panel {
    if !PLATFORM.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let panel = crate::Panel::new().expect("the panel builds");
    panel
        .window()
        .set_size(slint::LogicalSize::new(480.0, 620.0));
    let cards = ids
        .iter()
        .map(|&id| Card {
            id,
            ..Default::default()
        })
        .collect::<Vec<_>>();
    panel.set_cards(Rc::new(VecModel::from(cards)).into());
    panel.show().expect("the panel shows");
    panel
}

#[cfg(target_os = "macos")]
const PNG_FORMAT: &str = "public.png";
#[cfg(not(target_os = "macos"))]
const PNG_FORMAT: &str = "PNG";

fn png() -> Vec<u8> {
    let buffer = image::RgbaImage::from_fn(6, 4, |x, y| image::Rgba([x as u8, y as u8, 9, 255]));
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(buffer)
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("png");
    out.into_inner()
}

#[test]
fn widening_a_text_fills_the_big_card_with_the_whole_text() {
    let store = cp_store::Store::in_memory().expect("a store");
    let said = "one\ntwo\nthree";
    let id = store
        .insert_item("u1", &cp_core::item::Item::plain(said), said, 1)
        .expect("insert") as i32;
    let panel = panel_of(&[id]);
    panel.set_total(5);
    widen(&panel, &store, 1, 0);
    let big = panel.get_big();
    assert_eq!(big.id, id);
    assert_eq!(big.text.as_str(), said);
    assert!(!big.pictured);
}

#[test]
fn widening_says_the_place_in_the_list() {
    let store = cp_store::Store::in_memory().expect("a store");
    let first = store
        .insert_item("u1", &cp_core::item::Item::plain("a"), "a", 1)
        .expect("insert") as i32;
    let second = store
        .insert_item("u2", &cp_core::item::Item::plain("b"), "b", 2)
        .expect("insert") as i32;
    let panel = panel_of(&[first, second]);
    panel.set_total(5);
    widen(&panel, &store, 2, 1);
    let said = panel.get_at_said();
    assert!(said.contains('2'), "{said}");
    assert!(said.contains('5'), "{said}");
}

#[test]
fn widening_an_image_gives_a_picture_and_its_measures() {
    let store = cp_store::Store::in_memory().expect("a store");
    let item = Item {
        kind: Some(cp_core::kind::Kind::Image),
        formats: vec![Format {
            id: PNG_FORMAT.into(),
            payload: Payload::stored(png()),
        }],
    };
    let id = store.insert_item("u3", &item, "", 1).expect("insert") as i32;
    let panel = panel_of(&[id]);
    widen(&panel, &store, 1, 0);
    let big = panel.get_big();
    assert!(big.pictured);
    assert_eq!(big.measures.as_str(), "6×4");
}

#[test]
fn widening_a_card_the_store_does_not_have_leaves_it_empty() {
    let store = cp_store::Store::in_memory().expect("a store");
    let panel = panel_of(&[99]);
    widen(&panel, &store, 1, 0);
    let big = panel.get_big();
    assert_eq!(big.id, 99);
    assert!(big.text.is_empty());
    assert!(!big.pictured);
}

#[test]
fn widening_an_index_out_of_range_does_nothing() {
    let store = cp_store::Store::in_memory().expect("a store");
    let id = store
        .insert_item("u1", &cp_core::item::Item::plain("a"), "a", 1)
        .expect("insert") as i32;
    let panel = panel_of(&[id]);
    widen(&panel, &store, 1, 3);
    widen(&panel, &store, 1, -1);
    assert_eq!(panel.get_big().id, 0);
    assert!(panel.get_at_said().is_empty());
}
