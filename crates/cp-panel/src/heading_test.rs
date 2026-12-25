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
const ALERT: &str = "CADUCADO";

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

fn icons_of(panel: &Panel) -> (f32, f32) {
    let icons = ElementHandle::find_by_element_type_name(panel, "HeadActions")
        .next()
        .expect("the icons are on the card");
    let left = icons.absolute_position().x;
    (left, left + icons.size().width)
}

#[test]
fn the_icons_of_a_marked_card_move_nothing_of_its_heading() {
    for (badge, tags, name) in [
        ("", TAG, ""),
        (MARK, TAG, ""),
        (MARK, TAGS, ""),
        ("", TAGS, "Factura"),
        (MARK, TAGS, NAME),
    ] {
        let resting = panel_with(card(badge, tags, name), State::Resting);
        for state in [State::Lit, State::Opened] {
            let panel = panel_with(card(badge, tags, name), state);
            for said in [TITLE, name, tags, AGE] {
                if !said.is_empty() {
                    assert_eq!(span_of(&panel, said), span_of(&resting, said), "{said}");
                }
            }
        }
    }
}

#[test]
fn the_icons_stop_before_the_age_and_leave_the_kind_in_sight() {
    for (badge, tags) in [("", TAG), (MARK, TAGS)] {
        for state in [State::Lit, State::Opened] {
            let panel = panel_with(card(badge, tags, ""), state);
            let (left, right) = icons_of(&panel);
            let age = span_of(&panel, AGE);
            assert!(right <= age.0 + 0.5, "{right} over {age:?}");
            assert!(age.1 <= CARD_END, "{age:?}");
            assert!(span_of(&panel, TITLE).1 <= left, "the kind is covered");
        }
    }
}

#[test]
fn a_long_origin_ends_where_the_icons_begin_and_reads_whole_without_them() {
    let origin = "Visual Studio Code Insiders, a window with a very long name";
    let said = format!("· {origin}");
    for by_kind in [false, true] {
        let panel_in = |state| {
            let mut long = card("", "", "");
            long.aside_said = origin.into();
            long.source = origin.into();
            let panel = panel_with(long, state);
            panel.set_plain_way(by_kind);
            i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(600));
            panel
        };
        let resting = span_of(&panel_in(State::Resting), &said);
        for state in [State::Lit, State::Opened] {
            let panel = panel_in(state);
            let (from, to) = span_of(&panel, &said);
            assert_eq!(from, resting.0, "{by_kind}");
            assert!(to > from && to < resting.1, "{by_kind}: {from} to {to}");
            assert!(to <= icons_of(&panel).0 + 0.5, "{by_kind}: {to} goes under");
        }
    }
}

#[test]
fn the_kind_of_a_private_tagged_card_reads_whole() {
    let whole = width_of(&panel_with(card("", "", ""), State::Resting), TITLE);
    for tags in [TAG, TAGS] {
        let panel = panel_with(card(MARK, tags, ""), State::Lit);
        assert_eq!(width_of(&panel, TITLE), whole, "{tags}");
    }
}

#[test]
fn the_icons_give_their_place_to_the_name_while_it_is_written() {
    let panel = panel_with(card("", TAG, ""), State::Lit);
    let age = span_of(&panel, AGE);
    panel.set_naming(1);
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(600));
    assert_eq!(
        ElementHandle::find_by_element_type_name(&panel, "HeadActions").count(),
        0
    );
    assert_eq!(span_of(&panel, AGE), age);
}

#[test]
fn the_name_gives_way_when_an_alert_joins_the_private_mark() {
    let calm = panel_with(card(MARK, TAGS, NAME), State::Opened);
    let mut expired = card(MARK, TAGS, NAME);
    expired.alert = ALERT.into();
    let alerted = panel_with(expired, State::Opened);
    assert!(width_of(&alerted, NAME) < width_of(&calm, NAME));
}

#[test]
fn an_alert_stays_in_sight_beside_the_age_under_the_icons() {
    let mut expired = card(MARK, TAGS, NAME);
    expired.alert = ALERT.into();
    for (listing, by_kind) in [(false, false), (true, false), (false, true)] {
        for state in [State::Lit, State::Opened] {
            if listing && state == State::Opened {
                continue;
            }
            let panel = panel_with(expired.clone(), state);
            panel.global::<crate::Theme>().set_listing(listing);
            panel.set_plain_way(by_kind);
            i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(600));
            let alert = span_of(&panel, ALERT);
            assert!(icons_of(&panel).1 <= alert.0 + 0.5, "{listing} {by_kind}");
            assert!(alert.1 <= span_of(&panel, AGE).0, "{listing} {by_kind}");
        }
    }
}

#[test]
fn the_name_is_written_in_a_field_as_tall_in_every_view() {
    for by_kind in [false, true] {
        let panel = panel_with(card("", TAG, ""), State::Lit);
        panel.set_plain_way(by_kind);
        panel.set_naming(1);
        i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(600));
        let field = ElementHandle::find_by_element_type_name(&panel, "NameField")
            .next()
            .expect("the name is being written");
        assert_eq!(field.size().height, 22.0, "{by_kind}");
    }
}

fn pictured(name: &str, size: &str, named: bool) -> Panel {
    let card = Card {
        kind: "image".into(),
        face: "thumb".into(),
        headline: name.into(),
        media_measures: size.into(),
        named_picture: named,
        ..card("", "", "")
    };
    panel_with(card, State::Opened)
}

#[test]
fn a_long_file_name_is_cut_short_before_the_size_beside_it() {
    let long = format!("{}.jpg", "holidays-by-the-sea-".repeat(12));
    for name in ["photo.jpg", &long] {
        let panel = pictured(name, "4032×3024", true);
        let (_, name_end) = span_of(&panel, name);
        let (size_from, size_end) = span_of(&panel, " · 4032×3024");
        assert!((size_from - name_end).abs() < 1.0, "the size follows it");
        assert!(size_end <= CARD_END, "the size ends at {size_end}");
        assert!(size_end - size_from > 30.0, "the size is whole");
    }
}

#[test]
fn a_picture_with_no_name_says_its_size_and_one_nobody_measured_its_name() {
    let says = |panel: &Panel, said: &str| {
        ElementHandle::find_by_accessible_label(panel, said).count() > 0
    };
    let pixels = pictured("words beside it", "4032×3024", false);
    assert!(says(&pixels, "4032×3024"));
    assert!(!says(&pixels, "words beside it"));
    assert!(says(&pictured("photo.heic", "", true), "photo.heic"));
}
