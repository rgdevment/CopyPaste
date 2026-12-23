use crate::look::{Accent, Colors, READABLE, Surface, contrast, mix, reads_light, surface};

pub const HUES: usize = 14;
const SEEN: f64 = 3.0;
const STEP: f32 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inks {
    pub body: u32,
    pub muted: u32,
    pub accent: u32,
    pub danger: u32,
    pub hues: [u32; HUES],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub accent: u32,
    pub on_accent: u32,
    pub panel: u32,
    pub panel_border: u32,
    pub footer: u32,
    pub card: u32,
    pub card_edge: u32,
    pub lit_edge: u32,
    pub hover: u32,
    pub field_border: u32,
    pub tile: u32,
    pub grip: u32,
    pub selected: u32,
    pub selected_edge: u32,
    pub placeholder: u32,
    pub on_panel: Inks,
    pub on_card: Inks,
    pub on_lit: Inks,
    pub light_ground: bool,
    pub own_ground: bool,
    pub own_card: bool,
}

#[derive(Clone, Copy)]
enum Ink {
    Kept(u32),
    Lifted(u32),
}

struct Standard {
    footer: u32,
    card_edge: u32,
    hover: u32,
    field_border: u32,
    tile: u32,
    grip: u32,
    muted: u32,
    placeholder: u32,
}

const LIGHT: Standard = Standard {
    footer: 0xE9EBF3,
    card_edge: 0xE0E2EC,
    hover: 0xEEF0F6,
    field_border: 0xC9CCDB,
    tile: 0xEEF0F6,
    grip: 0x8587A0,
    muted: 0x5A5C69,
    placeholder: 0x6B6D7A,
};

const DARK: Standard = Standard {
    footer: 0x1C1F2D,
    card_edge: 0x31364D,
    hover: 0x2A2F45,
    field_border: 0x3A4058,
    tile: 0x2C3047,
    grip: 0x6E7391,
    muted: 0xA9ABBA,
    placeholder: 0x9A9CAC,
};

const LIGHT_DANGER: u32 = 0xC0392B;
const DARK_DANGER: u32 = 0xF28B82;

const LIGHT_HUES: [u32; HUES] = [
    0x4F46E5, 0x0369A1, 0x7C3AED, 0x1D4ED8, 0xB91C1C, 0x92570A, 0xA21CAF, 0x475569, 0xB83D0B,
    0x137238, 0x525252, 0xA64D0A, 0xBE185D, 0x0E7490,
];

const DARK_HUES: [u32; HUES] = [
    0xA5B4FC, 0x7DD3FC, 0xC4B5FD, 0x93C5FD, 0xFCA5A5, 0xFCD34D, 0xF0ABFC, 0x94A3B8, 0xFDBA74,
    0x86EFAC, 0xA3A3A3, 0xFBBF24, 0xF9A8D4, 0x67E8F9,
];

fn pole(grounds: &[u32]) -> u32 {
    let least = |ink: u32| {
        grounds
            .iter()
            .map(|ground| contrast(ink, *ground))
            .fold(f64::INFINITY, f64::min)
    };
    if least(0x000000) > least(0xFFFFFF) {
        0x000000
    } else {
        0xFFFFFF
    }
}

#[must_use]
pub fn legible(ink: u32, grounds: &[u32], least: f64) -> u32 {
    let reads = |ink: u32| grounds.iter().all(|ground| contrast(ink, *ground) >= least);
    let pole = pole(grounds);
    let (mut weight, mut said) = (1.0, ink);
    while !reads(said) && weight > 0.0 {
        weight -= STEP;
        said = mix(ink, pole, weight);
    }
    said
}

fn beside(ground: u32, ink: u32, weight: f32) -> u32 {
    let near = mix(ground, ink, weight);
    let pole = pole(&[ground]);
    if contrast(pole, near) >= READABLE {
        near
    } else {
        mix(ground, 0xFFFFFF - pole, weight)
    }
}

fn inks(body: u32, muted: u32, accent: Ink, grounds: &[u32]) -> Inks {
    let light = reads_light(grounds[0]);
    let read = |ink: u32| legible(ink, grounds, READABLE);
    let (danger, hues) = if light {
        (LIGHT_DANGER, LIGHT_HUES)
    } else {
        (DARK_DANGER, DARK_HUES)
    };
    Inks {
        body,
        muted: read(muted),
        accent: match accent {
            Ink::Kept(one) => one,
            Ink::Lifted(one) => read(one),
        },
        danger: read(danger),
        hues: hues.map(read),
    }
}

fn strong(accent: Accent, light: bool) -> Palette {
    let base = if light { LIGHT } else { DARK };
    let ground = surface(light);
    let worn = accent.swatch(light);
    let (panel_border, card_edge, field_border, body, title, muted, placeholder) = if light {
        (
            0xB7BACB, 0xC6C9D8, 0xA7ABBE, 0x15171E, 0x1B1D25, 0x464955, 0x5E6170,
        )
    } else {
        (
            0x3B405A, 0x3C4161, 0x484D6D, 0xF4F5F7, 0xE6E7EB, 0xBABCC9, 0x9EA1AF,
        )
    };
    let on = |body: u32, grounds: &[u32]| inks(body, muted, Ink::Lifted(worn.accent), grounds);
    Palette {
        accent: worn.accent,
        on_accent: legible(ground.background, &[worn.accent], READABLE),
        panel: ground.background,
        panel_border,
        footer: base.footer,
        card: ground.card,
        card_edge,
        lit_edge: worn.accent,
        hover: base.hover,
        field_border,
        tile: base.tile,
        grip: base.grip,
        selected: worn.selected,
        selected_edge: worn.edge,
        placeholder,
        on_panel: on(title, &[ground.background, base.footer]),
        on_card: on(body, &[ground.card, base.tile, base.hover]),
        on_lit: on(body, &[worn.selected]),
        light_ground: light,
        own_ground: false,
        own_card: false,
    }
}

#[must_use]
pub fn palette(accent: Accent, colors: &Colors, light: bool, contrast: bool) -> Palette {
    if contrast {
        return strong(accent, light);
    }
    let base = if light { LIGHT } else { DARK };
    let Surface {
        background,
        text,
        card,
        border,
    } = surface(light);
    let own = colors.of(light);
    let preset = accent.swatch(light);
    let plain = accent == Accent::Indigo && own.accent.is_none();
    let accent = own.accent.unwrap_or(preset.accent);
    let panel = own.background.unwrap_or(background);
    let own_ink = own.text.is_some() || own.card.is_some();
    let card = own.card.unwrap_or(card);
    let body = own.text.unwrap_or_else(|| legible(text, &[card], READABLE));
    let light_ground = reads_light(card);

    let (hover, tile, card_edge) = if own.card.is_some() {
        let near = beside(card, body, 0.93);
        (near, near, mix(card, body, 0.88))
    } else {
        (base.hover, base.tile, base.card_edge)
    };
    let body = own
        .text
        .unwrap_or_else(|| legible(body, &[card, tile, hover], READABLE));
    let selected = own.highlight.unwrap_or_else(|| {
        if own.card.is_none() && own.accent.is_none() {
            preset.lit
        } else {
            mix(accent, card, if light_ground { 0.12 } else { 0.16 })
        }
    });
    let selected_edge = if own.accent.is_some() || own.card.is_some() {
        mix(accent, card, if light_ground { 0.4 } else { 0.35 })
    } else {
        preset.edge
    };

    let title = legible(own.text.unwrap_or(text), &[panel], READABLE);
    let (footer, panel_border) = if own.background.is_some() {
        (beside(panel, title, 0.95), mix(panel, title, 0.8))
    } else {
        (base.footer, border)
    };
    let title = legible(title, &[panel, footer], READABLE);
    let panel_muted = if own.text.is_some() || own.background.is_some() {
        mix(title, panel, 0.75)
    } else {
        base.muted
    };
    let (muted, placeholder) = if own_ink {
        (mix(body, card, 0.75), mix(body, card, 0.65))
    } else {
        (base.muted, base.placeholder)
    };
    let field_border = if own.card.is_some() || own.background.is_some() {
        mix(card, body, 0.78)
    } else {
        base.field_border
    };
    let grip = if plain && own.background.is_none() {
        base.grip
    } else {
        legible(mix(accent, panel, 0.5), &[panel], SEEN)
    };
    let card_edge = own.border.unwrap_or(card_edge);
    let card_accent = own.accent.map_or(Ink::Lifted(accent), Ink::Kept);
    let (lit_body, lit_accent) = if own.highlight.is_some() {
        (
            own.text
                .unwrap_or_else(|| legible(body, &[selected], READABLE)),
            card_accent,
        )
    } else {
        (legible(body, &[selected], READABLE), Ink::Lifted(accent))
    };
    Palette {
        accent,
        on_accent: legible(panel, &[accent], READABLE),
        panel,
        panel_border: own.border.unwrap_or(panel_border),
        footer,
        card,
        card_edge,
        lit_edge: card_edge,
        hover,
        field_border: own.border.unwrap_or(field_border),
        tile,
        grip,
        selected,
        selected_edge,
        placeholder: legible(placeholder, &[card, tile], READABLE),
        on_panel: inks(title, panel_muted, Ink::Lifted(accent), &[panel, footer]),
        on_card: inks(body, muted, card_accent, &[card, tile, hover]),
        on_lit: inks(lit_body, muted, lit_accent, &[selected]),
        light_ground,
        own_ground: own.background.is_some() || own.card.is_some() || own.highlight.is_some(),
        own_card: own.card.is_some(),
    }
}

#[cfg(test)]
#[path = "palette_test.rs"]
mod tests;
