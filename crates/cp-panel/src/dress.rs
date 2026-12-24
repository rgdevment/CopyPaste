use cp_config::palette::{Inks, Palette, Sheet, palette};

pub fn dress(theme: crate::Theme<'_>, kept: crate::kept::Kept) {
    crate::pictures::hold_at_most(kept.thumbs.held_bytes());
    let light = kept.light(crate::here::system_is_light());
    let look = kept.look;
    theme.set_light(light);
    theme.set_contrast(look.contrast);
    paint(
        &theme,
        &palette(look.accent, &look.colors, light, look.contrast),
    );
    theme.set_font(crate::cut::worn(&look.font));
    theme.set_mono_font(look.mono.as_str().into());
    theme.set_zoom(look.size.zoom());
    theme.set_listing(look.density.lists());
    let (width, height) = look.panel_size.wanted();
    theme.set_wanted_width(width);
    theme.set_wanted_height(height.unwrap_or(0.0));
}

pub fn paint(theme: &crate::Theme<'_>, worn: &Palette) {
    theme.set_light_ground(worn.light_ground);
    theme.set_own_ground(worn.own_ground);
    theme.set_own_card(worn.own_card);
    theme.set_on_panel(said(&worn.on_panel));
    theme.set_on_card(said(&worn.on_card));
    theme.set_on_lit(said(&worn.on_lit));
    theme.set_panel(opaque(worn.panel));
    theme.set_panel_border(opaque(worn.panel_border));
    theme.set_footer(opaque(worn.footer));
    theme.set_card(opaque(worn.card));
    theme.set_card_edge(opaque(worn.card_edge));
    theme.set_row_hover(opaque(worn.hover));
    theme.set_field_border(opaque(worn.field_border));
    theme.set_tile(opaque(worn.tile));
    theme.set_grip(opaque(worn.grip));
    theme.set_placeholder(opaque(worn.placeholder));
    theme.set_card_shades(shades(worn.sheet));
    theme.set_lit_shades(shades(worn.lit));
    theme.set_key_shades(shades(worn.key));
    theme.set_under(opaque(worn.under));
    theme.set_outlined(worn.outlined);
    theme.set_focused_edge(opaque(worn.focused_edge));
    theme.set_on_accent(opaque(worn.on_accent));
    theme.set_accent(opaque(worn.accent));
    theme.set_selected(opaque(worn.selected));
    theme.set_selected_edge(opaque(worn.selected_edge));
}

fn shades(sheet: Sheet) -> crate::Shades {
    let [rim_top, rim_mid, rim_low] = sheet.rim.map(opaque);
    crate::Shades {
        top: opaque(sheet.top),
        low: opaque(sheet.low),
        rim_top,
        rim_mid,
        rim_low,
    }
}

fn said(inks: &Inks) -> crate::Inks {
    let [
        text,
        code,
        json,
        link,
        email,
        phone,
        paint,
        plain,
        token,
        image,
        file,
        folder,
        audio,
        video,
    ] = inks.hues.map(opaque);
    crate::Inks {
        body: opaque(inks.body),
        muted: opaque(inks.muted),
        accent: opaque(inks.accent),
        danger: opaque(inks.danger),
        text,
        code,
        json,
        link,
        email,
        phone,
        paint,
        plain,
        token,
        image,
        file,
        folder,
        audio,
        video,
    }
}

fn opaque(rgb: u32) -> slint::Color {
    slint::Color::from_argb_encoded(0xFF00_0000 | rgb)
}
