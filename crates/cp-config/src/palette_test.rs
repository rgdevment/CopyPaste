use super::*;
use crate::look::Tokens;

fn own(tokens: Tokens) -> Colors {
    Colors {
        light: tokens,
        dark: tokens,
    }
}

fn hard_to_read(said: &Palette) -> Vec<String> {
    hard_to_read_but(said, &[])
}

fn hard_to_read_but(said: &Palette, chosen: &[u32]) -> Vec<String> {
    let mut low = Vec::new();
    let mut check = |what: &str, ink: u32, back: u32, least: f64| {
        let ratio = contrast(ink, back);
        if ratio < least && !chosen.contains(&ink) {
            low.push(format!("{what} {ink:06X} on {back:06X}: {ratio:.2}"));
        }
    };
    for (what, inks, grounds) in [
        ("panel", said.on_panel, vec![said.panel, said.footer]),
        (
            "card",
            said.on_card,
            vec![
                said.card,
                said.sheet.top,
                said.sheet.low,
                said.key.top,
                said.key.low,
                said.tile,
                said.hover,
            ],
        ),
        ("lit", said.on_lit, vec![said.selected, said.lit.top]),
    ] {
        for back in grounds {
            for ink in [inks.muted, inks.accent, inks.danger] {
                check(what, ink, back, READABLE);
            }
            for hue in inks.hues {
                check(what, hue, back, READABLE);
            }
        }
    }
    check("title", said.on_panel.body, said.panel, READABLE);
    check("lit body", said.on_lit.body, said.selected, READABLE);
    check("lit body", said.on_lit.body, said.lit.top, READABLE);
    check("on accent", said.on_accent, said.accent, READABLE);
    check("placeholder", said.placeholder, said.card, READABLE);
    check(
        "placeholder on a tile",
        said.placeholder,
        said.tile,
        READABLE,
    );
    check("grip", said.grip, said.panel, SEEN);
    low
}

fn some_colours() -> Vec<u32> {
    let mut all = vec![0x1F3A5F, 0xE8ECF5, 0x2B3142, 0xF3EEDF, 0xA21CAF, 0xF0ABFC];
    for level in [0x00, 0x33, 0x66, 0x75, 0x77, 0x80, 0x99, 0xCC, 0xFF] {
        all.push(level << 16 | level << 8 | level);
        all.push(level << 16 | (0xFF - level) << 8 | 0x40);
        all.push(0x20 << 16 | level << 8 | (0xFF - level));
    }
    all
}

#[test]
fn every_standard_text_reads_on_its_surface_with_every_accent() {
    for accent in Accent::ALL {
        for light in [true, false] {
            for strong in [true, false] {
                let said = palette(accent, &Colors::default(), light, strong);
                let mut low = hard_to_read(&said);
                for back in [said.card, said.tile, said.hover] {
                    if contrast(said.on_card.body, back) < READABLE {
                        low.push(format!("body on {back:06X}"));
                    }
                }
                assert!(low.is_empty(), "{accent:?} {light} {strong}: {low:?}");
            }
        }
    }
}

#[test]
fn the_standard_colours_are_the_approved_ones() {
    let light = palette(Accent::Indigo, &Colors::default(), true, false);
    assert_eq!(
        (light.panel, light.panel_border, light.footer),
        (0xEEEFF4, 0xD0D4E2, 0xE5E7EE)
    );
    assert_eq!(
        (light.card, light.card_edge, light.field_border),
        (0xFFFFFF, 0xE0E2EC, 0xC9CCDB)
    );
    assert_eq!(
        (light.on_card.body, light.on_card.muted, light.placeholder),
        (0x1B1D27, 0x4F515E, 0x666876)
    );
    assert_eq!((light.selected, light.grip), (0xE5EBFF, 0x7C7E98));
    assert_eq!((light.tile, light.hover), (0xF1F2F7, 0xF5F6FA));
    let dark = palette(Accent::Indigo, &Colors::default(), false, false);
    assert_eq!(
        (dark.panel, dark.panel_border, dark.footer),
        (0x131622, 0x2B3047, 0x0D101A)
    );
    assert_eq!(
        (dark.card, dark.card_edge, dark.field_border),
        (0x1F2437, 0x31364D, 0x3A4058)
    );
    assert_eq!(
        (dark.on_card.body, dark.on_card.muted, dark.placeholder),
        (0xF1F2F6, 0xB0B2C1, 0xA0A2B2)
    );
    assert_eq!((dark.selected, dark.grip), (0x2C3364, 0x6E7391));
    assert_eq!((dark.tile, dark.hover), (0x191D2C, 0x272C42));
}

#[test]
fn whatever_one_colour_is_chosen_it_stays_and_the_rest_still_reads() {
    for light in [true, false] {
        for one in some_colours() {
            let said = |tokens: Tokens| palette(Accent::Indigo, &own(tokens), light, false);
            let background = said(Tokens {
                background: Some(one),
                ..Tokens::default()
            });
            assert_eq!(background.panel, one);
            let card = said(Tokens {
                card: Some(one),
                ..Tokens::default()
            });
            assert_eq!(card.card, one);
            let accent = said(Tokens {
                accent: Some(one),
                ..Tokens::default()
            });
            assert_eq!(accent.accent, one);
            let highlight = said(Tokens {
                highlight: Some(one),
                ..Tokens::default()
            });
            assert_eq!(highlight.selected, one);
            for (what, said) in [
                ("background", background),
                ("card", card),
                ("accent", accent),
                ("highlight", highlight),
            ] {
                let low = hard_to_read_but(&said, &[one]);
                assert!(low.is_empty(), "{what} {one:06X} light={light}: {low:?}");
                for ground in [said.card, said.tile, said.hover] {
                    let ratio = contrast(said.on_card.body, ground);
                    assert!(
                        ratio >= READABLE,
                        "{what} {one:06X} light={light}: body on {ground:06X} {ratio:.2}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_chosen_text_stays_on_the_card_and_is_adjusted_only_on_the_panel() {
    let said = palette(
        Accent::Indigo,
        &own(Tokens {
            text: Some(0x303030),
            card: Some(0x383838),
            background: Some(0x101010),
            ..Tokens::default()
        }),
        true,
        false,
    );
    assert_eq!(said.on_card.body, 0x303030);
    assert!(contrast(said.on_panel.body, said.panel) >= READABLE);
    assert!(contrast(said.on_card.muted, said.card) >= READABLE);
}

#[test]
fn every_colour_chosen_at_once_is_kept() {
    for one in some_colours() {
        let said = palette(
            Accent::Rose,
            &own(Tokens {
                accent: Some(one),
                background: Some(0xFFFFFF - one),
                text: Some(0x123456),
                card: Some(0xFAF3E0),
                border: Some(0x654321),
                highlight: Some(0xFFE08A),
            }),
            true,
            false,
        );
        assert_eq!(
            (said.accent, said.panel, said.on_card.body, said.card),
            (one, 0xFFFFFF - one, 0x123456, 0xFAF3E0)
        );
        assert_eq!(
            (said.panel_border, said.card_edge, said.field_border),
            (0x654321, 0x654321, 0x654321)
        );
        assert_eq!(said.selected, 0xFFE08A);
        assert_eq!(
            (said.on_card.accent, said.on_lit.accent, said.on_lit.body),
            (one, one, 0x123456)
        );
        let low = hard_to_read_but(&said, &[one]);
        assert!(low.is_empty(), "{one:06X}: {low:?}");
    }
}

#[test]
fn high_contrast_ignores_every_own_colour() {
    let all = own(Tokens {
        accent: Some(0x123456),
        background: Some(0x111111),
        text: Some(0x222222),
        card: Some(0x333333),
        border: Some(0x444444),
        highlight: Some(0x555555),
    });
    for light in [true, false] {
        let bare = palette(Accent::Teal, &Colors::default(), light, true);
        assert_eq!(palette(Accent::Teal, &all, light, true), bare);
        assert_eq!(bare.lit.rim, [bare.accent; 3]);
        assert_ne!(bare.lit.rim, bare.sheet.rim);
    }
}

#[test]
fn the_colours_of_the_other_mode_do_not_leak() {
    let dark_only = Colors {
        dark: Tokens {
            accent: Some(0xFF8800),
            card: Some(0x030303),
            ..Tokens::default()
        },
        ..Colors::default()
    };
    assert_eq!(
        palette(Accent::Blue, &dark_only, true, false),
        palette(Accent::Blue, &Colors::default(), true, false)
    );
}

#[test]
fn a_card_that_reads_dark_takes_the_hues_of_the_dark() {
    let said = palette(
        Accent::Indigo,
        &own(Tokens {
            card: Some(0x101018),
            ..Tokens::default()
        }),
        true,
        false,
    );
    assert!(!said.light_ground);
    assert_eq!(said.on_card.hues, DARK_HUES);
    assert_eq!(said.on_panel.hues[1], LIGHT_HUES[1]);
}

#[test]
fn an_ink_that_already_reads_is_left_alone_and_one_that_cannot_ends_at_a_pole() {
    assert_eq!(legible(0x4F46E5, &[0xFFFFFF], READABLE), 0x4F46E5);
    assert_eq!(legible(0x777777, &[0x777777], 21.0), 0x000000);
    assert!(contrast(legible(0x888888, &[0x202020], READABLE), 0x202020) >= READABLE);
}

#[test]
fn only_a_card_of_ones_own_counts_as_one() {
    let worn = |tokens, contrast| palette(Accent::Indigo, &own(tokens), false, contrast).own_card;
    let card = Tokens {
        card: Some(0x405060),
        ..Tokens::default()
    };
    let around_it = Tokens {
        background: Some(0x101010),
        highlight: Some(0xFFE08A),
        text: Some(0xFFFFFF),
        accent: Some(0xFF8800),
        border: Some(0x888888),
        ..Tokens::default()
    };
    assert!(worn(card, false));
    assert!(!worn(card, true));
    assert!(!worn(around_it, false));
}

#[test]
fn a_chosen_highlight_alone_turns_the_hover_into_a_veil() {
    let worn = |highlight| {
        let colors = own(Tokens {
            highlight,
            ..Tokens::default()
        });
        palette(Accent::Indigo, &colors, false, false).own_ground
    };
    assert!(worn(Some(0xFFE08A)));
    assert!(!worn(None));
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Shared {
    accent: Accent,
    mode: String,
    own: Tokens,
    worn: std::collections::BTreeMap<String, String>,
    sheet: SharedSheet,
    lit_sheet: SharedSheet,
    on_card: std::collections::BTreeMap<String, String>,
    on_lit: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
struct SharedSheet {
    top: String,
    low: String,
    rim: [String; 3],
}

fn sheet_told(sheet: &Sheet) -> SharedSheet {
    SharedSheet {
        top: crate::look::hex(sheet.top),
        low: crate::look::hex(sheet.low),
        rim: sheet.rim.map(crate::look::hex),
    }
}

fn told<const N: usize>(all: [(&str, u32); N]) -> std::collections::BTreeMap<String, String> {
    all.into_iter()
        .map(|(name, rgb)| (name.to_owned(), crate::look::hex(rgb)))
        .collect()
}

fn inks_told(inks: &Inks) -> std::collections::BTreeMap<String, String> {
    told([
        ("text", inks.body),
        ("muted", inks.muted),
        ("accent", inks.accent),
        ("hueText", inks.hues[0]),
        ("hueCode", inks.hues[1]),
    ])
}

#[test]
fn the_colours_shared_with_the_settings_window_are_these() {
    let shared: Vec<Shared> =
        serde_json::from_str(include_str!("../../../fixtures/own-colors.json")).unwrap();
    assert!(!shared.is_empty());
    for one in shared {
        let light = one.mode == "light";
        let said = palette(one.accent, &own(one.own), light, false);
        let what = format!("{:?} {} {:?}", one.accent, one.mode, one.own);
        let worn = told([
            ("accent", said.accent),
            ("panel", said.panel),
            ("title", said.on_panel.body),
            ("card", said.card),
            ("tile", said.tile),
            ("panelBorder", said.panel_border),
            ("fieldBorder", said.field_border),
            ("placeholder", said.placeholder),
            ("selected", said.selected),
            ("under", said.under),
            ("focusedEdge", said.focused_edge),
        ]);
        assert_eq!(worn, one.worn, "{what}");
        assert_eq!(sheet_told(&said.sheet), one.sheet, "{what} its card");
        assert_eq!(sheet_told(&said.lit), one.lit_sheet, "{what} a lit card");
        assert_eq!(inks_told(&said.on_card), one.on_card, "{what} on a card");
        assert_eq!(inks_told(&said.on_lit), one.on_lit, "{what} on a lit card");
    }
}

#[test]
fn a_card_is_lit_from_above_and_never_by_an_outline() {
    for light in [true, false] {
        let said = palette(Accent::Indigo, &Colors::default(), light, false);
        assert!(!said.outlined);
        let from_the_card = |rgb| contrast(rgb, said.sheet.low);
        let [top, mid, low] = said.sheet.rim.map(from_the_card);
        if light {
            assert!(top < mid && mid < low, "the light ends in a soft shade");
        } else {
            assert!(top > mid && mid > low, "the light fades downwards");
        }
        assert!(
            contrast(said.under, said.panel) < 1.3,
            "a line, not a border"
        );
    }
}

#[test]
fn no_edge_of_the_dark_is_as_bright_as_the_same_one_in_high_contrast() {
    for accent in Accent::ALL {
        let usual = palette(accent, &Colors::default(), false, false);
        let strong = palette(accent, &Colors::default(), false, true);
        let bright = |edge| contrast(edge, usual.panel);
        for (what, one, other) in [
            ("card", usual.sheet.rim[0], strong.sheet.rim[0]),
            ("chosen card", usual.lit.rim[0], strong.lit.rim[0]),
            ("button", usual.key.rim[0], strong.key.rim[0]),
            ("panel", usual.panel_border, strong.panel_border),
            ("search", usual.focused_edge, strong.focused_edge),
        ] {
            let (one, other) = (bright(one), bright(other));
            assert!(
                one < other * 0.95,
                "{}, {what}: {one:.2} against {other:.2}",
                accent.key()
            );
        }
    }
}

#[test]
fn high_contrast_and_the_light_keep_the_edges_they_had() {
    for (light, edges) in [
        (true, [0xB7BACB, 0xC6C9D8, 0xA7ABBE]),
        (false, [0x3B405A, 0x3C4161, 0x484D6D]),
    ] {
        for accent in Accent::ALL {
            let strong = palette(accent, &Colors::default(), light, true);
            let [panel, card, button] = edges;
            assert_eq!(strong.panel_border, panel);
            assert_eq!(strong.sheet.rim, [card; 3]);
            assert_eq!(strong.key.rim, [button; 3]);
            assert_eq!(strong.lit.rim, [strong.accent; 3]);
            assert_eq!(strong.focused_edge, strong.accent);
        }
    }
    let light = palette(Accent::Indigo, &Colors::default(), true, false);
    assert_eq!(light.panel_border, 0xD0D4E2);
    assert_eq!(light.sheet.rim, [0xF0F1F6, 0xE6E8F0, 0xD8DBE7]);
    assert_eq!(light.key.rim, [0xDFE2EC, 0xD1D5E1, 0xC3C7D6]);
    assert_eq!(light.lit.rim, [0xD8D6F9, 0xC8C6F7, 0xB9B5F5]);
}

#[test]
fn the_edge_of_the_search_in_use_is_softer_on_the_dark_and_always_seen() {
    for accent in Accent::ALL {
        for card in [None, Some(0x405060), Some(0x757575), Some(0x101010)] {
            let mine = own(Tokens {
                card,
                ..Tokens::default()
            });
            let said = palette(accent, &mine, false, false);
            assert!(contrast(said.focused_edge, said.card) >= SEEN);
        }
        let light = palette(accent, &Colors::default(), true, false);
        assert_eq!(light.focused_edge, light.accent);
        let dark = palette(accent, &Colors::default(), false, false);
        assert_ne!(dark.focused_edge, dark.accent);
    }
}

#[test]
fn high_contrast_and_an_edge_of_ones_own_draw_a_whole_outline() {
    let edge = own(Tokens {
        border: Some(0x654321),
        ..Tokens::default()
    });
    for light in [true, false] {
        let own = palette(Accent::Indigo, &edge, light, false);
        assert!(own.outlined);
        assert_eq!(
            [own.sheet.rim, own.lit.rim, own.key.rim],
            [[0x654321; 3]; 3]
        );
        let strong = palette(Accent::Indigo, &Colors::default(), light, true);
        assert!(strong.outlined);
        assert_eq!(strong.sheet, Sheet::flat(strong.card, strong.card_edge));
        assert_eq!(strong.lit, Sheet::flat(strong.selected, strong.accent));
    }
}

#[test]
fn a_middling_card_of_ones_own_is_never_shaded_past_its_text() {
    let said = Sheet::key_of_a_card(0x757575);
    assert!(contrast(0xFFFFFF, said.top) < READABLE);
    let held = said.read_as(0x757575);
    assert_eq!((held.top, held.low), (0x757575, 0x757575));
    assert_eq!(held.rim, said.rim);
}

#[test]
fn a_card_of_ones_own_keeps_the_proportions_of_the_standard_one() {
    let near = |one: u32, other: u32| contrast(one, other) < 1.06;
    for (card, said, sheet) in [
        (0x1F2437, Sheet::of_a_card as fn(u32) -> Sheet, DARK_SHEET),
        (0xFFFFFF, Sheet::of_a_card, LIGHT_SHEET),
        (0x1F2437, Sheet::key_of_a_card, DARK_KEY),
        (0xFFFFFF, Sheet::key_of_a_card, LIGHT_KEY),
    ] {
        let said = said(card);
        assert!(near(said.top, sheet.top) && near(said.low, sheet.low));
        for (one, other) in said.rim.into_iter().zip(sheet.rim) {
            assert!(near(one, other), "{one:06X} is not {other:06X}");
        }
    }
}
