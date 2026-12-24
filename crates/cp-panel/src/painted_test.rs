use crate::{Card, Panel};
use cp_config::look::{Accent, Colors, READABLE, Tokens, contrast, mix};
use i_slint_backend_testing::ElementHandle;
use i_slint_core::item_tree::ItemRc;
use i_slint_core::items::{
    BasicBorderRectangle, BorderRectangle, ComplexText, ImageItem, Opacity, Rectangle, SimpleText,
};
use i_slint_core::lengths::{LogicalPoint, LogicalRect};
use i_slint_core::window::WindowInner;
use slint::platform::WindowEvent;
use slint::{Brush, Color, ComponentHandle, VecModel};
use std::rc::Rc;
use std::time::Duration;

const SEEN: f64 = 3.0;

struct Painted {
    place: LogicalRect,
    color: Color,
    said: Option<String>,
    least: f64,
}

#[derive(Clone, Copy)]
enum End {
    First,
    Last,
}

fn color_at(brush: &Brush, end: End) -> Option<Color> {
    match brush {
        Brush::SolidColor(color) => Some(*color),
        Brush::LinearGradient(shade) => match end {
            End::First => shade.stops().next(),
            End::Last => shade.stops().last(),
        }
        .map(|stop| stop.color),
        _ => None,
    }
}

fn walk(item: &ItemRc, opacity: f32, end: End, all: &mut Vec<Painted>) {
    if !item.is_visible() {
        return;
    }
    let geometry = item.geometry();
    let place = LogicalRect::new(item.map_to_window(geometry.origin), geometry.size);
    let opacity = item
        .downcast::<Opacity>()
        .map_or(opacity, |one| opacity * one.as_pin_ref().opacity());
    let mut keep = |brush: Brush, said: Option<String>, least: f64| {
        if let Some(color) = color_at(&brush, end)
            && color.alpha() > 0
            && opacity > 0.0
        {
            let color = color.with_alpha(f32::from(color.alpha()) / 255.0 * opacity);
            all.push(Painted {
                place,
                color,
                said,
                least,
            });
        }
    };
    if let Some(one) = item.downcast::<Rectangle>() {
        keep(one.as_pin_ref().background(), None, 0.0);
    } else if let Some(one) = item.downcast::<BasicBorderRectangle>() {
        keep(one.as_pin_ref().background(), None, 0.0);
    } else if let Some(one) = item.downcast::<BorderRectangle>() {
        keep(one.as_pin_ref().background(), None, 0.0);
    } else if let Some(one) = item.downcast::<SimpleText>() {
        let one = one.as_pin_ref();
        keep(one.color(), Some(one.text().to_string()), READABLE);
    } else if let Some(one) = item.downcast::<ComplexText>() {
        let one = one.as_pin_ref();
        keep(one.color(), Some(one.text().to_string()), READABLE);
    } else if let Some(one) = item.downcast::<ImageItem>() {
        keep(one.as_pin_ref().colorize(), Some("an icon".into()), SEEN);
    }
    let mut child = item.first_child();
    while let Some(one) = child {
        walk(&one, opacity, end, all);
        child = one.next_sibling();
    }
}

fn rgb(color: Color) -> u32 {
    color.as_argb_encoded() & 0x00FF_FFFF
}

fn over(ground: u32, color: Color) -> u32 {
    mix(rgb(color), ground, f32::from(color.alpha()) / 255.0)
}

fn unread(panel: &Panel) -> Vec<String> {
    let mut faint = unread_at(panel, End::First);
    faint.extend(unread_at(panel, End::Last));
    faint
}

fn unread_at(panel: &Panel, end: End) -> Vec<String> {
    let card = ElementHandle::find_by_element_type_name(panel, "CardView")
        .next()
        .expect("the card is there");
    let (at, size) = (card.absolute_position(), card.size());
    let inside = LogicalRect::new(
        LogicalPoint::new(at.x, at.y),
        i_slint_core::lengths::LogicalSize::new(size.width, size.height),
    );
    let mut all = Vec::new();
    let root = ItemRc::new_root(WindowInner::from_pub(panel.window()).component());
    walk(&root, 1.0, end, &mut all);
    let mut measured = 0;
    let mut faint = Vec::new();
    for (order, ink) in all.iter().enumerate() {
        let Some(said) = ink.said.as_ref().filter(|said| !said.trim().is_empty()) else {
            continue;
        };
        let middle = ink.place.center();
        for point in [LogicalPoint::new(ink.place.min_x() + 1.0, middle.y), middle] {
            let under = |one: &&Painted| one.said.is_none() && one.place.contains(point);
            let covered = all[order..].iter().filter(under).count() > 0;
            if covered || !inside.contains(point) {
                continue;
            }
            measured += 1;
            let ground = all[..order]
                .iter()
                .filter(under)
                .fold(0, |ground, one| over(ground, one.color));
            let reads = contrast(over(ground, ink.color), ground);
            if reads < ink.least {
                faint.push(format!(
                    "«{said}» #{:06X} on #{ground:06X}: {reads:.1}",
                    rgb(ink.color)
                ));
            }
        }
    }
    assert!(measured > 3, "only {measured} inks were found");
    faint
}

fn cards() -> Vec<Card> {
    let plain = Card {
        id: 1,
        title: "Tipo".into(),
        age: "59 min".into(),
        aside_said: "Google Chrome".into(),
        squeezed: "Un texto cualquiera".into(),
        opened: "Un texto cualquiera".into(),
        line_one: "fn main()".into(),
        shape_keys: "id: 1".into(),
        link_domain: "example.test".into(),
        link_path: "/ruta".into(),
        headline: "informe".into(),
        folder_name: "informe".into(),
        folder_parent: "Documentos".into(),
        paint_said: "rgb(1, 2, 3)".into(),
        lead: "uno ".into(),
        hit: "dos".into(),
        tail: " tres".into(),
        shut_lines: 1,
        open_lines: 1,
        shut_px: 80.0,
        open_px: 200.0,
        can_open: true,
        ..Default::default()
    };
    let of = |kind: &str, face: &str| Card {
        kind: kind.into(),
        face: face.into(),
        ..plain.clone()
    };
    let mut all = vec![
        of("text", "words"),
        of("text", "found"),
        of("code", "block"),
        of("json", "keys"),
        of("link", "link"),
        of("color", "paint"),
        of("folder", "file"),
        of("audio", "media"),
    ];
    for family in ["sheets", "words", "slides", "pages", ""] {
        all.push(Card {
            papers_family: family.into(),
            papers_format: "PDF".into(),
            ..of("file", "file")
        });
    }
    for kind in ["folder", "file"] {
        all.push(Card {
            files_badge: "+3".into(),
            files_show: "Ver los 4".into(),
            files_count: 4,
            papers_family: "pages".into(),
            ..of(kind, "file")
        });
    }
    all.push(Card {
        name: "Factura".into(),
        tags: "#factura".into(),
        badge: "PRIVADO".into(),
        alert: "CADUCADO".into(),
        pinned: true,
        ..of("token", "block")
    });
    all
}

fn chosen(light: bool, tokens: Tokens) -> cp_config::palette::Palette {
    let colors = Colors {
        light: tokens,
        dark: tokens,
    };
    cp_config::palette::palette(Accent::Indigo, &colors, light, false)
}

fn looks() -> Vec<(&'static str, bool, Tokens)> {
    let none = Tokens::default();
    let highlight = |rgb| Tokens {
        highlight: Some(rgb),
        ..none
    };
    vec![
        ("light", true, none),
        ("dark", false, none),
        ("light with a dark highlight", true, highlight(0x1F3A5F)),
        ("dark with a light highlight", false, highlight(0xFFE08A)),
    ]
}

fn cards_of_ones_own() -> Vec<(&'static str, bool, Tokens)> {
    let card = |rgb| Tokens {
        card: Some(rgb),
        ..Tokens::default()
    };
    vec![
        ("light with a dark card", true, card(0x405060)),
        ("dark with a middling card", false, card(0x666666)),
        ("dark with a light card", false, card(0xFF8800)),
        ("light with the hardest card", true, card(0x667755)),
        ("dark with a pale card", false, card(0xF5E6C8)),
    ]
}

fn settle() {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(600));
}

fn over_every_button(panel: &Panel, mut look: impl FnMut(&str)) {
    for kind in ["Action", "Fold", "KeyChip", "FilesPill", "ShowAll"] {
        let buttons: Vec<_> = ElementHandle::find_by_element_type_name(panel, kind).collect();
        for button in buttons {
            let (at, size) = (button.absolute_position(), button.size());
            let position =
                slint::LogicalPosition::new(at.x + size.width / 2.0, at.y + size.height / 2.0);
            panel
                .window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            settle();
            look(kind);
        }
    }
}

#[test]
fn everything_on_the_chosen_card_reads_with_colours_of_the_other_lightness() {
    assert_reads(&looks(), &cards());
}

#[test]
fn the_text_on_a_tile_reads_with_a_card_of_ones_own() {
    let mut tiled = cards();
    tiled.retain(|card| card.face == "block" || card.face == "keys");
    assert_reads(&cards_of_ones_own(), &tiled);
}

#[test]
fn the_format_on_the_sheet_of_a_document_reads_with_a_card_of_ones_own() {
    let mut papers = cards();
    papers.retain(|card| !card.papers_format.is_empty());
    assert_reads(&cards_of_ones_own(), &papers);
}

fn assert_reads(looks: &[(&str, bool, Tokens)], cards: &[Card]) {
    i_slint_backend_testing::init_no_event_loop();
    let panel = Panel::new().expect("the panel builds");
    panel
        .window()
        .set_size(slint::LogicalSize::new(480.0, 620.0));
    panel.show().expect("the panel shows");
    let theme = panel.global::<crate::Theme>();
    let mut faint = std::collections::BTreeSet::new();
    for (name, light, tokens) in looks {
        theme.set_light(*light);
        crate::dress::paint(&theme, &chosen(*light, *tokens));
        for card in cards {
            let what = format!("{} {}", card.kind, card.face);
            let with_every_button = !card.files_badge.is_empty() || !card.alert.is_empty();
            panel.set_cards(Rc::new(VecModel::from(vec![card.clone()])).into());
            panel.set_current(0);
            for (view, listing, by_kind, opened) in [
                ("mixed", false, false, false),
                ("mixed, open", false, false, true),
                ("list", true, false, false),
                ("by kind", false, true, false),
                ("by kind, open", false, true, true),
            ] {
                theme.set_listing(listing);
                panel.set_plain_way(by_kind);
                panel.set_opened(opened);
                settle();
                let mut note = |on: &str| {
                    for one in unread(&panel) {
                        faint.insert(format!("{name}, {what}, {view}, pointer on {on}: {one}"));
                    }
                };
                note("nothing");
                if with_every_button {
                    over_every_button(&panel, &mut note);
                }
            }
        }
    }
    assert!(
        faint.is_empty(),
        "{}",
        faint.into_iter().collect::<Vec<_>>().join("\n")
    );
}

fn first_corner(item: &ItemRc) -> Option<f32> {
    if let Some(one) = item.downcast::<BasicBorderRectangle>() {
        return Some(one.as_pin_ref().border_radius().get());
    }
    let mut child = item.first_child();
    while let Some(one) = child {
        if let Some(corner) = first_corner(&one) {
            return Some(corner);
        }
        child = one.next_sibling();
    }
    None
}

#[test]
fn the_paste_as_card_has_the_corners_of_its_window() {
    i_slint_backend_testing::init_no_event_loop();
    let chooser = crate::Chooser::new().expect("the card builds");
    chooser.show().expect("the card shows");
    let root = ItemRc::new_root(WindowInner::from_pub(chooser.window()).component());
    let square = cfg!(target_os = "macos");
    assert_eq!(first_corner(&root), Some(if square { 0.0 } else { 12.0 }));
}

const DAY: &str = "Ayer";

fn three_days() -> Panel {
    i_slint_backend_testing::init_no_event_loop();
    let panel = Panel::new().expect("the panel builds");
    panel
        .window()
        .set_size(slint::LogicalSize::new(480.0, 620.0));
    let day = |id, said: &str| Card {
        id,
        kind: "text".into(),
        face: "words".into(),
        heads_group: true,
        group_said: said.into(),
        shut_lines: 1,
        open_lines: 1,
        shut_px: 80.0,
        open_px: 200.0,
        ..Default::default()
    };
    crate::dress::paint(
        &panel.global::<crate::Theme>(),
        &chosen(false, Tokens::default()),
    );
    let all = vec![day(1, "Hoy"), day(2, DAY), day(3, "Antes")];
    panel.set_cards(Rc::new(VecModel::from(all)).into());
    panel.set_current(0);
    panel.show().expect("the panel shows");
    panel
}

fn painted_days(panel: &Panel) -> Vec<String> {
    settle();
    let root = ItemRc::new_root(WindowInner::from_pub(panel.window()).component());
    assert!(
        crate::composing::shows(&root, DAY),
        "a reader finds the day even under a sheet"
    );
    let mut all = Vec::new();
    walk(&root, 1.0, End::First, &mut all);
    let days = ["Hoy", DAY, "Antes"];
    all.into_iter()
        .filter_map(|one| one.said)
        .filter(|said| days.contains(&said.as_str()))
        .collect()
}

#[test]
fn only_the_day_right_under_a_sheet_goes_and_it_is_back_when_the_sheet_closes() {
    let panel = three_days();
    let every = ["Hoy", DAY, "Antes"];
    for day in every {
        assert!(painted_days(&panel).iter().any(|one| one == day), "{day}");
    }
    let hides = |day: &str, what: &str| {
        let left = painted_days(&panel);
        for one in every {
            assert_eq!(left.iter().any(|said| said == one), one != day, "{what}");
        }
    };
    panel.set_tags_open(true);
    hides(DAY, "the tags of the first card");
    panel.set_tags_open(false);
    hides("", "the tags closed");
    panel.set_sheet_open(true);
    hides(DAY, "the ways to paste the first card");
    panel.set_sheet_open(false);
    hides("", "the ways closed");
    panel.set_current(1);
    panel.set_sheet_open(true);
    hides("Antes", "the ways to paste the second card");
    panel.set_sheet_narrow(true);
    hides("", "a narrow sheet hangs from the chips");
}
