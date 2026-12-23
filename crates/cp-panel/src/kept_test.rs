use super::*;
use crate::tongues::{en, es};

fn config(locale: Option<&str>, theme: cp_config::Theme, hides: bool) -> cp_config::Config {
    cp_config::Config {
        locale: locale.map(str::to_owned),
        theme,
        hides_when_left: hides,
        ..cp_config::Config::default()
    }
}

fn family(name: &str, mono: bool) -> cp_config::look::Family {
    cp_config::look::Family {
        name: name.to_owned(),
        local: name.to_owned(),
        mono,
        symbol: false,
    }
}

fn fonts() -> cp_config::look::Choices {
    cp_config::look::choices(
        &cp_config::look::fonts_here(),
        &cp_config::look::Installed::default(),
        std::path::Path::new("/fonts"),
        &|_: &std::path::Path| false,
    )
}

#[test]
fn an_explicit_theme_beats_the_system_and_system_follows_it() {
    assert!(light_for(cp_config::Theme::Light, false));
    assert!(!light_for(cp_config::Theme::Dark, true));
    assert!(light_for(cp_config::Theme::System, true));
    assert!(!light_for(cp_config::Theme::System, false));
}

#[test]
fn without_a_config_the_panel_follows_the_system_and_hides_when_left() {
    let kept = resolve(None, &fonts());
    assert!(kept.light(true));
    assert!(!kept.light(false));
    assert!(kept.hides);
}

#[test]
fn a_config_decides_language_theme_and_hiding_in_one_go() {
    let kept = resolve(
        Some(&config(Some("en-US"), cp_config::Theme::Dark, false)),
        &fonts(),
    );
    assert_eq!(
        kept,
        Kept {
            language: en(),
            theme: cp_config::Theme::Dark,
            hides: false,
            one_click: true,
            where_left: false,
            private_for: cp_config::PrivateFor::TwelveHours,
            thumbs: cp_config::ThumbQuality::Medium,
            look: Look::default(),
            chips: Chips::default(),
        }
    );
    assert!(
        !kept.light(true),
        "a chosen dark stays dark on a light system"
    );
    let kept = resolve(
        Some(&config(Some("es-CL"), cp_config::Theme::Light, true)),
        &fonts(),
    );
    assert_eq!(kept.language, es());
    assert!(
        kept.light(false),
        "a chosen light stays light on a dark system"
    );
    assert!(kept.hides);
}

#[test]
fn the_shelf_hands_out_what_was_last_set_across_clones() {
    let one = Shelf::new(resolve(None, &fonts()), fonts());
    let other = one.clone();
    let wanted = Kept {
        language: en(),
        theme: cp_config::Theme::Light,
        hides: false,
        one_click: true,
        where_left: true,
        private_for: cp_config::PrivateFor::TwelveHours,
        thumbs: cp_config::ThumbQuality::High,
        look: Look {
            accent: cp_config::Accent::Rose,
            ..Look::default()
        },
        chips: Chips {
            by_hand: true,
            order: vec!["#work".into(), "text".into()],
            hidden: vec!["image".into()],
            own: vec!["Ideas".into()],
        },
    };
    other.set(wanted.clone());
    let system = crate::here::system_wants_contrast();
    assert_eq!(one.get(), wanted.following(system));
}

#[test]
fn renewing_reads_what_the_settings_say_now() {
    let dir = tempfile::tempdir().expect("dir");
    let shelf = Shelf::new(resolve(None, &fonts()), fonts());
    let written = config(Some("en-GB"), cp_config::Theme::Dark, false);
    cp_config::write(&cp_config::at(dir.path()), &written).expect("written");
    let kept = shelf.renew_from(Some(dir.path()));
    assert_eq!(kept, resolve(Some(&written), &fonts()));
    let system = crate::here::system_wants_contrast();
    assert_eq!(
        shelf.get(),
        kept.following(system),
        "the shelf holds what was just read"
    );
}

#[test]
fn with_nowhere_to_read_from_the_defaults_rule() {
    assert_eq!(read_from(None, &fonts()), resolve(None, &fonts()));
}

#[test]
fn without_a_config_the_panel_looks_as_it_always_did() {
    let look = resolve(None, &fonts()).look;
    assert_eq!(look.size, cp_config::TextSize::Normal);
    assert_eq!(look.density, cp_config::Density::Normal);
    assert_eq!(look.accent, cp_config::Accent::Indigo);
    assert_eq!(look.font, cp_config::look::fonts_here().text.family);
    assert_eq!(look.mono, cp_config::look::fonts_here().code.family);
}

#[test]
fn the_look_chosen_reaches_the_panel_and_a_missing_font_does_not() {
    let chosen = cp_config::Config {
        text_size: cp_config::TextSize::Larger,
        density: cp_config::Density::Comfortable,
        accent: cp_config::Accent::Teal,
        font: Some("avenir-next".into()),
        code_font: Some("sf-mono".into()),
        ..cp_config::Config::default()
    };
    let installed = cp_config::look::Installed {
        families: vec![family("Avenir Next", false)],
        system: None,
    };
    let offered = cp_config::look::choices(
        &cp_config::look::MAC,
        &installed,
        std::path::Path::new("/fonts"),
        &|_: &std::path::Path| false,
    );
    let look = look_of(&chosen, &offered);
    assert_eq!(look.size, cp_config::TextSize::Larger);
    assert_eq!(look.density, cp_config::Density::Comfortable);
    assert_eq!(look.accent, cp_config::Accent::Teal);
    assert_eq!(look.font, "Avenir Next");
    assert_eq!(look.mono, "Menlo");
}

#[test]
fn an_old_font_id_and_an_installed_family_both_reach_the_panel() {
    let installed = cp_config::look::Installed {
        families: vec![
            family("Calibri", false),
            family("Fira Code", true),
            family("Comic Sans MS", false),
        ],
        system: None,
    };
    let offered = cp_config::look::choices(
        &cp_config::look::WINDOWS,
        &installed,
        std::path::Path::new("/fonts"),
        &|_: &std::path::Path| false,
    );
    let old = cp_config::Config {
        font: Some("calibri".into()),
        ..cp_config::Config::default()
    };
    assert_eq!(look_of(&old, &offered).font, "Calibri");
    let any = cp_config::Config {
        font: Some("Comic Sans MS".into()),
        code_font: Some("Fira Code".into()),
        ..cp_config::Config::default()
    };
    let look = look_of(&any, &offered);
    assert_eq!(look.font, "Comic Sans MS");
    assert_eq!(look.mono, "Fira Code");
    let gone = cp_config::Config {
        font: Some("Papyrus".into()),
        code_font: Some("Papyrus".into()),
        ..cp_config::Config::default()
    };
    let look = look_of(&gone, &offered);
    assert_eq!(look.font, "Segoe UI");
    assert_eq!(look.mono, "Consolas");
}

#[test]
fn a_system_font_other_than_the_platform_one_is_what_no_choice_reads_as() {
    let installed = cp_config::look::Installed {
        families: vec![family("Comic Sans MS", false)],
        system: Some("Comic Sans MS".into()),
    };
    let offered = cp_config::look::choices(
        &cp_config::look::WINDOWS,
        &installed,
        std::path::Path::new("/fonts"),
        &|_: &std::path::Path| false,
    );
    let look = look_of(&cp_config::Config::default(), &offered);
    assert_eq!(look.font, "Comic Sans MS");
    assert_eq!(look.mono, "Consolas");
}

#[test]
fn a_config_with_a_look_is_read_from_the_file() {
    let dir = tempfile::tempdir().expect("a folder");
    let chosen = cp_config::Config {
        accent: cp_config::Accent::Amber,
        density: cp_config::Density::Compact,
        ..cp_config::Config::default()
    };
    cp_config::write(&cp_config::at(dir.path()), &chosen).expect("writes");
    let look = read_from(Some(dir.path()), &fonts()).look;
    assert_eq!(look.accent, cp_config::Accent::Amber);
    assert_eq!(look.density, cp_config::Density::Compact);
}

#[test]
fn without_a_config_a_single_click_pastes() {
    assert!(resolve(None, &fonts()).one_click);
}

#[test]
fn a_single_click_in_the_config_makes_one_click_paste() {
    let with = |paste_with| cp_config::Config {
        paste_with,
        ..cp_config::Config::default()
    };
    assert!(resolve(Some(&with(cp_config::PasteWith::SingleClick)), &fonts()).one_click);
    assert!(!resolve(Some(&with(cp_config::PasteWith::DoubleClick)), &fonts()).one_click);
}

#[test]
fn the_panel_opens_where_it_was_left_only_when_asked() {
    let with = |opens_at| cp_config::Config {
        opens_at,
        ..cp_config::Config::default()
    };
    assert!(!resolve(None, &fonts()).where_left);
    assert!(resolve(Some(&with(cp_config::OpensAt::WhereLeft)), &fonts()).where_left);
    assert!(!resolve(Some(&with(cp_config::OpensAt::Newest)), &fonts()).where_left);
}

#[test]
fn the_panel_size_and_the_contrast_chosen_reach_the_panel() {
    let chosen = cp_config::Config {
        panel_size: cp_config::PanelSize::Tall,
        high_contrast: true,
        ..cp_config::Config::default()
    };
    let look = look_of(&chosen, &fonts());
    assert_eq!(look.panel_size, cp_config::PanelSize::Tall);
    assert!(look.contrast);
    let plain = look_of(&cp_config::Config::default(), &fonts());
    assert_eq!(plain.panel_size, cp_config::PanelSize::Normal);
    assert!(!plain.contrast);
}

#[test]
fn a_contrast_theme_of_the_system_raises_the_contrast_until_it_goes() {
    let plain = resolve(None, &fonts());
    let raised = plain.clone().following(true);
    assert!(raised.look.contrast);
    assert_eq!(raised.following(false), plain);
}

#[test]
fn the_contrast_someone_chose_stays_when_the_system_theme_goes() {
    let chosen = cp_config::Config {
        high_contrast: true,
        ..cp_config::Config::default()
    };
    let kept = resolve(Some(&chosen), &fonts());
    assert_eq!(kept.clone().following(true).following(false), kept);
    assert!(kept.look.contrast);
}

#[test]
fn the_bubble_is_off_by_default_on_macos_and_on_elsewhere() {
    let on = !cfg!(target_os = "macos");
    assert_eq!(Bubble::default().on, on);
    assert_eq!(Bubble::default().color, cp_config::BubbleColor::Panel);
    assert_eq!(Bubble::default().shape, cp_config::BubbleShape::Pointed);
    assert_eq!(Bubble::default().size, cp_config::BubbleSize::Medium);
    assert_eq!(
        look_of(&cp_config::Config::default(), &fonts()).bubble.on,
        on
    );
    assert_eq!(resolve(None, &fonts()).look.bubble.on, on);
}

#[test]
fn the_look_carries_the_bubble_choice() {
    let chosen = cp_config::Config {
        bubble: false,
        bubble_color: cp_config::BubbleColor::Mint,
        bubble_shape: cp_config::BubbleShape::Straight,
        bubble_size: cp_config::BubbleSize::Large,
        ..cp_config::Config::default()
    };
    let bubble = look_of(&chosen, &fonts()).bubble;
    assert!(!bubble.on);
    assert_eq!(bubble.color, cp_config::BubbleColor::Mint);
    assert_eq!(bubble.shape, cp_config::BubbleShape::Straight);
    assert_eq!(bubble.size, cp_config::BubbleSize::Large);
}

#[test]
fn private_items_last_twelve_hours_unless_a_span_is_chosen() {
    assert_eq!(
        resolve(Some(&cp_config::Config::default()), &fonts()).private_for,
        cp_config::PrivateFor::TwelveHours
    );
    assert_eq!(
        resolve(None, &fonts()).private_for,
        cp_config::PrivateFor::TwelveHours
    );
    let chosen = cp_config::Config {
        private_for: Some(cp_config::PrivateFor::UntilClosed),
        ..cp_config::Config::default()
    };
    assert_eq!(
        resolve(Some(&chosen), &fonts()).private_for,
        cp_config::PrivateFor::UntilClosed
    );
}

#[test]
fn the_chips_come_from_the_settings_as_they_were_kept() {
    let config = cp_config::Config {
        chips_order: cp_config::ChipsOrder::ByHand,
        chips: vec!["#work".into(), "link".into()],
        hidden_chips: vec!["image".into()],
        own_tags: vec!["Ideas".into()],
        ..cp_config::Config::default()
    };
    let kept = resolve(Some(&config), &fonts());
    assert!(kept.chips.by_hand);
    assert_eq!(kept.chips.order, vec!["#work", "link"]);
    assert_eq!(kept.chips.hidden, vec!["image"]);
    assert_eq!(kept.chips.own, vec!["Ideas"]);
    assert_eq!(resolve(None, &fonts()).chips, Chips::default());
}

#[test]
fn the_look_carries_the_own_colours_of_the_config() {
    assert!(
        look_of(&cp_config::Config::default(), &fonts())
            .colors
            .is_plain()
    );
    let colors = cp_config::look::Colors {
        light: cp_config::look::Tokens {
            card: Some(0x102030),
            ..cp_config::look::Tokens::default()
        },
        ..cp_config::look::Colors::default()
    };
    let chosen = cp_config::Config {
        colors,
        ..cp_config::Config::default()
    };
    assert_eq!(look_of(&chosen, &fonts()).colors, colors);
}
