use super::*;

fn rule(app: Option<&str>, kind: Option<Kind>, lasts: Lasts) -> Rule {
    Rule {
        app: app.map(str::to_owned),
        kind,
        lasts,
    }
}

#[test]
fn what_is_written_reads_back_the_same() {
    for lasts in [
        Lasts::Skip,
        Lasts::Restart,
        Lasts::Forever,
        Lasts::History,
        Lasts::Hours(1),
        Lasts::Hours(72),
        Lasts::Hours(AT_MOST_HOURS),
    ] {
        assert_eq!(Lasts::read(&lasts.said()), Some(lasts));
    }
    assert_eq!(Lasts::read(" Forever "), Some(Lasts::Forever));
}

#[test]
fn nonsense_and_spans_out_of_reach_are_not_read() {
    for said in ["", "soon", "0h", "-3h", "3d", "h", "1.5h"] {
        assert_eq!(Lasts::read(said), None, "{said}");
    }
}

#[test]
fn a_span_beyond_the_most_is_read_as_the_most() {
    for said in [
        format!("{}h", AT_MOST_HOURS + 1),
        "4294967296h".to_owned(),
        "99999999999999h".to_owned(),
        "4294967295h".to_owned(),
    ] {
        assert_eq!(
            Lasts::read(&said),
            Some(Lasts::Hours(AT_MOST_HOURS)),
            "{said}"
        );
    }
    assert_eq!(
        Lasts::read(&format!("{}h", AT_MOST_HOURS - 1)),
        Some(Lasts::Hours(AT_MOST_HOURS - 1))
    );
    for said in ["0h", "-3h", "-99999999999999h", "00h"] {
        assert_eq!(Lasts::read(said), None, "{said}");
    }
}

#[test]
fn the_most_specific_rule_decides() {
    let rules = [
        rule(None, Some(Kind::Image), Lasts::Hours(72)),
        rule(Some("ShareX"), None, Lasts::Forever),
        rule(Some("ShareX"), Some(Kind::Image), Lasts::Hours(1)),
    ];
    assert_eq!(
        keeping(&rules, Some("sharex"), Some(Kind::Image)),
        Lasts::Hours(1)
    );
    assert_eq!(
        keeping(&rules, Some("ShareX"), Some(Kind::Text)),
        Lasts::Forever
    );
    assert_eq!(
        keeping(&rules, Some("Vivaldi"), Some(Kind::Image)),
        Lasts::Hours(72)
    );
    assert_eq!(
        keeping(&rules, Some("Vivaldi"), Some(Kind::Text)),
        Lasts::History
    );
    assert_eq!(keeping(&rules, None, Some(Kind::Image)), Lasts::Hours(72));
    assert_eq!(keeping(&[], Some("Vivaldi"), None), Lasts::History);
}

#[test]
fn an_app_rule_like_the_history_shields_it_from_a_kind_rule() {
    let rules = [
        rule(None, Some(Kind::Image), Lasts::Hours(24)),
        rule(Some("Vivaldi"), None, Lasts::History),
    ];
    assert_eq!(
        keeping(&rules, Some("Vivaldi"), Some(Kind::Image)),
        Lasts::History
    );
}

#[test]
fn skipping_an_app_wins_over_any_span_and_only_counts_at_capture() {
    let rules = [
        rule(Some("ShareX"), None, Lasts::Skip),
        rule(Some("ShareX"), Some(Kind::Image), Lasts::Hours(3)),
    ];
    assert!(left_out(&rules, Some("SHAREX"), Some(Kind::Image)));
    assert!(left_out(&rules, Some("ShareX"), None));
    assert!(!left_out(&rules, Some("Vivaldi"), Some(Kind::Image)));
    assert!(!left_out(&rules, None, Some(Kind::Image)));
    assert_eq!(
        keeping(&rules, Some("ShareX"), Some(Kind::Image)),
        Lasts::Hours(3)
    );
    assert_eq!(
        keeping(&rules, Some("ShareX"), Some(Kind::Text)),
        Lasts::History
    );
}

#[test]
fn skipping_one_kind_of_an_app_leaves_its_other_kinds() {
    let rules = [rule(Some("Vivaldi"), Some(Kind::Image), Lasts::Skip)];
    assert!(left_out(&rules, Some("vivaldi"), Some(Kind::Image)));
    assert!(!left_out(&rules, Some("vivaldi"), Some(Kind::Text)));
}

#[test]
fn a_kind_rule_never_skips_at_capture_that_is_the_kinds_list() {
    let rules = [rule(None, Some(Kind::Image), Lasts::Skip)];
    assert!(!left_out(&rules, Some("ShareX"), Some(Kind::Image)));
}

#[test]
fn each_span_cuts_where_it_should() {
    let now = 10 * AN_HOUR_MS;
    assert_eq!(
        cutoff(Lasts::Hours(3), now, None, None),
        Some(7 * AN_HOUR_MS)
    );
    assert_eq!(cutoff(Lasts::Forever, now, Some(AN_HOUR_MS), Some(5)), None);
    assert_eq!(
        cutoff(Lasts::History, now, Some(AN_HOUR_MS), None),
        Some(9 * AN_HOUR_MS)
    );
    assert_eq!(cutoff(Lasts::History, now, None, None), None);
    assert_eq!(cutoff(Lasts::Restart, now, None, Some(1234)), Some(1234));
    assert_eq!(cutoff(Lasts::Restart, now, Some(AN_HOUR_MS), None), None);
}
