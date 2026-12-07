use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cp-gui-settings-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch");
    dir
}

fn with(flag: bool, name: &str) -> PathBuf {
    let dir = scratch(name);
    let config = Config {
        keeps_private_windows: flag,
        theme: cp_config::Theme::Dark,
        ..Config::default()
    };
    cp_config::write(&cp_config::at(&dir), &config).expect("written");
    dir
}

#[test]
fn turning_private_windows_off_writes_the_setting_and_says_it_changed() {
    let dir = with(true, "on");
    assert_eq!(turned_private_off(Some(&dir)), Ok(true));
    let now = cp_config::read(&cp_config::at(&dir)).expect("read");
    assert!(!now.keeps_private_windows);
    assert_eq!(now.theme, cp_config::Theme::Dark, "nothing else moves");
    let text = std::fs::read_to_string(cp_config::at(&dir)).expect("file");
    assert!(text.contains("keeps-private-windows = false"), "{text}");
}

#[test]
fn turning_off_what_was_already_off_leaves_the_file_alone() {
    let dir = with(false, "off");
    let path = cp_config::at(&dir);
    let before = std::fs::read(&path).expect("file");
    assert_eq!(turned_private_off(Some(&dir)), Ok(false));
    assert_eq!(std::fs::read(&path).expect("file"), before);
}

#[test]
fn without_a_folder_there_is_nothing_to_turn_off() {
    assert!(turned_private_off(None).is_err());
}
