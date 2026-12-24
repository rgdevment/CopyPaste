use super::windowing::whereabouts;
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
    let mut kept = crate::kept::resolve(None, &fonts());
    kept.look.bubble.on = true;
    kept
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
            shut_px: 40.0,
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
            shut_px: 40.0,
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
            shut_px: 40.0,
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
            shut_px: 40.0,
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
            shut_px: 40.0,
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

fn hover(panel: &Panel, at: i32) {
    panel.set_hovered(at);
    after(1);
}

#[test]
fn the_marked_card_is_the_current_one_until_the_mouse_rests_on_another() {
    let panel = panel_with(&[7, 8]);
    assert_eq!(panel.get_hovered(), -1);
    assert_eq!(panel.get_marked(), 0);
    hover(&panel, 1);
    assert_eq!(panel.get_marked(), 1);
    assert_eq!(panel.get_current(), 0);
}

#[test]
fn clearing_the_hover_returns_the_mark_to_the_current_card() {
    let panel = panel_with(&[7, 8]);
    hover(&panel, 1);
    hover(&panel, -1);
    assert_eq!(panel.get_marked(), 0);
    panel.set_current(1);
    assert_eq!(panel.get_marked(), 1);
}

#[test]
fn a_hovered_card_is_worth_a_bubble_and_the_current_one_is_not() {
    let panel = panel_with(&[7, 8]);
    hover(&panel, 1);
    assert!(still_worth(&panel, 8));
    assert!(!still_worth(&panel, 7));
    hover(&panel, -1);
    assert!(still_worth(&panel, 7));
    assert!(!still_worth(&panel, 8));
}

#[test]
fn a_hovered_long_text_raises_the_bubble_while_another_card_is_current() {
    let panel = panel_with(&[7]);
    let store = cp_store::Store::in_memory().expect("a store");
    let short = store
        .insert_item("u1", &cp_core::item::Item::plain("short"), "short", 1)
        .expect("insert");
    let text = long_text();
    let long = store
        .insert_item("u2", &cp_core::item::Item::plain(&text), &text, 2)
        .expect("insert");
    let card = |id: i64| Card {
        id: id as i32,
        kind: "text".into(),
        shut_px: 40.0,
        ..Default::default()
    };
    panel.set_cards(Rc::new(VecModel::from(vec![card(short), card(long)])).into());
    panel.set_current(0);
    let balloon = Balloon::default();
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), None);
    balloon.pointed(&panel, 1);
    hover(&panel, 1);
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), Some(long as i32));
}

#[test]
fn hovering_another_card_hides_the_bubble_of_the_current_one_and_asks_again_after_a_rest() {
    let panel = panel_with(&[7, 8]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    hover(&panel, 1);
    let asked = Rc::new(Cell::new(0));
    let counted = asked.clone();
    balloon.settled(&panel, move |_| counted.set(counted.get() + 1));
    assert_eq!(balloon.showing(), None);
    assert_eq!(asked.get(), 0);
    after(1_000);
    assert_eq!(asked.get(), 1);
}

#[test]
fn hovering_the_card_that_already_has_the_bubble_keeps_it_up() {
    let panel = panel_with(&[7, 8]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    balloon.pointed(&panel, 0);
    hover(&panel, 0);
    balloon.settled(&panel, |_| {});
    assert_eq!(balloon.showing(), Some(7));
}

#[test]
fn an_opened_current_card_does_not_stop_the_bubble_of_another_hovered_card() {
    let panel = panel_with(&[7, 8]);
    panel.set_opened(true);
    after(1);
    assert!(!still_worth(&panel, 7));
    hover(&panel, 1);
    assert!(still_worth(&panel, 8));
    assert!(!still_worth(&panel, 7));
}

#[test]
fn an_opened_card_that_is_marked_is_not_worth_a_bubble() {
    let panel = panel_with(&[7, 8]);
    panel.set_opened(true);
    hover(&panel, 0);
    assert!(!still_worth(&panel, 7));
    hover(&panel, -1);
    assert!(!still_worth(&panel, 7));
}

#[test]
fn a_row_is_in_sight_only_while_its_middle_is_inside_the_list() {
    assert!(in_sight(0.0, 40.0, 497.0));
    assert!(in_sight(-20.0, 40.0, 497.0));
    assert!(in_sight(476.0, 40.0, 497.0));
    assert!(!in_sight(-21.0, 40.0, 497.0));
    assert!(!in_sight(-1_103.0, 40.0, 497.0));
    assert!(!in_sight(478.0, 40.0, 497.0));
    assert!(!in_sight(10.0, 0.0, 497.0));
}

#[test]
fn pointing_at_another_row_hides_the_bubble_at_once_and_cancels_the_pending_ask() {
    let panel = panel_with(&[7, 8]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    assert_eq!(panel.get_marked(), 0);
    balloon.pointed(&panel, 1);
    assert_eq!(balloon.showing(), None);

    hover(&panel, 1);
    let asked = Rc::new(Cell::new(0));
    let counted = asked.clone();
    balloon.settled(&panel, move |_| counted.set(counted.get() + 1));
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    balloon.pointed(&panel, 0);
    assert_eq!(balloon.showing(), None);
    after(1_000);
    assert_eq!(asked.get(), 0);
}

#[test]
fn pointing_at_the_marked_row_keeps_the_bubble_up() {
    let panel = panel_with(&[7, 8]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    balloon.pointed(&panel, 0);
    assert_eq!(balloon.showing(), Some(7));
}

#[test]
fn leaving_the_marked_row_puts_the_bubble_away_until_the_pointer_is_back() {
    let panel = panel_with(&[7]);
    let (store, id) = store_with(&long_text());
    panel.set_cards(
        Rc::new(VecModel::from(vec![Card {
            id: id as i32,
            kind: "text".into(),
            shut_px: 40.0,
            ..Default::default()
        }]))
        .into(),
    );
    let balloon = Balloon::default();
    balloon.pointed(&panel, 0);
    hover(&panel, 0);
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), Some(id as i32));

    balloon.let_go(0);
    assert_eq!(balloon.showing(), None);
    balloon.settled(&panel, |_| {});
    assert_eq!(balloon.showing(), None);
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), None, "the pointer is still away");

    balloon.pointed(&panel, 0);
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), Some(id as i32));
}

#[test]
fn settling_does_not_keep_a_bubble_whose_row_the_pointer_left() {
    let panel = panel_with(&[7]);
    let balloon = Balloon::default();
    balloon.pointed(&panel, 0);
    hover(&panel, 0);
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    balloon.let_go(0);
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    balloon.settled(&panel, |_| {});
    assert_eq!(balloon.showing(), None);
}

#[test]
fn pointing_back_at_the_row_that_was_left_asks_the_panel_to_settle_again() {
    let panel = panel_with(&[7]);
    let balloon = Balloon::default();
    hover(&panel, 0);
    let settled = Rc::new(Cell::new(0));
    let counted = settled.clone();
    panel.on_settled(move || counted.set(counted.get() + 1));
    balloon.pointed(&panel, 0);
    assert_eq!(settled.get(), 1);
    balloon.let_go(0);
    balloon.pointed(&panel, 0);
    assert_eq!(settled.get(), 2);
    balloon.pointed(&panel, 0);
    assert_eq!(settled.get(), 2, "moving within the row does not count");
}

#[test]
fn moving_to_the_keyboard_lets_the_bubble_rise_for_the_current_card() {
    let panel = panel_with(&[7]);
    let (store, id) = store_with(&long_text());
    panel.set_cards(
        Rc::new(VecModel::from(vec![Card {
            id: id as i32,
            kind: "text".into(),
            shut_px: 40.0,
            ..Default::default()
        }]))
        .into(),
    );
    let balloon = Balloon::default();
    balloon.pointed(&panel, 0);
    hover(&panel, 0);
    balloon.let_go(0);
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), None);
    hover(&panel, -1);
    assert_eq!(panel.get_marked(), 0);
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), Some(id as i32));
}

#[test]
fn a_fading_out_panel_is_not_worth_a_bubble() {
    let panel = panel_with(&[7]);
    panel.set_shown(1.0);
    assert!(still_worth(&panel, 7));
    panel.set_shown(0.0);
    assert!(!still_worth(&panel, 7));
}

fn one_long_card() -> (Panel, cp_store::Store, i32) {
    let panel = panel_with(&[7]);
    let (store, id) = store_with(&long_text());
    panel.set_cards(
        Rc::new(VecModel::from(vec![Card {
            id: id as i32,
            kind: "text".into(),
            shut_px: 40.0,
            ..Default::default()
        }]))
        .into(),
    );
    (panel, store, id as i32)
}

#[test]
fn losing_focus_puts_the_bubble_away_and_keeps_it_down_until_focus_returns() {
    let (panel, store, id) = one_long_card();
    let balloon = Balloon::default();
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), Some(id));

    balloon.unfocused();
    assert_eq!(balloon.showing(), None);
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(
        balloon.showing(),
        None,
        "a refresh while away raises nothing"
    );

    balloon.focused();
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), Some(id));
}

#[test]
fn settling_while_away_does_not_keep_the_bubble() {
    let (panel, store, id) = one_long_card();
    let balloon = Balloon::default();
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), Some(id));
    balloon.unfocused();
    balloon.settled(&panel, |_| {});
    assert_eq!(balloon.showing(), None);
}

#[test]
fn pointing_at_a_card_of_an_unfocused_panel_lets_the_bubble_rise_again() {
    let (panel, store, id) = one_long_card();
    let balloon = Balloon::default();
    balloon.unfocused();
    balloon.pointed(&panel, 0);
    bubble_up(&panel, &balloon, kept(), &store, 1);
    assert_eq!(balloon.showing(), Some(id));
}

fn wired(panel: &Panel, balloon: &Rc<Balloon>, store: Rc<cp_store::Store>) -> Rc<Cell<u32>> {
    let raised = Rc::new(Cell::new(0));
    let (weak, held, counted) = (panel.as_weak(), balloon.clone(), raised.clone());
    panel.on_settled(move || {
        let Some(ui) = weak.upgrade() else {
            return;
        };
        let (again, store, counted) = (held.clone(), store.clone(), counted.clone());
        held.settled(&ui, move |ui| {
            bubble_up(ui, &again, kept(), &store, 1);
            if again.showing().is_some() {
                counted.set(counted.get() + 1);
            }
        });
    });
    raised
}

fn two_long_cards() -> (Panel, Rc<cp_store::Store>) {
    let panel = panel_with(&[7, 8]);
    let store = cp_store::Store::in_memory().expect("a store");
    let text = long_text();
    let ids = ["u1", "u2"].map(|uid| {
        store
            .insert_item(uid, &cp_core::item::Item::plain(&text), &text, 1)
            .expect("insert") as i32
    });
    let cards = ids
        .iter()
        .map(|&id| Card {
            id,
            kind: "text".into(),
            shut_px: 40.0,
            ..Default::default()
        })
        .collect::<Vec<_>>();
    panel.set_cards(Rc::new(VecModel::from(cards)).into());
    (panel, Rc::new(store))
}

#[test]
fn a_quick_trip_to_the_next_card_and_back_brings_the_bubble_back() {
    let (panel, store) = two_long_cards();
    let balloon = Rc::new(Balloon::default());
    let raised = wired(&panel, &balloon, store);
    balloon.pointed(&panel, 0);
    hover(&panel, 0);
    after(1_000);
    assert!(balloon.showing().is_some());

    balloon.pointed(&panel, 1);
    balloon.let_go(0);
    balloon.pointed(&panel, 0);
    balloon.let_go(1);
    after(1_000);
    assert!(
        balloon.showing().is_some(),
        "the late let-go of the next card changes nothing"
    );
    assert!(raised.get() >= 2);
}

#[test]
fn a_quick_trip_through_the_gap_between_cards_and_back_brings_the_bubble_back() {
    let (panel, store) = two_long_cards();
    let balloon = Rc::new(Balloon::default());
    let _raised = wired(&panel, &balloon, store);
    balloon.pointed(&panel, 0);
    hover(&panel, 0);
    after(1_000);
    assert!(balloon.showing().is_some());

    balloon.let_go(0);
    assert_eq!(balloon.showing(), None);
    balloon.pointed(&panel, 1);
    balloon.let_go(1);
    balloon.pointed(&panel, 0);
    after(1_000);
    assert!(balloon.showing().is_some());
}

#[test]
fn a_bubble_put_away_while_on_screen_is_hidden_once_the_loop_turns() {
    assert_eq!(due(false, true, false), Move::Hide);
    assert_eq!(due(false, true, true), Move::Hide);
}

#[test]
fn a_bubble_that_is_not_on_screen_has_nothing_to_hide_or_aim() {
    assert_eq!(due(false, false, false), Move::Nothing);
    assert_eq!(due(false, false, true), Move::Nothing);
    assert_eq!(due(true, false, true), Move::Nothing);
}

#[test]
fn a_kept_bubble_is_aimed_only_when_settling_asked_for_it() {
    assert_eq!(due(true, true, true), Move::Aim);
    assert_eq!(due(true, true, false), Move::Nothing);
}

#[test]
fn settling_away_forgets_the_card_at_once_but_moves_the_window_only_when_the_loop_turns() {
    let panel = panel_with(&[7, 8]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    assert!(balloon.drawn.get());
    panel.set_current(1);
    balloon.settled(&panel, |_| {});
    assert_eq!(balloon.showing(), None);
    assert!(balloon.drawn.get(), "the window waits for the event loop");
    after(1);
    assert!(!balloon.drawn.get());
}

#[test]
fn putting_away_moves_no_window_until_the_loop_turns() {
    let panel = panel_with(&[7]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    balloon.put_away();
    assert!(balloon.drawn.get());
    after(1);
    assert!(!balloon.drawn.get());
}

#[test]
fn a_bubble_shown_again_before_the_loop_turns_stays_on_screen() {
    let panel = panel_with(&[7, 8]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    balloon.put_away();
    balloon.show(&panel, 8, &long_text(), kept().look.bubble, kept());
    after(1);
    assert!(balloon.drawn.get());
    assert_eq!(balloon.showing(), Some(8));
}

#[test]
fn settling_from_changed_callbacks_hides_the_window_on_the_turn_after() {
    let panel = panel_with(&[7, 8]);
    let balloon = Rc::new(Balloon::default());
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    let settles = balloon.clone();
    let weak = panel.as_weak();
    panel.on_settled(move || {
        if let Some(panel) = weak.upgrade() {
            settles.settled(&panel, |_| {});
        }
    });
    for step in 0..20 {
        panel.set_scroll_y(-(step as f32) * 7.0);
        after(1);
    }
    assert!(balloon.drawn.get());
    panel.set_current(1);
    after(1);
    assert_eq!(balloon.showing(), None);
    assert!(balloon.drawn.get(), "the changed callback only asked");
    after(1);
    assert!(!balloon.drawn.get());
}

#[test]
fn the_bubble_draws_its_tail_only_where_the_window_can_be_see_through() {
    let panel = panel_with(&[7]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    let bubble = balloon.window.get().expect("a bubble");
    assert_eq!(bubble.get_whole(), crate::here::BUBBLE_FILLS_WINDOW);
    let (points, corner) = if cfg!(target_os = "macos") {
        (false, 14.0)
    } else {
        (true, 12.0)
    };
    assert_eq!(bubble.get_points(), points);
    assert!((bubble.get_corner() - corner).abs() < f32::EPSILON);
}

#[test]
fn grounding_a_bubble_that_was_never_made_does_nothing() {
    let balloon = Balloon::default();
    balloon.ground();
    assert!(balloon.window.get().is_none());
}

#[test]
fn making_the_bubble_early_leaves_it_off_screen_and_forgotten() {
    let panel = panel_with(&[7]);
    let balloon = Balloon::default();
    balloon.make_early(&panel);
    assert_eq!(balloon.showing(), None);
    assert!(!balloon.drawn.get());
    assert_eq!(
        balloon.window.get().is_some(),
        crate::here::BUBBLE_MADE_EARLY
    );
}

#[test]
fn putting_away_now_hides_the_window_before_the_panel_steps_aside() {
    let panel = panel_with(&[7]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    balloon.put_away_now();
    assert_eq!(balloon.showing(), None);
    assert!(!balloon.drawn.get());
    after(1);
    assert!(!balloon.drawn.get());
}

type Rearm = std::cell::RefCell<Option<Box<dyn Fn()>>>;

#[test]
fn a_move_asked_for_while_the_last_one_runs_is_not_lost() {
    let _panel = panel_with(&[7]);
    let timer = Rc::new(slint::Timer::default());
    let fired = Rc::new(Cell::new(0));
    let again = Rc::downgrade(&timer);
    let counted = fired.clone();
    let rearm: Rc<Rearm> = Rc::new(std::cell::RefCell::new(None));
    let inner = rearm.clone();
    *rearm.borrow_mut() = Some(Box::new(move || {
        let (Some(timer), counted, inner) = (again.upgrade(), counted.clone(), inner.clone())
        else {
            return;
        };
        timer.start(slint::TimerMode::SingleShot, Duration::ZERO, move || {
            counted.set(counted.get() + 1);
            if counted.get() == 1
                && let Some(arm) = inner.borrow().as_ref()
            {
                arm();
            }
        });
    }));
    if let Some(arm) = rearm.borrow().as_ref() {
        arm();
    }
    after(1);
    after(1);
    after(1);
    rearm.borrow_mut().take();
    assert_eq!(fired.get(), 2);
}

#[test]
fn a_bubble_hidden_while_its_hide_runs_is_still_hidden_on_the_next_turn() {
    let panel = panel_with(&[7, 8]);
    let balloon = Rc::new(Balloon::default());
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    balloon.put_away();
    after(1);
    balloon.show(&panel, 8, &long_text(), kept().look.bubble, kept());
    balloon.put_away();
    after(1);
    assert!(!balloon.drawn.get());
    assert_eq!(balloon.showing(), None);
}

#[test]
fn a_made_bubble_is_ready_whatever_the_window_or_the_platform() {
    for window in [
        Whereabouts::There,
        Whereabouts::Coming,
        Whereabouts::Elsewhere,
    ] {
        for dressed_first in [false, true] {
            assert_eq!(birth(true, window, dressed_first), Birth::Ready);
        }
    }
}

#[test]
fn a_bubble_not_dressed_first_opens_unless_its_window_is_already_there() {
    assert_eq!(birth(false, Whereabouts::There, false), Birth::Ready);
    assert_eq!(birth(false, Whereabouts::Coming, false), Birth::Open);
    assert_eq!(birth(false, Whereabouts::Elsewhere, false), Birth::Open);
}

#[test]
fn a_bubble_dressed_first_is_dressed_waited_for_or_opened_by_its_window() {
    assert_eq!(birth(false, Whereabouts::There, true), Birth::Dress);
    assert_eq!(birth(false, Whereabouts::Coming, true), Birth::Wait);
    assert_eq!(birth(false, Whereabouts::Elsewhere, true), Birth::Open);
}

#[test]
fn the_testing_backend_has_no_winit_window_so_the_bubble_opens_at_once() {
    let panel = panel_with(&[7]);
    let balloon = Balloon::default();
    let bubble = balloon.inner.window().expect("a bubble");
    assert_eq!(whereabouts(bubble.window()), Whereabouts::Elsewhere);
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    assert_eq!(balloon.showing(), Some(7));
    assert!(balloon.drawn.get());
    assert!(!balloon.inner.waiting.get());
}

#[test]
fn a_row_whose_middle_reaches_the_bottom_of_the_list_is_out_of_sight() {
    assert!(in_sight(59.0, 40.0, 80.0));
    assert!(!in_sight(60.0, 40.0, 80.0));
}

#[test]
fn a_card_being_named_from_the_first_row_is_not_worth_it() {
    let panel = panel_with(&[0, 8]);
    panel.set_naming(0);
    assert!(!still_worth(&panel, 0));
}

#[test]
fn a_card_scrolled_out_of_sight_is_not_worth_it() {
    let ids: Vec<i32> = (1..=40).collect();
    let panel = panel_with(&ids);
    assert!(still_worth(&panel, 1));
    let middle = panel.get_mark_anchor() + panel.get_mark_span() / 2.0;
    assert!(middle > 0.0 && middle * 2.0 < panel.get_viewport_height());
    panel.set_scroll_y(-middle - 1.0);
    after(2_000);
    assert_eq!(panel.get_scroll_y(), -middle - 1.0);
    assert!(!still_worth(&panel, 1));
}

#[test]
fn only_the_row_the_mark_sits_on_is_in_view() {
    let panel = panel_with(&[7, 8]);
    assert!(in_view(&panel, 0));
    assert!(!in_view(&panel, 1));
}

#[test]
fn the_bubble_is_quiet_while_it_is_being_made() {
    QUIET.with(|quiet| quiet.set(true));
    assert!(quiet_now());
    QUIET.with(|quiet| quiet.set(false));
    assert!(!quiet_now());
}

#[test]
fn asking_the_bubble_to_tell_its_moves_is_remembered() {
    tell_its_moves();
    assert!(TELLS.load(Ordering::Relaxed));
}

const TAIL_ROOM: f32 = 24.0;

#[test]
fn the_tail_points_at_the_middle_of_the_marked_card() {
    let panel = panel_with(&[7]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    let bubble = balloon.window.get().expect("a bubble");
    assert!(bubble.get_tail_left());
    assert_eq!(bubble.get_tail_y(), TAIL_ROOM);
}

#[test]
fn the_tail_of_a_card_scrolled_above_the_panel_still_points_inside_the_bubble() {
    let ids: Vec<i32> = (1..=40).collect();
    let panel = panel_with(&ids);
    panel.set_scroll_y(-2_000.0);
    let balloon = Balloon::default();
    balloon.show(&panel, 1, &long_text(), kept().look.bubble, kept());
    let bubble = balloon.window.get().expect("a bubble");
    assert_eq!(bubble.get_tail_y(), TAIL_ROOM);
}

#[test]
fn the_tail_is_drawn_in_the_bubbles_own_units_on_a_scaled_screen() {
    let panel = panel_with(&[7]);
    on_a_screen(&panel, 2.0, 1.0);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, "a few words", kept().look.bubble, kept());
    let bubble = balloon.window.get().expect("a bubble");
    assert_eq!(bubble.get_tail_y(), TAIL_ROOM);
}

fn on_a_screen(panel: &Panel, scale: f32, zoom: f32) {
    panel.global::<crate::Theme>().set_zoom(zoom);
    panel
        .window()
        .dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged {
            scale_factor: scale * zoom,
        });
}

fn aimed_beside(room_at_the_right: f64, scale: f32, zoom: f32) -> (bool, f64, Area) {
    let panel = panel_with(&[7]);
    on_a_screen(&panel, scale, zoom);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    let bubble = balloon.window.get().expect("a bubble");
    let size = panel.window().size();
    let at = panel.window().position();
    let ours = stepped(
        (f64::from(at.x), f64::from(at.y)),
        (f64::from(size.width), f64::from(size.height)),
        1.0,
    );
    let room = Area {
        left: ours.left - 2_000.0,
        top: ours.top - 2_000.0,
        right: ours.right + room_at_the_right,
        bottom: ours.bottom + 2_000.0,
    };
    balloon.placed.set(None);
    balloon.aim_within(&panel, bubble, ours, Some(room));
    let x = balloon.placed.get().expect("placed").x;
    let wide = f64::from(bubble.get_wide()) * f64::from(scale);
    (bubble.get_tail_left(), f64::from(x) + wide, ours)
}

#[test]
fn a_bubble_without_room_at_the_right_goes_whole_to_the_left_of_the_panel() {
    let (tail_left, ends, panel) = aimed_beside(40.0, 1.0, 1.0);
    assert!(!tail_left);
    assert!(ends <= panel.left, "{ends} reaches over {panel:?}");
}

#[test]
fn a_first_bubble_on_a_scaled_screen_does_not_cover_the_panel() {
    for scale in [1.25, 1.5, 1.75, 2.0] {
        let (tail_left, ends, panel) = aimed_beside(40.0, scale, 1.0);
        assert!(!tail_left);
        assert!(
            ends <= panel.left,
            "at {scale}, {ends} reaches over {panel:?}"
        );
    }
}

#[test]
fn larger_text_in_the_panel_does_not_push_the_bubble_away() {
    let gap = |zoom: f32| {
        let (_, ends, panel) = aimed_beside(40.0, 1.5, zoom);
        panel.left - ends
    };
    let larger = cp_config::TextSize::Larger.zoom();
    assert!(larger > 1.0);
    assert!((gap(larger) - gap(1.0)).abs() <= 1.0);
}

#[test]
fn a_bubble_with_room_at_the_right_stays_there() {
    let (tail_left, ends, panel) = aimed_beside(2_000.0, 1.0, 1.0);
    assert!(tail_left);
    assert!(ends > panel.right, "{ends} is not beyond {panel:?}");
}

#[test]
fn a_bubble_held_at_the_edge_is_put_back_after_the_panel_carries_it_along() {
    let panel = panel_with(&[7]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    let bubble = balloon.window.get().expect("a bubble");
    let room = Area {
        left: 0.0,
        top: 0.0,
        right: 4_000.0,
        bottom: 700.0,
    };
    let aimed = |top: f64| {
        let at = stepped((100.0, top), (480.0, 620.0), 1.0);
        let set = balloon.aim_within(&panel, bubble, at, Some(room));
        (set, balloon.placed.get().map(|placed| placed.y))
    };
    let (_, held) = aimed(600.0);
    assert_eq!(aimed(600.0), (false, held), "nothing moved");
    assert_eq!(aimed(700.0), (true, held), "the panel took it along");
}

#[test]
fn a_bubble_put_away_closes_its_window_once_the_loop_turns() {
    let panel = panel_with(&[7]);
    let balloon = Balloon::default();
    balloon.show(&panel, 7, &long_text(), kept().look.bubble, kept());
    let bubble = balloon.window.get().expect("a bubble");
    assert!(bubble.window().is_visible());
    balloon.put_away();
    after(1);
    assert!(!bubble.window().is_visible());
}
