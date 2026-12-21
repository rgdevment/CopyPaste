use super::*;

fn written(app: Option<&str>, kind: Option<&str>, keep: &str) -> KeepRule {
    KeepRule {
        app: app.map(str::to_owned),
        kind: kind.map(str::to_owned),
        keep: keep.to_owned(),
    }
}

#[test]
fn a_rule_is_understood_only_with_something_to_match_and_a_span() {
    assert!(written(None, None, "24h").understood().is_none());
    assert!(written(None, Some("picture"), "24h").understood().is_none());
    assert!(written(Some("ShareX"), None, "soon").understood().is_none());
    let rule = written(Some("ShareX"), Some("image"), "72h")
        .understood()
        .expect("understood");
    assert_eq!(rule.kind, Some(Kind::Image));
    assert_eq!(rule.lasts, Lasts::Hours(72));
}

#[test]
fn tidying_trims_drops_the_unreadable_and_keeps_the_last_of_twins() {
    let mut skipped = Vec::new();
    let rules = tidied(
        vec![
            written(Some("  ShareX "), Some(" Image "), "72H"),
            written(Some("sharex"), Some("image"), "24h"),
            written(Some("   "), None, "24h"),
            written(Some("Vivaldi"), None, "nonsense"),
            written(None, Some("video"), "forever"),
        ],
        &mut skipped,
    );
    assert_eq!(
        rules,
        vec![
            written(Some("sharex"), Some("image"), "24h"),
            written(None, Some("video"), "forever"),
        ]
    );
    assert!(skipped.is_empty());
}

#[test]
fn skipping_a_kind_goes_to_the_kinds_left_unsaved_and_history_rules_drop() {
    let mut skipped = vec!["token".to_owned()];
    let rules = tidied(
        vec![
            written(None, Some("image"), "skip"),
            written(None, Some("text"), "history"),
            written(Some("ShareX"), Some("token"), "skip"),
        ],
        &mut skipped,
    );
    assert_eq!(skipped, vec!["token".to_owned(), "image".to_owned()]);
    assert_eq!(rules, vec![written(Some("ShareX"), Some("token"), "skip")]);
}

#[test]
fn a_span_for_a_kind_left_unsaved_stays_to_govern_what_is_already_saved() {
    let mut skipped = vec!["token".to_owned()];
    let rules = tidied(vec![written(None, Some("token"), "72h")], &mut skipped);
    assert_eq!(skipped, vec!["token".to_owned()]);
    assert_eq!(rules, vec![written(None, Some("token"), "72h")]);
}

#[test]
fn a_span_and_a_skip_for_one_kind_stay_and_skip_in_either_order() {
    let mut span_first = Vec::new();
    let rules = tidied(
        vec![
            written(None, Some("image"), "72h"),
            written(None, Some("image"), "skip"),
        ],
        &mut span_first,
    );
    assert_eq!(span_first, vec!["image".to_owned()]);
    assert_eq!(rules, vec![written(None, Some("image"), "72h")]);
    let mut skip_first = Vec::new();
    let rules = tidied(
        vec![
            written(None, Some("image"), "skip"),
            written(None, Some("image"), "72h"),
        ],
        &mut skip_first,
    );
    assert_eq!(skip_first, vec!["image".to_owned()]);
    assert_eq!(rules, vec![written(None, Some("image"), "72h")]);
}

#[test]
fn the_rules_cross_the_settings_file_and_back() {
    let config = crate::Config {
        rules: vec![
            written(Some("ShareX"), Some("image"), "72h"),
            written(Some("Vivaldi"), None, "skip"),
            written(None, Some("video"), "restart"),
        ],
        ..crate::Config::default()
    };
    let text = toml::to_string(&config).expect("written");
    let back: crate::Config = toml::from_str(&text).expect("read");
    assert_eq!(back.rules, config.rules);
    assert_eq!(back.keep_rules().len(), 3);
}

#[test]
fn a_settings_file_from_before_the_rules_reads_with_none() {
    let back: crate::Config = toml::from_str("theme = \"dark\"").expect("read");
    assert!(back.rules.is_empty());
}
