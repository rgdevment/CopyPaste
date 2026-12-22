use crate::{Card, Panel};
use i_slint_backend_testing::ElementHandle;
use slint::{ComponentHandle, VecModel};
use std::rc::Rc;
use std::time::Duration;

thread_local! {
    static PLATFORM: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

const CARD_END: f32 = 470.0;
const TITLE: &str = "Teléfono";
const AGE: &str = "59 min";
const TAG: &str = "#factura";
const TAGS: &str = "#facturas #clientes-del-norte #pendientes";
const MARK: &str = "PRIVADO · hasta cerrar";
const NAME: &str = "Factura de la renovación anual del servidor";
const ASIDE: &str = "Google Chrome";

#[derive(Clone, Copy, PartialEq)]
enum State {
    Resting,
    Lit,
    Opened,
}

fn card(badge: &str, tags: &str, name: &str) -> Card {
    Card {
        id: 1,
        kind: "text".into(),
        face: "words".into(),
        title: TITLE.into(),
        age: AGE.into(),
        aside_said: ASIDE.into(),
        badge: badge.into(),
        tags: tags.into(),
        name: name.into(),
        can_open: true,
        shut_lines: 1,
        shut_px: 58.0,
        open_px: 190.0,
        ..Default::default()
    }
}

fn panel_with(card: Card, state: State) -> Panel {
    if !PLATFORM.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let panel = Panel::new().expect("the panel builds");
    panel
        .window()
        .set_size(slint::LogicalSize::new(480.0, 620.0));
    panel.set_cards(Rc::new(VecModel::from(vec![card])).into());
    panel.set_current(if state == State::Resting { -1 } else { 0 });
    panel.show().expect("the panel shows");
    panel.set_opened(state == State::Opened);
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(600));
    panel
}

fn span_of(panel: &Panel, said: &str) -> (f32, f32) {
    let found = ElementHandle::find_by_accessible_label(panel, said)
        .next()
        .unwrap_or_else(|| panic!("«{said}» is on the card"));
    let left = found.absolute_position().x;
    (left, left + found.size().width)
}

fn width_of(panel: &Panel, said: &str) -> f32 {
    let (left, right) = span_of(panel, said);
    right - left
}

#[test]
fn the_kind_of_a_private_tagged_card_reads_whole_when_it_is_lit_or_open() {
    let whole = width_of(&panel_with(card("", "", ""), State::Resting), TITLE);
    for tags in [TAG, TAGS] {
        let free = width_of(&panel_with(card(MARK, tags, ""), State::Resting), tags);
        for state in [State::Lit, State::Opened] {
            let panel = panel_with(card(MARK, tags, ""), state);
            assert_eq!(width_of(&panel, TITLE), whole, "{tags}");
            assert!(width_of(&panel, tags) < free, "the tags give way first");
            if state == State::Lit {
                assert!(span_of(&panel, AGE).1 <= CARD_END, "{tags}");
            }
        }
    }
}

#[test]
fn the_name_of_a_private_tagged_card_keeps_more_room_than_its_kind_and_tags() {
    for name in ["Factura", NAME] {
        for state in [State::Lit, State::Opened] {
            let panel = panel_with(card(MARK, TAGS, name), state);
            let kept = width_of(&panel, name);
            assert!(kept > width_of(&panel, TITLE), "{name}: {kept}");
            assert!(kept > width_of(&panel, TAGS), "{name}: {kept}");
            if state == State::Lit {
                assert!(span_of(&panel, AGE).1 <= CARD_END, "{name}");
            }
        }
    }
}

#[test]
fn a_lit_card_with_room_shows_its_kind_and_its_tag_whole() {
    let resting = panel_with(card("", TAG, ""), State::Resting);
    let lit = panel_with(card("", TAG, ""), State::Lit);
    assert_eq!(width_of(&lit, TITLE), width_of(&resting, TITLE));
    assert_eq!(width_of(&lit, TAG), width_of(&resting, TAG));
}

#[test]
fn the_kind_gives_way_while_the_card_is_renamed() {
    let panel = panel_with(card("", TAG, ""), State::Lit);
    let whole = width_of(&panel, TITLE);
    panel.set_naming(1);
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(600));
    assert!(width_of(&panel, TITLE) < whole);
}

#[test]
fn the_name_gives_way_when_an_alert_joins_the_private_mark() {
    let name = "Factura";
    let calm = panel_with(card(MARK, TAG, name), State::Opened);
    let mut expired = card(MARK, TAG, name);
    expired.alert = "CADUCADO".into();
    let alerted = panel_with(expired, State::Opened);
    assert!(width_of(&alerted, name) < width_of(&calm, name));
}
