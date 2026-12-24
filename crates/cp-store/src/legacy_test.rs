use super::*;

#[test]
fn the_numbers_the_2x_stores_are_not_the_positions_of_its_enum() {
    for (said, want) in [
        (0, Kind::Text),
        (1, Kind::Image),
        (2, Kind::File),
        (3, Kind::Folder),
        (4, Kind::Link),
        (5, Kind::Audio),
        (6, Kind::Video),
        (7, Kind::Email),
        (8, Kind::Phone),
        (9, Kind::Color),
        (10, Kind::Ip),
        (11, Kind::Uuid),
        (12, Kind::Json),
    ] {
        assert_eq!(
            kind_of(said),
            Some(want),
            "the 2.x wrote {said} for {want:?} and that number is in its database, not ours"
        );
    }
    assert_eq!(
        kind_of(-1),
        Some(Kind::Text),
        "what the 2.x could not tell apart arrives as text"
    );
    assert_eq!(kind_of(99), Some(Kind::Text));
}

#[test]
fn what_carries_a_path_instead_of_its_content_is_known() {
    assert!(holds_a_path(Kind::Image));
    assert!(holds_a_path(Kind::File));
    assert!(holds_a_path(Kind::Video));
    assert!(!holds_a_path(Kind::Text));
    assert!(!holds_a_path(Kind::Link));
}

#[test]
fn metadata_that_is_not_an_object_brings_nothing_and_does_not_fail() {
    assert!(meta_in(None).is_empty());
    assert!(meta_in(Some("")).is_empty());
    assert!(meta_in(Some("not json at all")).is_empty());
    assert!(meta_in(Some("[1, 2, 3]")).is_empty());
}

#[test]
fn metadata_comes_across_as_pairs_whatever_the_json_held() {
    let mut pairs = meta_in(Some(
        r#"{"width": 1920, "artist": "alguien", "empty": "", "nothing": null}"#,
    ));
    pairs.sort();
    assert_eq!(
        pairs,
        vec![
            ("artist".to_owned(), "alguien".to_owned()),
            ("width".to_owned(), "1920".to_owned())
        ],
        "numbers keep their value, and what says nothing is left out"
    );
}

#[test]
fn a_name_from_the_2x_says_where_it_came_from() {
    let row = Row {
        uuid: "abc-123".to_owned(),
        content: String::new(),
        kind: Kind::Text,
        created_at: 1,
        modified_at: 1,
        app: None,
        pinned: false,
        label: None,
        colour: 0,
        meta: None,
        pastes: 0,
        broken: None,
    };
    assert_eq!(named(&row, 9), "2x-abc-123");
    let nameless = Row {
        uuid: String::new(),
        ..row
    };
    assert!(named(&nameless, 9).starts_with('9'));
}

fn text_item(what: &str) -> cp_core::item::Item {
    cp_core::item::Item {
        kind: Some(Kind::Text),
        formats: vec![cp_core::item::Format {
            id: SYNTHETIC_TEXT.into(),
            payload: cp_core::item::Payload::Inline(what.as_bytes().to_vec()),
        }],
    }
}

const FORMER: &str = "CREATE TABLE clipboard_items (
            id TEXT NOT NULL PRIMARY KEY,
            content TEXT NOT NULL,
            type INTEGER NOT NULL,
            created_at INTEGER NOT NULL,
            modified_at INTEGER NOT NULL,
            app_source TEXT,
            is_pinned INTEGER NOT NULL DEFAULT 0,
            label TEXT,
            card_color INTEGER NOT NULL DEFAULT 0,
            metadata TEXT,
            paste_count INTEGER NOT NULL DEFAULT 0,
            content_hash TEXT,
            thumb_path TEXT,
            broken_since INTEGER);";

fn a_former_history(dir: &Path, picture: &Path) -> std::path::PathBuf {
    let at = dir.join("clipboard.db");
    let db = Connection::open(&at).expect("opened");
    db.execute_batch(FORMER).expect("made");
    let mut put = db
        .prepare(
            "INSERT INTO clipboard_items
                 (id, content, type, created_at, modified_at, app_source, is_pinned, label,
                  card_color, metadata, paste_count, content_hash, thumb_path, broken_since)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
        )
        .expect("prepared");
    put.execute(rusqlite::params![
        "one",
        "just some text",
        0,
        1_000,
        1_000,
        "Mail",
        0,
        None::<String>,
        0,
        None::<String>,
        3,
        "h1",
        None::<String>,
        None::<i64>
    ])
    .expect("stored");
    put.execute(rusqlite::params![
        "two",
        picture.to_string_lossy(),
        1,
        2_000,
        2_000,
        "Preview",
        1,
        "the receipt",
        2,
        r#"{"width": 800}"#,
        0,
        "h2",
        None::<String>,
        None::<i64>
    ])
    .expect("stored");
    put.execute(rusqlite::params![
        "three",
        "/gone/for/good.png",
        1,
        3_000,
        3_000,
        None::<String>,
        0,
        None::<String>,
        0,
        None::<String>,
        0,
        "h3",
        None::<String>,
        None::<i64>
    ])
    .expect("stored");
    put.execute(rusqlite::params![
        "four",
        "https://example.com",
        4,
        4_000,
        4_000,
        None::<String>,
        0,
        None::<String>,
        0,
        None::<String>,
        0,
        "h4",
        None::<String>,
        9_000
    ])
    .expect("stored");
    put.execute(rusqlite::params![
        "five",
        "{\"a\": 1}",
        12,
        5_000,
        5_000,
        None::<String>,
        0,
        None::<String>,
        0,
        None::<String>,
        0,
        "h5",
        None::<String>,
        None::<i64>
    ])
    .expect("stored");
    drop(put);
    drop(db);
    at
}

#[test]
fn a_history_from_the_2x_crosses_with_what_the_3_0_can_hold() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"\x89PNG-pretend").expect("written");
    let former = a_former_history(there.path(), &picture);

    let looked = look(&former, 0, &crate::Policy::default()).expect("looked");
    assert_eq!(looked.items, 5);
    assert_eq!(looked.pictures, 2);
    assert_eq!(looked.pictures_gone, 1, "one picture is no longer on disk");
    assert_eq!(looked.pinned, 1);
    assert_eq!(looked.labelled, 1);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    let brought = bring(&former, &into, 9_999).expect("brought");
    assert_eq!(brought.added, 5);
    assert_eq!(brought.already, 0);
    assert_eq!(brought.refused, 0);
    assert_eq!(
        brought.without_their_picture, 1,
        "the one whose file is gone arrives as the path it pointed at"
    );

    let page = into
        .list(
            &crate::Filter {
                broken: crate::Broken::Shown,
                ..Default::default()
            },
            20,
            None,
        )
        .expect("listed");
    assert_eq!(page.rows.len(), 5);

    let picture_row = page
        .rows
        .iter()
        .find(|one| one.label.as_deref() == Some("the receipt"))
        .expect("the labelled one is here");
    assert_eq!(picture_row.kind, Some(Kind::Image));
    assert!(picture_row.pinned, "what was pinned is still pinned");
    assert_eq!(picture_row.app.as_deref(), Some("Preview"));
    assert_eq!(picture_row.color, 2, "and its colour crossed too");
    let bytes = into
        .payload_of(picture_row.id, SYNTHETIC_IMAGE)
        .expect("read")
        .expect("the picture itself, not its path");
    assert_eq!(bytes, b"\x89PNG-pretend");
    let meta = into.all_meta(picture_row.id).expect("read");
    assert_eq!(meta, vec![("width".to_owned(), "800".to_owned())]);

    let link = page
        .rows
        .iter()
        .find(|one| one.kind == Some(Kind::Link))
        .expect("the link is here");
    assert!(link.broken_since.is_some(), "what was broken stays broken");

    assert!(
        page.rows.iter().any(|one| one.kind == Some(Kind::Json)),
        "the 2.x told json apart and so does this"
    );
}

#[test]
fn bringing_the_same_history_twice_adds_nothing_the_second_time() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    let first = bring(&former, &into, 1).expect("brought");
    let again = bring(&former, &into, 2).expect("brought again");
    assert_eq!(first.added, 5);
    assert_eq!(again.added, 0);
    assert_eq!(again.already, 5);
    assert_eq!(into.count().expect("counted"), 5);
}

#[test]
fn a_private_twin_of_a_2x_item_is_made_regular_and_not_added_twice() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    let twin = into
        .insert_private(
            "twin",
            &text_item("just some text"),
            "just some text",
            1,
            Some("1:2:3"),
        )
        .expect("stored");
    let brought = bring(&former, &into, 2).expect("brought");
    assert_eq!(brought.added, 4);
    assert_eq!(brought.already, 1);
    assert!(!into.is_private(twin).expect("read"));
    assert_eq!(into.meta(twin, crate::PRIVATE_WINDOW).expect("read"), None);
    assert_eq!(into.count().expect("counted"), 5);
}

#[test]
fn what_was_deleted_here_does_not_come_back_when_the_2x_is_brought_again() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, 1).expect("brought");
    let page = into
        .list(&crate::Filter::default(), 10, None)
        .expect("listed");
    let first = page.rows.first().expect("a row").id;
    into.mark_deleted(first, 2).expect("deleted");

    let again = bring(&former, &into, 3).expect("brought again");
    assert_eq!(again.added, 0);
    assert_eq!(
        into.count().expect("counted"),
        4,
        "deleting something is a decision, and bringing the 2x again must not undo it"
    );
    assert_eq!(
        again.refused, 0,
        "what was deleted on purpose already crossed once, and the page must not call that a failure"
    );
    assert_eq!(again.already, 5);
}

#[test]
fn the_store_says_when_the_2x_crossed_and_how_much_of_it_is_still_here() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    assert_eq!(
        into.came_from_the_former().expect("asked").count,
        0,
        "nothing crossed yet, so the page may still offer to bring it"
    );

    bring(&former, &into, 7_000).expect("brought");
    let came = into.came_from_the_former().expect("asked");
    assert_eq!(came.count, 5);
    assert_eq!(came.when, Some(7_000));
}

#[test]
fn what_this_machine_copied_is_not_counted_as_coming_from_the_2x() {
    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    into.insert_text("mine", "copiado hoy", 1).expect("insert");
    assert_eq!(
        into.came_from_the_former().expect("asked").count,
        0,
        "only the names the crossing writes count, or the page would say it crossed when it did not"
    );
}

#[test]
fn what_the_2x_left_behind_is_never_written_to() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);
    let before = std::fs::metadata(&former).expect("there").len();

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, 1).expect("brought");

    assert_eq!(
        std::fs::metadata(&former).expect("still there").len(),
        before,
        "the former history is read, never touched"
    );
    assert!(picture.exists(), "and neither are the files it points at");
}

#[test]
fn dropping_the_2x_takes_its_own_and_leaves_everything_else() {
    let dir = tempfile::tempdir().expect("a folder");
    let at = dir.path();
    std::fs::write(at.join("clipboard.db"), b"the former history").expect("written");
    std::fs::write(at.join("clipboard.db-wal"), b"its log").expect("written");
    std::fs::create_dir_all(at.join("images")).expect("made");
    std::fs::write(at.join("images/one.png"), b"a picture").expect("written");
    std::fs::create_dir_all(at.join("config")).expect("made");
    std::fs::write(at.join("config/app.json"), b"its settings").expect("written");
    std::fs::write(at.join(".initialized"), b"").expect("written");
    std::fs::write(at.join("crash.log"), b"where it fell over").expect("written");
    std::fs::write(at.join("last_cleanup.txt"), b"when it last swept").expect("written");
    std::fs::create_dir_all(at.join("logs")).expect("made");
    std::fs::write(at.join("logs/copypaste_2026-09-24.log"), b"its day").expect("written");

    std::fs::write(at.join("history.db"), b"what the 3.0 keeps").expect("written");
    std::fs::create_dir_all(at.join("blobs")).expect("made");
    std::fs::write(at.join("blobs/kept"), b"ours").expect("written");
    std::fs::write(at.join("config.toml"), b"ours too").expect("written");
    std::fs::write(at.join("logs/cp-panel.log"), b"ours as well").expect("written");

    let swept = drop_former(at).expect("swept");
    assert_eq!(
        swept.files, 8,
        "database, log, picture, settings, the flag, the crash, the sweep mark and its day"
    );
    assert!(swept.bytes > 0);

    for gone in [
        "clipboard.db",
        "clipboard.db-wal",
        "images",
        "config",
        ".initialized",
        "crash.log",
        "last_cleanup.txt",
        "logs/copypaste_2026-09-24.log",
    ] {
        assert!(
            !at.join(gone).exists(),
            "{gone} was the 2.x's and had to go"
        );
    }
    for kept in [
        "history.db",
        "blobs/kept",
        "config.toml",
        "logs/cp-panel.log",
    ] {
        assert!(at.join(kept).exists(), "{kept} is the 3.0's and stays");
    }
}

#[test]
fn the_shared_log_folder_loses_only_what_the_2x_wrote_there() {
    let dir = tempfile::tempdir().expect("a folder");
    let logs = dir.path().join("logs");
    std::fs::create_dir_all(&logs).expect("made");
    std::fs::write(logs.join("copypaste_2026-09-24.log"), b"theirs").expect("written");
    std::fs::write(logs.join("copypaste_2026-09-25.log"), b"theirs too").expect("written");
    std::fs::write(logs.join("cp-gui.log"), b"ours").expect("written");
    std::fs::write(logs.join("cp-panel.log"), b"ours too").expect("written");
    std::fs::write(dir.path().join("clipboard.db"), b"history").expect("written");

    let swept = drop_former(dir.path()).expect("swept");
    assert_eq!(swept.files, 3, "the history and their two logs");
    assert!(!logs.join("copypaste_2026-09-24.log").exists());
    assert!(!logs.join("copypaste_2026-09-25.log").exists());
    assert!(logs.join("cp-gui.log").exists(), "ours stays");
    assert!(
        logs.join("cp-panel.log").exists(),
        "and so does the panel's"
    );
    assert!(logs.exists(), "the folder is shared, so it stays");
}

#[test]
fn dropping_the_2x_never_reaches_the_files_it_only_pointed_at() {
    let dir = tempfile::tempdir().expect("a folder");
    let elsewhere = tempfile::tempdir().expect("another folder");
    let theirs = elsewhere.path().join("the report they copied.pdf");
    std::fs::write(&theirs, b"a document of their own").expect("written");
    std::fs::write(dir.path().join("clipboard.db"), b"history").expect("written");

    drop_former(dir.path()).expect("swept");
    assert!(
        theirs.exists(),
        "a file the 2.x listed is the person's, not CopyPaste's"
    );
}

#[test]
fn dropping_a_folder_that_holds_nothing_of_the_2x_does_nothing_and_says_so() {
    let dir = tempfile::tempdir().expect("a folder");
    std::fs::write(dir.path().join("history.db"), b"only the 3.0 here").expect("written");
    let swept = drop_former(dir.path()).expect("swept");
    assert_eq!(swept.files, 0);
    assert!(dir.path().join("history.db").exists());
}

#[test]
fn a_database_that_is_not_the_former_one_is_refused() {
    let dir = tempfile::tempdir().expect("a folder");
    let stranger = dir.path().join("whatever.db");
    let db = Connection::open(&stranger).expect("opened");
    db.execute_batch("CREATE TABLE something (id INTEGER);")
        .expect("made");
    drop(db);
    assert!(matches!(
        look(&stranger, 0, &crate::Policy::default()),
        Err(Error::NotTheFormerOne)
    ));
}
#[test]
fn the_seconds_the_2x_counts_become_the_milliseconds_the_3_0_counts() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, 9_999).expect("brought");

    let page = into
        .list(
            &crate::Filter {
                broken: crate::Broken::Shown,
                ..Default::default()
            },
            20,
            None,
        )
        .expect("listed");
    for row in &page.rows {
        assert!(
            row.created_at >= 1_000_000,
            "{} is the row of seconds the 2.x wrote, not milliseconds",
            row.created_at
        );
    }
}

const A_DAY: i64 = 24 * 60 * 60 * 1_000;

fn aged(former: &Path, seconds: i64) {
    let db = Connection::open(former).expect("opened");
    db.execute(
        "UPDATE clipboard_items SET created_at = ?1, modified_at = ?1",
        [seconds],
    )
    .expect("aged");
}

#[test]
fn a_history_younger_than_the_kept_time_survives_the_first_sweep() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);
    let yesterday = 1_789_950_000;
    aged(&former, yesterday);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    let now = in_millis(yesterday) + A_DAY;
    bring(&former, &into, now).expect("brought");
    let before = into.count().expect("counted");
    assert!(before > 0);

    let swept = into
        .sweep(
            &crate::Policy {
                keep_for: Some(30 * A_DAY),
                ..Default::default()
            },
            now,
        )
        .expect("swept");

    assert_eq!(swept.expired, 0, "nothing brought over is a month old yet");
    assert_eq!(into.count().expect("counted"), before);
}

#[test]
fn what_the_look_counts_as_beyond_the_kept_time_is_what_the_sweep_takes() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);
    let a_year_ago = 1_758_000_000;
    aged(&former, a_year_ago);
    let now = in_millis(a_year_ago) + 365 * A_DAY;

    let said = look(
        &former,
        now,
        &crate::Policy {
            keep_for: Some(30 * A_DAY),
            ..Default::default()
        },
    )
    .expect("looked");
    assert!(said.beyond_keep > 0, "a year old is past a month");
    assert_eq!(
        said.beyond_keep,
        said.items - said.pinned,
        "what is pinned is not swept and is not counted"
    );

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, now).expect("brought");
    let swept = into
        .sweep(
            &crate::Policy {
                keep_for: Some(30 * A_DAY),
                ..Default::default()
            },
            now,
        )
        .expect("swept");

    assert_eq!(
        swept.expired as i64, said.beyond_keep,
        "the warning shown beforehand is what actually happens"
    );
    assert_eq!(into.count().expect("counted"), said.pinned);
}

fn looked_and_swept(policy: &crate::Policy, now: i64, then: i64) -> (i64, i64, usize) {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);
    aged(&former, then);
    let said = look(&former, now, policy).expect("looked");
    let alone = look(
        &former,
        now,
        &crate::Policy {
            keep_for: policy.keep_for,
            ..Default::default()
        },
    )
    .expect("looked");
    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, now).expect("brought");
    let swept = into.sweep(policy, now).expect("swept");
    (said.beyond_keep, alone.beyond_keep, swept.expired)
}

fn a_rule(
    app: Option<&str>,
    kind: Option<Kind>,
    lasts: cp_core::keeping::Lasts,
) -> cp_core::keeping::Rule {
    cp_core::keeping::Rule {
        app: app.map(str::to_owned),
        kind,
        lasts,
    }
}

#[test]
fn what_the_look_counts_beyond_a_kind_rule_is_what_the_sweep_takes() {
    let then = 1_758_000_000;
    let now = in_millis(then) + 5 * 3_600_000;
    let policy = crate::Policy {
        keep_for: Some(30 * A_DAY),
        ..Default::default()
    }
    .ruled_by(
        vec![a_rule(
            None,
            Some(Kind::Image),
            cp_core::keeping::Lasts::Hours(2),
        )],
        None,
    );
    assert_eq!(looked_and_swept(&policy, now, then), (1, 0, 1));
}

#[test]
fn what_the_look_counts_beyond_an_app_rule_is_what_the_sweep_takes() {
    let then = 1_758_000_000;
    let now = in_millis(then) + 5 * 3_600_000;
    let policy = crate::Policy {
        keep_for: Some(2 * 3_600_000),
        ..Default::default()
    }
    .ruled_by(
        vec![a_rule(Some("mail"), None, cp_core::keeping::Lasts::Forever)],
        None,
    );
    assert_eq!(looked_and_swept(&policy, now, then), (3, 4, 3));
}

#[test]
fn what_the_look_counts_beyond_a_restart_rule_is_what_the_sweep_takes() {
    let then = 1_758_000_000;
    let now = in_millis(then) + 5 * 3_600_000;
    let policy = crate::Policy {
        keep_for: Some(30 * A_DAY),
        ..Default::default()
    }
    .ruled_by(
        vec![a_rule(
            None,
            Some(Kind::Text),
            cp_core::keeping::Lasts::Restart,
        )],
        Some(now - 3_600_000),
    );
    assert_eq!(looked_and_swept(&policy, now, then), (1, 0, 1));
}

#[test]
fn a_row_without_a_day_of_its_own_lands_today_and_is_not_counted_as_lost() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);
    let long_ago = 1_758_000_000;
    let db = Connection::open(&former).expect("opened");
    db.execute(
        "UPDATE clipboard_items SET created_at = 0, modified_at = ?1",
        [long_ago],
    )
    .expect("aged");
    drop(db);
    let now = in_millis(long_ago) + 365 * A_DAY;

    let said = look(
        &former,
        now,
        &crate::Policy {
            keep_for: Some(30 * A_DAY),
            ..Default::default()
        },
    )
    .expect("looked");
    assert_eq!(
        said.beyond_keep, 0,
        "a row the migration dates today is not a row the sweep will take"
    );

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, now).expect("brought");
    let swept = into
        .sweep(
            &crate::Policy {
                keep_for: Some(30 * A_DAY),
                ..Default::default()
            },
            now,
        )
        .expect("swept");
    assert_eq!(swept.expired, 0);
    assert_eq!(into.count().expect("counted"), said.items);
}

#[test]
fn a_picture_the_old_database_points_outside_its_folder_is_not_read() {
    let theirs = tempfile::tempdir().expect("a folder");
    let elsewhere = tempfile::tempdir().expect("another folder");
    let key = elsewhere.path().join("id_rsa");
    let secret = b"zqxjkvbnm-opensshprivatekey";
    std::fs::write(&key, secret).expect("written");
    let former = a_former_history(theirs.path(), &key);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    let brought = bring(&former, &into, 10_000).expect("brought");
    drop(into);

    assert!(
        brought.without_their_picture >= 1,
        "it came over, but without a file we were never meant to read"
    );
    for at in crate::blobs::files_under(here.path()) {
        let read = std::fs::read(&at).unwrap_or_default();
        assert!(
            !read.windows(secret.len()).any(|one| one == secret),
            "{} holds what was outside the old folder",
            at.display()
        );
    }
}

#[test]
fn a_picture_bigger_than_we_would_store_today_comes_over_without_it() {
    let there = tempfile::tempdir().expect("a folder");
    let huge = there.path().join("huge.png");
    let file = std::fs::File::create(&huge).expect("made");
    file.set_len(cp_core::item::BLOB_UP_TO as u64 + 1)
        .expect("sized");
    drop(file);
    let former = a_former_history(there.path(), &huge);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    let brought = bring(&former, &into, 10_000).expect("brought");

    assert!(brought.without_their_picture >= 1);
    assert!(
        into.usage().expect("weighed").bytes < cp_core::item::BLOB_UP_TO as i64,
        "nothing the capture would refuse today is let in by the migration"
    );
}

#[cfg(unix)]
#[test]
fn a_link_where_the_pictures_were_is_not_followed_out_of_the_folder() {
    let theirs = tempfile::tempdir().expect("a folder");
    let mine = tempfile::tempdir().expect("my own folder");
    let keepsake = mine.path().join("taxes.pdf");
    std::fs::write(&keepsake, b"the only copy I have").expect("written");
    std::os::unix::fs::symlink(mine.path(), theirs.path().join("images")).expect("linked");

    let swept = drop_former(theirs.path()).expect("swept");

    assert_eq!(
        swept.files, 1,
        "the link is counted as the one thing removed"
    );
    assert_eq!(
        swept.bytes, 0,
        "and it weighs nothing of what it pointed at"
    );
    assert!(keepsake.exists(), "somebody else's file was deleted");
    assert_eq!(
        std::fs::read(&keepsake).expect("read"),
        b"the only copy I have",
        "somebody else's file was written over"
    );
    assert!(
        !theirs.path().join("images").exists(),
        "the link itself is still ours to remove"
    );
}

#[test]
fn the_spare_copy_a_broken_restore_left_behind_goes_with_the_rest() {
    let theirs = tempfile::tempdir().expect("a folder");
    let spare = theirs.path().join(format!("{THEIR_SPARE}1700000000"));
    std::fs::create_dir_all(&spare).expect("made");
    let inside = spare.join("clipboard.db");
    std::fs::write(&inside, b"a whole second history").expect("written");

    let swept = drop_former(theirs.path()).expect("swept");

    assert!(!inside.exists());
    assert!(!spare.exists());
    assert!(swept.files >= 1);
}

#[test]
fn what_came_over_is_searchable_by_the_application_it_came_from() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, 10_000).expect("brought");

    let found = |query: &str| {
        into.list(
            &crate::Filter {
                query: Some(query.into()),
                ..Default::default()
            },
            Store::PAGE,
            None,
        )
        .expect("queried")
        .rows
        .len()
    };
    assert_eq!(found("mail"), 1, "the application it came from");
    assert_eq!(found("receipt"), 1, "the label it was given");
}

#[test]
fn what_was_copied_again_in_the_2x_keeps_the_day_it_was_copied_again() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);
    let db = Connection::open(&former).expect("opened");
    db.execute(
        "UPDATE clipboard_items SET modified_at = 8_000 WHERE id = 'one'",
        [],
    )
    .expect("touched");
    drop(db);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, 9_999).expect("brought");

    let page = into
        .list(&crate::Filter::default(), 20, None)
        .expect("listed");
    let first = page.rows.first().expect("something came over");
    assert_eq!(
        first.created_at,
        in_millis(1_000),
        "the one copied again is at the top, and it was created first"
    );
}

fn as_windows_wraps_it(markup: &str) -> String {
    let head = |at: usize| format!("Version:0.9\r\nStartHTML:{at:08}\r\n");
    let mut at = head(0).len();
    loop {
        let said = format!("{}{markup}", head(at));
        let found = said.find('<').expect("markup");
        if found == at {
            return said;
        }
        at = found;
    }
}

#[test]
fn the_windows_wrapper_is_taken_off_by_its_own_offset() {
    let wrapped = as_windows_wraps_it("<b>hi</b>");
    let kept = unwrapped(wrapped.as_bytes()).expect("the html is in there");
    assert_eq!(kept, b"<b>hi</b>", "the header goes, the markup stays");
}

#[test]
fn a_wrapper_whose_offset_lies_still_gives_back_the_markup() {
    let lying = b"Version:0.9\r\nStartHTML:00000002\r\n<p>still here</p>";
    let kept = unwrapped(lying).expect("an offset that points at nothing is not trusted");
    assert_eq!(kept, b"<p>still here</p>");

    let far = b"Version:0.9\r\nStartHTML:99999999\r\n<p>still here</p>";
    assert_eq!(
        unwrapped(far).expect("found by its tag"),
        b"<p>still here</p>"
    );

    let none = b"Version:0.9\r\nnothing that looks like markup";
    assert!(unwrapped(none).is_none(), "and nothing is invented");
}

#[test]
fn a_history_carried_from_windows_keeps_its_styles_on_a_mac() {
    let from_windows = as_windows_wraps_it("<b>the receipt</b>");
    let carried = rich_of(Some(&format!(
        r#"{{"html": "{}"}}"#,
        to_base64(from_windows.as_bytes())
    )));
    if cfg!(target_os = "windows") {
        let (id, bytes) = carried.first().expect("it crossed whole");
        assert_eq!(*id, RICH_HTML);
        assert!(
            bytes.starts_with(THE_WINDOWS_HEADER),
            "Windows wants CF_HTML"
        );
    } else {
        let (id, bytes) = carried.first().expect("it crossed unwrapped");
        assert_eq!(*id, RICH_HTML);
        assert_eq!(
            bytes, b"<b>the receipt</b>",
            "a Mac pasteboard wants the markup on its own"
        );
    }
}

fn to_base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let mut held = [0u8; 3];
        held[..chunk.len()].copy_from_slice(chunk);
        let joined = u32::from(held[0]) << 16 | u32::from(held[1]) << 8 | u32::from(held[2]);
        for at in 0..4 {
            if at <= chunk.len() {
                let six = (joined >> (18 - at * 6)) & 0x3F;
                out.push(ALPHABET[six as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[test]
fn the_styles_the_2x_kept_cross_as_a_format_and_not_as_a_note() {
    let carried = rich_of(Some(
        r#"{"html": "VmVyc2lvbjowLjkNCjxiPmhvbGE8L2I+", "width": 8}"#,
    ));
    let (id, bytes) = carried.first().expect("the html crossed");
    assert_eq!(*id, RICH_HTML);
    assert!(
        std::str::from_utf8(bytes)
            .expect("utf8")
            .contains("<b>hola</b>")
    );
    assert!(
        !meta_in(Some(r#"{"html": "VmVyc2lvbjowLjk=", "width": 8}"#))
            .iter()
            .any(|(key, _)| key == "html"),
        "what crossed as a format is not written down twice"
    );
}

#[test]
fn base64_the_2x_wrote_comes_back_byte_for_byte() {
    assert_eq!(un_base64("aG9sYQ==").expect("decoded"), b"hola");
    assert_eq!(un_base64("aG9sYQ").expect("decoded"), b"hola");
    assert_eq!(
        un_base64("aG9s\r\nYQ==").expect("decoded"),
        b"hola",
        "a line break inside it is not a byte"
    );
    assert!(un_base64("not base64 at all").is_none());
    assert!(un_base64("").is_none());
}
#[test]
fn a_picture_that_crossed_asks_for_its_thumbnail_and_its_reading() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, 9_999).expect("brought");

    let waiting = into.take_pending("thumb", 9_999, 20).expect("asked");
    let reading = into.take_pending("ocr", 9_999, 20).expect("asked");
    assert_eq!(waiting.len(), 1, "the picture that came with its bytes");
    assert_eq!(reading.len(), 1);

    let page = into
        .list(&crate::Filter::default(), 20, None)
        .expect("listed");
    let carried = page
        .rows
        .iter()
        .find(|one| one.label.as_deref() == Some("the receipt"))
        .expect("the picture is here");
    assert!(
        waiting.contains(&carried.id),
        "the one queued is the picture itself"
    );
}

#[test]
fn a_picture_whose_file_is_gone_asks_for_nothing() {
    assert!(jobs_for(Kind::Image, false).is_empty());
    assert_eq!(jobs_for(Kind::Image, true), ["thumb", "ocr"]);
    assert!(jobs_for(Kind::Text, true).is_empty());
}

#[test]
fn the_path_the_2x_kept_a_picture_at_is_not_what_the_card_says() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, 9_999).expect("brought");

    let page = into
        .list(&crate::Filter::default(), 20, None)
        .expect("listed");
    let carried = page
        .rows
        .iter()
        .find(|one| one.label.as_deref() == Some("the receipt"))
        .expect("the picture is here");
    assert!(
        carried.preview.is_empty(),
        "a picture that crossed as bytes shows its picture, not where it used to live: {:?}",
        carried.preview
    );
    assert!(
        into.list(
            &crate::Filter {
                query: Some("shot".to_owned()),
                ..Default::default()
            },
            20,
            None,
        )
        .expect("searched")
        .rows
        .is_empty(),
        "and the path it used to live at is not searchable either"
    );
}

#[test]
fn how_many_times_something_was_pasted_crosses_too() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, 9_999).expect("brought");

    let page = into
        .list(&crate::Filter::default(), 20, None)
        .expect("listed");
    let counted: Vec<i64> = page
        .rows
        .iter()
        .map(|one| one.paste_count)
        .filter(|times| *times > 0)
        .collect();
    assert_eq!(
        counted,
        vec![3],
        "the 2.x had pasted one of them three times"
    );
}

#[test]
fn a_thumbnail_the_2x_left_in_its_own_folder_is_not_adopted() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);
    let thumb = there.path().join("images");
    std::fs::create_dir_all(&thumb).expect("made");
    let thumb = thumb.join("shot_thumb.png");
    std::fs::write(&thumb, b"png").expect("written");
    let db = Connection::open(&former).expect("opened");
    db.execute(
        "UPDATE clipboard_items SET thumb_path = ?1 WHERE id = 'two'",
        [thumb.to_string_lossy()],
    )
    .expect("pointed");
    drop(db);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, 9_999).expect("brought");

    let page = into
        .list(&crate::Filter::default(), 20, None)
        .expect("listed");
    assert!(
        page.rows.iter().all(|one| one.thumb_path.is_none()),
        "it lives in the folder that deleting the 2.x empties, so the 3.0 draws its own"
    );
}

#[test]
fn a_picture_is_taken_only_if_it_is_a_real_file_with_bytes_inside_its_folder() {
    let there = tempfile::tempdir().expect("a folder");
    let root = std::fs::canonicalize(there.path()).expect("canonical");

    assert_eq!(picture_at(Some(&root), ""), None, "the 2.x stored no path");
    assert_eq!(picture_at(None, "shot.png"), None, "and we know no folder");

    let empty = root.join("empty.png");
    std::fs::write(&empty, b"").expect("written");
    assert_eq!(
        picture_at(Some(&root), empty.to_str().expect("utf8")),
        None,
        "a file of zero bytes carries no picture"
    );

    let folder = root.join("inside");
    std::fs::create_dir(&folder).expect("created");
    assert_eq!(
        picture_at(Some(&root), folder.to_str().expect("utf8")),
        None,
        "a folder is not a picture"
    );

    let elsewhere = tempfile::tempdir().expect("a folder");
    let stray = elsewhere.path().join("stray.png");
    std::fs::write(&stray, b"png").expect("written");
    assert_eq!(
        picture_at(Some(&root), stray.to_str().expect("utf8")),
        None,
        "and what the database points at outside its own folder is not followed"
    );

    let good = root.join("shot.png");
    std::fs::write(&good, b"png").expect("written");
    assert_eq!(
        picture_at(Some(&root), good.to_str().expect("utf8")),
        Some(std::fs::canonicalize(&good).expect("canonical"))
    );
}

#[test]
fn a_row_the_2x_left_unreadable_is_counted_and_the_rest_still_crosses() {
    let there = tempfile::tempdir().expect("a folder");
    let at = there.path().join("clipboard.db");
    let db = Connection::open(&at).expect("opened");
    db.execute_batch(FORMER).expect("made");
    db.execute(
        "INSERT INTO clipboard_items (id, content, type, created_at, modified_at)
             VALUES ('good', 'plain text', 0, 1000, 1000)",
        [],
    )
    .expect("stored");
    db.execute(
        "INSERT INTO clipboard_items (id, content, type, created_at, modified_at)
             VALUES ('bad', 'plain text', 'not a number', 2000, 2000)",
        [],
    )
    .expect("stored");
    drop(db);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    let brought = bring(&at, &into, 9_999).expect("brought");
    assert_eq!(brought.added, 1);
    assert_eq!(
        brought.refused, 1,
        "a row that cannot be read is counted, not swallowed, and does not stop the others"
    );
}

#[test]
fn deleting_everything_that_crossed_does_not_make_it_look_like_it_never_did() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, 7_000).expect("brought");
    let every = crate::Filter {
        broken: crate::Broken::Shown,
        ..Default::default()
    };
    let page = into.list(&every, 10, None).expect("listed");
    assert_eq!(page.rows.len(), 5);
    for row in &page.rows {
        into.mark_deleted(row.id, 8_000).expect("deleted");
    }

    let came = into.came_from_the_former().expect("asked");
    assert_eq!(
        came.count, 5,
        "it crossed, and deleting is not undoing that"
    );
    assert_eq!(came.still, 0, "none of them are here any more");
    assert_eq!(
        came.when,
        Some(7_000),
        "the day it crossed is written once and nothing else writes it, so deleting the rows          cannot move it"
    );
}

#[test]
fn naming_a_row_that_crossed_does_not_move_the_day_it_crossed() {
    let there = tempfile::tempdir().expect("a folder");
    let picture = there.path().join("shot.png");
    std::fs::write(&picture, b"png").expect("written");
    let former = a_former_history(there.path(), &picture);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    bring(&former, &into, 7_000).expect("brought");
    let page = into
        .list(&crate::Filter::default(), 10, None)
        .expect("listed");
    for row in &page.rows {
        into.set_label(row.id, Some("un nombre"), 9_000)
            .expect("labelled");
        into.set_pinned(row.id, true, 9_500).expect("pinned");
    }
    assert_eq!(
        into.came_from_the_former().expect("asked").when,
        Some(7_000),
        "everything that touches a row writes updated_at, which is why the day it crossed needed \
         a column nobody else writes"
    );
}

#[test]
fn what_a_backup_brings_is_not_counted_as_the_2x_crossing() {
    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    into.insert_text("mine", "copiado hoy", 1).expect("insert");
    assert_eq!(
        into.came_from_the_former().expect("asked").count,
        0,
        "only the crossing writes that moment, so nothing else can look like it"
    );
}

#[test]
fn a_picture_the_store_kept_inside_its_package_is_found_by_its_name() {
    let there = tempfile::tempdir().expect("a folder");
    let root = std::fs::canonicalize(there.path()).expect("canonical");
    std::fs::create_dir(root.join("images")).expect("images");
    let kept = root.join("images").join("shot-1.png");
    std::fs::write(&kept, b"png").expect("written");
    let said = r"C:\Users\someone\AppData\Local\CopyPaste\images\shot-1.png";
    assert_eq!(
        picture_at(Some(&root), said),
        Some(std::fs::canonicalize(&kept).expect("canonical")),
        "a packaged 2.x wrote the logical path, and the file lives in its own folder"
    );
    assert_eq!(
        picture_at(Some(&root), r"C:\nowhere\images\missing.png"),
        None,
        "a name that is not in the folder is still lost, and says so"
    );
}

#[test]
fn a_name_that_climbs_out_of_the_folder_is_never_looked_for() {
    let there = tempfile::tempdir().expect("a folder");
    let root = std::fs::canonicalize(there.path()).expect("canonical");
    std::fs::create_dir(root.join("images")).expect("images");
    assert_eq!(picture_at(Some(&root), r"C:\x\images\.."), None);
    assert_eq!(picture_at(Some(&root), "/x/images/"), None);
}

fn a_former_with(dir: &Path, rows: &[(&str, &str, i64, i64, Option<&str>)]) -> std::path::PathBuf {
    let at = dir.join("clipboard.db");
    let db = Connection::open(&at).expect("opened");
    db.execute_batch(FORMER).expect("made");
    for (id, content, kind, created, meta) in rows {
        db.execute(
            "INSERT INTO clipboard_items
                 (id, content, type, created_at, modified_at, metadata)
                 VALUES (?1,?2,?3,?4,?4,?5)",
            rusqlite::params![id, content, kind, created, meta],
        )
        .expect("stored");
    }
    at
}

fn a_styled(key: &str, bytes: &[u8]) -> String {
    format!(r#"{{"{key}": "{}"}}"#, to_base64(bytes))
}

#[test]
fn the_look_counts_the_rows_that_kept_their_styles() {
    let there = tempfile::tempdir().expect("a folder");
    let rtf = a_styled("rtf", br"{\rtf1 hello}");
    let html = a_styled("html", as_windows_wraps_it("<b>hi</b>").as_bytes());
    let plain = a_styled("rtf", b"not rich at all");
    let former = a_former_with(
        there.path(),
        &[
            ("a", "one", 0, 1_000, Some(&rtf)),
            ("b", "two", 0, 2_000, Some(&html)),
            ("c", "three", 0, 3_000, Some(&plain)),
            ("d", "four", 0, 4_000, None),
        ],
    );

    let looked = look(&former, 0, &crate::Policy::default()).expect("looked");

    assert_eq!(looked.items, 4);
    assert_eq!(
        looked.with_styles, 2,
        "one with rtf and one with html, and not the ones that only say they have styles"
    );
}

#[test]
fn a_row_is_styled_by_either_of_its_formats_and_by_nothing_else() {
    let rtf = a_styled("rtf", br"{\rtf1 hello}");
    let html = a_styled("html", as_windows_wraps_it("<b>hi</b>").as_bytes());
    assert!(styled_of(Some(&rtf)), "rtf alone is styled");
    assert!(styled_of(Some(&html)), "html alone is styled");
    assert!(!styled_of(None));
    assert!(!styled_of(Some("{}")));
    assert!(!styled_of(Some("not json")));
    assert!(!styled_of(Some(&a_styled("rtf", b"plain words"))));
    assert!(!styled_of(Some(&a_styled("html", b""))));
}

#[test]
fn only_what_is_really_html_or_rtf_counts_as_either() {
    assert!(!html_ok(b""), "nothing is not markup");
    assert!(
        html_ok(b"Version:0.9\r\n<b>x</b>"),
        "the wrapped one is whole"
    );
    assert_eq!(
        html_ok(b"<b>x</b>"),
        !cfg!(target_os = "windows"),
        "Windows asks for its wrapper, the others take the markup as it is"
    );
    assert!(rtf_ok(br"{\rtf1 hello}"));
    assert!(!rtf_ok(b"hello"));
    assert!(!rtf_ok(b""));
}

#[test]
fn html_without_a_wrapper_is_kept_as_it_came_and_the_wrapped_is_adapted_to_where_it_lands() {
    let bare = b"words before <i>x</i>".to_vec();
    assert_eq!(
        html_for(bare.clone()),
        Some(bare),
        "nothing is cut from what had no wrapper"
    );
    let wrapped = as_windows_wraps_it("<b>hi</b>").into_bytes();
    let expected = if cfg!(target_os = "windows") {
        wrapped.clone()
    } else {
        b"<b>hi</b>".to_vec()
    };
    assert_eq!(html_for(wrapped), Some(expected));
}

#[test]
fn a_number_the_header_says_is_read_by_its_key_and_only_by_its_key() {
    let header = b"Version:0.9\r\nStartHTML:00000042\r\nEndHTML:00000099\r\n";
    assert_eq!(said_at(header, b"StartHTML:"), Some(42));
    assert_eq!(said_at(header, b"EndHTML:"), Some(99));
    assert_eq!(said_at(header, b"StartFragment:"), None);
    assert_eq!(said_at(b"StartHTML:", b"StartHTML:"), None, "no digits");
    assert_eq!(said_at(b"", b"StartHTML:"), None);
}

#[test]
fn every_character_of_base64_counts_for_its_own_value() {
    assert_eq!(un_base64("Lw==").expect("decoded"), vec![0x2F], "the slash");
    assert_eq!(un_base64("+w==").expect("decoded"), vec![0xFB], "the plus");
    assert_eq!(
        un_base64("//79").expect("decoded"),
        vec![0xFF, 0xFE, 0xFD],
        "a slash in every position"
    );
    assert_eq!(
        un_base64_upto("aG9sYSBhbWlnbw==", 4).expect("decoded"),
        b"hola",
        "and it stops where it was asked to"
    );
}

#[test]
fn a_file_the_2x_pointed_at_is_found_only_by_a_name_that_says_something() {
    let there = tempfile::tempdir().expect("a folder");
    let root = std::fs::canonicalize(there.path()).expect("a root");
    std::fs::create_dir_all(root.join("images")).expect("made");
    std::fs::write(root.join("images").join("shot.png"), b"png").expect("written");

    let found = picture_at(Some(&root), "C:\\gone\\elsewhere\\shot.png").expect("by its name");
    assert!(found.ends_with("shot.png"));
    assert!(picture_at(Some(&root), "/gone/elsewhere/.").is_none());
    assert!(picture_at(Some(&root), "/gone/elsewhere/..").is_none());
    assert!(picture_at(Some(&root), "/gone/elsewhere/").is_none());
    assert!(picture_at(None, "shot.png").is_none());
}

#[test]
fn the_kinds_that_ask_for_a_thumbnail_are_the_ones_the_platform_makes() {
    assert_eq!(jobs_for(Kind::Image, true), ["thumb", "ocr"]);
    assert!(jobs_for(Kind::Image, false).is_empty());
    assert!(jobs_for(Kind::Text, true).is_empty());
    for kind in [Kind::File, Kind::Folder] {
        assert_eq!(
            jobs_for(kind, true).len(),
            usize::from(cp_core::thumbnail::THUMBNAILS_FILES),
            "{kind:?} is thumbnailed where files are"
        );
    }
    assert!(jobs_for(Kind::Link, true).is_empty());
}

#[test]
fn a_preview_says_what_was_copied_except_when_a_picture_stands_in_for_it() {
    let row = |kind| Row {
        uuid: "u".to_owned(),
        content: "the words".to_owned(),
        kind,
        created_at: 1,
        modified_at: 1,
        app: None,
        pinned: false,
        label: None,
        colour: 0,
        meta: None,
        pastes: 0,
        broken: None,
    };
    assert_eq!(
        preview_of(&row(Kind::Image), false),
        "",
        "the picture speaks"
    );
    assert_eq!(
        preview_of(&row(Kind::Image), true),
        "the words",
        "without its picture the path is all there is"
    );
    assert_eq!(preview_of(&row(Kind::Text), false), "the words");
    assert_eq!(preview_of(&row(Kind::Text), true), "the words");
}

#[test]
fn a_picture_file_with_nothing_in_it_is_not_a_picture() {
    let there = tempfile::tempdir().expect("a folder");
    let root = std::fs::canonicalize(there.path()).expect("a root");
    let empty = root.join("empty.png");
    std::fs::write(&empty, b"").expect("written");
    let row = Row {
        uuid: "u".to_owned(),
        content: empty.to_string_lossy().into_owned(),
        kind: Kind::Image,
        created_at: 1,
        modified_at: 1,
        app: None,
        pinned: false,
        label: None,
        colour: 0,
        meta: None,
        pastes: 0,
        broken: None,
    };
    let (item, without_picture) = body_of(&row, Some(&root));
    assert!(without_picture, "an empty file is a picture that is gone");
    assert!(
        item.formats
            .iter()
            .all(|one| !matches!(one.payload, Payload::Blob(_))),
        "no empty blob is carried as the picture"
    );
}

#[test]
fn the_day_a_row_lands_follows_its_latest_change() {
    assert_eq!(lands_at(100, 200, 9_999_999), in_millis(200));
    assert_eq!(lands_at(200, 100, 9_999_999), in_millis(200));
    assert_eq!(lands_at(0, 0, 9_999_999), 9_999_999);
    assert_eq!(lands_at(0, 50, 9_999_999), 9_999_999);
}

#[test]
fn the_progress_the_migration_tells_is_how_many_rows_are_done_out_of_all() {
    let there = tempfile::tempdir().expect("a folder");
    let rows: Vec<(String, String)> = (0..=AT_A_TIME)
        .map(|n| (format!("id-{n}"), format!("text number {n}")))
        .collect();
    let rows: Vec<(&str, &str, i64, i64, Option<&str>)> = rows
        .iter()
        .enumerate()
        .map(|(n, (id, text))| (id.as_str(), text.as_str(), 0, 1_000 + n as i64, None))
        .collect();
    let former = a_former_with(there.path(), &rows);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    let told = std::cell::RefCell::new(Vec::new());
    let brought = bring_telling(&former, &into, 9_999, &|done, total| {
        told.borrow_mut().push((done, total));
    })
    .expect("brought");

    let all = AT_A_TIME as i64 + 1;
    assert_eq!(brought.added, all);
    assert_eq!(
        told.into_inner(),
        vec![(AT_A_TIME as i64, all), (all, all)],
        "one note per batch, counting what is done and never how many are left"
    );
}

#[test]
fn a_row_that_cannot_be_read_or_cannot_land_is_refused_and_counted() {
    let there = tempfile::tempdir().expect("a folder");
    let former = a_former_with(
        there.path(),
        &[
            ("a", "fine", 0, 1_000, None),
            ("b", "also fine", 0, 2_000, None),
        ],
    );
    let db = Connection::open(&former).expect("opened");
    db.execute(
        "UPDATE clipboard_items SET content = x'00ff' WHERE id = 'b'",
        [],
    )
    .expect("spoiled");
    drop(db);

    let here = tempfile::tempdir().expect("a folder");
    let into = Store::open(&here.path().join("history.db")).expect("opened");
    let brought = bring(&former, &into, 9_999).expect("brought");
    assert_eq!(brought.added, 1);
    assert_eq!(brought.refused, 1, "the one that could not be read");

    let again = tempfile::tempdir().expect("a folder");
    let broken = Store::open(&again.path().join("history.db")).expect("opened");
    broken
        .raw()
        .execute_batch("PRAGMA foreign_keys = OFF; DROP TABLE items;")
        .expect("broken");
    let refused = bring(&former, &broken, 9_999).expect("brought");
    assert_eq!(refused.added, 0);
    assert_eq!(
        refused.refused, 2,
        "the unreadable one again, and the readable one that had nowhere to go"
    );
}

fn file_linked(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, link).is_ok();
    #[cfg(windows)]
    return std::os::windows::fs::symlink_file(target, link).is_ok();
    #[cfg(not(any(unix, windows)))]
    return false;
}

#[test]
fn a_link_the_2x_left_is_counted_as_removed_and_what_it_points_at_is_left_alone() {
    let theirs = tempfile::tempdir().expect("a folder");
    let mine = tempfile::tempdir().expect("my own folder");
    let keepsake = mine.path().join("taxes.pdf");
    std::fs::write(&keepsake, b"the only copy I have").expect("written");
    if !file_linked(&keepsake, &theirs.path().join("crash.log")) {
        return;
    }

    let swept = drop_former(theirs.path()).expect("swept");

    assert_eq!(swept.files, 1, "the link is one thing removed");
    assert_eq!(swept.bytes, 0, "and it weighs nothing of what it points at");
    assert!(keepsake.exists(), "somebody else's file was deleted");
    assert_eq!(
        std::fs::read(&keepsake).expect("read"),
        b"the only copy I have"
    );
    assert!(!theirs.path().join("crash.log").exists());
}

#[test]
fn what_the_look_counts_beyond_a_general_restart_or_hours_is_what_the_sweep_takes() {
    use cp_core::keeping::Lasts;
    let then = 1_758_000_000;
    let now = in_millis(then) + 5 * 3_600_000;
    for (lasts, booted_at, gone) in [
        (Lasts::Restart, Some(now - 3_600_000), 4),
        (Lasts::Restart, Some(in_millis(then) - 1), 0),
        (Lasts::Restart, None, 0),
        (Lasts::Hours(2), None, 4),
        (Lasts::Hours(36), None, 0),
        (Lasts::Forever, Some(now), 0),
    ] {
        let policy = crate::Policy::default()
            .lasting(lasts)
            .ruled_by(Vec::new(), booted_at);
        let (said, _, swept) = looked_and_swept(&policy, now, then);
        assert_eq!(
            (said, swept),
            (gone, gone as usize),
            "{lasts:?} {booted_at:?}"
        );
    }
}
