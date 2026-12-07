use super::{language_for, worded};
use cp_core::language::Language;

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
