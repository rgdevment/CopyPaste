use super::*;
use crate::Card;
use slint::VecModel;
use std::rc::Rc;

thread_local! {
    static PLATFORM: Cell<bool> = const { Cell::new(false) };
}

fn fonts() -> cp_config::look::Choices {
    cp_config::look::choices(
        &cp_config::look::fonts_here(),
        &cp_config::look::Installed::default(),
        std::path::Path::new("/fonts"),
        &|_: &std::path::Path| false,
    )
}

fn kept() -> crate::kept::Kept {
    crate::kept::resolve(None, &fonts())
}

fn long_text() -> String {
    (0..12)
        .map(|at| format!("line number {at}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn panel_with(ids: &[i32]) -> Panel {
    if !PLATFORM.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let panel = Panel::new().expect("the panel builds");
    panel
        .window()
        .set_size(slint::LogicalSize::new(480.0, 620.0));
    let cards = ids
        .iter()
        .map(|&id| Card {
            id,
            kind: "text".into(),
            ..Default::default()
        })
        .collect::<Vec<_>>();
    panel.set_cards(Rc::new(VecModel::from(cards)).into());
    panel.set_current(0);
    panel.show().expect("the panel shows");
    panel
}

fn store_with(text: &str) -> (cp_store::Store, i64) {
    let store = cp_store::Store::in_memory().expect("a store");
    let id = store
        .insert_item("u1", &cp_core::item::Item::plain(text), text, 1)
        .expect("insert");
    (store, id)
}

#[test]
fn a_shut_current_card_is_still_worth_a_bubble() {
    let panel = panel_with(&[7, 8]);
    assert!(still_worth(&panel, 7));
}

#[test]
fn another_id_is_not_worth_it() {
    let panel = panel_with(&[7, 8]);
    assert!(!still_worth(&panel, 8));
}

#[test]
fn no_current_card_is_not_worth_it() {
    let panel = panel_with(&[7]);
    panel.set_current(-1);
    assert!(!still_worth(&panel, 7));
    panel.set_current(5);
    assert!(!still_worth(&panel, 7));
}

#[test]
fn an_opened_expanded_or_busy_panel_is_not_worth_it() {
    let panel = panel_with(&[7]);
    panel.set_opened(true);
    assert!(!still_worth(&panel, 7));
    panel.set_opened(false);
    panel.set_expanded(true);
    assert!(!still_worth(&panel, 7));
    panel.set_expanded(false);
    panel.set_sheet_open(true);
    assert!(!still_worth(&panel, 7));
    panel.set_sheet_open(false);
    panel.set_naming(7);
    assert!(!still_worth(&panel, 7));
    panel.set_naming(-1);
    assert!(still_worth(&panel, 7));
}

#[test]
fn a_hidden_or_lingering_panel_is_not_worth_it() {
    let panel = panel_with(&[7]);
    panel.set_lingering(true);
    assert!(!still_worth(&panel, 7));
    panel.set_lingering(false);
    panel.hide().expect("the panel hides");
    assert!(!still_worth(&panel, 7));
}

#[test]
fn a_gridded_image_layout_is_not_worth_it_but_rows_are() {
    let panel = panel_with(&[7]);
    panel.set_layout("image".into());
    panel.set_way("grid".into());
    assert!(!still_worth(&panel, 7));
    panel.set_way("rows".into());
    assert!(still_worth(&panel, 7));
}

#[test]
fn the_bubble_is_not_quiet_outside_its_creation() {
    assert!(!quiet_now());
    let panel = panel_with(&[7]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, "some words", kept().look.bubble, kept());
    assert!(!quiet_now());
}

#[test]
fn showing_the_bubble_remembers_the_card_and_hiding_forgets_it() {
    let panel = panel_with(&[7]);
    let balloon = Balloon::default();
    assert_eq!(balloon.showing(), None);
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    assert_eq!(balloon.showing(), Some(7));
    balloon.hide();
    assert_eq!(balloon.showing(), None);
    balloon.hide();
    assert_eq!(balloon.showing(), None);
}

#[test]
fn the_bubble_can_be_shown_again_after_hiding() {
    let panel = panel_with(&[7, 8]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    balloon.hide();
    balloon.show(&panel, 8, &long_text(), kept().look.bubble, kept());
    assert_eq!(balloon.showing(), Some(8));
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    assert_eq!(balloon.showing(), Some(7));
}

#[test]
fn hiding_a_bubble_that_never_showed_does_nothing() {
    let balloon = Balloon::default();
    balloon.hide();
    assert_eq!(balloon.showing(), None);
}

#[test]
fn a_long_text_raises_the_bubble() {
    let panel = panel_with(&[7]);
    let (store, id) = store_with(&long_text());
    panel.set_cards(
        Rc::new(VecModel::from(vec![Card {
            id: id as i32,
            kind: "text".into(),
            ..Default::default()
        }]))
        .into(),
    );
    panel.set_current(0);
    let balloon = Balloon::default();
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), Some(id as i32));
}

#[test]
fn a_short_text_raises_no_bubble() {
    let panel = panel_with(&[7]);
    let (store, id) = store_with("short");
    panel.set_cards(
        Rc::new(VecModel::from(vec![Card {
            id: id as i32,
            kind: "text".into(),
            ..Default::default()
        }]))
        .into(),
    );
    let balloon = Balloon::default();
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), None);
}

#[test]
fn a_switched_off_bubble_never_rises() {
    let panel = panel_with(&[7]);
    let (store, id) = store_with(&long_text());
    panel.set_cards(
        Rc::new(VecModel::from(vec![Card {
            id: id as i32,
            kind: "text".into(),
            ..Default::default()
        }]))
        .into(),
    );
    let mut off = kept();
    off.look.bubble.on = false;
    let balloon = Balloon::default();
    bubble_up(&panel, &balloon, off, &store, 1);
    assert_eq!(balloon.showing(), None);
}

#[test]
fn an_image_raises_no_bubble() {
    use cp_core::item::{Format, Item, Payload};
    let panel = panel_with(&[7]);
    let store = cp_store::Store::in_memory().expect("a store");
    let item = Item {
        kind: Some(cp_core::kind::Kind::Image),
        formats: vec![Format {
            id: "PNG".into(),
            payload: Payload::stored(vec![1; 64]),
        }],
    };
    let id = store.insert_item("u2", &item, "", 1).expect("insert");
    panel.set_cards(
        Rc::new(VecModel::from(vec![Card {
            id: id as i32,
            kind: "image".into(),
            ..Default::default()
        }]))
        .into(),
    );
    let balloon = Balloon::default();
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), None);
}

#[test]
fn a_card_missing_from_the_store_raises_no_bubble() {
    let panel = panel_with(&[7]);
    let store = cp_store::Store::in_memory().expect("a store");
    let balloon = Balloon::default();
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), None);
}

#[test]
fn without_a_current_card_no_bubble_rises() {
    let panel = panel_with(&[7]);
    panel.set_current(-1);
    let (store, _) = store_with(&long_text());
    let balloon = Balloon::default();
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), None);
}

fn after(ms: u64) {
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(ms));
}

#[test]
fn settling_on_another_card_hides_the_bubble_and_asks_again_after_a_rest() {
    let panel = panel_with(&[7, 8]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    panel.set_current(1);
    let asked = Rc::new(Cell::new(0));
    let counted = asked.clone();
    balloon.settled(&panel, move |_| counted.set(counted.get() + 1));
    assert_eq!(balloon.showing(), None);
    assert_eq!(asked.get(), 0);
    after(1_000);
    assert_eq!(asked.get(), 1);
}

#[test]
fn settling_on_the_same_shut_card_keeps_the_bubble_up() {
    let panel = panel_with(&[7, 8]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    balloon.settled(&panel, |_| {});
    assert_eq!(balloon.showing(), Some(7));
}

#[test]
fn putting_the_bubble_away_hides_it_and_cancels_the_pending_ask() {
    let panel = panel_with(&[7, 8]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    panel.set_current(1);
    let asked = Rc::new(Cell::new(0));
    let counted = asked.clone();
    balloon.settled(&panel, move |_| counted.set(counted.get() + 1));
    balloon.put_away();
    after(1_000);
    assert_eq!(balloon.showing(), None);
    assert_eq!(asked.get(), 0);
}
