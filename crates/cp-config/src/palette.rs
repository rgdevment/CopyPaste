use crate::look::{
    Accent, Colors, LIGHT_SURFACE, READABLE, Surface, contrast, mix, reads_light, surface,
};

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
    pub hover: u32,
    pub field_border: u32,
    pub tile: u32,
    pub grip: u32,
    pub selected: u32,
    pub selected_edge: u32,
    pub sheet: Sheet,
    pub lit: Sheet,
    pub key: Sheet,
    pub under: u32,
    pub outlined: bool,
    pub focused_edge: u32,
    pub placeholder: u32,
    pub on_panel: Inks,
    pub on_card: Inks,
    pub on_lit: Inks,
    pub light_ground: bool,
    pub own_ground: bool,
    pub own_card: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sheet {
    pub top: u32,
    pub low: u32,
    pub rim: [u32; 3],
}

impl Sheet {
    fn flat(ground: u32, edge: u32) -> Self {
        Self {
            top: ground,
            low: ground,
            rim: [edge; 3],
        }
    }

    fn outlined(self, edge: Option<u32>) -> Self {
        Self {
            rim: edge.map_or(self.rim, |edge| [edge; 3]),
            ..self
        }
    }

    fn read_as(self, card: u32) -> Self {
        let ink = if reads_light(card) {
            0x000000
        } else {
            0xFFFFFF
        };
        let held = |shade| {
            if contrast(ink, shade) < READABLE {
                card
            } else {
                shade
            }
        };
        Self {
            top: held(self.top),
            low: held(self.low),
            ..self
        }
    }

    fn of_a_card(card: u32) -> Self {
        let rim = |ink: u32, weights: [f32; 3]| weights.map(|weight| mix(card, ink, weight));
        if reads_light(card) {
            Self {
                rim: rim(LIGHT_SURFACE.text, [0.94, 0.9, 0.85]),
                ..Self::flat(card, card)
            }
        } else {
            Self {
                top: mix(card, 0xFFFFFF, 0.985),
                low: mix(card, 0x000000, 0.97),
                rim: rim(0xFFFFFF, [0.94, 0.977, 0.995]),
            }
        }
    }

    fn key_of_a_card(card: u32) -> Self {
        let toward = |ink: u32, weight| mix(card, ink, weight);
        if reads_light(card) {
            let ink = LIGHT_SURFACE.text;
            Self {
                top: card,
                low: toward(ink, 0.95),
                rim: [toward(ink, 0.86), toward(ink, 0.8), toward(ink, 0.74)],
            }
        } else {
            let ink = 0xFFFFFF;
            Self {
                top: toward(ink, 0.945),
                low: toward(ink, 0.96),
                rim: [toward(ink, 0.87), toward(ink, 0.9), toward(ink, 0.93)],
            }
        }
    }

    fn lit(selected: u32, accent: u32) -> Self {
        if reads_light(selected) {
            let rim = |weight| mix(accent, 0xFFFFFF, weight);
            Self {
                top: mix(0xFFFFFF, selected, 0.38),
                low: selected,
                rim: [rim(0.22), rim(0.31), rim(0.4)],
            }
        } else {
            let rim = |weight| mix(accent, selected, weight);
            Self {
                top: mix(accent, selected, 0.05),
                low: selected,
                rim: [rim(0.27), rim(0.18), rim(0.08)],
            }
        }
    }
}

const LIGHT_SHEET: Sheet = Sheet {
    top: 0xFFFFFF,
    low: 0xFFFFFF,
    rim: [0xF0F1F6, 0xE6E8F0, 0xD8DBE7],
};

const DARK_SHEET: Sheet = Sheet {
    top: 0x22273B,
    low: 0x1E2335,
    rim: [0x2B3145, 0x24293D, 0x202538],
};

const LIGHT_KEY: Sheet = Sheet {
    top: 0xFFFFFF,
    low: 0xF3F4F9,
    rim: [0xDFE2EC, 0xD1D5E1, 0xC3C7D6],
};

const DARK_KEY: Sheet = Sheet {
    top: 0x2B3047,
    low: 0x272C42,
    rim: [0x3A4058, 0x343A51, 0x2E3349],
};

fn under(panel: u32) -> u32 {
    if reads_light(panel) {
        mix(0x262C5C, panel, 0.07)
    } else {
        mix(0x000000, panel, 0.42)
    }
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
    footer: 0xE5E7EE,
    card_edge: 0xE0E2EC,
    hover: 0xF5F6FA,
    field_border: 0xC9CCDB,
    tile: 0xF1F2F7,
    grip: 0x7C7E98,
    muted: 0x4F515E,
    placeholder: 0x666876,
};

const DARK: Standard = Standard {
    footer: 0x0D101A,
    card_edge: 0x31364D,
    hover: 0x272C42,
    field_border: 0x3A4058,
    tile: 0x191D2C,
    grip: 0x6E7391,
    muted: 0xB0B2C1,
    placeholder: 0xA0A2B2,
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
            0x3B405A, 0x3C4161, 0x484D6D, 0xF4F5F7, 0xF4F5F7, 0xBABCC9, 0xAEB0BE,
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
        hover: base.hover,
        field_border,
        tile: base.tile,
        grip: base.grip,
        selected: worn.selected,
        selected_edge: worn.edge,
        sheet: Sheet::flat(ground.card, card_edge),
        lit: Sheet::flat(worn.selected, worn.accent),
        key: Sheet::flat(ground.card, field_border),
        under: ground.background,
        outlined: true,
        focused_edge: worn.accent,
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
    let (sheet, key) = match own.card {
        Some(card) => (
            Sheet::of_a_card(card).read_as(card),
            Sheet::key_of_a_card(card).read_as(card),
        ),
        None if light => (LIGHT_SHEET, LIGHT_KEY),
        None => (DARK_SHEET, DARK_KEY),
    };
    let on_card = [card, sheet.top, sheet.low, key.top, key.low, tile, hover];
    let body = own
        .text
        .unwrap_or_else(|| legible(body, &on_card, READABLE));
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

    let lit = Sheet::lit(selected, accent)
        .read_as(selected)
        .outlined(own.border);
    let on_lit = [selected, lit.top];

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
            own.text.unwrap_or_else(|| legible(body, &on_lit, READABLE)),
            card_accent,
        )
    } else {
        (legible(body, &on_lit, READABLE), Ink::Lifted(accent))
    };
    Palette {
        accent,
        on_accent: legible(panel, &[accent], READABLE),
        panel,
        panel_border: own.border.unwrap_or(panel_border),
        footer,
        card,
        card_edge,
        hover,
        field_border: own.border.unwrap_or(field_border),
        tile,
        grip,
        selected,
        selected_edge,
        sheet: sheet.outlined(own.border),
        lit,
        key: key.outlined(own.border),
        under: under(panel),
        outlined: own.border.is_some(),
        focused_edge: if reads_light(card) {
            accent
        } else {
            legible(mix(accent, card, 0.56), &[card], SEEN)
        },
        placeholder: legible(placeholder, &[card, sheet.top, tile], READABLE),
        on_panel: inks(title, panel_muted, Ink::Lifted(accent), &[panel, footer]),
        on_card: inks(body, muted, card_accent, &on_card),
        on_lit: inks(lit_body, muted, lit_accent, &on_lit),
        light_ground,
        own_ground: own.background.is_some() || own.card.is_some() || own.highlight.is_some(),
        own_card: own.card.is_some(),
    }
}

#[cfg(test)]
#[path = "palette_test.rs"]
mod tests;
