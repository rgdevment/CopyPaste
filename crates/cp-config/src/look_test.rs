use super::*;

const LIGHT_CARD: u32 = 0xFFFFFF;
const LIGHT_PANEL: u32 = 0xF7F8FB;
const DARK_CARD: u32 = 0x1E2132;
const DARK_PANEL: u32 = 0x1A1D2B;

#[test]
fn every_accent_reads_as_text_on_the_cards_of_its_own_theme() {
    for one in Accent::ALL {
        for (light, backs) in [
            (true, [LIGHT_CARD, LIGHT_PANEL]),
            (false, [DARK_CARD, DARK_PANEL]),
        ] {
            let swatch = one.swatch(light);
            for back in backs.into_iter().chain([swatch.selected]) {
                let said = contrast(swatch.accent, back);
                assert!(
                    said >= 4.5,
                    "{one:?} light={light} on {back:06X}: {said:.2}"
                );
            }
            let dim = contrast(swatch.dim, backs[0]);
            assert!(dim >= 3.0, "{one:?} light={light} dim: {dim:.2}");
        }
    }
}

#[test]
fn the_default_accent_is_the_one_the_panel_always_had() {
    assert_eq!(Accent::default(), Accent::Indigo);
    assert_eq!(
        Accent::Indigo.swatch(true),
        swatch(0x4F46E5, 0x6B63EA, 0xE9E9FB, 0xB4B1EC)
    );
    assert_eq!(
        Accent::Indigo.swatch(false),
        swatch(0xA5B4FC, 0x7C86C9, 0x282C46, 0x4A5085)
    );
}

#[test]
fn each_accent_answers_to_its_own_name() {
    let keys: Vec<_> = Accent::ALL.iter().map(|one| one.key()).collect();
    for (one, key) in Accent::ALL.iter().zip(&keys) {
        let back: Accent = serde_json::from_str(&format!("\"{key}\"")).expect("parses");
        assert_eq!(back, *one);
    }
    let mut unique = keys.clone();
    unique.dedup();
    assert_eq!(unique.len(), keys.len());
}

#[test]
fn the_sizes_grow_in_order_and_never_past_a_sixth() {
    let zooms: Vec<f32> = [
        TextSize::Small,
        TextSize::Normal,
        TextSize::Large,
        TextSize::Larger,
    ]
    .into_iter()
    .map(TextSize::zoom)
    .collect();
    assert!(zooms.windows(2).all(|pair| pair[0] < pair[1]), "{zooms:?}");
    assert!((TextSize::Normal.zoom() - 1.0).abs() < f32::EPSILON);
    assert!(
        zooms.iter().all(|one| (0.9..=1.17).contains(one)),
        "{zooms:?}"
    );
}

#[test]
fn a_closed_card_shows_one_two_or_three_lines() {
    assert_eq!(Density::Compact.shut_lines(), 1);
    assert_eq!(Density::Normal.shut_lines(), 2);
    assert_eq!(Density::Comfortable.shut_lines(), 3);
}

fn family(name: &str, mono: bool) -> Family {
    Family {
        name: name.to_owned(),
        local: name.to_owned(),
        mono,
        symbol: false,
    }
}

fn symbol(name: &str) -> Family {
    Family {
        symbol: true,
        ..family(name, false)
    }
}

fn here(families: Vec<Family>, system: Option<&str>) -> Installed {
    Installed {
        families,
        system: system.map(str::to_owned),
    }
}

fn windows_with(families: Vec<Family>, system: Option<&str>) -> Choices {
    let none = |_: &Path| false;
    choices(
        &WINDOWS,
        &here(families, system),
        Path::new("/fonts"),
        &none,
    )
}

fn ids(list: &[Offered]) -> Vec<&str> {
    list.iter().map(|one| one.id.as_str()).collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn a_legacy_font_is_offered_when_its_file_is_on_disk() {
    let dir = Path::new("/fonts");
    let only_avenir = |path: &Path| path.ends_with("Avenir Next.ttc");
    let offered = choices(&MAC, &Installed::default(), dir, &only_avenir);
    assert_eq!(ids(&offered.texts), ["avenir-next"]);
    assert_eq!(offered.text.label, "SF Pro");
    assert!(offered.codes.is_empty());
    assert_eq!(offered.accents.len(), Accent::ALL.len());
    assert_eq!(offered.accents[0].light, "#4F46E5");
    assert_eq!(offered.accents[0].dark, "#A5B4FC");
    assert_eq!(offered.accents[0].light_selected, "#E9E9FB");
    assert_eq!(offered.accents[0].dark_selected, "#282C46");
}

#[test]
fn a_legacy_font_is_offered_when_its_family_is_installed_without_the_file() {
    let offered = windows_with(
        vec![family("Calibri", false), family("Cascadia Mono", true)],
        None,
    );
    assert_eq!(ids(&offered.texts), ["calibri", "Cascadia Mono"]);
    assert_eq!(ids(&offered.codes), ["cascadia-mono"]);
}

#[test]
fn the_old_ids_still_resolve_to_their_families() {
    let windows = windows_with(
        vec![
            family("Segoe UI Variable Text", false),
            family("Calibri", false),
            family("Arial", false),
            family("Cascadia Mono", true),
        ],
        None,
    );
    assert_eq!(
        windows.text_family(Some("segoe-ui-variable")),
        "Segoe UI Variable Text"
    );
    assert_eq!(windows.text_family(Some("calibri")), "Calibri");
    assert_eq!(windows.text_family(Some("arial")), "Arial");
    assert_eq!(windows.code_family(Some("cascadia-mono")), "Cascadia Mono");
    let mac = choices(
        &MAC,
        &here(
            vec![family("Avenir Next", false), family(".SF NS Mono", true)],
            None,
        ),
        Path::new("/fonts"),
        &|_: &Path| false,
    );
    assert_eq!(mac.text_family(Some("avenir-next")), "Avenir Next");
}

#[test]
fn a_font_that_is_not_installed_or_unknown_falls_back_to_the_default() {
    let offered = windows_with(vec![family("Arial", false), family("Consolas", true)], None);
    assert_eq!(offered.text_family(Some("calibri")), "Segoe UI");
    assert_eq!(offered.text_family(Some("Comic Sans MS")), "Segoe UI");
    assert_eq!(offered.text_family(None), "Segoe UI");
    assert_eq!(offered.text_family(Some("arial")), "Arial");
    assert_eq!(offered.code_family(Some("cascadia-mono")), "Consolas");
    assert_eq!(offered.code_family(Some("nope")), "Consolas");
    assert_eq!(offered.code_family(None), "Consolas");
}

#[test]
fn the_code_list_has_only_monospaced_families_and_never_the_default_twice() {
    let offered = windows_with(
        vec![
            family("Consolas", true),
            family("Cascadia Mono", true),
            family("Fira Code", true),
            family("Arial", false),
        ],
        None,
    );
    assert_eq!(ids(&offered.codes), ["cascadia-mono", "Fira Code"]);
    assert!(
        offered
            .codes
            .iter()
            .all(|one| !one.family.eq_ignore_ascii_case("Consolas"))
    );
    assert_eq!(offered.code.family, "Consolas");
}

#[test]
fn symbol_and_dotted_families_are_never_offered() {
    let offered = windows_with(
        vec![
            symbol("Anything Flagged"),
            family(".SF NS Display", false),
            family("Marlett", false),
            family("Segoe MDL2 Assets", false),
            family("Segoe Fluent Icons", false),
            family("Webdings", false),
            family("Wingdings", false),
            family("Wingdings 2", false),
            family("Wingdings 3", false),
            family("Symbol", false),
            family("Segoe UI Symbol", false),
            family("Fira Code", true),
        ],
        None,
    );
    assert_eq!(ids(&offered.texts), ["Fira Code", "Segoe UI Symbol"]);
    assert_eq!(ids(&offered.codes), ["Fira Code"]);
    assert!(!offerable(&symbol("Fine Name")));
    assert!(!offerable(&family(".Hidden", false)));
    assert!(offerable(&family("Fine Name", false)));
}

#[test]
fn labels_are_localized_and_ids_stay_english_sorted_by_label() {
    let local = |name: &str, local: &str| Family {
        local: local.to_owned(),
        ..family(name, false)
    };
    let offered = windows_with(
        vec![
            local("Yu Mincho", "Zeta"),
            local("MS Gothic", "Mitad"),
            local("Arial Black", "Alfa"),
        ],
        None,
    );
    assert_eq!(
        ids(&offered.texts),
        ["Arial Black", "MS Gothic", "Yu Mincho"]
    );
    assert_eq!(offered.texts[1].label, "Mitad");
    assert_eq!(offered.texts[1].family, "MS Gothic");
    assert_eq!(offered.texts[1].css, "\"MS Gothic\"");
}

#[test]
fn a_family_is_found_by_either_name_without_regard_to_case() {
    let one = Family {
        local: "Mitad".to_owned(),
        ..family("Segoe UI", false)
    };
    let all = vec![one];
    assert!(installed("segoe ui", &all).is_some());
    assert!(installed("MITAD", &all).is_some());
    assert!(installed("Segoe", &all).is_none());
}

#[test]
fn with_no_choice_the_text_is_system_and_the_old_default_id_reads_as_system() {
    let offered = windows_with(vec![family("Segoe UI", false)], None);
    assert_eq!(offered.text.id, "");
    assert_eq!(offered.text.family, "Segoe UI");
    assert!(offered.plain_system);
    assert_eq!(offered.text_family(None), "Segoe UI");
    assert_eq!(offered.text_family(Some("")), "Segoe UI");
    let said = serde_json::to_value(&offered).expect("serializes");
    assert_eq!(said["plainSystem"], true);
    assert!(said["text"].get("family").is_none());
}

#[test]
fn an_installed_system_font_that_is_not_the_platform_one_becomes_the_default() {
    let offered = windows_with(
        vec![family("Segoe UI", false), family("Comic Sans MS", false)],
        Some("Comic Sans MS"),
    );
    assert!(!offered.plain_system);
    assert_eq!(offered.text.id, "");
    assert_eq!(offered.text.family, "Comic Sans MS");
    assert_eq!(offered.text.css, "\"Comic Sans MS\"");
    assert_eq!(offered.text_family(None), "Comic Sans MS");
    assert_eq!(offered.text_family(Some("unknown")), "Comic Sans MS");
    assert_eq!(offered.text_family(Some("Segoe UI")), "Segoe UI");
}

#[test]
fn a_system_font_that_is_missing_symbolic_or_segoe_keeps_the_platform_default() {
    let all = vec![family("Segoe UI", false), symbol("Odd Icons")];
    for system in [
        Some("Comic Sans MS"),
        Some("segoe ui"),
        Some("Odd Icons"),
        None,
    ] {
        let offered = windows_with(all.clone(), system);
        assert!(offered.plain_system, "{system:?}");
        assert_eq!(offered.text.family, "Segoe UI", "{system:?}");
        assert_eq!(offered.text.css, "\"Segoe UI\"", "{system:?}");
    }
}

#[test]
fn a_substitute_is_found_by_its_plain_key() {
    let entries = pairs(&[("MS Shell Dlg", "Microsoft Sans Serif")]);
    assert_eq!(
        substituted("MS Shell Dlg", &entries),
        "Microsoft Sans Serif"
    );
}

#[test]
fn a_substitute_may_carry_a_charset_in_its_key_and_its_value() {
    let entries = pairs(&[("Helv,0", "Arial,0")]);
    assert_eq!(substituted("Helv", &entries), "Arial");
}

#[test]
fn a_substitute_ignores_case_and_an_exact_key_beats_a_suffixed_one() {
    let entries = pairs(&[("ms shell dlg,0", "Suffixed"), ("MS Shell Dlg", "Exact")]);
    assert_eq!(substituted("ms SHELL dlg", &entries), "Exact");
    let only_suffixed = pairs(&[("ms shell dlg,0", "Suffixed")]);
    assert_eq!(substituted("MS Shell Dlg", &only_suffixed), "Suffixed");
}

#[test]
fn without_a_usable_substitute_the_face_is_its_own() {
    assert_eq!(substituted("Segoe UI", &[]), "Segoe UI");
    assert_eq!(
        substituted("Segoe UI", &pairs(&[("Arial", "Other")])),
        "Segoe UI"
    );
    assert_eq!(
        substituted("Segoe UI", &pairs(&[("Segoe UI", "")])),
        "Segoe UI"
    );
}

#[test]
fn a_css_family_is_quoted_and_escaped() {
    assert_eq!(css_of("Segoe UI"), "\"Segoe UI\"");
    assert_eq!(css_of("Odd\"Name"), "\"Odd\\\"Name\"");
    assert_eq!(css_of("Back\\slash"), "\"Back\\\\slash\"");
}

#[test]
fn the_fonts_offered_are_those_of_the_system_it_runs_on() {
    let here = fonts_here();
    if cfg!(target_os = "macos") {
        assert_eq!(here, MAC);
        assert_eq!(fonts_dir_here(), Path::new(MAC_DIR));
    } else {
        assert_eq!(here, WINDOWS);
        assert!(fonts_dir_here().ends_with("Fonts"));
    }
    let offered = choices_here();
    assert_eq!(offered.code.label, here.code.label);
}

#[test]
fn the_window_reads_the_selected_colours_in_its_own_case() {
    let said = serde_json::to_value(&choices_here().accents[0]).expect("serializes");
    assert_eq!(said["lightSelected"], "#E9E9FB");
    assert_eq!(said["darkSelected"], "#282C46");
}

#[test]
fn colours_are_written_as_the_web_writes_them() {
    assert_eq!(hex(0x4F46E5), "#4F46E5");
    assert_eq!(hex(0xFF00_0A0B), "#000A0B");
}

#[test]
fn the_list_density_shows_one_line_and_is_the_only_one_that_lists() {
    assert_eq!(Density::List.shut_lines(), 1);
    assert!(Density::List.lists());
    for one in [Density::Compact, Density::Normal, Density::Comfortable] {
        assert!(!one.lists(), "{one:?}");
    }
}

#[test]
fn each_panel_size_wants_its_width_and_its_height() {
    assert_eq!(PanelSize::default(), PanelSize::Normal);
    assert_eq!(PanelSize::Normal.wanted(), (480.0, Some(620.0)));
    assert_eq!(PanelSize::Large.wanted(), (560.0, Some(800.0)));
    assert_eq!(PanelSize::Tall.wanted(), (480.0, None));
}

#[test]
fn every_bubble_color_has_its_name() {
    assert_eq!(BubbleColor::Note.as_str(), "note");
    assert_eq!(BubbleColor::Panel.as_str(), "panel");
    assert_eq!(BubbleColor::Indigo.as_str(), "indigo");
    assert_eq!(BubbleColor::Mint.as_str(), "mint");
}

#[test]
fn every_bubble_shape_has_its_corner_and_only_the_pointed_one_points() {
    assert_eq!(BubbleShape::Straight.radius(), 3.0);
    assert_eq!(BubbleShape::Rounded.radius(), 14.0);
    assert_eq!(BubbleShape::Pointed.radius(), 12.0);
    assert!(BubbleShape::Pointed.points());
    assert!(!BubbleShape::Straight.points());
    assert!(!BubbleShape::Rounded.points());
}

#[test]
fn every_bubble_size_has_its_text_and_width_growing_together() {
    assert_eq!(BubbleSize::Small.font(), 12.0);
    assert_eq!(BubbleSize::Medium.font(), 13.0);
    assert_eq!(BubbleSize::Large.font(), 15.0);
    assert_eq!(BubbleSize::Small.width(), 300.0);
    assert_eq!(BubbleSize::Medium.width(), 340.0);
    assert_eq!(BubbleSize::Large.width(), 400.0);
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
#[test]
fn the_system_always_has_some_fonts_installed() {
    let here = installed_here();
    assert!(!here.families.is_empty());
    assert!(
        here.families.iter().any(|one| !one.name.is_empty()),
        "{:?}",
        here.families
    );
    assert_eq!(here.families.len(), families_here().len());
}

fn colors_of(text: &str) -> Colors {
    toml::from_str::<crate::Config>(text).expect("reads").colors
}

#[test]
fn a_hex_colour_reads_in_six_or_three_digits_in_any_case_and_trimmed() {
    assert_eq!(rgb_of("#FF8800"), Some(0xFF8800));
    assert_eq!(rgb_of("#ff8800"), Some(0xFF8800));
    assert_eq!(rgb_of("#f80"), Some(0xFF8800));
    assert_eq!(rgb_of("#F80"), Some(0xFF8800));
    assert_eq!(rgb_of("  #0a84ff \n"), Some(0x0A84FF));
    assert_eq!(rgb_of("#000"), Some(0));
}

#[test]
fn a_hex_colour_without_its_hash_or_with_the_wrong_digits_is_refused() {
    for bad in [
        "FF8800",
        "#FF8800FF",
        "#GG8800",
        "#12345",
        "#12",
        "#",
        "",
        "  ",
        "red",
        "##FF8800",
    ] {
        assert_eq!(rgb_of(bad), None, "{bad:?}");
    }
}

#[test]
fn a_config_without_colors_reads_the_default_ones() {
    let colors = colors_of("theme = \"dark\"\n");
    assert_eq!(colors, Colors::default());
    assert!(colors.is_plain());
}

#[test]
fn a_colour_that_is_not_a_hex_or_not_text_is_dropped_and_the_rest_is_kept() {
    let colors = colors_of(
        "[colors.light]\naccent = \"nope\"\ntext = 5\nbackground = \"#fff\"\ncard = \"#102030\"\n",
    );
    assert_eq!(colors.light.accent, None);
    assert_eq!(colors.light.text, None);
    assert_eq!(colors.light.background, Some(0xFFFFFF));
    assert_eq!(colors.light.card, Some(0x102030));
    assert!(colors.dark.is_plain());
}

#[test]
fn colors_of_the_wrong_shape_read_as_plain_and_leave_the_rest_of_the_config_alone() {
    for text in [
        "theme = \"dark\"\ncolors = 3\n",
        "theme = \"dark\"\n[colors]\nlight = \"x\"\ndark = 7\n",
    ] {
        let config: crate::Config = toml::from_str(text).expect("reads");
        assert_eq!(config.colors, Colors::default(), "{text}");
        assert_eq!(config.theme, crate::Theme::Dark, "{text}");
    }
}

#[test]
fn a_token_the_panel_does_not_know_is_ignored() {
    let colors = colors_of("[colors.dark]\nshadow = \"#123456\"\nborder = \"#654321\"\n");
    assert_eq!(colors.dark.border, Some(0x654321));
    assert_eq!(colors.dark.accent, None);
}

#[test]
fn a_plain_config_writes_no_colors_and_an_own_colour_is_written_in_uppercase() {
    let plain = toml::to_string(&crate::Config::default()).expect("writes");
    assert!(!plain.contains("colors"), "{plain}");
    let mine = crate::Config {
        colors: Colors {
            dark: Tokens {
                accent: Some(0xff8800),
                ..Tokens::default()
            },
            ..Colors::default()
        },
        ..crate::Config::default()
    };
    let text = toml::to_string(&mine).expect("writes");
    assert!(text.contains("accent = \"#FF8800\""), "{text}");
    assert!(!text.contains("light"), "{text}");
}

fn own(tokens: Tokens, light: bool) -> Colors {
    if light {
        Colors {
            light: tokens,
            ..Colors::default()
        }
    } else {
        Colors {
            dark: tokens,
            ..Colors::default()
        }
    }
}

#[test]
fn with_no_own_colours_the_palette_is_the_preset_of_the_accent() {
    for accent in Accent::ALL {
        for light in [true, false] {
            let preset = accent.swatch(light);
            let said = palette(accent, &Colors::default(), light, false);
            assert_eq!(
                (said.accent, said.dim, said.selected, said.edge),
                (preset.accent, preset.dim, preset.selected, preset.edge),
                "{accent:?} light={light}"
            );
            assert_eq!(
                (said.background, said.text, said.card, said.border),
                (None, None, None, None)
            );
        }
    }
}

#[test]
fn high_contrast_ignores_every_own_colour() {
    let all = Tokens {
        accent: Some(0x123456),
        background: Some(0x111111),
        text: Some(0x222222),
        card: Some(0x333333),
        border: Some(0x444444),
        highlight: Some(0x555555),
    };
    for light in [true, false] {
        let colors = Colors {
            light: all,
            dark: all,
        };
        let said = palette(Accent::Teal, &colors, light, true);
        let preset = Accent::Teal.swatch(light);
        assert_eq!(said.accent, preset.accent);
        assert_eq!(said.dim, preset.dim);
        assert_eq!(said.selected, preset.selected);
        assert_eq!(said.edge, preset.edge);
        assert_eq!(
            (said.background, said.text, said.card, said.border),
            (None, None, None, None)
        );
    }
}

#[test]
fn an_own_accent_is_mixed_with_the_own_background_or_else_the_default_surface() {
    let accent = 0xFF8800;
    let back = 0x202020;
    let with_back = palette(
        Accent::Indigo,
        &own(
            Tokens {
                accent: Some(accent),
                background: Some(back),
                ..Tokens::default()
            },
            true,
        ),
        true,
        false,
    );
    assert_eq!(with_back.accent, accent);
    assert_eq!(with_back.dim, mix(accent, back, 0.88));
    assert_eq!(with_back.selected, mix(accent, back, 0.08));
    assert_eq!(with_back.edge, mix(accent, back, 0.4));
    assert_eq!(with_back.background, Some(back));
    let bare = palette(
        Accent::Indigo,
        &own(
            Tokens {
                accent: Some(accent),
                ..Tokens::default()
            },
            true,
        ),
        true,
        false,
    );
    assert_eq!(bare.dim, mix(accent, LIGHT_SURFACE.background, 0.88));
    assert_eq!(bare.background, None);
}

#[test]
fn an_own_highlight_wins_over_the_derived_one() {
    let said = palette(
        Accent::Indigo,
        &own(
            Tokens {
                accent: Some(0xFF8800),
                highlight: Some(0x123456),
                ..Tokens::default()
            },
            false,
        ),
        false,
        false,
    );
    assert_eq!(said.selected, 0x123456);
    assert_eq!(said.accent, 0xFF8800);
    let alone = palette(
        Accent::Indigo,
        &own(
            Tokens {
                highlight: Some(0x123456),
                ..Tokens::default()
            },
            false,
        ),
        false,
        false,
    );
    assert_eq!(alone.selected, 0x123456);
    assert_eq!(alone.accent, Accent::Indigo.swatch(false).accent);
}

#[test]
fn the_colours_of_the_other_mode_do_not_leak() {
    let tokens = Tokens {
        accent: Some(0xFF8800),
        background: Some(0x010101),
        text: Some(0x020202),
        card: Some(0x030303),
        border: Some(0x040404),
        highlight: Some(0x050505),
    };
    let dark_only = own(tokens, false);
    let said = palette(Accent::Blue, &dark_only, true, false);
    let preset = Accent::Blue.swatch(true);
    assert_eq!(said.accent, preset.accent);
    assert_eq!(said.selected, preset.selected);
    assert_eq!(said.background, None);
    assert_eq!(said.border, None);
}

#[test]
fn mixing_at_the_ends_gives_one_colour_or_the_other_and_clamps() {
    assert_eq!(mix(0x102030, 0xA0B0C0, 1.0), 0x102030);
    assert_eq!(mix(0x102030, 0xA0B0C0, 0.0), 0xA0B0C0);
    assert_eq!(mix(0x102030, 0xA0B0C0, 7.0), 0x102030);
    assert_eq!(mix(0x102030, 0xA0B0C0, -3.0), 0xA0B0C0);
    assert_eq!(mix(0x000000, 0xFFFFFF, 0.5), 0x808080);
}

#[test]
fn the_contrast_runs_from_one_to_twenty_one_and_is_symmetric() {
    assert!((contrast(0x000000, 0xFFFFFF) - 21.0).abs() < 1e-9);
    assert!((contrast(0xFFFFFF, 0x000000) - 21.0).abs() < 1e-9);
    assert!((contrast(0x336699, 0x336699) - 1.0).abs() < 1e-9);
    let (a, b) = (0x4F46E5, 0xF7F8FB);
    assert!((contrast(a, b) - contrast(b, a)).abs() < 1e-12);
}

#[test]
fn the_defaults_never_warn_every_preset_accent_reads_on_the_default_surfaces() {
    for accent in Accent::ALL {
        for light in [true, false] {
            let surface = surface(light);
            let said = palette(accent, &Colors::default(), light, false);
            for (what, ink, back) in [
                ("text/background", surface.text, surface.background),
                ("text/card", surface.text, surface.card),
                ("text/highlight", surface.text, said.selected),
                ("accent/card", said.accent, surface.card),
                ("accent/highlight", said.accent, said.selected),
            ] {
                let ratio = contrast(ink, back);
                assert!(
                    ratio >= READABLE,
                    "{accent:?} light={light} {what}: {ratio:.2}"
                );
            }
        }
    }
}

#[test]
fn the_default_surfaces_are_the_ones_the_panel_theme_paints() {
    let slint = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../cp-panel/ui/theme.slint"),
    )
    .expect("the theme is there");
    let line = |name: &str| {
        slint
            .lines()
            .find(|one| one.contains(&format!("property <color> {name}:")))
            .unwrap_or_else(|| panic!("{name} is not in the theme"))
            .to_owned()
    };
    for (name, light, dark) in [
        ("panel", LIGHT_SURFACE.background, DARK_SURFACE.background),
        ("card", LIGHT_SURFACE.card, DARK_SURFACE.card),
        ("body", LIGHT_SURFACE.text, DARK_SURFACE.text),
        ("panel-border", LIGHT_SURFACE.border, DARK_SURFACE.border),
    ] {
        let said = line(name);
        assert!(
            said.contains(&format!("light ? {} : {}", hex(light), hex(dark))),
            "{said}"
        );
    }
}

#[test]
fn an_own_orange_accent_on_dark_gives_these_exact_colours() {
    let said = palette(
        Accent::Indigo,
        &own(
            Tokens {
                accent: Some(0xFF8800),
                ..Tokens::default()
            },
            false,
        ),
        false,
        false,
    );
    assert_eq!(
        (said.accent, said.dim, said.selected, said.edge),
        (0xFF8800, 0xBA680D, 0x312827, 0x6A421C)
    );
}

#[test]
fn the_kind_colours_follow_how_light_the_own_cards_are_not_the_mode() {
    let white_cards = Colors {
        dark: Tokens {
            card: Some(0xFFFFFF),
            ..Tokens::default()
        },
        light: Tokens {
            card: Some(0x14161C),
            ..Tokens::default()
        },
    };
    assert!(palette(Accent::Indigo, &white_cards, false, false).light_ground);
    assert!(!palette(Accent::Indigo, &white_cards, true, false).light_ground);
    assert!(!palette(Accent::Indigo, &white_cards, false, true).light_ground);
    assert!(palette(Accent::Indigo, &white_cards, true, true).light_ground);
    let plain = Colors::default();
    assert!(palette(Accent::Indigo, &plain, true, false).light_ground);
    assert!(!palette(Accent::Indigo, &plain, false, false).light_ground);
    let only_ground = Colors {
        dark: Tokens {
            background: Some(0xF3EFE6),
            ..Tokens::default()
        },
        ..Colors::default()
    };
    assert!(!palette(Accent::Indigo, &only_ground, false, false).light_ground);
}

#[test]
fn a_colour_reads_light_when_dark_text_reads_better_on_it() {
    assert!(reads_light(0xFFFFFF));
    assert!(reads_light(LIGHT_SURFACE.card));
    assert!(!reads_light(0x000000));
    assert!(!reads_light(DARK_SURFACE.card));
}

#[test]
fn colors_written_as_arrays_are_refused_and_not_read_by_position() {
    let light: crate::Config =
        toml::from_str("theme = \"dark\"\n[colors]\nlight = [\"#FF0000\", \"#00FF00\"]\n")
            .expect("reads");
    assert_eq!(light.colors.light, Tokens::default());
    assert_eq!(light.theme, crate::Theme::Dark);
    let whole: crate::Config =
        toml::from_str("theme = \"dark\"\ncolors = [{ accent = \"#FF0000\" }, {}]\n")
            .expect("reads");
    assert_eq!(whole.colors, Colors::default());
    assert_eq!(whole.theme, crate::Theme::Dark);
}

#[test]
fn a_colour_side_written_as_an_array_does_not_spoil_the_other_side() {
    let colors =
        colors_of("[colors]\nlight = [\"#FF0000\"]\n[colors.dark]\nborder = \"#654321\"\n");
    assert_eq!(colors.light, Tokens::default());
    assert_eq!(colors.dark.border, Some(0x654321));
}

#[test]
fn colors_in_json_still_read_as_objects() {
    let colors: Colors =
        serde_json::from_str(r##"{"light":{"accent":"#FF0000"}}"##).expect("reads");
    assert_eq!(colors.light.accent, Some(0xFF0000));
}
