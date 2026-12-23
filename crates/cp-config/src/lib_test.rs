use super::*;

fn a_dir() -> tempfile::TempDir {
    tempfile::tempdir().expect("a temporary directory")
}

#[test]
fn a_fresh_install_keeps_a_month_and_answers_to_a_shortcut() {
    let config = Config::default();
    assert_eq!(config.keeps_days, Some(30));
    assert_eq!(config.images_quota_mb, Some(5120));
    assert!(config.hides_when_left);
    assert_eq!(config.theme, Theme::System);
    assert_eq!(config.locale, None);
    assert!(config.shortcut.ends_with("Alt+V"), "{}", config.shortcut);
}

#[test]
fn nothing_written_yet_reads_as_the_defaults() {
    let dir = a_dir();
    assert_eq!(read(&at(dir.path())).expect("reads"), Config::default());
}

#[test]
fn what_goes_in_comes_back() {
    let dir = a_dir();
    let path = at(dir.path());
    let mine = Config {
        locale: Some("es".into()),
        theme: Theme::Dark,
        shortcut: "Ctrl+Shift+V".into(),
        plain_shortcut: "Ctrl+Alt+B".into(),
        forms_shortcut: String::new(),
        hides_when_left: false,
        paste_with: PasteWith::DoubleClick,
        opens_at: OpensAt::WhereLeft,
        keeps_days: None,
        keeps: Some("restart".into()),
        images_quota_mb: Some(512),
        thumb_quality: ThumbQuality::High,
        welcomed: Some("3.0.0".into()),
        text_size: TextSize::Large,
        density: Density::Compact,
        font: Some("avenir-next".into()),
        code_font: Some("sf-mono".into()),
        accent: Accent::Teal,
        panel_size: PanelSize::Tall,
        high_contrast: true,
        bubble: false,
        bubble_color: BubbleColor::Mint,
        bubble_shape: BubbleShape::Straight,
        bubble_size: BubbleSize::Large,
        updates_itself: Some(true),
        updates_itself_put_off: Some("3.6".into()),
        candidates: Some(true),
        looks_for_updates: Some(false),
        update_source: Some("https://mirror.example.org/copanda/".into()),
        keeps_private_windows: true,
        keeps_screenshots: true,
        private_for: Some(PrivateFor::SevenDays),
        chips_order: ChipsOrder::ByHand,
        chips: vec!["#work".into(), "text".into()],
        hidden_chips: vec!["image".into()],
        own_tags: vec!["Ideas".into()],
        rules: vec![crate::rules::KeepRule {
            app: Some("ShareX".into()),
            kind: Some("image".into()),
            keep: "72h".into(),
        }],
        tag_rules: vec![crate::tag_rules::TagRule {
            tag: "Ideas".into(),
            how: crate::tag_rules::Mode::Regex,
            text: "idea".into(),
        }],
        revised: REVISED,
        colors: look::Colors {
            light: look::Tokens {
                accent: Some(0x0A84FF),
                highlight: Some(0xFFF4CC),
                ..look::Tokens::default()
            },
            dark: look::Tokens {
                background: Some(0x101010),
                text: Some(0xF0F0F0),
                ..look::Tokens::default()
            },
        },
    };
    write(&path, &mine).expect("writes");
    assert_eq!(read(&path).expect("reads"), mine);
}

#[test]
fn the_file_is_written_where_nothing_existed() {
    let dir = a_dir();
    let path = at(&dir.path().join("deeper"));
    write(&path, &Config::default()).expect("writes");
    assert!(path.exists());
    assert_eq!(leftovers(&dir), 0);
}

#[test]
fn two_writers_at_once_leave_one_good_file_and_no_leftovers() {
    let dir = a_dir();
    let path = at(dir.path());
    std::thread::scope(|all| {
        for turn in 0..8 {
            let path = path.clone();
            all.spawn(move || {
                let mine = Config {
                    keeps_days: Some(turn + 1),
                    ..Config::default()
                };
                write(&path, &mine).expect("writes");
            });
        }
    });
    let landed = read(&path).expect("reads");
    assert!(matches!(landed.keeps_days, Some(one) if (1..=8).contains(&one)));
    assert_eq!(leftovers(&dir), 0);
}

#[test]
fn a_rename_that_is_refused_for_good_is_not_retried_forever() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::create_dir(&path).expect("makes a directory");
    let why = write(&path, &Config::default()).expect_err("refuses");
    assert!(matches!(why, Error::File(_)), "{why}");
    assert_eq!(leftovers(&dir), 0);
}

fn leftovers(dir: &tempfile::TempDir) -> usize {
    std::fs::read_dir(dir.path())
        .expect("reads the directory")
        .filter_map(Result::ok)
        .filter(|one| one.file_name().to_string_lossy().ends_with(".new"))
        .count()
}

#[test]
fn a_half_written_file_fills_the_rest_with_the_defaults() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "theme = \"dark\"\n").expect("writes");
    let config = read(&path).expect("reads");
    assert_eq!(config.theme, Theme::Dark);
    assert_eq!(config.keeps_days, Config::default().keeps_days);
    assert_eq!(config.shortcut, Config::default().shortcut);
}

#[test]
fn a_file_that_is_not_toml_says_so_instead_of_starting_over() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "theme = = dark").expect("writes");
    let why = read(&path).expect_err("refuses");
    assert!(matches!(why, Error::Malformed(_)), "{why}");
    assert!(why.to_string().contains("TOML"), "{why}");
}

#[test]
fn an_unknown_key_is_ignored_not_rejected() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(
        &path,
        "theme = \"dark\"\nthis-setting-does-not-exist = \"whatever\"\n",
    )
    .expect("writes");
    let config = read(&path).expect("an unknown key does not refuse the whole file");
    assert_eq!(config.theme, Theme::Dark);
}

#[test]
fn a_value_of_the_wrong_type_is_reported_as_malformed_not_guessed() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "keeps-days = \"treinta\"\n").expect("writes");
    let why = read(&path).expect_err("a string is not a count of days");
    assert!(matches!(why, Error::Malformed(_)), "{why}");
}

#[test]
fn a_read_only_file_is_kept_only_where_the_system_keeps_it() {
    let dir = a_dir();
    let path = at(dir.path());
    write(&path, &Config::default()).expect("writes the first time");
    let mut permissions = std::fs::metadata(&path).expect("stat").permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&path, permissions).expect("marked read-only");

    let outcome = write(
        &path,
        &Config {
            theme: Theme::Dark,
            ..Config::default()
        },
    );
    #[cfg(windows)]
    {
        assert!(
            outcome.is_err(),
            "windows refuses to rename onto a read-only file"
        );
        assert_eq!(
            read(&path).expect("still readable").theme,
            Theme::System,
            "the previous, still read-only content is the one that survives"
        );
    }
    #[cfg(not(windows))]
    {
        assert!(
            outcome.is_ok(),
            "a rename asks the directory for permission, not the file it replaces"
        );
        assert_eq!(
            read(&path).expect("still readable").theme,
            Theme::Dark,
            "unix replaces a read-only file as long as its directory allows it"
        );
    }

    let mut permissions = std::fs::metadata(&path).expect("stat").permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    std::fs::set_permissions(&path, permissions).expect("cleared for cleanup");
}

#[test]
fn a_directory_where_the_file_should_be_is_not_mistaken_for_an_empty_one() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::create_dir(&path).expect("makes a directory");
    assert!(matches!(read(&path), Err(Error::File(_))));
}

#[test]
fn nothing_and_zero_mean_the_same_and_are_written_once() {
    let asked = Config {
        keeps_days: Some(0),
        images_quota_mb: Some(0),
        shortcut: "   ".into(),
        locale: Some("  ".into()),
        ..Config::default()
    }
    .sane();
    assert_eq!(asked.keeps_days, None);
    assert_eq!(asked.images_quota_mb, None);
    assert_eq!(asked.shortcut, SHORTCUT);
    assert_eq!(asked.locale, None);
}

#[test]
fn what_is_read_is_sane_even_when_the_file_is_not() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "keeps-days = 0\nimages-quota-mb = 0\n").expect("writes");
    let config = read(&path).expect("reads");
    assert_eq!(config.keeps_days, None);
    assert_eq!(config.images_quota_mb, None);
}

#[test]
fn the_shortcut_loses_the_spaces_around_it() {
    let asked = Config {
        shortcut: " Ctrl+Shift+V ".into(),
        ..Config::default()
    }
    .sane();
    assert_eq!(asked.shortcut, "Ctrl+Shift+V");
}

#[test]
fn a_fresh_install_pastes_plain_and_asks_how_with_shortcuts_of_their_own() {
    let config = Config::default().sane();
    assert_eq!(config.plain_shortcut, PLAIN_SHORTCUT);
    assert_eq!(config.forms_shortcut, FORMS_SHORTCUT);
    assert_ne!(config.plain_shortcut, config.shortcut);
    assert_ne!(config.forms_shortcut, config.shortcut);
    assert_ne!(config.forms_shortcut, config.plain_shortcut);
}

#[test]
fn settings_from_before_the_paste_shortcuts_get_them() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "shortcut = \"Ctrl+Alt+V\"\n").expect("writes");
    let config = read(&path).expect("reads");
    assert_eq!(config.plain_shortcut, PLAIN_SHORTCUT);
    assert_eq!(config.forms_shortcut, FORMS_SHORTCUT);
}

#[test]
fn a_paste_shortcut_left_blank_stays_off() {
    let dir = a_dir();
    let path = at(dir.path());
    let mine = Config {
        plain_shortcut: "  ".into(),
        forms_shortcut: String::new(),
        ..Config::default()
    };
    write(&path, &mine).expect("writes");
    let config = read(&path).expect("reads");
    assert_eq!(config.plain_shortcut, "");
    assert_eq!(config.forms_shortcut, "");
}

#[test]
fn a_combination_already_opening_the_panel_is_not_also_a_paste_shortcut() {
    let asked = Config {
        shortcut: PLAIN_SHORTCUT.into(),
        ..Config::default()
    }
    .sane();
    assert_eq!(asked.shortcut, PLAIN_SHORTCUT);
    assert_eq!(asked.plain_shortcut, "");
    assert_eq!(asked.forms_shortcut, FORMS_SHORTCUT);
}

#[test]
fn asking_how_never_takes_the_combination_that_pastes_plain() {
    let asked = Config {
        plain_shortcut: " Ctrl+Alt+B ".into(),
        forms_shortcut: "Ctrl+Alt+B".into(),
        ..Config::default()
    }
    .sane();
    assert_eq!(asked.plain_shortcut, "Ctrl+Alt+B");
    assert_eq!(asked.forms_shortcut, "");
}

#[test]
fn a_shortcut_that_matches_no_real_key_combination_is_accepted_untouched() {
    let asked = Config {
        shortcut: "this is not a shortcut".into(),
        ..Config::default()
    }
    .sane();
    assert_eq!(
        asked.shortcut, "this is not a shortcut",
        "sane() only resets an empty or blank shortcut to the default; it never checks \
         that what is left looks like Ctrl/Alt/Shift plus a key, so garbage from a hand \
         edited config.toml reaches the rest of the app unchanged, and whether a given \
         combination is already taken by the OS or another app is never checked here at all"
    );
}

#[test]
fn the_file_reads_as_a_person_would_write_it() {
    let dir = a_dir();
    let path = at(dir.path());
    write(&path, &Config::default()).expect("writes");
    let said = std::fs::read_to_string(&path).expect("reads");
    assert!(said.contains("theme = \"system\""), "{said}");
    assert!(said.contains("keeps-days = 30"), "{said}");
}

#[test]
fn nothing_written_as_null_is_taken_for_nothing_at_all() {
    let asked: Config = serde_json::from_str(
        r#"{"locale":null,"theme":"system","shortcut":"Ctrl+Alt+V","hides-when-left":true,"keeps-days":null,"images-quota-mb":null}"#,
    )
    .expect("what the window sends gets in");
    assert_eq!(asked.keeps_days, None);
    assert_eq!(asked.images_quota_mb, None);
}

#[test]
fn keeping_it_forever_survives_the_file() {
    let dir = a_dir();
    let path = at(dir.path());
    let mine = Config {
        keeps_days: None,
        ..Config::default()
    };
    write(&path, &mine).expect("writes");
    let said = std::fs::read_to_string(&path).expect("reads");
    assert!(said.contains("keeps-days = 0"), "{said}");
    assert_eq!(read(&path).expect("reads").keeps_days, None);
}

#[test]
fn the_path_hangs_from_the_folder_it_is_given() {
    let where_it_is = at(Path::new("anywhere"));
    assert_eq!(where_it_is, Path::new("anywhere").join("config.toml"));
}

#[test]
fn an_existing_but_empty_file_reads_as_the_defaults() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "").expect("writes");
    let unlimited = Config {
        images_quota_mb: None,
        ..Config::default()
    };
    assert_eq!(read(&path).expect("reads"), unlimited);
}

#[test]
fn a_fresh_install_writes_the_five_gigabyte_limit_down() {
    let dir = a_dir();
    let path = at(dir.path());
    write(&path, &Config::default()).expect("writes");
    let said = std::fs::read_to_string(&path).expect("reads");
    assert!(said.contains("images-quota-mb = 5120"), "{said}");
    assert_eq!(read(&path).expect("reads").images_quota_mb, Some(5120));
}

#[test]
fn a_file_written_before_the_limit_existed_stays_without_one() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "theme = \"dark\"\nkeeps-days = 30\n").expect("writes");
    assert_eq!(read(&path).expect("reads").images_quota_mb, None);
}

#[test]
fn a_file_that_said_no_limit_keeps_saying_it() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "images-quota-mb = 0\n").expect("writes");
    assert_eq!(read(&path).expect("reads").images_quota_mb, None);
    let unlimited = Config {
        images_quota_mb: None,
        ..Config::default()
    };
    write(&path, &unlimited).expect("writes");
    let said = std::fs::read_to_string(&path).expect("reads");
    assert!(said.contains("images-quota-mb = 0"), "{said}");
    assert_eq!(read(&path).expect("reads").images_quota_mb, None);
}

#[test]
fn a_limit_chosen_in_an_existing_file_is_kept() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "images-quota-mb = 512\n").expect("writes");
    assert_eq!(read(&path).expect("reads").images_quota_mb, Some(512));
}

#[test]
fn a_boolean_where_a_string_is_expected_is_rejected() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "shortcut = true\n").expect("writes");
    assert!(matches!(read(&path), Err(Error::Malformed(_))));
}

#[test]
fn a_negative_count_is_a_parse_error_not_something_sane_clamps_to_zero() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "keeps-days = -1\n").expect("writes");
    assert!(
        matches!(read(&path), Err(Error::Malformed(_))),
        "only an explicit 0 is normalised by sane(); a negative count never gets that far \
         because keeps-days is unsigned, so it fails to parse at all instead"
    );
}

#[test]
fn the_largest_representable_counts_round_trip() {
    let dir = a_dir();
    let path = at(dir.path());
    let mine = Config {
        keeps_days: Some(u16::MAX),
        images_quota_mb: Some(u32::MAX),
        ..Config::default()
    };
    write(&path, &mine).expect("writes");
    assert_eq!(read(&path).expect("reads"), mine);
}

#[test]
fn a_blank_welcome_is_no_welcome() {
    let asked = Config {
        welcomed: Some("  ".into()),
        ..Config::default()
    }
    .sane();
    assert_eq!(asked.welcomed, None);
    let kept = Config {
        welcomed: Some(" 3.0.1 ".into()),
        ..Config::default()
    }
    .sane();
    assert_eq!(kept.welcomed.as_deref(), Some("3.0.1"));
}

#[cfg(target_os = "macos")]
#[test]
fn the_old_mac_default_moves_to_the_one_handed_one_when_read() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "shortcut = \"Cmd+Alt+V\"\n").expect("writes");
    assert_eq!(read(&path).expect("reads").shortcut, SHORTCUT);
}

#[cfg(target_os = "macos")]
#[test]
fn a_command_option_v_picked_by_hand_is_left_alone() {
    let asked = Config {
        shortcut: "Alt+Cmd+V".into(),
        ..Config::default()
    }
    .sane();
    assert_eq!(asked.shortcut, "Alt+Cmd+V");
}

const BROKEN_AT_MS: i64 = 1_700_000_000_000;

#[test]
fn a_broken_file_is_kept_aside_and_the_defaults_are_written_in_its_place() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "theme = = dark").expect("writes");
    let config = read_or_reset(&path, BROKEN_AT_MS).expect("carries on");
    let forgiving = Config {
        keeps_days: None,
        images_quota_mb: None,
        ..Config::default()
    };
    assert_eq!(
        config, forgiving,
        "a file nobody can read says nothing about how long to keep, so nothing is let go"
    );
    let kept = dir.path().join("config.broken-1700000000000.toml");
    assert_eq!(
        std::fs::read_to_string(kept).expect("kept"),
        "theme = = dark"
    );
    assert_eq!(read(&path).expect("now valid"), forgiving);
}

#[test]
fn a_healthy_or_missing_file_leaves_no_backup() {
    let dir = a_dir();
    let path = at(dir.path());
    assert_eq!(
        read_or_reset(&path, BROKEN_AT_MS).expect("missing"),
        Config::default()
    );
    let mine = Config {
        theme: Theme::Dark,
        ..Config::default()
    };
    write(&path, &mine).expect("writes");
    assert_eq!(read_or_reset(&path, BROKEN_AT_MS).expect("healthy"), mine);
    let files = std::fs::read_dir(dir.path()).expect("listed").count();
    assert_eq!(files, 1, "only config.toml");
}

#[test]
fn a_file_that_cannot_be_read_at_all_is_not_replaced() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::create_dir(&path).expect("a folder where the file should be");
    assert!(matches!(
        read_or_reset(&path, BROKEN_AT_MS),
        Err(Error::File(_))
    ));
}

#[test]
fn a_file_cut_off_in_the_middle_of_a_letter_is_kept_aside_too() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, b"theme = \"dark\"\nshortcut = \"Ctrl+\xc3").expect("writes");
    let config = read_or_reset(&path, BROKEN_AT_MS).expect("carries on");
    assert_eq!(
        config.keeps_days, None,
        "nothing is let go after a broken file"
    );
    assert_eq!(config.images_quota_mb, None, "nor squeezed by a limit");
    assert!(dir.path().join("config.broken-1700000000000.toml").exists());
    assert_eq!(read(&path).expect("now valid"), config);
}

#[test]
fn the_untouched_five_gigabyte_default_is_lifted_for_the_former_history() {
    let lifted = unlimited_for_the_former(&Config::default()).expect("lifted");
    assert_eq!(lifted.images_quota_mb, None);
    assert_eq!(lifted.keeps_days, Config::default().keeps_days);
}

#[test]
fn a_limit_other_than_the_default_is_not_lifted_for_the_former_history() {
    for quota_mb in [None, Some(512), Some(2048)] {
        let mine = Config {
            images_quota_mb: quota_mb,
            ..Config::default()
        };
        assert_eq!(unlimited_for_the_former(&mine), None, "{quota_mb:?}");
    }
}

#[test]
fn lifting_for_the_former_history_is_written_down() {
    let dir = a_dir();
    let path = at(dir.path());
    let mine = Config {
        theme: Theme::Dark,
        ..Config::default()
    };
    write(&path, &mine).expect("writes");
    let lifted = lift_for_the_former(&path).expect("lifts").expect("changed");
    assert_eq!(lifted.images_quota_mb, None);
    let landed = read(&path).expect("reads");
    assert_eq!(landed.images_quota_mb, None);
    assert_eq!(landed.theme, Theme::Dark);
    assert_eq!(lift_for_the_former(&path).expect("lifts"), None);
}

#[test]
fn a_chosen_limit_is_left_in_the_file_when_the_former_history_comes() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "images-quota-mb = 512\n").expect("writes");
    assert_eq!(lift_for_the_former(&path).expect("lifts"), None);
    assert_eq!(read(&path).expect("reads").images_quota_mb, Some(512));
}

#[test]
fn a_settings_file_that_cannot_be_read_is_not_lifted() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::create_dir(&path).expect("a folder where the file should be");
    assert!(matches!(lift_for_the_former(&path), Err(Error::File(_))));
}

#[test]
fn only_a_history_left_without_a_limit_gets_the_default_back() {
    let unlimited = Config {
        images_quota_mb: None,
        theme: Theme::Dark,
        ..Config::default()
    };
    let limited = limited_again(&unlimited).expect("limited again");
    assert_eq!(limited.images_quota_mb, Some(5120));
    assert_eq!(limited.theme, Theme::Dark);
    for quota_mb in [Some(512), Some(5120)] {
        let mine = Config {
            images_quota_mb: quota_mb,
            ..Config::default()
        };
        assert_eq!(limited_again(&mine), None, "{quota_mb:?}");
    }
}

#[test]
fn a_failed_crossing_writes_the_limit_it_lifted_back_down() {
    let dir = a_dir();
    let path = at(dir.path());
    write(&path, &Config::default()).expect("writes");
    lift_for_the_former(&path).expect("lifts").expect("changed");
    let back = put_back_after_the_former(&path)
        .expect("puts back")
        .expect("changed");
    assert_eq!(back.images_quota_mb, Some(5120));
    assert_eq!(read(&path).expect("reads"), Config::default());
    assert_eq!(put_back_after_the_former(&path).expect("puts back"), None);
}

#[test]
fn a_settings_file_that_cannot_be_read_is_not_put_back() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::create_dir(&path).expect("a folder where the file should be");
    assert!(matches!(
        put_back_after_the_former(&path),
        Err(Error::File(_))
    ));
}

#[test]
fn a_file_from_before_the_appearance_tab_keeps_today_s_look() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "theme = \"dark\"\n").expect("writes");
    let kept = read(&path).expect("reads");
    assert_eq!(kept.text_size, TextSize::Normal);
    assert_eq!(kept.density, Density::Normal);
    assert_eq!(kept.accent, Accent::Indigo);
    assert_eq!((kept.font, kept.code_font), (None, None));
}

#[test]
fn an_appearance_value_this_version_does_not_know_falls_back_alone() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(
        &path,
        "theme = \"dark\"\ntext-size = \"huge\"\ndensity = \"airy\"\naccent = \"gold\"\n",
    )
    .expect("writes");
    let kept = read(&path).expect("reads");
    assert_eq!(kept.theme, Theme::Dark);
    assert_eq!(kept.text_size, TextSize::Normal);
    assert_eq!(kept.density, Density::Normal);
    assert_eq!(kept.accent, Accent::Indigo);
}

#[test]
fn an_appearance_value_of_the_wrong_type_falls_back_alone_too() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(
        &path,
        "shortcut = \"Ctrl+Shift+V\"\ntext-size = 2\naccent = true\ndensity = [1]\n",
    )
    .expect("writes");
    let kept = read(&path).expect("reads");
    assert_eq!(kept.shortcut, "Ctrl+Shift+V");
    assert_eq!(kept.text_size, TextSize::Normal);
    assert_eq!(kept.accent, Accent::Indigo);
    assert_eq!(kept.density, Density::Normal);
}

#[test]
fn a_blank_font_means_the_system_one() {
    let blank = Config {
        font: Some("  ".into()),
        code_font: Some(" sf-mono ".into()),
        ..Config::default()
    }
    .sane();
    assert_eq!(blank.font, None);
    assert_eq!(blank.code_font.as_deref(), Some("sf-mono"));
}

#[test]
fn one_combination_is_one_combination_however_it_is_spelled() {
    assert!(same_keys("Ctrl+Alt+V", "alt + ctrl + v"));
    assert!(!same_keys("Ctrl+Alt+V", "Ctrl+Alt+Shift+V"));
    assert!(!same_keys("", ""));
    let asked = Config {
        plain_shortcut: "alt+ctrl+v".into(),
        forms_shortcut: "v+alt+ctrl".into(),
        ..Config::default()
    }
    .sane();
    assert_eq!(asked.plain_shortcut, "");
    assert_eq!(asked.forms_shortcut, "");
}

#[test]
fn copying_cutting_and_pasting_stay_with_every_app() {
    let asked = Config {
        shortcut: "Ctrl+V".into(),
        plain_shortcut: "shift+insert".into(),
        forms_shortcut: "Ctrl+X".into(),
        ..Config::default()
    }
    .sane();
    assert_eq!(asked.shortcut, SHORTCUT);
    assert_eq!(asked.plain_shortcut, "");
    assert_eq!(asked.forms_shortcut, "");
    for one in [SHORTCUT, PLAIN_SHORTCUT, FORMS_SHORTCUT] {
        assert!(!the_systems(one), "{one}");
    }
}

#[test]
fn the_command_key_pastes_on_a_mac_and_is_the_windows_key_elsewhere() {
    let asked = Config {
        shortcut: "Cmd+V".into(),
        plain_shortcut: "Super+C".into(),
        forms_shortcut: "Cmd+X".into(),
        ..Config::default()
    }
    .sane();
    if cfg!(target_os = "macos") {
        assert_eq!(asked.shortcut, SHORTCUT);
        assert_eq!(asked.plain_shortcut, "");
        assert_eq!(asked.forms_shortcut, "");
    } else {
        assert_eq!(asked.shortcut, "Cmd+V");
        assert_eq!(asked.plain_shortcut, "Super+C");
        assert_eq!(asked.forms_shortcut, "Cmd+X");
    }
    assert_eq!(the_systems("Cmd+V"), cfg!(target_os = "macos"));
}

#[test]
fn the_other_names_the_system_knows_a_key_by_are_the_same_key() {
    assert!(same_keys("Control+Alt+KeyV", "Ctrl+Alt+V"));
    assert!(same_keys("Option+Super+Digit1", "Alt+Cmd+1"));
    assert!(the_systems("CommandOrControl+V"));
    assert!(the_systems("Control+keyc"));
    assert!(!the_systems("Control+Alt+V"));
}

#[test]
fn pasting_with_a_single_click_is_the_default() {
    assert_eq!(PasteWith::default(), PasteWith::SingleClick);
    assert_eq!(Config::default().paste_with, PasteWith::SingleClick);
}

#[test]
fn a_file_from_before_pasting_with_a_click_reads_as_a_single_click() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(
        &path,
        "hides-when-left = false
",
    )
    .expect("writes");
    assert_eq!(
        read(&path).expect("reads").paste_with,
        PasteWith::SingleClick
    );
}

fn an_old_config(extra: &str) -> String {
    format!("paste-with = \"double-click\"\n{extra}")
}

#[test]
fn a_double_click_from_before_the_revision_reads_as_a_single_click() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, an_old_config("")).expect("writes");
    let config = read(&path).expect("reads");
    assert_eq!(config.paste_with, PasteWith::SingleClick);
    assert_eq!(config.revised, REVISED);
}

#[test]
fn revising_an_old_config_rewrites_it_as_a_single_click_once() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, an_old_config("")).expect("writes");
    assert!(revise(&path).expect("revises"));
    let text = std::fs::read_to_string(&path).expect("reads the file");
    assert!(text.contains(&format!("revised = {REVISED}")), "{text}");
    assert!(text.contains("paste-with = \"single-click\""), "{text}");
    assert!(!revise(&path).expect("revises again"));
    assert_eq!(std::fs::read_to_string(&path).expect("reads"), text);
}

#[test]
fn a_double_click_in_a_revised_config_stays_and_is_left_untouched() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, an_old_config(&format!("revised = {REVISED}\n"))).expect("writes");
    let before = std::fs::read(&path).expect("reads the file");
    assert_eq!(
        read(&path).expect("reads").paste_with,
        PasteWith::DoubleClick
    );
    assert!(!revise(&path).expect("revises"));
    assert_eq!(std::fs::read(&path).expect("reads the file"), before);
}

#[test]
fn a_fresh_config_is_a_single_click_and_already_revised() {
    let config = Config::default();
    assert_eq!(config.paste_with, PasteWith::SingleClick);
    assert_eq!(config.revised, REVISED);
}

#[test]
fn a_double_click_chosen_after_the_revision_stays_for_good() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, an_old_config("")).expect("writes");
    assert!(revise(&path).expect("revises"));
    let mut mine = read(&path).expect("reads");
    mine.paste_with = PasteWith::DoubleClick;
    write(&path, &mine).expect("writes");
    assert_eq!(
        read(&path).expect("reads").paste_with,
        PasteWith::DoubleClick
    );
    assert!(!revise(&path).expect("revises again"));
    assert_eq!(
        read(&path).expect("reads again").paste_with,
        PasteWith::DoubleClick
    );
}

#[test]
fn writing_a_config_never_changes_the_way_it_pastes_but_stamps_the_revision() {
    let dir = a_dir();
    let path = at(dir.path());
    let mine = Config {
        paste_with: PasteWith::DoubleClick,
        revised: 0,
        ..Config::default()
    };
    write(&path, &mine).expect("writes");
    let text = std::fs::read_to_string(&path).expect("reads the file");
    assert!(text.contains("paste-with = \"double-click\""), "{text}");
    assert!(text.contains(&format!("revised = {REVISED}")), "{text}");
    let back = read(&path).expect("reads");
    assert_eq!(back.paste_with, PasteWith::DoubleClick);
    assert_eq!(back.revised, REVISED);
}

#[test]
fn revising_a_missing_file_does_nothing() {
    let dir = a_dir();
    let path = at(dir.path());
    assert!(!revise(&path).expect("revises"));
    assert!(!path.exists());
}

#[test]
fn revising_an_old_config_keeps_its_other_settings() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(
        &path,
        an_old_config("hides-when-left = false\nlocale = \"es\"\n"),
    )
    .expect("writes");
    assert!(revise(&path).expect("revises"));
    let config = read(&path).expect("reads");
    assert!(!config.hides_when_left);
    assert_eq!(config.locale.as_deref(), Some("es"));
    assert_eq!(config.paste_with, PasteWith::SingleClick);
}

#[test]
fn pasting_with_a_single_click_is_written_and_read_back() {
    let dir = a_dir();
    let path = at(dir.path());
    let mine = Config {
        paste_with: PasteWith::SingleClick,
        ..Config::default()
    };
    write(&path, &mine).expect("writes");
    let text = std::fs::read_to_string(&path).expect("reads the file");
    assert!(text.contains("paste-with = \"single-click\""), "{text}");
    assert_eq!(
        read(&path).expect("reads").paste_with,
        PasteWith::SingleClick
    );
}

#[test]
fn a_way_of_pasting_this_version_does_not_know_falls_back_to_the_single_click() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(
        &path,
        "paste-with = \"triple\"
hides-when-left = false
",
    )
    .expect("writes");
    let read = read(&path).expect("reads");
    assert_eq!(read.paste_with, PasteWith::SingleClick);
    assert!(!read.hides_when_left);
}

#[test]
fn a_file_from_before_the_panel_size_reads_as_normal_without_contrast() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(
        &path,
        "theme = \"dark\"
density = \"compact\"
",
    )
    .expect("writes");
    let kept = read(&path).expect("reads");
    assert_eq!(kept.panel_size, PanelSize::Normal);
    assert!(!kept.high_contrast);
    assert_eq!(kept.density, Density::Compact);
}

#[test]
fn a_panel_size_this_version_does_not_know_falls_back_alone() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(
        &path,
        "theme = \"dark\"
panel-size = \"huge\"
high-contrast = true
density = \"list\"
",
    )
    .expect("writes");
    let kept = read(&path).expect("reads");
    assert_eq!(kept.panel_size, PanelSize::Normal);
    assert!(kept.high_contrast);
    assert_eq!(kept.theme, Theme::Dark);
    assert_eq!(kept.density, Density::List);
}

#[test]
fn the_list_density_and_the_panel_size_are_written_as_the_settings_say_them() {
    let dir = a_dir();
    let path = at(dir.path());
    let mine = Config {
        density: Density::List,
        panel_size: PanelSize::Large,
        high_contrast: true,
        ..Config::default()
    };
    write(&path, &mine).expect("writes");
    let text = std::fs::read_to_string(&path).expect("reads");
    assert!(text.contains("density = \"list\""), "{text}");
    assert!(text.contains("panel-size = \"large\""), "{text}");
    assert!(text.contains("high-contrast = true"), "{text}");
    assert_eq!(read(&path).expect("reads"), mine);
}

#[test]
fn a_copy_that_was_never_asked_does_not_update_itself() {
    assert_eq!(Config::default().updates_itself, None);
}

#[test]
fn a_config_without_the_updates_key_reads_as_never_answered() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "theme = \"dark\"\n").expect("written");
    let config = read(&path).expect("reads");
    assert_eq!(config.theme, Theme::Dark);
    assert_eq!(config.updates_itself, None);
}

#[test]
fn a_no_to_updating_itself_survives_writing_and_reading() {
    let dir = a_dir();
    let path = at(dir.path());
    let said_no = Config {
        updates_itself: Some(false),
        ..Config::default()
    };
    write(&path, &said_no).expect("writes");
    assert_eq!(read(&path).expect("reads").updates_itself, Some(false));
    let text = std::fs::read_to_string(&path).expect("file");
    assert!(text.contains("updates-itself = false"), "{text}");
}

#[test]
fn what_was_put_off_is_unset_by_default_and_kept_trimmed() {
    assert_eq!(Config::default().updates_itself_put_off, None);
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "updates-itself-put-off = \" 3.6 \"\n").expect("written");
    assert_eq!(
        read(&path)
            .expect("reads")
            .updates_itself_put_off
            .as_deref(),
        Some("3.6")
    );
}

#[test]
fn the_bubble_follows_the_platform_and_is_panel_pointed_medium_by_default() {
    let config = Config::default();
    assert_eq!(config.bubble, BUBBLE_BY_DEFAULT);
    assert_eq!(config.bubble_color, BubbleColor::Panel);
    assert_eq!(config.bubble_shape, BubbleShape::Pointed);
    assert_eq!(config.bubble_size, BubbleSize::Medium);
}

#[test]
fn a_file_without_the_bubble_keys_reads_the_bubble_defaults() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "hides-when-left = false\n").expect("writes");
    let read = read(&path).expect("reads");
    assert_eq!(read.bubble, BUBBLE_BY_DEFAULT);
    assert_eq!(read.bubble_color, BubbleColor::default());
    assert_eq!(read.bubble_shape, BubbleShape::default());
    assert_eq!(read.bubble_size, BubbleSize::default());
}

#[test]
fn the_bubble_choices_are_written_in_kebab_case_and_read_back() {
    let dir = a_dir();
    let path = at(dir.path());
    let mine = Config {
        bubble: false,
        bubble_color: BubbleColor::Indigo,
        bubble_shape: BubbleShape::Rounded,
        bubble_size: BubbleSize::Small,
        ..Config::default()
    };
    write(&path, &mine).expect("writes");
    let text = std::fs::read_to_string(&path).expect("reads the file");
    assert!(text.contains("bubble = false"), "{text}");
    assert!(text.contains("bubble-color = \"indigo\""), "{text}");
    assert!(text.contains("bubble-shape = \"rounded\""), "{text}");
    assert!(text.contains("bubble-size = \"small\""), "{text}");
    assert_eq!(read(&path).expect("reads"), mine);
}

#[test]
fn a_bubble_choice_this_version_does_not_know_falls_back_without_losing_the_rest() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(
        &path,
        "bubble-color = \"magenta\"\nbubble-shape = \"star\"\nbubble-size = \"huge\"\nbubble = false\nhides-when-left = false\n",
    )
    .expect("writes");
    let read = read(&path).expect("reads");
    assert_eq!(read.bubble_color, BubbleColor::Panel);
    assert_eq!(read.bubble_shape, BubbleShape::Pointed);
    assert_eq!(read.bubble_size, BubbleSize::Medium);
    assert!(!read.bubble);
    assert!(!read.hides_when_left);
}

#[test]
fn the_panel_opens_at_the_newest_unless_asked_otherwise() {
    assert_eq!(OpensAt::default(), OpensAt::Newest);
    assert_eq!(Config::default().opens_at, OpensAt::Newest);
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(
        &path,
        "hides-when-left = false
",
    )
    .expect("writes");
    assert_eq!(read(&path).expect("reads").opens_at, OpensAt::Newest);
}

#[test]
fn opening_where_it_was_left_is_written_and_read_back() {
    let dir = a_dir();
    let path = at(dir.path());
    let mine = Config {
        opens_at: OpensAt::WhereLeft,
        ..Config::default()
    };
    write(&path, &mine).expect("writes");
    let text = std::fs::read_to_string(&path).expect("reads the file");
    assert!(text.contains("opens-at = \"where-left\""), "{text}");
    assert_eq!(read(&path).expect("reads").opens_at, OpensAt::WhereLeft);
}

#[test]
fn a_place_to_open_this_version_does_not_know_falls_back_to_the_newest() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(
        &path,
        "opens-at = \"sideways\"
hides-when-left = false
",
    )
    .expect("writes");
    let read = read(&path).expect("reads");
    assert_eq!(read.opens_at, OpensAt::Newest);
    assert!(!read.hides_when_left);
}

#[test]
fn private_windows_are_not_kept_unless_asked() {
    assert!(!Config::default().keeps_private_windows);
}

#[test]
fn a_config_without_the_private_windows_key_reads_as_not_kept() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(
        &path,
        "theme = \"dark\"
",
    )
    .expect("written");
    assert!(!read(&path).expect("reads").keeps_private_windows);
}

#[test]
fn keeping_private_windows_survives_writing_and_reading() {
    let dir = a_dir();
    let path = at(dir.path());
    let asked = Config {
        keeps_private_windows: true,
        ..Config::default()
    };
    write(&path, &asked).expect("writes");
    assert!(read(&path).expect("reads").keeps_private_windows);
    let text = std::fs::read_to_string(&path).expect("file");
    assert!(text.contains("keeps-private-windows = true"), "{text}");
}

#[test]
fn screenshots_are_not_kept_unless_asked() {
    assert!(!Config::default().keeps_screenshots);
}

#[test]
fn a_config_without_the_screenshots_key_reads_as_not_kept() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(
        &path,
        "theme = \"dark\"
",
    )
    .expect("written");
    assert!(!read(&path).expect("reads").keeps_screenshots);
}

#[test]
fn keeping_screenshots_survives_writing_and_reading() {
    let dir = a_dir();
    let path = at(dir.path());
    let asked = Config {
        keeps_screenshots: true,
        ..Config::default()
    };
    write(&path, &asked).expect("writes");
    assert!(read(&path).expect("reads").keeps_screenshots);
    let text = std::fs::read_to_string(&path).expect("file");
    assert!(text.contains("keeps-screenshots = true"), "{text}");
}

fn kept_for(span: Option<PrivateFor>, on: bool) -> Config {
    Config {
        keeps_private_windows: on,
        private_for: span,
        ..Config::default()
    }
}

#[test]
fn how_long_private_items_stay_survives_writing_and_reading() {
    let dir = a_dir();
    let path = at(dir.path());
    for span in [
        PrivateFor::UntilClosed,
        PrivateFor::TwelveHours,
        PrivateFor::SevenDays,
        PrivateFor::LikeHistory,
    ] {
        write(&path, &kept_for(Some(span), true)).expect("writes");
        assert_eq!(read(&path).expect("reads").private_for, Some(span));
    }
    write(&path, &kept_for(Some(PrivateFor::UntilClosed), true)).expect("writes");
    let text = std::fs::read_to_string(&path).expect("file");
    assert!(text.contains("private-for = \"until-closed\""), "{text}");
}

#[test]
fn nothing_chosen_writes_no_private_for_key() {
    let dir = a_dir();
    let path = at(dir.path());
    write(&path, &kept_for(None, true)).expect("writes");
    let text = std::fs::read_to_string(&path).expect("file");
    assert!(!text.contains("private-for"), "{text}");
    assert_eq!(read(&path).expect("reads").private_for, None);
}

#[test]
fn a_private_for_nobody_knows_reads_as_nothing_chosen_and_never_resets_the_file() {
    let dir = a_dir();
    let path = at(dir.path());
    for line in [
        "private-for = \"fortnight\"",
        "private-for = 12",
        "private-for = [1]",
    ] {
        std::fs::write(
            &path,
            format!(
                "theme = \"dark\"
keeps-private-windows = true
{line}
"
            ),
        )
        .expect("written");
        let read = read_or_reset(&path, BROKEN_AT_MS).expect("carries on");
        assert_eq!(read.private_for, None, "{line}");
        assert!(read.keeps_private_windows, "{line}");
        assert!(
            !dir.path()
                .join(format!("config.broken-{BROKEN_AT_MS}.toml"))
                .exists(),
            "{line}"
        );
    }
}

#[test]
fn with_nothing_chosen_private_items_last_twelve_hours() {
    assert_eq!(Config::default().private_span(), PrivateFor::TwelveHours);
    assert_eq!(
        kept_for(Some(PrivateFor::SevenDays), true).private_span(),
        PrivateFor::SevenDays
    );
}

#[test]
fn each_span_says_how_long_it_lasts() {
    assert_eq!(PrivateFor::UntilClosed.lasts_ms(), Some(PRIVATE_AT_MOST_MS));
    assert_eq!(
        PrivateFor::TwelveHours.lasts_ms(),
        Some(12 * 60 * 60 * 1_000)
    );
    assert_eq!(
        PrivateFor::SevenDays.lasts_ms(),
        Some(7 * 24 * 60 * 60 * 1_000)
    );
    assert_eq!(PrivateFor::LikeHistory.lasts_ms(), None);
}

#[test]
fn turning_private_windows_on_with_no_span_chooses_until_closed() {
    let off = kept_for(None, false);
    let on = kept_for(None, true);
    assert_eq!(
        on.clone().private_turned_on(Some(&off)).private_for,
        Some(PrivateFor::UntilClosed)
    );
    assert_eq!(
        on.private_turned_on(None).private_for,
        Some(PrivateFor::UntilClosed)
    );
}

#[test]
fn a_config_that_was_already_on_keeps_its_span_unchosen() {
    let was = kept_for(None, true);
    let now = kept_for(None, true);
    assert_eq!(now.private_turned_on(Some(&was)).private_for, None);
}

#[test]
fn turning_on_keeps_a_span_that_was_already_there() {
    let off = kept_for(Some(PrivateFor::LikeHistory), false);
    let on = kept_for(Some(PrivateFor::LikeHistory), true);
    assert_eq!(
        on.private_turned_on(Some(&off)).private_for,
        Some(PrivateFor::LikeHistory)
    );
}

#[test]
fn staying_off_chooses_nothing() {
    let off = kept_for(None, false);
    assert_eq!(off.clone().private_turned_on(Some(&off)).private_for, None);
}

#[test]
fn the_preview_quality_is_medium_unless_said_otherwise() {
    assert_eq!(Config::default().thumb_quality, ThumbQuality::Medium);
    assert_eq!(ThumbQuality::default(), ThumbQuality::Medium);
}

#[test]
fn every_preview_quality_comes_back_as_it_went_in() {
    for quality in [ThumbQuality::Low, ThumbQuality::Medium, ThumbQuality::High] {
        let dir = a_dir();
        let path = at(dir.path());
        let mine = Config {
            thumb_quality: quality,
            ..Config::default()
        };
        write(&path, &mine).expect("writes");
        assert_eq!(read(&path).expect("reads").thumb_quality, quality);
    }
}

#[test]
fn a_preview_quality_this_version_does_not_know_reads_as_medium() {
    for said in ["\"ultra\"", "3", "true", "[1]"] {
        let dir = a_dir();
        let path = at(dir.path());
        std::fs::write(
            &path,
            format!(
                "theme = \"dark\"
thumb-quality = {said}
"
            ),
        )
        .expect("writes");
        let kept = read(&path).expect("reads");
        assert_eq!(kept.thumb_quality, ThumbQuality::Medium, "{said}");
        assert_eq!(kept.theme, Theme::Dark);
    }
}

#[test]
fn the_preview_quality_is_written_as_a_lowercase_word() {
    let dir = a_dir();
    let path = at(dir.path());
    let mine = Config {
        thumb_quality: ThumbQuality::High,
        ..Config::default()
    };
    write(&path, &mine).expect("writes");
    let text = std::fs::read_to_string(&path).expect("reads");
    assert!(text.contains("thumb-quality = \"high\""), "{text}");
}

#[test]
fn each_preview_quality_has_its_side_and_its_memory_budget() {
    assert_eq!(ThumbQuality::Low.side(), 160);
    assert_eq!(ThumbQuality::Medium.side(), 256);
    assert_eq!(ThumbQuality::High.side(), 768);
    assert_eq!(ThumbQuality::Low.held_bytes(), 8 * 1024 * 1024);
    assert_eq!(ThumbQuality::Medium.held_bytes(), 16 * 1024 * 1024);
    assert_eq!(ThumbQuality::High.held_bytes(), 96 * 1024 * 1024);
}

fn a_config_at(revised: u32, bubble: bool) -> Config {
    Config {
        revised,
        bubble,
        ..Config::default()
    }
}

#[test]
fn a_fresh_install_has_the_bubble_off_on_macos_and_on_elsewhere() {
    assert_eq!(Config::default().bubble, BUBBLE_BY_DEFAULT);
    assert_eq!(BUBBLE_BY_DEFAULT, !cfg!(target_os = "macos"));
}

#[test]
fn a_config_from_before_the_bubble_revision_gets_it_off_where_it_is_off_by_default() {
    let moved = a_config_at(1, true).revised_where(false);
    assert!(!moved.bubble);
    assert_eq!(moved.revised, REVISED);
}

#[test]
fn an_unrevised_config_gets_a_single_click_and_the_bubble_off_where_it_is_off_by_default() {
    let old = Config {
        paste_with: PasteWith::DoubleClick,
        ..a_config_at(0, true)
    };
    let moved = old.revised_where(false);
    assert_eq!(moved.paste_with, PasteWith::SingleClick);
    assert!(!moved.bubble);
    assert_eq!(moved.revised, REVISED);
}

#[test]
fn a_bubble_turned_on_after_the_revision_stays_on_where_it_is_off_by_default() {
    let moved = a_config_at(REVISED, true).revised_where(false);
    assert!(moved.bubble);
    assert_eq!(moved.revised, REVISED);
}

#[test]
fn the_bubble_is_left_as_it_was_where_it_is_on_by_default() {
    assert!(a_config_at(1, true).revised_where(true).bubble);
    assert!(!a_config_at(1, false).revised_where(true).bubble);
    assert_eq!(a_config_at(1, true).revised_where(true).revised, REVISED);
}

#[test]
fn revising_a_file_with_the_bubble_on_turns_it_off_once_where_it_is_off_by_default() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "revised = 1\nbubble = true\n").expect("writes");
    assert!(revise(&path).expect("revises"));
    assert_eq!(read(&path).expect("reads").bubble, BUBBLE_BY_DEFAULT);
    let mut mine = read(&path).expect("reads");
    mine.bubble = true;
    write(&path, &mine).expect("writes");
    assert!(read(&path).expect("reads").bubble);
    assert!(!revise(&path).expect("revises again"));
    assert!(read(&path).expect("reads again").bubble);
}

#[test]
fn a_config_without_the_candidates_key_reads_as_following_the_running_build() {
    assert_eq!(Config::default().candidates, None);
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "theme = \"dark\"\n").expect("written");
    assert_eq!(read(&path).expect("reads").candidates, None);
}

#[test]
fn a_no_to_candidates_survives_writing_and_reading() {
    let dir = a_dir();
    let path = at(dir.path());
    let said_no = Config {
        candidates: Some(false),
        ..Config::default()
    };
    write(&path, &said_no).expect("writes");
    assert_eq!(read(&path).expect("reads").candidates, Some(false));
    let text = std::fs::read_to_string(&path).expect("file");
    assert!(text.contains("candidates = false"), "{text}");
}

#[test]
fn the_update_choices_are_unset_by_default_and_an_old_file_without_them_still_reads() {
    let config = Config::default();
    assert_eq!(config.looks_for_updates, None);
    assert_eq!(config.update_source, None);
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, "theme = \"dark\"\n").expect("written");
    let old = read(&path).expect("reads");
    assert_eq!(old.looks_for_updates, None);
    assert_eq!(old.update_source, None);
}

#[test]
fn the_update_choices_are_written_in_kebab_case_and_read_back() {
    let dir = a_dir();
    let path = at(dir.path());
    let chosen = Config {
        looks_for_updates: Some(false),
        update_source: Some("https://mirror.example.org/copanda/".into()),
        ..Config::default()
    };
    write(&path, &chosen).expect("writes");
    let text = std::fs::read_to_string(&path).expect("file");
    assert!(text.contains("looks-for-updates = false"), "{text}");
    assert!(
        text.contains("update-source = \"https://mirror.example.org/copanda/\""),
        "{text}"
    );
    let back = read(&path).expect("reads");
    assert_eq!(back.looks_for_updates, Some(false));
    assert_eq!(
        back.update_source.as_deref(),
        Some("https://mirror.example.org/copanda/")
    );
}

#[test]
fn nothing_chosen_about_updates_writes_no_key() {
    let dir = a_dir();
    let path = at(dir.path());
    write(&path, &Config::default()).expect("writes");
    let text = std::fs::read_to_string(&path).expect("file");
    assert!(!text.contains("looks-for-updates"), "{text}");
    assert!(!text.contains("update-source"), "{text}");
}

fn why_a_folder_cannot_be_read(path: &Path) -> std::io::ErrorKind {
    std::fs::read_to_string(path)
        .expect_err("a folder is not a file")
        .kind()
}

#[test]
fn revising_a_file_that_cannot_be_read_says_why() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::create_dir(&path).expect("a folder where the file should be");
    match revise(&path) {
        Err(Error::File(why)) => assert_eq!(why.kind(), why_a_folder_cannot_be_read(&path)),
        other => panic!("expected the read error, got {other:?}"),
    }
}

#[test]
fn a_file_that_cannot_be_read_fails_with_its_own_reason_and_keeps_nothing_aside() {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::create_dir(&path).expect("a folder where the file should be");
    match read_or_reset(&path, BROKEN_AT_MS) {
        Err(Error::File(why)) => assert_eq!(why.kind(), why_a_folder_cannot_be_read(&path)),
        other => panic!("expected the read error, got {other:?}"),
    }
    assert!(path.is_dir());
}

#[test]
fn only_a_sharing_violation_is_worth_waiting_for_and_only_on_windows() {
    let busy = std::io::Error::from_raw_os_error(32);
    let locked = std::io::Error::from_raw_os_error(33);
    let denied = std::io::Error::from_raw_os_error(5);
    assert_eq!(for_a_moment(&busy), cfg!(windows));
    assert_eq!(for_a_moment(&locked), cfg!(windows));
    assert!(!for_a_moment(&denied));
    assert!(!for_a_moment(&std::io::Error::other("anything else")));
}

#[test]
fn a_rename_that_fails_for_good_gives_up_at_once() {
    let dir = a_dir();
    let started = std::time::Instant::now();
    let outcome = renamed(&dir.path().join("never-written.new"), &at(dir.path()));
    assert_eq!(
        outcome.expect_err("nothing to rename").kind(),
        std::io::ErrorKind::NotFound
    );
    assert!(
        started.elapsed() < std::time::Duration::from_millis(500),
        "a failure that waiting cannot fix is not retried: {:?}",
        started.elapsed()
    );
}

#[cfg(windows)]
#[test]
fn a_rename_of_a_file_still_held_open_waits_for_it_to_be_let_go() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = a_dir();
    let path = at(dir.path());
    let meanwhile = dir.path().join("config.toml.new");
    std::fs::write(&path, b"old").expect("writes");
    std::fs::write(&meanwhile, b"new").expect("writes");
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&meanwhile)
        .expect("held open, shared with nobody");
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(400));
        drop(held);
    });
    renamed(&meanwhile, &path).expect("waits for the other one to let go");
    letting_go.join().expect("joins");
    assert_eq!(std::fs::read(&path).expect("reads"), b"new");
}

#[test]
fn a_double_click_chosen_in_the_first_revision_stays_and_only_the_one_before_it_is_reset() {
    let chosen = Config {
        paste_with: PasteWith::DoubleClick,
        ..a_config_at(1, true)
    };
    assert_eq!(
        chosen.revised_where(true).paste_with,
        PasteWith::DoubleClick
    );
    let before = Config {
        paste_with: PasteWith::DoubleClick,
        ..a_config_at(0, true)
    };
    assert_eq!(
        before.revised_where(true).paste_with,
        PasteWith::SingleClick
    );
}

#[test]
fn an_unknown_chips_order_falls_back_to_by_use() {
    let config: Config =
        toml::from_str("chips-order = \"sideways\"\nchips = [\"#work\"]\nown-tags = [\"Ideas\"]")
            .expect("reads");
    assert_eq!(config.chips_order, ChipsOrder::ByUse);
    assert_eq!(config.chips, vec!["#work"]);
    assert!(config.hidden_chips.is_empty());
    assert_eq!(config.own_tags, vec!["Ideas"]);
    assert!(Config::default().own_tags.is_empty());
}

#[test]
fn a_broken_file_keeps_the_skipped_kinds_in_its_backup() {
    let dir = a_dir();
    let path = at(dir.path());
    let broken = "skipped-kinds = [\"image\", \"token\"]\ntheme = = dark";
    std::fs::write(&path, broken).expect("writes");
    read_or_reset(&path, BROKEN_AT_MS).expect("carries on");
    let kept = dir.path().join("config.broken-1700000000000.toml");
    let saved = std::fs::read_to_string(kept).expect("kept");
    assert_eq!(saved, broken);
    assert!(saved.contains("skipped-kinds = [\"image\", \"token\"]"));
}

fn holding(said: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = a_dir();
    let path = at(dir.path());
    std::fs::write(&path, said).expect("writes");
    (dir, path)
}

#[test]
fn a_kind_left_unsaved_in_3_15_reads_with_only_its_filter_hidden() {
    let (_dir, path) = holding(
        "revised = 2\nhidden-chips = [\"image\", \"#work\"]\nskipped-kinds = [\" Image \", \"TOKEN\", \"token\"]",
    );
    let kept = read(&path).expect("reads");
    assert_eq!(kept.hidden_chips, vec!["image", "#work", "token"]);
    assert_eq!(kept.rules, Vec::new());
}

#[test]
fn a_rule_that_left_a_whole_kind_unsaved_reads_with_only_its_filter_hidden() {
    let (_dir, path) = holding(
        "[[rules]]\nkind = \"image\"\nkeep = \"skip\"\n[[rules]]\napp = \" \"\nkind = \"Link\"\nkeep = \"skip\"\n[[rules]]\napp = \"ShareX\"\nkind = \"token\"\nkeep = \"skip\"",
    );
    let kept = read(&path).expect("reads");
    assert_eq!(kept.hidden_chips, vec!["image", "link"]);
    assert_eq!(kept.rules.len(), 1);
    assert_eq!(kept.rules[0].app.as_deref(), Some("ShareX"));
}

#[test]
fn the_span_of_a_kind_left_unsaved_in_3_15_still_applies() {
    let (_dir, path) =
        holding("skipped-kinds = [\"token\"]\n[[rules]]\nkind = \"token\"\nkeep = \"72h\"");
    let kept = read(&path).expect("reads");
    assert_eq!(kept.hidden_chips, vec!["token"]);
    assert_eq!(kept.rules[0].keep, "72h");
}

#[test]
fn an_old_list_of_unsaved_kinds_never_keeps_the_settings_from_being_read() {
    for said in [
        "skipped-kinds = []",
        "skipped-kinds = \"image\"",
        "skipped-kinds = 7",
        "skipped-kinds = [3, \"hologram\", \"\"]",
    ] {
        let (_dir, path) = holding(&format!("theme = \"dark\"\n{said}"));
        let kept = read(&path).expect("reads");
        assert_eq!(kept.theme, Theme::Dark, "{said}");
        assert!(kept.hidden_chips.is_empty(), "{said}");
    }
}

#[test]
fn a_filter_shown_again_stays_shown_once_the_settings_are_written() {
    let (_dir, path) = holding("skipped-kinds = [\"image\"]");
    let shown = Config {
        hidden_chips: Vec::new(),
        ..read(&path).expect("reads")
    };
    write(&path, &shown).expect("writes");
    let text = std::fs::read_to_string(&path).expect("reads the file");
    assert!(!text.contains("skipped-kinds"), "{text}");
    assert!(read(&path).expect("reads").hidden_chips.is_empty());
}

#[test]
fn revising_an_old_file_keeps_the_filter_of_an_unsaved_kind_hidden() {
    let (_dir, path) = holding("skipped-kinds = [\"image\"]");
    assert!(revise(&path).expect("revises"));
    let text = std::fs::read_to_string(&path).expect("reads the file");
    assert!(!text.contains("skipped-kinds"), "{text}");
    assert_eq!(read(&path).expect("reads").hidden_chips, vec!["image"]);
}

fn keeps_line(path: &Path) -> Option<String> {
    std::fs::read_to_string(path)
        .expect("reads")
        .lines()
        .find(|line| line.starts_with("keeps ="))
        .map(str::to_owned)
}

#[test]
fn a_file_that_only_says_days_is_read_and_written_back_without_a_second_time() {
    for days in [7u16, 30, 90, 0, 3] {
        let dir = a_dir();
        let path = at(dir.path());
        std::fs::write(&path, format!("keeps-days = {days}\n")).expect("writes");
        let config = read(&path).expect("reads");
        let meant = if days == 0 {
            Lasts::Forever
        } else {
            Lasts::Hours(u32::from(days) * 24)
        };
        assert_eq!(config.lasts(), meant, "{days}");
        assert_eq!(config.keeps, None, "{days}");
        write(&path, &config).expect("writes");
        assert_eq!(keeps_line(&path), None, "{days}");
        let said = std::fs::read_to_string(&path).expect("reads");
        assert!(said.contains(&format!("keeps-days = {days}\n")), "{said}");
    }
}

#[test]
fn every_general_time_survives_the_file() {
    for (lasts, days, said) in [
        (Lasts::Restart, None, Some("restart")),
        (Lasts::Hours(1), Some(1), Some("1h")),
        (Lasts::Hours(36), Some(2), Some("36h")),
        (Lasts::Hours(24), Some(1), None),
        (Lasts::Forever, None, None),
    ] {
        let dir = a_dir();
        let path = at(dir.path());
        write(&path, &Config::default().lasting(lasts)).expect("writes");
        let back = read(&path).expect("reads");
        assert_eq!(back.lasts(), lasts);
        assert_eq!(back.keeps_days, days, "{lasts:?}");
        assert_eq!(back.keeps.as_deref(), said, "{lasts:?}");
        assert_eq!(keeps_line(&path).is_some(), said.is_some(), "{lasts:?}");
    }
}

#[test]
fn the_days_written_beside_the_time_are_never_shorter_than_it() {
    for (lasts, days) in [
        (Lasts::Hours(1), Some(1)),
        (Lasts::Hours(25), Some(2)),
        (Lasts::Restart, None),
        (Lasts::Forever, None),
    ] {
        assert_eq!(
            Config::default().lasting(lasts).keeps_days,
            days,
            "{lasts:?}"
        );
    }
    for hours in 1..=200u32 {
        let config = Config::default().lasting(Lasts::Hours(hours));
        let days = config.keeps_days.expect("a number of days");
        assert!(u32::from(days) * 24 >= hours, "{hours}h as {days}");
        assert!((u32::from(days) - 1) * 24 < hours, "{hours}h as {days}");
        assert_eq!(config.lasts(), Lasts::Hours(hours));
    }
}

#[test]
fn a_time_that_disagrees_with_the_days_gives_way_to_them() {
    for (said, days) in [
        ("restart", 7u16),
        ("36h", 30),
        ("1h", 0),
        ("forever", 7),
        ("240h", 30),
    ] {
        let dir = a_dir();
        let path = at(dir.path());
        std::fs::write(&path, format!("keeps-days = {days}\nkeeps = \"{said}\"\n"))
            .expect("writes");
        let config = read(&path).expect("reads");
        let meant = if days == 0 {
            Lasts::Forever
        } else {
            Lasts::Hours(u32::from(days) * 24)
        };
        assert_eq!(config.lasts(), meant, "{said} beside {days}");
        write(&path, &config).expect("writes");
        assert_eq!(keeps_line(&path), None, "{said} beside {days}");
        assert_eq!(read(&path).expect("reads").lasts(), meant);
    }
}

#[test]
fn a_time_nobody_understands_costs_no_other_setting() {
    for said in [
        "keeps = \"soon\"",
        "keeps = \"skip\"",
        "keeps = \"history\"",
        "keeps = \"0h\"",
        "keeps = \"\"",
        "keeps = 36",
        "keeps = true",
        "keeps = [\"restart\"]",
        "keeps = { hours = 36 }",
    ] {
        for days in [0u16, 7] {
            let dir = a_dir();
            let path = at(dir.path());
            std::fs::write(
                &path,
                format!("theme = \"dark\"\nkeeps-days = {days}\n{said}\nimages-quota-mb = 512\n"),
            )
            .expect("writes");
            let config = read(&path).unwrap_or_else(|why| panic!("{said}: {why}"));
            assert_eq!(config.theme, Theme::Dark, "{said}");
            assert_eq!(config.images_quota_mb, Some(512), "{said}");
            assert_eq!(
                config.keeps_days,
                Some(days).filter(|days| *days > 0),
                "{said}"
            );
            assert_eq!(config.keeps, None, "{said}");
        }
    }
}

#[test]
fn the_window_may_send_the_second_time_as_null_or_not_at_all() {
    for said in [r#"{"keeps-days":7,"keeps":null}"#, r#"{"keeps-days":7}"#] {
        let asked: Config = serde_json::from_str(said).expect(said);
        assert_eq!(asked.lasts(), Lasts::Hours(168), "{said}");
    }
    let asked: Config =
        serde_json::from_str(r#"{"keeps-days":0,"keeps":"restart"}"#).expect("gets in");
    assert_eq!(asked.sane().lasts(), Lasts::Restart);
}

#[test]
fn a_restart_is_asked_about_by_the_general_time_or_by_any_rule() {
    let rule = |keep: &str| crate::rules::KeepRule {
        app: None,
        kind: Some("image".into()),
        keep: keep.into(),
    };
    let none = Config::default();
    assert!(!none.goes_at_a_restart());
    assert!(none.clone().lasting(Lasts::Restart).goes_at_a_restart());
    let ruled = Config {
        rules: vec![rule("restart")],
        ..none.clone()
    };
    assert!(ruled.goes_at_a_restart());
    let other = Config {
        rules: vec![rule("1h")],
        ..none
    };
    assert!(!other.goes_at_a_restart());
}

#[test]
fn a_version_that_reads_only_the_days_never_keeps_less_than_asked() {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "kebab-case")]
    struct Older {
        keeps_days: u16,
    }
    for lasts in [
        Lasts::Restart,
        Lasts::Forever,
        Lasts::Hours(1),
        Lasts::Hours(25),
        Lasts::Hours(36),
        Lasts::Hours(720),
    ] {
        let dir = a_dir();
        let path = at(dir.path());
        write(&path, &Config::default().lasting(lasts)).expect("writes");
        let said = std::fs::read_to_string(&path).expect("reads");
        let older: Older = toml::from_str(&said).expect("an older reader");
        match lasts {
            Lasts::Hours(hours) => {
                assert!(u32::from(older.keeps_days) * 24 >= hours, "{lasts:?}");
            }
            _ => assert_eq!(older.keeps_days, 0, "{lasts:?}"),
        }
    }
}
