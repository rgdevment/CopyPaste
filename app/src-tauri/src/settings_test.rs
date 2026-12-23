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
fn keeping_moved_when_there_was_no_config_before_or_the_rules_differ() {
    let now = ruled(vec![one_rule("72h")]);
    assert!(keeping_moved(None, &now));
    assert!(keeping_moved(Some(&ruled(Vec::new())), &now));
    assert!(keeping_moved(Some(&ruled(vec![one_rule("24h")])), &now));
    assert!(!keeping_moved(Some(&ruled(vec![one_rule("72h")])), &now));
    assert!(!keeping_moved(Some(&Config::default()), &Config::default()));
}

#[test]
fn keeping_stays_still_when_only_the_theme_changed() {
    let was = Config {
        theme: cp_config::Theme::Dark,
        ..Config::default()
    };
    assert!(!keeping_moved(Some(&was), &Config::default()));
}

fn moves_both_ways(changed: Config) {
    assert!(keeping_moved(Some(&Config::default()), &changed));
    assert!(keeping_moved(Some(&changed), &Config::default()));
    assert!(!keeping_moved(Some(&changed), &changed.clone()));
}

#[test]
fn keeping_moved_when_the_history_span_changes() {
    moves_both_ways(Config {
        keeps_days: Some(3),
        ..Config::default()
    });
    moves_both_ways(Config {
        keeps_days: None,
        ..Config::default()
    });
}

#[test]
fn keeping_moved_when_the_images_quota_changes() {
    moves_both_ways(Config {
        images_quota_mb: Some(7),
        ..Config::default()
    });
    moves_both_ways(Config {
        images_quota_mb: None,
        ..Config::default()
    });
}

#[test]
fn keeping_moved_when_the_private_span_changes() {
    for span in [
        cp_config::PrivateFor::UntilClosed,
        cp_config::PrivateFor::SevenDays,
        cp_config::PrivateFor::LikeHistory,
    ] {
        moves_both_ways(Config {
            private_for: Some(span),
            ..Config::default()
        });
    }
}

#[test]
fn naming_the_private_span_that_already_applied_moves_nothing() {
    let named = Config {
        private_for: Some(cp_config::PrivateFor::TwelveHours),
        ..Config::default()
    };
    assert!(!keeping_moved(Some(&Config::default()), &named));
    assert!(!keeping_moved(Some(&named), &Config::default()));
}

#[test]
fn settings_that_do_not_say_what_is_kept_move_nothing() {
    for changed in [
        Config {
            keeps_private_windows: true,
            ..Config::default()
        },
        Config {
            thumb_quality: cp_config::ThumbQuality::Low,
            ..Config::default()
        },
        Config {
            hidden_chips: vec!["text".into()],
            ..Config::default()
        },
    ] {
        assert!(!keeping_moved(Some(&Config::default()), &changed));
    }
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

const SPARED: &str = "Ctrl+Alt+Shift+V";

fn spared() -> Config {
    Config {
        shortcut: SPARED.to_owned(),
        ..Config::default()
    }
}

fn never_asked() -> Config {
    panic!("a profile that already exists is not asked for a shortcut")
}

fn shortcut_in(dir: &std::path::Path) -> String {
    cp_config::read(&cp_config::at(dir)).expect("read").shortcut
}

fn left_as_it_was(dir: &std::path::Path) {
    let path = cp_config::at(dir);
    let before = std::fs::read(&path).expect("file");
    assert!(!settled_in(dir, never_asked));
    assert_eq!(std::fs::read(&path).expect("file"), before);
    assert_eq!(shortcut_in(dir), cp_config::SHORTCUT);
}

#[test]
fn a_fresh_install_writes_down_the_shortcut_chosen_for_it() {
    let dir = scratch("fresh");
    assert!(settled_in(&dir, spared));
    assert_eq!(shortcut_in(&dir), SPARED);
}

#[test]
fn a_profile_with_the_factory_shortcut_is_left_as_it_was() {
    let dir = scratch("kept");
    cp_config::write(&cp_config::at(&dir), &Config::default()).expect("written");
    left_as_it_was(&dir);
}

#[test]
fn a_profile_that_never_named_its_shortcut_is_left_as_it_was() {
    let dir = scratch("unnamed");
    std::fs::write(cp_config::at(&dir), "revised = 2\n").expect("written");
    left_as_it_was(&dir);
}

#[test]
fn an_older_profile_is_revised_and_keeps_the_factory_shortcut() {
    let dir = scratch("older");
    let path = cp_config::at(&dir);
    std::fs::write(&path, "locale = \"es\"\n").expect("written");
    assert!(!settled_in(&dir, never_asked));
    let text = std::fs::read_to_string(&path).expect("file");
    assert!(
        text.contains(&format!("revised = {}", cp_config::REVISED)),
        "{text}"
    );
    assert_eq!(shortcut_in(&dir), cp_config::SHORTCUT);
}

#[test]
fn a_history_without_settings_belongs_to_someone_who_has_the_factory_shortcut() {
    let dir = scratch("history");
    std::fs::write(dir.join(cp_core::elsewhere::HISTORY), "").expect("written");
    assert!(settled_in(&dir, never_asked));
    assert_eq!(shortcut_in(&dir), cp_config::SHORTCUT);
}

#[test]
fn the_second_start_keeps_the_shortcut_the_first_one_chose() {
    let dir = scratch("second");
    assert!(settled_in(&dir, spared));
    assert!(!settled_in(&dir, never_asked));
    assert_eq!(shortcut_in(&dir), SPARED);
}

#[test]
fn keeping_moved_between_a_month_thirty_six_hours_two_days_and_a_restart() {
    use cp_core::keeping::Lasts;
    let all = [
        Lasts::Hours(720),
        Lasts::Hours(36),
        Lasts::Hours(48),
        Lasts::Restart,
        Lasts::Forever,
    ];
    for was in all {
        for now in all {
            let before = Config::default().lasting(was);
            let after = Config::default().lasting(now);
            assert_eq!(
                keeping_moved(Some(&before), &after),
                was != now,
                "{was:?} to {now:?}"
            );
        }
    }
}

#[test]
fn the_general_time_becomes_the_policy_the_panel_also_builds() {
    use cp_core::keeping::{AN_HOUR_MS, Lasts};
    for (lasts, hours, restart) in [
        (Lasts::Hours(1), Some(1), false),
        (Lasts::Hours(36), Some(36), false),
        (Lasts::Hours(48), Some(48), false),
        (Lasts::Hours(720), Some(720), false),
        (Lasts::Restart, None, true),
        (Lasts::Forever, None, false),
    ] {
        let kept = Config {
            images_quota_mb: Some(1),
            ..Config::default()
        }
        .lasting(lasts);
        let policy = policy_of(&kept);
        assert_eq!(
            policy.keep_for,
            hours.map(|hours| hours * AN_HOUR_MS),
            "{lasts:?}"
        );
        assert_eq!(policy.until_restart, restart, "{lasts:?}");
        assert_eq!(policy.bytes_at_most, Some(1024 * 1024), "{lasts:?}");
        assert!(policy.rules.is_empty(), "{lasts:?}");
        assert_eq!(
            policy.booted_at.is_some(),
            restart && booted_at().is_some(),
            "{lasts:?}"
        );
    }
}

#[test]
fn rules_beside_the_general_time_make_the_same_policy_on_both_sides() {
    use cp_core::keeping::{AN_HOUR_MS, Lasts};
    for (lasts, app, kind, keep, keep_for, restart) in [
        (Lasts::Restart, None, Some("image"), "forever", None, true),
        (
            Lasts::Hours(36),
            None,
            Some("text"),
            "restart",
            Some(36),
            false,
        ),
        (Lasts::Forever, Some("Mail"), None, "1h", None, false),
    ] {
        let kept = Config {
            images_quota_mb: Some(1),
            rules: vec![cp_config::rules::KeepRule {
                app: app.map(str::to_owned),
                kind: kind.map(str::to_owned),
                keep: keep.to_owned(),
            }],
            ..Config::default()
        }
        .lasting(lasts);
        let asks = restart || keep == "restart";
        let policy = policy_of(&kept);
        assert_eq!(policy.booted_at.is_some(), asks && booted_at().is_some());
        assert_eq!(
            policy,
            cp_store::Policy {
                keep_for: keep_for.map(|hours| hours * AN_HOUR_MS),
                until_restart: restart,
                bytes_at_most: Some(1024 * 1024),
                rules: kept.keep_rules(),
                booted_at: policy.booted_at,
                ..cp_store::Policy::default()
            },
            "{lasts:?} with {keep}"
        );
    }
}
