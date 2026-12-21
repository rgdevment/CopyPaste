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

fn ruled(rules: Vec<cp_config::rules::KeepRule>) -> Config {
    Config {
        rules,
        ..Config::default()
    }
}

fn one_rule(keep: &str) -> cp_config::rules::KeepRule {
    cp_config::rules::KeepRule {
        app: None,
        kind: Some("image".to_owned()),
        keep: keep.to_owned(),
    }
}

#[test]
fn the_rules_moved_when_there_was_no_config_before_or_they_differ() {
    let now = ruled(vec![one_rule("72h")]);
    assert!(rules_moved(None, &now));
    assert!(rules_moved(Some(&ruled(Vec::new())), &now));
    assert!(rules_moved(Some(&ruled(vec![one_rule("24h")])), &now));
    assert!(!rules_moved(Some(&ruled(vec![one_rule("72h")])), &now));
    assert!(!rules_moved(Some(&Config::default()), &Config::default()));
}

#[test]
fn the_rules_stay_still_when_only_something_else_changed() {
    let was = Config {
        theme: cp_config::Theme::Dark,
        ..Config::default()
    };
    assert!(!rules_moved(Some(&was), &Config::default()));
}

#[test]
fn the_track_moved_when_there_was_no_config_before_or_the_candidates_or_the_source_changed() {
    let now = Config::default();
    assert!(track_moved(None, &now));
    assert!(!track_moved(Some(&Config::default()), &now));
    let candidates = Config {
        candidates: Some(true),
        ..Config::default()
    };
    assert!(track_moved(Some(&candidates), &now));
    assert!(track_moved(Some(&now), &candidates));
    let source = Config {
        update_source: Some("https://example.test/feed".to_owned()),
        ..Config::default()
    };
    assert!(track_moved(Some(&source), &now));
    assert!(track_moved(Some(&now), &source));
    assert!(!track_moved(Some(&source), &source.clone()));
}

#[test]
fn the_track_stays_still_when_only_the_rules_changed() {
    let rules = ruled(vec![one_rule("72h")]);
    assert!(!track_moved(Some(&Config::default()), &rules));
}
