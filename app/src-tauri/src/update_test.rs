use super::*;

#[test]
fn a_copy_the_store_keeps_is_updated_by_the_store() {
    assert_eq!(
        chosen(Some(Path::new(
            r"C:\Program Files\WindowsApps\CopyPaste\cp-gui.exe"
        ))),
        Route::Store
    );
    assert!(!self_installs(Route::Store));
}

#[test]
fn any_copy_outside_the_store_replaces_itself_whatever_put_it_there() {
    for at in [
        "/Applications/CopyPaste.app/Contents/MacOS/CopyPaste",
        "/opt/homebrew/Caskroom/copypaste/3.0.0/CopyPaste.app/Contents/MacOS/CopyPaste",
        "/Users/quien/Downloads/CopyPaste.app/Contents/MacOS/CopyPaste",
    ] {
        let route = chosen(Some(Path::new(at)));
        assert_eq!(route, Route::Download, "{at}");
        assert!(self_installs(route), "{at}");
    }
    assert_eq!(chosen(None), Route::Download);
}

#[test]
fn a_copy_running_from_somewhere_read_only_knows_it_cannot_replace_itself() {
    if cfg!(target_os = "macos") {
        assert!(mounted(Some(Path::new("/Volumes/CopyPaste/CopyPaste.app"))));
        assert!(
            mounted(Some(Path::new(
                "/private/var/folders/xy/AppTranslocation/1E2/d/CopyPaste.app"
            ))),
            "Gatekeeper's copy is read only too"
        );
        assert!(!mounted(Some(Path::new("/Applications/CopyPaste.app"))));
    }
    assert!(!mounted(None));
}

const TAGGED: &str =
    "https://github.com/rgdevment/CopyPaste/releases/download/v3.0.1/copypaste.exe";

#[test]
fn a_download_that_does_not_come_from_github_releases_is_refused() {
    assert!(ours(TAGGED, "3.0.1"));
    assert!(!ours("https://evil.example.com/copypaste.exe", "3.0.1"));
    assert!(!ours(
        "https://objects.githubusercontent.com/whatever",
        "3.0.1"
    ));
    assert!(!ours("http://github.com/rgdevment/CopyPaste", "3.0.1"));
    assert!(!ours("https://github.com.evil.example.com/x", "3.0.1"));
    assert!(!ours("github.com/rgdevment", "3.0.1"));
    assert!(!ours("", "3.0.1"));
}

#[test]
fn a_download_from_any_owner_and_repo_is_ours_while_the_tag_is_the_version() {
    for (owner, repo) in [
        ("rgment-dev", "CopyPaste"),
        ("rgdevment", "CopyPaste"),
        ("rgdevment", "CoPanda"),
        ("someone-else", "a-fork"),
    ] {
        assert!(
            ours(
                &format!(
                    "https://github.com/{owner}/{repo}/releases/download/v3.0.1/copypaste.exe"
                ),
                "3.0.1"
            ),
            "{owner}/{repo}"
        );
    }
    assert!(ours(
        "https://github.com/a/b/releases/download/v3.0.1-rc2/x.exe",
        "3.0.1-rc2"
    ));
}

#[test]
fn a_download_for_another_version_or_with_another_shape_is_refused() {
    let base = "https://github.com/rgdevment/CoPanda/releases/download";
    for (url, why) in [
        (format!("{base}/v3.0.2/x.exe"), "another version"),
        (
            format!("{base}/v3.0.10/x.exe"),
            "a version that only starts the same",
        ),
        (format!("{base}/3.0.1/x.exe"), "no v"),
        (format!("{base}/v3.0.1/sub/x.exe"), "an extra segment"),
        (format!("{base}/v3.0.1/"), "no file"),
        (format!("{base}/v3.0.1"), "no file at all"),
        (format!("{base}/v3.0.1/x.exe?a=1"), "a query"),
        (format!("{base}/v3.0.1/x.exe#top"), "a fragment"),
        (
            "https://github.com:8443/a/b/releases/download/v3.0.1/x.exe".to_owned(),
            "a port",
        ),
        (
            "https://user@github.com/a/b/releases/download/v3.0.1/x.exe".to_owned(),
            "a user",
        ),
        (
            "https://user:pw@github.com/a/b/releases/download/v3.0.1/x.exe".to_owned(),
            "a password",
        ),
        (
            "http://github.com/a/b/releases/download/v3.0.1/x.exe".to_owned(),
            "http",
        ),
        (
            "https://objects.githubusercontent.com/a/b/releases/download/v3.0.1/x.exe".to_owned(),
            "another host",
        ),
        (
            "https://example.com/a/b/releases/download/v3.0.1/x.exe".to_owned(),
            "another host",
        ),
        (
            "https://github.com//b/releases/download/v3.0.1/x.exe".to_owned(),
            "no owner",
        ),
        (
            "https://github.com/a//releases/download/v3.0.1/x.exe".to_owned(),
            "no repo",
        ),
        (
            "https://github.com/a/b/releases/latest".to_owned(),
            "not a download",
        ),
        (
            "https://github.com/a/b/archive/download/v3.0.1/x.exe".to_owned(),
            "not releases",
        ),
    ] {
        assert!(!ours(&url, "3.0.1"), "{why}: {url}");
    }
}

#[test]
fn only_a_signature_that_does_not_verify_is_worth_the_spare_key() {
    use tauri_plugin_updater::Error;
    assert!(worth_the_spare(&Error::Minisign(
        minisign_verify::Error::InvalidSignature
    )));
    assert!(worth_the_spare(&Error::Minisign(
        minisign_verify::Error::UnexpectedKeyId
    )));
    assert!(!worth_the_spare(&Error::Network("down".to_owned())));
    assert!(!worth_the_spare(&Error::TargetNotFound("x".to_owned())));
    assert!(!worth_the_spare(&Error::SignedVersionMismatch {
        signed: "1.0.0".to_owned(),
        announced: "2.0.0".to_owned(),
    }));
}

#[test]
fn the_primary_the_spare_and_the_retired_updater_keys_are_three_different_ones() {
    let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let primary = conf["plugins"]["updater"]["pubkey"]
        .as_str()
        .unwrap()
        .trim();
    let retired = include_str!("../../../.github/updater-retired.pub").trim();
    assert!(!primary.is_empty());
    assert!(!SPARE.is_empty());
    assert_ne!(primary, SPARE);
    assert_ne!(primary, retired);
    assert_ne!(SPARE, retired);
}

#[test]
fn only_an_intel_build_running_translated_asks_for_the_native_one() {
    assert_eq!(target_for("x86_64", true), Some("darwin-aarch64"));
    assert_eq!(target_for("x86_64", false), None);
    assert_eq!(target_for("aarch64", false), None);
    assert_eq!(target_for("aarch64", true), None);
}

#[test]
fn a_clock_put_back_does_not_stop_the_next_look() {
    let now = 1_000_000;
    assert!(due(None, now));
    assert!(due(Some(now - APART), now));
    assert!(!due(Some(now - APART + 1), now));
    assert!(due(Some(now + 5_000), now), "a look in the future is stale");
}

#[test]
fn only_a_higher_version_is_worth_offering() {
    assert!(worth_offering("3.0.1", "3.0.0"));
    assert!(!worth_offering("3.0.0", "3.0.0"));
    assert!(!worth_offering("2.9.9", "3.0.0"));
    assert!(!worth_offering("not a version", "3.0.0"));
    assert!(!worth_offering("3.0.1", "neither is this"));
}

#[test]
fn a_candidate_is_not_offered_over_the_stable_it_came_from() {
    assert!(!worth_offering("3.0.0-rc.1", "3.0.0"));
    assert!(worth_offering("3.0.0", "3.0.0-rc.1"));
}

#[test]
fn only_one_install_can_be_under_way_at_a_time() {
    let alone = Installing::default();
    let first = alone.claim();
    assert!(first.is_some());
    assert!(alone.claim().is_none(), "a second one is turned away");
    drop(first);
    assert!(alone.claim().is_some(), "and the next one may go");
}

#[test]
fn what_is_kept_survives_being_written_and_read_again() {
    let one = Kept {
        checked_at: Some(1_700_000_000),
        found: Some("3.0.1".to_owned()),
        from: Some("3.0.0".to_owned()),
        ..Kept::default()
    };
    let said = serde_json::to_string(&one).expect("written");
    let back: Kept = serde_json::from_str(&said).expect("read");
    assert_eq!(back.checked_at, one.checked_at);
    assert_eq!(back.found, one.found);

    let empty: Kept = serde_json::from_str("{}").expect("an empty one still reads");
    assert!(empty.checked_at.is_none() && empty.found.is_none());
}

#[test]
fn what_the_store_and_the_staging_remember_survives_being_written_and_read_again() {
    let one = Kept {
        checked_at: Some(1),
        found: Some("3.6.0".to_owned()),
        from: Some("3.5.1".to_owned()),
        shop: Some(crate::shop::Memory {
            version: Some("3.6.0".to_owned()),
            said: Some(crate::shop::Said::NotYet),
        }),
        staged: Some("3.6.0".to_owned()),
        tried: Some("3.5.9".to_owned()),
        attempt: Some(Attempt {
            version: "3.6.0".to_owned(),
            at: 99,
        }),
        offline_starts: Some(2),
    };
    let said = serde_json::to_string(&one).expect("written");
    assert!(said.contains(r#""said":"notYet""#), "{said}");
    let back: Kept = serde_json::from_str(&said).expect("read");
    assert_eq!(back, one);
}

#[test]
fn what_is_not_there_is_not_written() {
    let said = serde_json::to_string(&Kept::default()).expect("written");
    for key in ["shop", "staged", "tried", "attempt", "offline_starts"] {
        assert!(!said.contains(key), "{said}");
    }
}

#[test]
fn a_file_kept_before_the_store_and_the_staging_still_reads() {
    let old: Kept =
        serde_json::from_str(r#"{"checked_at":1700000000,"found":"3.0.1","from":"3.0.0"}"#)
            .expect("an old file reads");
    assert_eq!(old.found.as_deref(), Some("3.0.1"));
    assert_eq!(old.shop, None);
    assert_eq!(old.staged, None);
    assert_eq!(old.tried, None);
    assert_eq!(old.attempt, None);
    assert_eq!(old.offline_starts, None);
}

#[test]
fn only_a_stable_release_ahead_counts_for_a_copy_the_store_sells() {
    let manifest = |latest: &str, pre: &str| {
        format!(r#"{{"schema":1,"latest":"{latest}","latestPrerelease":"{pre}"}}"#)
    };
    assert_eq!(
        newer_stable("3.5.1", &manifest("3.6.0", "3.7.0-rc1")),
        Ok(Some("3.6.0".to_owned()))
    );
    assert_eq!(
        newer_stable("3.5.1", &manifest("3.5.1", "3.7.0-rc1")),
        Ok(None)
    );
    assert_eq!(
        newer_stable("3.6.0", &manifest("3.5.1", "3.7.0-rc1")),
        Ok(None)
    );
    assert_eq!(
        newer_stable("3.5.0-rc1", &manifest("3.6.0-rc2", "3.7.0-rc1")),
        Ok(None)
    );
    assert_eq!(
        newer_stable("nonsense", &manifest("3.6.0", "3.7.0-rc1")),
        Ok(None)
    );
    assert_eq!(newer_stable("3.5.1", "not json"), Err(UNREADABLE));
    assert_eq!(
        newer_stable("3.5.1", r#"{"schema":2,"latest":"3.6.0"}"#),
        Err(UNREADABLE)
    );
    assert_eq!(
        newer_stable("3.5.1", r#"{"schema":1,"latest":"soon"}"#),
        Err(UNREADABLE)
    );
}

const TODAY: &str = r#"{"schema":1,"latest":"0.0.0","latestPrerelease":"3.0.0-rc2"}"#;

fn offer(here: &str, manifest: &str) -> Option<String> {
    newer(here, manifest, None).expect("a manifest that reads")
}

#[test]
fn a_candidate_is_offered_the_next_candidate_while_no_stable_exists() {
    assert_eq!(offer("3.0.0-rc1", TODAY).as_deref(), Some("3.0.0-rc2"));
    assert_eq!(offer("3.0.0-rc2", TODAY), None, "it is already there");
}

#[test]
fn a_stable_copy_is_never_walked_onto_a_candidate() {
    assert_eq!(offer("3.0.0", TODAY), None);
    let hostile = r#"{"schema":1,"latest":"3.1.0-rc1"}"#;
    assert_eq!(
        offer("3.0.0", hostile),
        None,
        "a candidate written into the stable field is still a candidate"
    );
}

#[test]
fn a_candidate_takes_the_stable_release_that_passes_it() {
    let shipped = r#"{"schema":1,"latest":"3.0.0","latestPrerelease":"3.0.0-rc2"}"#;
    assert_eq!(offer("3.0.0-rc2", shipped).as_deref(), Some("3.0.0"));
    let both = r#"{"schema":1,"latest":"3.0.0","latestPrerelease":"3.1.0-rc1"}"#;
    assert_eq!(offer("3.0.0-rc2", both).as_deref(), Some("3.1.0-rc1"));
    assert_eq!(
        offer("3.0.0", both),
        None,
        "the stable copy stays on its track"
    );
    let behind = r#"{"schema":1,"latest":"3.0.1","latestPrerelease":"3.0.1-rc1"}"#;
    assert_eq!(
        offer("3.0.0-rc2", behind).as_deref(),
        Some("3.0.1"),
        "a candidate older than the stable one is passed over"
    );
}

#[test]
fn a_stable_copy_is_offered_the_next_stable() {
    let next = r#"{"schema":1,"latest":"3.0.1"}"#;
    assert_eq!(offer("3.0.0", next).as_deref(), Some("3.0.1"));
    assert_eq!(offer("3.0.1", next), None);
    assert_eq!(
        offer("3.1.0", next),
        None,
        "an older number is never offered"
    );
}

#[test]
fn semver_reads_a_dotted_or_two_digit_candidate_as_older_which_is_why_tags_stop_at_rc9() {
    let dotted = r#"{"schema":1,"latest":"0.0.0","latestPrerelease":"3.0.0-rc.3"}"#;
    assert_eq!(offer("3.0.0-rc2", dotted), None);
    let ten = r#"{"schema":1,"latest":"0.0.0","latestPrerelease":"3.0.0-rc10"}"#;
    assert_eq!(offer("3.0.0-rc2", ten), None);
}

#[test]
fn a_manifest_that_does_not_read_is_an_error_and_not_an_answer() {
    for broken in [
        "not json",
        r#"{"schema":1}"#,
        r#"{"schema":2,"latest":"3.0.0"}"#,
        r#"{"schema":1,"latest":"three"}"#,
        r#"{"latest":"3.0.0"}"#,
    ] {
        assert_eq!(
            newer("3.0.0-rc1", broken, None),
            Err(UNREADABLE),
            "{broken}"
        );
    }
    assert_eq!(newer("dev", TODAY, None), Ok(None));
}

#[test]
fn what_was_kept_is_offered_again_only_under_the_same_rule() {
    assert!(allowed("3.0.0-rc3", "3.0.0-rc2", None));
    assert!(allowed("3.0.1", "3.0.0", None));
    assert!(
        !allowed("3.1.0-rc1", "3.0.1", None),
        "a candidate a former candidate found is not offered to the stable copy that replaced it"
    );
    assert!(!allowed("3.0.0", "3.0.0", None));
    assert!(!allowed("2.9.0", "3.0.0", None));
}

#[test]
fn a_candidate_downloads_from_the_candidates_first_and_a_stable_only_from_the_stable() {
    assert_eq!(
        feeds_for("3.0.0-rc2"),
        vec!["candidate.json", "latest.json"]
    );
    assert_eq!(feeds_for("3.0.0"), vec!["latest.json"]);
    assert_eq!(feeds_for("nonsense"), vec!["latest.json"]);
}

#[test]
fn a_copy_refuses_an_update_not_signed_for_its_version() {
    let conf: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).expect("tauri.conf.json reads");
    assert_eq!(
        conf["plugins"]["updater"]["requireSignedVersion"],
        serde_json::Value::Bool(true)
    );
}

#[test]
fn what_the_copy_is_running_decides_the_track_until_the_setting_says_otherwise() {
    assert!(tracking("3.14.1-rc2", None));
    assert!(!tracking("3.14.0", None));
    assert!(tracking("3.14.0", Some(true)));
    assert!(!tracking("3.14.1-rc2", Some(false)));
    assert!(tracking("3.14.1-rc2", Some(true)));
    assert!(!tracking("3.14.0", Some(false)));
}

#[test]
fn a_stable_copy_that_wants_candidates_is_allowed_one_and_one_that_does_not_is_not() {
    assert!(allowed("3.15.0-rc1", "3.14.0", Some(true)));
    assert!(!allowed("3.15.0-rc1", "3.14.0", Some(false)));
    assert!(!allowed("3.15.0-rc1", "3.14.0", None));
    assert!(allowed("3.14.1", "3.14.0", Some(true)));
    assert!(allowed("3.14.1", "3.14.0", Some(false)));
    assert!(!allowed("3.14.0-rc1", "3.14.0", Some(true)));
}

#[test]
fn a_candidate_copy_that_does_not_want_candidates_is_allowed_only_a_stable_release() {
    assert!(!allowed("3.14.1-rc3", "3.14.1-rc2", Some(false)));
    assert!(allowed("3.14.1-rc3", "3.14.1-rc2", Some(true)));
    assert!(allowed("3.14.1-rc3", "3.14.1-rc2", None));
    assert!(allowed("3.14.1", "3.14.1-rc2", Some(false)));
    assert!(!allowed("3.14.0", "3.14.1-rc2", Some(false)));
}

#[test]
fn a_stable_copy_that_wants_candidates_is_offered_the_one_that_beats_the_stable() {
    let both = r#"{"schema":1,"latest":"3.14.1","latestPrerelease":"3.15.0-rc1"}"#;
    assert_eq!(
        newer("3.14.0", both, Some(true)),
        Ok(Some("3.15.0-rc1".to_owned()))
    );
    assert_eq!(
        newer("3.14.0", both, Some(false)),
        Ok(Some("3.14.1".to_owned()))
    );
    assert_eq!(newer("3.14.0", both, None), Ok(Some("3.14.1".to_owned())));
    let behind = r#"{"schema":1,"latest":"3.14.1","latestPrerelease":"3.14.1-rc1"}"#;
    assert_eq!(
        newer("3.14.0", behind, Some(true)),
        Ok(Some("3.14.1".to_owned()))
    );
    let none = r#"{"schema":1,"latest":"3.14.0","latestPrerelease":"3.15.0-rc1"}"#;
    assert_eq!(
        newer("3.14.0", none, Some(true)),
        Ok(Some("3.15.0-rc1".to_owned()))
    );
    assert_eq!(newer("3.14.0", none, Some(false)), Ok(None));
}

#[test]
fn a_candidate_copy_that_does_not_want_candidates_is_offered_only_a_newer_stable_and_never_a_downgrade()
 {
    let manifest = |latest: &str| {
        format!(r#"{{"schema":1,"latest":"{latest}","latestPrerelease":"3.14.1-rc3"}}"#)
    };
    assert_eq!(
        newer("3.14.1-rc2", &manifest("3.14.1"), Some(false)),
        Ok(Some("3.14.1".to_owned()))
    );
    assert_eq!(
        newer("3.14.1-rc2", &manifest("3.14.0"), Some(false)),
        Ok(None)
    );
    assert_eq!(
        newer("3.14.1-rc2", &manifest("3.14.0"), Some(true)),
        Ok(Some("3.14.1-rc3".to_owned()))
    );
    assert_eq!(
        newer("3.14.1-rc2", &manifest("3.14.0"), None),
        Ok(Some("3.14.1-rc3".to_owned()))
    );
}

#[test]
fn the_feed_follows_the_version_on_offer_whatever_the_setting() {
    assert_eq!(
        feeds_for("3.15.0-rc1"),
        vec!["candidate.json", "latest.json"]
    );
    assert_eq!(feeds_for("3.14.1"), vec!["latest.json"]);
}

#[test]
fn a_new_track_forgets_what_the_last_look_found_and_keeps_the_rest() {
    let held = Kept {
        checked_at: Some(100),
        found: Some("3.14.1".to_owned()),
        from: Some("3.14.0".to_owned()),
        staged: Some("3.14.1".to_owned()),
        ..Kept::default()
    };
    assert_eq!(
        unlooked(held),
        Some(Kept {
            from: Some("3.14.0".to_owned()),
            staged: Some("3.14.1".to_owned()),
            ..Kept::default()
        })
    );
    assert_eq!(unlooked(Kept::default()), None);
}
