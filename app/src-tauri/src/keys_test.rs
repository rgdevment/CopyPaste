use super::*;

const EVERY_SPARE: [&[&str]; 3] = [SPARE, PLAIN_SPARE, FORMS_SPARE];

fn every_spare() -> impl Iterator<Item = &'static &'static str> {
    EVERY_SPARE.into_iter().flatten()
}

#[test]
fn what_the_settings_file_ships_with_is_a_combination_the_system_knows() {
    for role in Role::ALL {
        assert!(
            role.of(&Config::default()).parse::<Shortcut>().is_ok(),
            "{role:?}"
        );
    }
}

#[test]
fn each_shortcut_reads_and_writes_its_own_line_of_the_settings() {
    let mut config = Config::default();
    for role in Role::ALL {
        assert_eq!(role.of(&config), role.of(&Config::default()));
        role.set(&mut config, format!("Ctrl+Alt+F{}", role as u8 + 1));
    }
    assert_eq!(config.shortcut, "Ctrl+Alt+F1");
    assert_eq!(config.plain_shortcut, "Ctrl+Alt+F2");
    assert_eq!(config.forms_shortcut, "Ctrl+Alt+F3");
}

#[test]
fn the_window_names_each_shortcut_the_way_the_settings_spell_it() {
    let roles: Vec<Role> =
        serde_json::from_str(r#"["panel","plain","forms"]"#).expect("names it knows");
    assert_eq!(roles, Role::ALL);
    assert_eq!(Role::default(), Role::Panel);
}

#[test]
fn every_spare_list_starts_with_the_shortcut_it_ships_with() {
    for role in Role::ALL {
        assert_eq!(
            role.spare().first(),
            Some(&role.of(&Config::default())),
            "{role:?}"
        );
    }
}

#[test]
fn a_combination_nobody_could_press_is_refused_before_the_system_sees_it() {
    assert!("".parse::<Shortcut>().is_err());
    assert!("Ctrl+".parse::<Shortcut>().is_err());
}

#[test]
fn nothing_is_bound_until_the_system_says_yes() {
    let bound = Bound::default();
    assert!(bound.0.lock().expect("unpoisoned").is_empty());
}

#[test]
fn every_spare_combination_is_one_the_system_can_be_asked_for() {
    assert!(EVERY_SPARE.iter().all(|one| !one.is_empty()));
    for said in every_spare() {
        assert!(
            said.parse::<Shortcut>().is_ok(),
            "«{said}» would be dropped in silence"
        );
    }
}

#[test]
fn the_spare_list_spells_its_modifiers_the_way_the_picker_does() {
    for said in every_spare() {
        let parts: Vec<&str> = said.split('+').collect();
        let order = ["Ctrl", "Alt", "Shift", "Cmd"];
        let mut seen = 0;
        for part in &parts[..parts.len() - 1] {
            let at = order
                .iter()
                .position(|one| one == part)
                .unwrap_or_else(|| panic!("«{part}» is not a modifier the picker emits"));
            assert!(at >= seen, "«{said}» is spelled out of the picker's order");
            seen = at;
        }
    }
}

#[test]
fn no_two_spare_entries_are_the_same_combination_spelled_differently() {
    for list in EVERY_SPARE {
        let parsed: Vec<Shortcut> = list
            .iter()
            .filter_map(|said| said.parse::<Shortcut>().ok())
            .collect();
        for (at, one) in parsed.iter().enumerate() {
            for other in &parsed[at + 1..] {
                assert_ne!(one, other, "one combination is offered twice");
            }
        }
    }
}

#[cfg(target_os = "macos")]
const SPOKEN_FOR: &[&str] = &[
    "Shift+Cmd+V",
    "Alt+Shift+Cmd+V",
    "Alt+Cmd+V",
    "Cmd+Space",
    "Alt+Cmd+Space",
    "Ctrl+Space",
    "Ctrl+Alt+Space",
    "Ctrl+Cmd+Space",
];
#[cfg(not(target_os = "macos"))]
const SPOKEN_FOR: &[&str] = &[
    "Ctrl+Shift+V",
    "Ctrl+Alt+C",
    "Ctrl+Shift+C",
    "Ctrl+Shift+Space",
    "Ctrl+Alt+Space",
    "Alt+Space",
];

#[test]
fn no_spare_takes_a_combination_the_system_or_everyday_apps_already_use() {
    let spoken: Vec<Shortcut> = SPOKEN_FOR
        .iter()
        .map(|said| said.parse::<Shortcut>().expect("a real combination"))
        .collect();
    for said in every_spare() {
        let one: Shortcut = said.parse().expect("a real combination");
        assert!(!spoken.contains(&one), "«{said}» is already spoken for");
    }
}

#[test]
fn settings_that_cannot_be_read_take_no_combination_beyond_the_panel() {
    let unread = unread();
    assert_eq!(unread.shortcut, cp_config::SHORTCUT);
    assert_eq!(unread.plain_shortcut, "");
    assert_eq!(unread.forms_shortcut, "");
}

#[test]
fn only_the_shortcut_that_opens_no_window_keeps_the_menu_closed_by_hand() {
    assert!(Role::Plain.masks_the_menu());
    assert!(
        !Role::Panel.masks_the_menu(),
        "a window of ours takes the keys, and a typed mask would cost it the front"
    );
    assert!(!Role::Forms.masks_the_menu());
}

#[test]
fn cmd_and_super_are_the_windows_key_the_system_registers_with_mod_win() {
    use tauri_plugin_global_shortcut::{Code, Modifiers};
    for said in ["Cmd+V", "Super+V"] {
        let one: Shortcut = said.parse().expect("a real combination");
        assert_eq!(one.mods, Modifiers::SUPER, "«{said}» is the Windows key");
        assert_eq!(one.key, Code::KeyV, "«{said}» is on V");
    }
    assert_eq!(
        "Cmd+V".parse::<Shortcut>().unwrap(),
        "Super+V".parse::<Shortcut>().unwrap()
    );
}

#[test]
fn only_what_altgr_can_press_is_asked_of_the_keyboards() {
    let asked = |said: &str| on_altgr(said.parse().expect("a real combination"));
    assert_eq!(asked("Ctrl+Alt+V"), Some((b'V', false)));
    assert_eq!(asked("Ctrl+Alt+Shift+P"), Some((b'P', true)));
    assert_eq!(asked("Ctrl+Alt+2"), Some((b'2', false)));
    assert_eq!(asked("Ctrl+Alt+Space"), Some((b' ', false)));
    for said in [
        "Alt+Shift+V",
        "Ctrl+Shift+V",
        "Ctrl+Alt+Cmd+V",
        "Ctrl+Alt+F1",
    ] {
        assert_eq!(asked(said), None, "«{said}»");
    }
}

#[test]
fn a_spare_that_does_not_fit_is_never_offered_nor_the_one_being_replaced() {
    let shifted: Shortcut = "Ctrl+Alt+Shift+P".parse().expect("a real combination");
    let every = offered(Role::Forms, "Ctrl+Alt+P", |_| true);
    assert!(!every.contains(&"Ctrl+Alt+P".to_owned()));
    assert_eq!(every.len(), FORMS_SPARE.len() - 1);

    let fitting = offered(Role::Forms, "Ctrl+Alt+P", |one| one != shifted);
    assert!(!fitting.contains(&"Ctrl+Alt+Shift+P".to_owned()));
    assert!(!fitting.is_empty());
}

#[cfg(target_os = "macos")]
const NEXT_IN_LINE: &str = "Ctrl+Cmd+V";
#[cfg(not(target_os = "macos"))]
const NEXT_IN_LINE: &str = "Ctrl+Alt+Shift+V";

fn combination(said: &str) -> Shortcut {
    said.parse().expect("a real combination")
}

#[test]
fn a_fresh_install_keeps_the_factory_settings_when_no_keyboard_types_anything() {
    let chosen = chosen_where(|_| false);
    assert_eq!(chosen.shortcut, cp_config::SHORTCUT);
    assert_eq!(chosen, Config::default());
}

#[test]
fn a_fresh_install_takes_the_next_spare_when_the_factory_one_types_a_character() {
    let factory = combination(cp_config::SHORTCUT);
    let chosen = chosen_where(|one| one == factory);
    assert_eq!(chosen.shortcut, NEXT_IN_LINE);
    for config in [chosen.clone(), chosen.sane()] {
        assert_eq!(config.shortcut, NEXT_IN_LINE);
        assert_eq!(config.plain_shortcut, cp_config::PLAIN_SHORTCUT);
        assert_eq!(config.forms_shortcut, cp_config::FORMS_SHORTCUT);
    }
}

#[test]
fn one_keyboard_that_types_a_character_is_enough_among_several() {
    let factory = combination(cp_config::SHORTCUT);
    let next = combination(NEXT_IN_LINE);
    let chosen_for = |keyboards: &[&[Shortcut]]| {
        chosen_where(|one| keyboards.iter().any(|typing| typing.contains(&one))).shortcut
    };
    assert_eq!(chosen_for(&[&[], &[factory]]), NEXT_IN_LINE);
    assert_eq!(chosen_for(&[&[factory], &[]]), NEXT_IN_LINE);
    assert_eq!(chosen_for(&[&[factory], &[next]]), cp_config::SHORTCUT);
}

#[test]
fn the_factory_shortcut_stays_when_every_spare_types_a_character() {
    let chosen = chosen_where(|_| true);
    assert_eq!(chosen, Config::default());
}

#[test]
fn a_fresh_install_never_takes_the_combination_of_another_shortcut() {
    let spares: Vec<Shortcut> = SPARE.iter().map(|said| combination(said)).collect();
    let others = [cp_config::PLAIN_SHORTCUT, cp_config::FORMS_SHORTCUT].map(combination);
    for subset in 0..1_u32 << spares.len() {
        let chosen = chosen_where(|one| {
            spares
                .iter()
                .position(|spare| *spare == one)
                .is_some_and(|at| subset & (1 << at) != 0)
        });
        assert!(
            !others.contains(&combination(&chosen.shortcut)),
            "subset {subset:b} took «{}»",
            chosen.shortcut
        );
    }
}

#[cfg(target_os = "macos")]
#[test]
fn a_mac_ships_with_the_factory_shortcut() {
    assert_eq!(out_of_the_box().shortcut, cp_config::SHORTCUT);
}

#[cfg(windows)]
#[test]
fn windows_ships_with_a_shortcut_no_keyboard_here_types_with() {
    let shortcut = out_of_the_box().shortcut;
    if shortcut != cp_config::SHORTCUT {
        assert_eq!(typed(combination(&shortcut)), None, "«{shortcut}»");
    }
}
