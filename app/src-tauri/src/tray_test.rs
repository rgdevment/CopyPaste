use super::{IDS, language_for, private_on, shows_panel, tip_of, worded, words};
use cp_core::language::Language;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent, TrayIconId};
use tauri::{PhysicalPosition, PhysicalSize, Rect};

fn code_for(locale: &str) -> &'static str {
    language_for(Some(locale)).code()
}

fn spoken(code: &str) -> Language {
    Language::for_locale(code)
}
use tauri::image::Image;

const WINDOWS: &[u8] = include_bytes!("../icons/tray/windows-32.png");
const MACOS: &[u8] = include_bytes!("../icons/tray/macos@2x.png");

fn ink(png: &[u8]) -> (u32, usize) {
    let art = Image::from_bytes(png).expect("the icon is a png");
    let pixels = art.rgba();
    let (sum, seen) = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .fold((0u64, 0usize), |(sum, seen), px| {
            if px[3] < 128 {
                return (sum, seen);
            }
            let grey = (px[0] as u64 * 299 + px[1] as u64 * 587 + px[2] as u64 * 114) / 1000;
            (sum + grey, seen + 1)
        });
    assert!(seen > 0, "the icon is transparent through and through");
    ((sum / seen as u64) as u32, seen)
}

#[test]
fn the_bar_icon_on_macos_is_pale_because_the_system_paints_it_itself() {
    let (grey, _) = ink(MACOS);
    assert!(grey > 200, "the macOS template has to be pale: {grey}");
}

#[test]
fn only_a_locale_that_starts_with_es_gets_spanish() {
    assert_eq!(code_for("en"), "en");
    assert_eq!(code_for("en-GB"), "en");
    assert_eq!(code_for("es"), "es");
    assert_eq!(code_for("es-CL"), "es");
    assert_eq!(code_for("ES-mx"), "es");
    assert_eq!(code_for("pt-BR"), "en");
    assert_eq!(code_for("fr"), "en");
    assert_eq!(code_for("de-DE"), "en");
}

#[test]
fn the_windows_icon_is_dark_enough_for_a_light_bar() {
    let (grey, seen) = ink(WINDOWS);
    assert!(seen > 64, "the Windows icon has hardly any ink: {seen}");
    assert!(grey < 200, "on a light bar it would not show: {grey}");
}

#[cfg(target_os = "windows")]
#[test]
fn the_small_windows_icon_is_dark_enough_for_a_light_bar_at_every_scale() {
    for dpi in [96, 120, 144, 192] {
        let (small, _) = cp_win_sys::badge::sides(dpi);
        let (side, png) = cp_win_sys::badge::pick(crate::looks::BADGE, small).expect("a frame");
        assert_eq!(
            side, small,
            "the tray at {dpi} dpi would be scaled from {side} px"
        );
        let (grey, seen) = ink(png);
        let least = (small * small / 4) as usize;
        assert!(
            seen > least,
            "the {small} px icon has hardly any ink: {seen}"
        );
        assert!(
            grey < 200,
            "on a light bar the {small} px icon would not show: {grey}"
        );
    }
}

#[test]
fn the_words_come_in_the_order_the_menu_was_built() {
    for language in [spoken("es"), Language::EN] {
        let said = worded(language);
        assert_eq!(said.len(), 4, "reword zips these against the live items");
        assert!(
            said[0].to_lowercase().contains("panel"),
            "the first item shows the panel: {}",
            said[0]
        );
        assert!(
            said[2].to_lowercase().contains("panel"),
            "the third item restarts it: {}",
            said[2]
        );
        assert!(
            said[3].to_lowercase().contains("copanda"),
            "the last one leaves: {}",
            said[3]
        );
    }
}

#[test]
fn the_two_tongues_say_different_things_item_by_item() {
    let es = worded(spoken("es"));
    let en = worded(Language::EN);
    for (one, other) in es.iter().zip(en.iter()) {
        assert_ne!(one, other, "«{one}» was left untranslated");
    }
}

#[test]
fn chinese_is_used_by_the_menu_and_every_trouble_tip() {
    assert_eq!(code_for("zh-CN"), "zh-Hans");
    assert_eq!(
        worded(spoken("zh-Hans")),
        ["显示面板", "设置…", "重启面板", "退出 CoPanda"]
    );
    for trouble in cp_core::trouble::ALL {
        let zh = trouble.worded_in(spoken("zh-Hans"));
        assert!(!zh.is_empty());
        assert_ne!(zh, trouble.worded_in(Language::EN));
        assert_ne!(zh, trouble.worded_in(spoken("es")));
    }
}

#[test]
fn traditional_chinese_is_used_by_the_menu_and_every_trouble_tip() {
    for locale in ["zh-TW", "zh-HK", "zh-MO", "zh-Hant-CN"] {
        assert_eq!(code_for(locale), "zh-Hant");
    }
    assert_eq!(
        worded(spoken("zh-Hant")),
        ["顯示面板", "設定…", "重新啟動面板", "結束 CoPanda"]
    );
    for trouble in cp_core::trouble::ALL {
        let said = trouble.worded_in(spoken("zh-Hant"));
        assert!(!said.is_empty());
        assert_ne!(said, trouble.worded_in(Language::EN));
        assert_ne!(said, trouble.worded_in(spoken("es")));
    }
}

fn click(button: MouseButton, button_state: MouseButtonState) -> TrayIconEvent {
    TrayIconEvent::Click {
        id: TrayIconId::new("copypaste"),
        position: PhysicalPosition::new(0.0, 0.0),
        rect: Rect {
            position: PhysicalPosition::new(0.0, 0.0).into(),
            size: PhysicalSize::new(16, 16).into(),
        },
        button,
        button_state,
    }
}

#[test]
fn the_menu_ids_line_up_one_to_one_with_the_words_and_never_repeat() {
    assert_eq!(IDS.len(), worded(Language::EN).len());
    for (at, id) in IDS.iter().enumerate() {
        assert!(!IDS[..at].contains(id), "«{id}» is used twice");
    }
}

#[test]
fn only_a_left_button_release_on_the_icon_shows_the_panel() {
    assert!(shows_panel(&click(MouseButton::Left, MouseButtonState::Up)));
    assert!(!shows_panel(&click(
        MouseButton::Left,
        MouseButtonState::Down
    )));
    assert!(!shows_panel(&click(
        MouseButton::Right,
        MouseButtonState::Up
    )));
    assert!(!shows_panel(&click(
        MouseButton::Middle,
        MouseButtonState::Up
    )));
}

#[cfg(target_os = "windows")]
#[test]
fn the_taskbar_guid_is_set_and_differs_from_the_other_build_profile() {
    use super::windows_icon::GUID;
    #[cfg(debug_assertions)]
    const OTHER: u128 = 0xa049_0bd6_732c_4bf4_a770_796c_6dbc_850a;
    #[cfg(not(debug_assertions))]
    const OTHER: u128 = 0x904b_90f8_d88b_4ff1_9df1_9704_d7c2_fe43;
    assert_ne!(GUID, 0);
    assert_ne!(GUID, OTHER);
}

#[cfg(target_os = "windows")]
#[test]
fn changing_the_tip_the_words_or_forgetting_does_nothing_when_no_icon_was_raised() {
    use super::windows_icon::{forget, retip, reword, show_private};
    retip("CoPanda: something");
    reword(worded(Language::EN), "Keep private windows");
    show_private(true);
    show_private(false);
    forget();
    forget();
}

#[cfg(target_os = "windows")]
#[test]
fn the_tray_crate_built_here_is_the_one_tauri_listens_to() {
    let click = tray_icon::TrayIconEvent::Click {
        id: tray_icon::TrayIconId::new(super::windows_icon::ID),
        position: tray_icon::dpi::PhysicalPosition::new(0.0, 0.0),
        rect: tray_icon::Rect::default(),
        button: tray_icon::MouseButton::Left,
        button_state: tray_icon::MouseButtonState::Up,
    };
    let heard: TrayIconEvent = click.into();
    assert!(shows_panel(&heard));
    assert_eq!(heard.id(), super::windows_icon::ID);

    let picked = tray_icon::menu::MenuEvent {
        id: tray_icon::menu::MenuId::new(IDS[0]),
    };
    let heard: tauri::menu::MenuEvent = picked.into();
    assert_eq!(heard.id().as_ref(), IDS[0]);
}

fn asking(on: bool) -> cp_config::Config {
    cp_config::Config {
        keeps_private_windows: on,
        ..cp_config::Config::default()
    }
}

#[test]
fn the_tip_is_just_the_name_when_nothing_is_on_and_nothing_is_wrong() {
    assert_eq!(tip_of(None, false, spoken("en")), "CoPanda");
}

#[test]
fn the_tip_says_private_windows_are_kept_only_when_they_are() {
    let en = spoken("en");
    assert_eq!(
        tip_of(None, true, en),
        format!("CoPanda · {}", en.say(words::PRIVATE_TIP))
    );
    assert!(!tip_of(None, false, en).contains(en.say(words::PRIVATE_TIP)));
}

#[test]
fn the_tip_adds_the_trouble_after_everything_else() {
    let en = spoken("en");
    let trouble = cp_core::trouble::Trouble::ClipboardDenied;
    assert_eq!(
        tip_of(Some(trouble), false, en),
        format!("CoPanda: {}", trouble.worded_in(en))
    );
    assert_eq!(
        tip_of(Some(trouble), true, en),
        format!(
            "CoPanda · {}: {}",
            en.say(words::PRIVATE_TIP),
            trouble.worded_in(en)
        )
    );
}

#[test]
fn the_tip_speaks_the_language_it_is_given() {
    let es = spoken("es");
    assert!(tip_of(None, true, es).contains(es.say(words::PRIVATE_TIP)));
    assert_ne!(tip_of(None, true, es), tip_of(None, true, spoken("en")));
}

#[test]
fn private_windows_count_as_on_only_with_a_config_that_asks_and_only_on_windows() {
    assert!(!private_on(None));
    assert!(!private_on(Some(&asking(false))));
    assert_eq!(private_on(Some(&asking(true))), cfg!(target_os = "windows"));
}
