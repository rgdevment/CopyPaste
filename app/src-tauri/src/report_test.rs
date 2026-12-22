use super::*;

#[test]
fn the_home_folder_is_hidden_however_its_slashes_or_case_are_written() {
    let said = redact(
        "a copy written to C:\\Users\\Mario\\Desktop\\x.copypaste\nopened c:/users/mario/AppData",
        Some("C:\\Users\\Mario"),
        None,
    );
    assert_eq!(
        said,
        "a copy written to ~\\Desktop\\x.copypaste\nopened ~/AppData"
    );
}

#[test]
fn the_user_name_is_hidden_only_as_a_whole_word() {
    let said = redact(
        "D:\\mario\\backup and MARIO~1 but not marionette",
        Some("C:\\Users\\Mario"),
        Some("mario"),
    );
    assert_eq!(said, "D:\\<user>\\backup and <user>~1 but not marionette");
}

#[test]
fn a_name_too_short_to_hide_safely_is_left_alone() {
    let said = redact("a b c", Some("/"), Some("a"));
    assert_eq!(said, "a b c");
}

#[test]
fn the_tail_starts_on_a_whole_line_and_keeps_the_end() {
    let dir = std::env::temp_dir().join("cp-report-tests");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("tail.log");
    std::fs::write(&path, "first line\nsecond line\nthird\n").expect("written");

    assert_eq!(
        tail_of(&path, 12).as_deref(),
        Some("third\n"),
        "a line cut in half would read as a different message"
    );
    assert_eq!(
        tail_of(&path, 1024).as_deref(),
        Some("first line\nsecond line\nthird\n")
    );
    assert_eq!(tail_of(&dir.join("missing.log"), 1024), None);
}

#[test]
fn the_report_is_named_after_the_day_it_was_saved() {
    assert_eq!(
        named("2026-10-10 12:00:00Z"),
        "copanda-report-2026-10-10.txt"
    );
}

#[test]
fn a_line_said_over_and_over_is_written_once_with_its_count() {
    let log = [
        "2026-10-10 10:00:00Z 7 started",
        "2026-10-10 10:00:01Z 7 the panel said: Slint chain",
        "2026-10-10 10:00:02Z 7 the panel said: Slint chain",
        "2026-10-10 10:00:03Z 7 the panel said: Slint chain",
        "2026-10-10 10:00:04Z 7 done",
    ]
    .join("\n");
    let folded = [
        "2026-10-10 10:00:00Z 7 started",
        "2026-10-10 10:00:01Z 7 the panel said: Slint chain",
        "  (the line above, 2 more times)",
        "2026-10-10 10:00:04Z 7 done",
        "",
    ]
    .join("\n");
    assert_eq!(fold(&log, 100), folded);
}

#[test]
fn only_the_last_lines_are_kept() {
    assert_eq!(fold("a 1 1 x\nb 1 1 y\nc 1 1 z\n", 2), "b 1 1 y\nc 1 1 z\n");
}

#[test]
fn a_name_with_accents_is_hidden_whatever_its_case() {
    let said = redact(
        r"C:\USERS\JOSÉ\x and müller and MÜLLER",
        Some(r"C:\Users\José"),
        Some("Müller"),
    );
    assert_eq!(said, r"~\x and <user> and <user>");
}

fn at(clock: &str, what: &str) -> String {
    format!("2026-10-10 {clock}Z 7 {what}")
}

#[test]
fn an_old_panic_keeps_its_place_and_loses_its_message() {
    assert_eq!(
        scrubbed("panic at src/a.rs:12:5: index 3 is out of range for the secret-thing"),
        format!("panic at src/a.rs:12:5: {}", cp_core::note::WITHHELD)
    );
    assert_eq!(
        scrubbed(r"panic at C:\Users\x\src\a.rs:12:5: it said: something private"),
        format!(
            r"panic at C:\Users\x\src\a.rs:12:5: {}",
            cp_core::note::WITHHELD
        )
    );
}

#[test]
fn an_old_panic_that_could_not_be_placed_loses_its_message() {
    assert_eq!(
        scrubbed("a panic that could not be placed: something private"),
        format!(
            "a panic that could not be placed: {}",
            cp_core::note::WITHHELD
        )
    );
}

#[test]
fn a_relayed_panic_loses_the_message_lines_and_the_pointer_to_the_logs() {
    let log = [
        at("10:00:00", "started"),
        at(
            "10:00:01",
            "the panel said: thread 'main' (123) panicked at src/a.rs:1:2:",
        ),
        at("10:00:01", "the panel said: a secret message"),
        at("10:00:01", "the panel said: and a second line"),
        at(
            "10:00:01",
            "the panel said: note: run with `RUST_BACKTRACE=1` environment variable",
        ),
        at(
            "10:00:01",
            "the panel said: anything worth noting is written to C:\\Users\\x\\logs",
        ),
        at("10:00:02", "done"),
    ]
    .join("\n");
    let clean = scrub(&log);
    assert!(!clean.contains("secret"), "{clean}");
    assert!(!clean.contains("second line"), "{clean}");
    assert!(!clean.contains("anything worth noting"), "{clean}");
    let want = [
        at("10:00:00", "started"),
        at(
            "10:00:01",
            "the panel said: thread 'main' (123) panicked at src/a.rs:1:2:",
        ),
        at("10:00:01", &format!("the panel said: {LEFT_OUT}")),
        at("10:00:01", &format!("the panel said: {LEFT_OUT}")),
        at(
            "10:00:01",
            "the panel said: note: run with `RUST_BACKTRACE=1` environment variable",
        ),
        at("10:00:02", "done"),
        String::new(),
    ]
    .join("\n");
    assert_eq!(clean, want);
}

#[test]
fn what_the_panel_says_after_a_panic_is_kept_once_the_panic_is_over() {
    let log = [
        at(
            "10:00:01",
            "the panel said: thread 'main' panicked at a.rs:1:2:",
        ),
        at("10:00:01", "the panel said: message"),
        at(
            "10:00:01",
            "the panel said: note: run with `RUST_BACKTRACE=1`",
        ),
        at("10:00:02", "the panel said: something else"),
    ]
    .join("\n");
    assert!(scrub(&log).contains("the panel said: something else"));
}

#[test]
fn a_second_start_loses_its_arguments_and_where_it_came_from() {
    let said = scrubbed(
        "a second start came while this one was starting and was let go: [--secret] from C:\\x",
    );
    assert_eq!(
        said,
        "a second start came while this one was starting and was let go"
    );
}

#[test]
fn an_old_backup_line_loses_its_path() {
    assert_eq!(
        scrubbed("a copy written to C:\\Users\\x\\b.cpbackup: 12 items"),
        "a copy was written: 12 items"
    );
    assert_eq!(
        scrubbed("3 items came from C:\\x\\y.cpbackup and 4 were already here"),
        "3 items came from a copy and 4 were already here"
    );
}

#[test]
fn an_old_starting_over_line_loses_its_path() {
    assert_eq!(
        scrubbed("starting over /Users/x/Library/history.db"),
        "starting over"
    );
}

#[test]
fn the_other_old_lines_that_carried_a_folder_lose_it() {
    assert_eq!(
        scrubbed("the data moved to D:\\own\\folder: 5 items"),
        "the data moved: 5 items"
    );
    assert_eq!(
        scrubbed("the data now lives in D:\\own, which already held a history"),
        "the data now lives in a folder that already held a history"
    );
}

#[test]
fn a_line_without_a_stamp_is_left_out_because_it_may_carry_a_message() {
    let log = format!(
        "{}\n  left: \"CANARY\"\n\n right: \"x\"\n",
        at("10:00:00", "panic at src/a.rs:3: assertion failed")
    );
    let said = scrub(&log);
    assert!(!said.contains("CANARY"), "{said}");
    assert_eq!(said.matches(UNTIMED).count(), 2, "{said}");
}

#[test]
fn a_relayed_panic_stays_left_out_across_lines_the_settings_wrote_between() {
    let log = [
        at(
            "10:00:00",
            "the panel said: thread 'main' (9) panicked at src/y.rs:3:4:",
        ),
        at(
            "10:00:00",
            "the panel closed on its own, code None, signal None, fell true",
        ),
        at(
            "10:00:00",
            "the panel said: called unwrap on an Err value: \"CANARY\"",
        ),
        at(
            "10:00:00",
            "the panel said: note: run with `RUST_BACKTRACE=1` environment variable",
        ),
        at("10:00:01", "the panel said: a warning after it"),
    ]
    .join("\n");
    let said = scrub(&log);
    assert!(!said.contains("CANARY"), "{said}");
    assert!(said.contains("a warning after it"), "{said}");
    assert!(said.contains("panicked at src/y.rs:3:4"), "{said}");
}

#[test]
fn two_panics_in_a_row_are_never_folded_into_one() {
    let log = [
        at(
            "10:00:00",
            "panic in thread 'main' at src/a.rs:12:5: x · frames +12 +34",
        ),
        at(
            "10:00:01",
            "panic in thread 'main' at src/a.rs:99:1: x · frames +56 +78",
        ),
    ]
    .join("\n");
    let said = fold(&log, 100);
    assert!(said.contains("src/a.rs:99:1"), "{said}");
    assert!(!said.contains("more like"), "{said}");
}

#[test]
fn the_last_panic_is_the_latest_whichever_log_it_came_from() {
    let lines = vec![
        at(
            "09:00:00",
            "panic in thread 'main' at src/gui.rs:1:1: x · frames none",
        ),
        at(
            "08:00:00",
            "panic in thread 'main' at src/panel.rs:1:1: x · frames none",
        ),
    ];
    let tally = tally(&lines, "2026-12-08 10:00:00Z");
    assert!(
        tally
            .last_panic
            .as_deref()
            .is_some_and(|it| it.contains("src/gui.rs")),
        "{tally:?}"
    );
}

#[test]
fn a_line_that_says_nothing_private_is_kept_whole() {
    let log = format!("{}\n", at("10:00:00", "the panel hid: a window opened"));
    assert_eq!(scrub(&log), log);
}

#[test]
fn lines_that_differ_only_in_their_numbers_fold_into_one() {
    let log = [
        at("10:00:00", "the paste took 1200 ms"),
        at("10:00:01", "the paste took 1300 ms"),
        at("10:00:02", "the paste took 1450 ms"),
        at("10:00:03", "done"),
    ]
    .join("\n");
    let folded = fold(&log, 100);
    assert_eq!(
        folded,
        [
            at("10:00:00", "the paste took 1200 ms"),
            "  (2 more like the line above, with other numbers)".to_owned(),
            at("10:00:03", "done"),
            String::new(),
        ]
        .join("\n")
    );
}

#[test]
fn one_line_that_differs_only_in_its_numbers_says_one_more() {
    let log = [
        at("10:00:00", "the paste took 1200 ms"),
        at("10:00:01", "the paste took 1300 ms"),
    ]
    .join("\n");
    assert!(
        fold(&log, 100).ends_with("  (one more like the line above, with other numbers)\n"),
        "{}",
        fold(&log, 100)
    );
}

#[test]
fn identical_lines_keep_the_old_wording() {
    let log = [
        at("10:00:00", "same"),
        at("10:00:00", "same"),
        at("10:00:00", "same"),
    ]
    .join("\n");
    assert!(fold(&log, 100).ends_with("  (the line above, 2 more times)\n"));
    let once = [at("10:00:00", "same"), at("10:00:00", "same")].join("\n");
    assert!(fold(&once, 100).ends_with("  (the line above, once more)\n"));
}

#[test]
fn a_different_line_in_between_stops_a_fold() {
    let log = [
        at("10:00:00", "a 1"),
        at("10:00:00", "b 1"),
        at("10:00:00", "a 2"),
    ]
    .join("\n");
    assert_eq!(fold(&log, 100).lines().count(), 3);
}

const NOW: &str = "2026-10-10 12:00:00Z";

fn counted(lines: &[String]) -> Tally {
    tally(lines, NOW)
}

#[test]
fn every_kind_of_trouble_is_counted_on_its_own() {
    let lines = vec![
        at(
            "11:00:00",
            "panic in thread 'main' at a.rs:1:2: x · frames +1",
        ),
        at("11:00:01", "panic at a.rs:1:2: old"),
        at("11:00:02", "a panic that could not be placed: x"),
        at(
            "11:00:03",
            "the run before this one ended without saying goodbye",
        ),
        at("11:00:04", "the panel closed on its own"),
        at("11:00:05", "the panel closed on its own"),
        at("11:00:06", "the panel is being restarted"),
        at("11:00:07", "it stays on the clipboard, unpasted"),
        at("11:00:08", "no window was left to paste"),
        at("11:00:09", "pasted plain onto the clipboard, unpasted"),
        at("11:00:10", "the paste took 1500 ms"),
        at("11:00:11", "the settings window failed: TypeError"),
        at("11:00:12", "something nobody counts"),
        at("11:00:13", "a library failed, wgpu: it broke"),
        at("11:00:14", "a library warned, wry: careful"),
        at("11:00:15", "a library warned, tao: careful"),
    ];
    assert_eq!(
        counted(&lines),
        Tally {
            panics: 3,
            without_goodbye: 1,
            panel_fell: 2,
            panel_restarts: 1,
            failed_pastes: 3,
            slow_pastes: 1,
            faults: 1,
            library_failures: 1,
            library_warnings: 2,
            hid: Vec::new(),
            last_panic: Some(at("11:00:02", "a panic that could not be placed: x")),
        }
    );
}

#[test]
fn only_the_last_day_is_counted_but_the_last_panic_is_found_further_back() {
    let lines = vec![
        "2026-10-09 11:59:59Z 7 panic in thread 'main' at a.rs:1:2: old · frames none".to_owned(),
        "2026-10-09 12:00:00Z 7 the panel closed on its own".to_owned(),
        "2026-10-09 11:59:59Z 7 the panel closed on its own".to_owned(),
    ];
    let tally = counted(&lines);
    assert_eq!(tally.panics, 0);
    assert_eq!(tally.panel_fell, 1);
    assert_eq!(
        tally.last_panic.as_deref(),
        Some(lines[0].as_str()),
        "a panic from last week is still the last one"
    );
}

#[test]
fn lines_without_a_readable_time_are_not_counted() {
    let lines = vec![
        "the panel closed on its own".to_owned(),
        "  (the line above, 2 more times)".to_owned(),
        "2026-10-10 xx:00:00Z 7 the panel closed on its own".to_owned(),
        String::new(),
    ];
    assert_eq!(counted(&lines), Tally::default());
}

#[test]
fn a_now_that_cannot_be_read_counts_nothing_recent() {
    let lines = vec![at("11:00:00", "the panel closed on its own")];
    assert_eq!(tally(&lines, "garbage").panel_fell, 0);
}

#[test]
fn the_reasons_the_panel_hid_are_grouped_in_the_order_they_first_came() {
    let lines = vec![
        at("11:00:00", "the panel hid: lost focus"),
        at("11:00:01", "the panel hid: escape"),
        at("11:00:02", "the panel hid: lost focus"),
        at("11:00:03", "the panel hid: lost focus"),
    ];
    assert_eq!(
        counted(&lines).hid,
        vec![("lost focus".to_owned(), 3), ("escape".to_owned(), 1)]
    );
}

#[test]
fn a_line_is_parted_in_its_time_and_what_it_says() {
    assert_eq!(
        parted("2026-10-10 10:00:00Z 7 what was said here"),
        Some(("2026-10-10 10:00:00Z", "what was said here"))
    );
    assert_eq!(parted("short"), None);
    assert_eq!(parted("2026-10-10 10:00:00Z"), None);
    assert_eq!(parted("2026-10-10 10:00:00Z 7"), None);
    assert_eq!(parted("not a stamp at all here 7 what"), None);
    assert_eq!(parted("ééééééééééééééééééééé 7 what"), None);
}

fn facts() -> Facts {
    Facts {
        version: "3.13.0".to_owned(),
        arch: "x86_64".to_owned(),
        route: "download".to_owned(),
        build: "abc123".to_owned(),
        system: "Windows 11".to_owned(),
        runtime: "Tauri 2 · Slint 1 · WebView 3".to_owned(),
        now: NOW.to_owned(),
        up: "5 min".to_owned(),
        updated: "none recorded".to_owned(),
        installed: "C:\\Apps\\CoPanda".to_owned(),
        data: "own folder, within reach".to_owned(),
        history: "10 items, 1.5 MB".to_owned(),
        backed_up: "none recorded".to_owned(),
        settings: vec![
            ("theme".to_owned(), "dark".to_owned()),
            ("font".to_owned(), "own".to_owned()),
        ],
    }
}

#[test]
fn the_summary_says_every_fact_in_its_place() {
    let tally = Tally {
        panics: 1,
        without_goodbye: 2,
        panel_fell: 3,
        panel_restarts: 4,
        failed_pastes: 5,
        slow_pastes: 6,
        faults: 7,
        library_failures: 8,
        library_warnings: 9,
        hid: vec![("lost focus".to_owned(), 2), ("escape".to_owned(), 1)],
        last_panic: Some("the last one".to_owned()),
    };
    assert_eq!(
        summary(&facts(), &tally),
        "CoPanda report, format 1
app: 3.13.0 · x86_64 · download · build abc123
system: Windows 11
runtime: Tauri 2 · Slint 1 · WebView 3
written: 2026-10-10 12:00:00Z
up: 5 min
last update: none recorded
installed in: C:\\Apps\\CoPanda
data: own folder, within reach
history: 10 items, 1.5 MB
last backup: none recorded
last 24 h: panics 1 · runs ended without goodbye 2 · panel closed on its own 3 · panel restarts 4 · failed pastes 5 · slow pastes 6 · settings window faults 7 · library errors 8 · library warnings 9
panel hid in 24 h: lost focus 2 · escape 1
last panic: the last one
settings:
  theme: dark
  font: own
"
    );
}

#[test]
fn a_quiet_day_says_none_where_there_is_nothing_to_say() {
    let said = summary(&facts(), &Tally::default());
    assert!(said.contains("\npanel hid in 24 h: none\n"), "{said}");
    assert!(said.contains("\nlast panic: none\n"), "{said}");
    assert!(said.contains("\nlast 24 h: panics 0 · "), "{said}");
}

#[test]
fn the_settings_say_whether_the_fonts_are_own_or_the_systems_and_never_which() {
    let said = settings_said(&cp_config::Config::default());
    let find = |key: &str| {
        said.iter()
            .find(|(it, _)| it == key)
            .map(|(_, v)| v.as_str())
    };
    assert_eq!(find("font"), Some("system"));
    assert_eq!(find("code-font"), Some("system"));
    let chosen = cp_config::Config {
        font: Some("Comic Secret Sans".to_owned()),
        code_font: Some("Fira Private".to_owned()),
        ..cp_config::Config::default()
    };
    let said = settings_said(&chosen);
    let find = |key: &str| {
        said.iter()
            .find(|(it, _)| it == key)
            .map(|(_, v)| v.as_str())
    };
    assert_eq!(find("font"), Some("own"));
    assert_eq!(find("code-font"), Some("own"));
    let all = format!("{said:?}");
    assert!(!all.contains("Comic"), "{all}");
    assert!(!all.contains("Fira"), "{all}");
}

#[test]
fn the_settings_say_the_colours_are_own_and_never_which() {
    let find = |kept: &cp_config::Config| {
        settings_said(kept)
            .into_iter()
            .find(|(key, _)| key == "colors")
            .map(|(_, value)| value)
    };
    assert_eq!(find(&cp_config::Config::default()), None);
    let chosen = cp_config::Config {
        colors: cp_config::look::Colors {
            dark: cp_config::look::Tokens {
                accent: Some(0xFF8800),
                ..cp_config::look::Tokens::default()
            },
            ..cp_config::look::Colors::default()
        },
        ..cp_config::Config::default()
    };
    assert_eq!(find(&chosen), Some("own".to_owned()));
    let all = format!("{:?}", settings_said(&chosen)).to_lowercase();
    assert!(
        !all.contains("ff8800") && !all.contains("16746496"),
        "{all}"
    );
}

#[test]
fn the_settings_say_which_tags_have_a_rule_and_its_mode_and_never_what_it_looks_for() {
    let kept = cp_config::Config {
        tag_rules: vec![cp_config::tag_rules::TagRule {
            tag: "facturas".to_owned(),
            how: cp_config::tag_rules::Mode::Regex,
            text: "secreto-4471".to_owned(),
        }],
        ..cp_config::Config::default()
    };
    let said = settings_said(&kept);
    let rules = said
        .iter()
        .find(|(key, _)| key == "tag-rules")
        .map(|(_, value)| value.as_str())
        .expect("said");
    assert!(rules.contains("facturas"), "{rules}");
    assert!(rules.contains("regex"), "{rules}");
    let all = format!("{said:?}");
    assert!(!all.contains("secreto-4471"), "{all}");
}

#[test]
fn the_settings_leave_out_what_says_nothing_about_a_problem() {
    let kept = cp_config::Config {
        welcomed: Some("3.0.0".to_owned()),
        ..cp_config::Config::default()
    };
    let said = settings_said(&kept);
    for left_out in ["welcomed", "updates-itself-put-off", "revised"] {
        assert!(said.iter().all(|(key, _)| key != left_out), "{said:?}");
    }
    assert!(!said.is_empty());
    assert!(said.iter().all(|(_, value)| value != "null"), "{said:?}");
}

#[test]
fn the_data_folder_is_named_only_when_it_is_the_usual_one() {
    use cp_core::elsewhere::Lives;
    let usual = data_said(Some(Lives::Usual(PathBuf::from("/usual/place"))));
    assert!(usual.starts_with("usual folder, "), "{usual}");
    assert!(usual.contains("place"), "{usual}");
    let chosen = data_said(Some(Lives::Chosen(PathBuf::from("/secret/chosen"))));
    assert_eq!(chosen, "own folder, within reach");
    let lost = data_said(Some(Lives::Unreachable(PathBuf::from("/secret/lost"))));
    assert_eq!(lost, "own folder, out of reach");
    assert_eq!(data_said(None), "unknown");
}

#[test]
fn an_own_folder_is_hidden_written_with_either_kind_of_slash() {
    assert_eq!(
        hide_folder(
            "from D:\\own\\data\\history.db and D:/own/data/x",
            Some("D:\\own\\data")
        ),
        "from <data>\\history.db and <data>/x"
    );
    assert_eq!(hide_folder("untouched D:\\own", None), "untouched D:\\own");
    assert_eq!(hide_folder("a /x b", Some("/x")), "a /x b");
}

#[test]
fn a_time_span_is_said_in_the_biggest_units_that_apply() {
    assert_eq!(span(0), "0 min");
    assert_eq!(span(59), "0 min");
    assert_eq!(span(61), "1 min");
    assert_eq!(span(3_600 + 120), "1 h 2 min");
    assert_eq!(span(86_400 * 2 + 3_600 * 3 + 60 * 4), "2 d 3 h 4 min");
}

#[test]
fn a_size_is_said_in_megabytes_with_one_decimal() {
    assert_eq!(size_said(0), "0.0 MB");
    assert_eq!(size_said(1_572_864), "1.5 MB");
    assert_eq!(size_said(1024 * 1024 * 100), "100.0 MB");
}

#[test]
fn nothing_private_from_an_old_log_survives_into_the_report() {
    let marker = "MARKER-7f3a";
    let own = "D:\\Own-MARKER-7f3a\\data";
    let log = [
        at(
            "10:00:00",
            &format!("panic at C:\\src\\a.rs:12:5: it held {marker}"),
        ),
        at("10:00:01", &format!("a panic that could not be placed: {marker}")),
        at(
            "10:00:02",
            "the panel said: thread 'main' (1) panicked at a.rs:1:2:",
        ),
        at("10:00:02", &format!("the panel said: {marker} inside")),
        at(
            "10:00:02",
            "the panel said: note: run with `RUST_BACKTRACE=1` environment variable",
        ),
        at(
            "10:00:03",
            &format!(
                "a second start came while this one was starting and was let go: [{marker}] from C:\\{marker}"
            ),
        ),
        at(
            "10:00:04",
            &format!("a copy written to C:\\Users\\x\\{marker}.cpbackup: 12 items"),
        ),
        at(
            "10:00:05",
            &format!("3 items came from C:\\x\\{marker}.cpbackup and 4 were already here"),
        ),
        at("10:00:06", &format!("starting over /Users/x/{marker}/history.db")),
        at("10:00:07", &format!("the data moved to {own}: 5 items")),
    ]
    .join("\n");
    let clean = scrub(&log);
    let out = redact(
        &hide_folder(
            &format!("{}{clean}", summary(&facts(), &tally(&[], NOW))),
            Some(own),
        ),
        Some("C:\\Users\\x"),
        Some("x"),
    );
    assert!(!out.contains(marker), "{out}");
    assert!(!out.contains("MARKER"), "{out}");
}

#[test]
fn an_old_move_line_with_files_left_behind_loses_its_folder() {
    let said = scrubbed("the data moved to /own/MARKER: 5 files, 2 left behind");
    assert!(!said.contains("MARKER"), "{said}");
    assert!(said.contains("5 files, 2 left behind"), "{said}");
}

#[test]
fn a_relayed_panic_without_its_hint_stops_hiding_lines_once_its_moment_is_over() {
    let log = [
        at(
            "10:00:00",
            "the panel said: thread 'errands' (9) panicked at src/y.rs:3:4:",
        ),
        at("10:00:00", "the panel said: called unwrap on CANARY"),
        at("10:05:00", "the panel said: a warning much later"),
    ]
    .join("\n");
    let said = scrub(&log);
    assert!(!said.contains("CANARY"), "{said}");
    assert!(said.contains("a warning much later"), "{said}");
}

#[test]
fn a_relayed_line_that_only_mentions_a_panic_hides_nothing_after_it() {
    let log = [
        at(
            "10:00:00",
            "the panel said: worker panicked at startup, retrying",
        ),
        at(
            "10:00:00",
            "the panel said: Slint: long callback chain detected",
        ),
    ]
    .join("\n");
    let said = scrub(&log);
    assert!(
        said.contains("Slint: long callback chain detected"),
        "{said}"
    );
    assert!(!said.contains(LEFT_OUT), "{said}");
}
