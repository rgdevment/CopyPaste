mod clip;
mod panel;

use cp_core::kind::Kind;
use panel::{Panel, Sandbox, poll, until};
use std::time::Duration;
use unicode_normalization::UnicodeNormalization;

const DAY_MS: i64 = 86_400_000;

fn texts(copies: &[panel::Copy]) -> Vec<&str> {
    copies.iter().map(|one| one.text.as_str()).collect()
}

fn calm(panel: &mut Panel, sandbox: &Sandbox) {
    assert!(
        panel.alive(),
        "the panel ended:\n{}",
        panel.said().join("\n")
    );
    let log = sandbox.log_text();
    assert!(!log.contains("panic"), "the panel panicked:\n{log}");
}

fn turn_the_bubble_on(sandbox: &Sandbox) {
    let config = cp_config::Config {
        bubble: true,
        ..cp_config::Config::default()
    };
    cp_config::write(&cp_config::at(&sandbox.data_dir()), &config).expect("a config");
}

#[test]
#[ignore = "uses the system clipboard"]
fn text_is_kept_newest_first() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let mut panel = sandbox.start();
    let said = [
        "plain words",
        "ñandú — 日本語 🐼 مرحبا",
        "two\r\nlines\twith a tab\n\nand a gap",
    ];
    for text in said {
        clip::set_text(text);
        panel.wait_copy(text);
    }
    let copies = panel.copies();
    assert_eq!(
        texts(&copies),
        [said[2], said[1], said[0]],
        "the newest copy comes first and nothing is lost to the encoding"
    );
    calm(&mut panel, &sandbox);
}

#[test]
#[ignore = "uses the system clipboard"]
fn a_repeated_copy_rises_instead_of_doubling() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let mut panel = sandbox.start();
    clip::set_text("first thing");
    let first = panel.wait_copy("first thing").id;
    clip::set_text("second thing");
    panel.wait_copy("second thing");
    clip::set_text("first thing");
    let copies = panel.wait_for("the repeat to rise", |copies| {
        copies.first().is_some_and(|top| top.text == "first thing")
    });
    assert_eq!(copies.len(), 2, "the repeat is not a third row");
    assert_eq!(copies[0].id, first, "the old row came up, not a new one");
    calm(&mut panel, &sandbox);
}

#[test]
#[ignore = "uses the system clipboard"]
fn a_big_text_is_kept_whole() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let mut panel = sandbox.start();
    let big: String = (0..40_000)
        .map(|n| format!("line {n}: ¿qué tal? 🐼\n"))
        .collect();
    assert!(big.len() > 1024 * 1024);
    clip::set_text(&big);
    let kept = panel.wait_copy(&big);
    assert_eq!(kept.text.len(), big.len());
    calm(&mut panel, &sandbox);
}

#[test]
#[ignore = "uses the system clipboard"]
fn rich_text_keeps_its_markup_and_its_words() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let mut panel = sandbox.start();
    let fragment = "<b>bold</b> and <i>slanted</i>";
    clip::set_html("bold and slanted", fragment);
    let kept = panel.wait_copy("bold and slanted");
    let markup = kept
        .item
        .formats
        .iter()
        .find(|one| one.id == "HTML Format" || one.id == "public.html")
        .expect("the markup was kept beside the words");
    let bytes = match &markup.payload {
        cp_core::item::Payload::Inline(bytes) | cp_core::item::Payload::Blob(bytes) => bytes,
        other => panic!("the markup has no bytes: {other:?}"),
    };
    assert!(String::from_utf8_lossy(bytes).contains(fragment));
    calm(&mut panel, &sandbox);
}

#[test]
#[ignore = "uses the system clipboard"]
fn an_image_is_kept_once_with_a_thumbnail() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let mut panel = sandbox.start();
    clip::set_image(&clip::png_of(640, 480, 10));
    let copies = panel.wait_for("the image and its thumbnail", |copies| {
        copies
            .first()
            .is_some_and(|one| one.kind == Some(Kind::Image) && one.thumb.is_some())
    });
    let thumb = copies[0].thumb.clone().expect("a thumbnail path");
    let drawn = image::open(&thumb).expect("the thumbnail is a picture");
    assert!(
        (1..=256).contains(&drawn.width().max(drawn.height())),
        "a thumbnail is small: {}x{}",
        drawn.width(),
        drawn.height()
    );
    assert!(
        std::path::Path::new(&thumb).starts_with(sandbox.data_dir()),
        "the thumbnail went to the scratch history, not the user's"
    );
    let before = copies[0].touched;
    clip::set_image(&clip::png_of(640, 480, 10));
    panel.wait_for("the repeated image to be read", |copies| {
        copies
            .iter()
            .any(|one| one.kind == Some(Kind::Image) && one.touched > before)
    });
    let images = panel
        .copies()
        .iter()
        .filter(|one| one.kind == Some(Kind::Image))
        .count();
    assert_eq!(images, 1, "the same picture twice is one row");
    clip::set_image(&clip::png_of(300, 700, 99));
    panel.wait_for("a different picture", |copies| {
        copies
            .iter()
            .filter(|one| one.kind == Some(Kind::Image))
            .count()
            == 2
    });
    calm(&mut panel, &sandbox);
}

#[test]
#[ignore = "uses the system clipboard"]
fn copied_files_are_kept_by_their_paths() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let mut panel = sandbox.start();
    let dir = sandbox.path().join("files");
    std::fs::create_dir_all(&dir).expect("a folder");
    let (one, other) = (dir.join("budget 2026.txt"), dir.join("ñandú.bin"));
    std::fs::write(&one, b"numbers").expect("a file");
    std::fs::write(&other, b"bytes").expect("a file");
    clip::set_files(&[one, other]);
    let copies = poll(panel::WAIT, || {
        let copies = panel.copies();
        copies
            .first()
            .is_some_and(|one| one.kind == Some(Kind::File))
            .then_some(copies)
    })
    .unwrap_or_else(|| {
        let seen: Vec<_> = panel
            .copies()
            .iter()
            .map(|one| {
                let formats: Vec<_> = one.item.formats.iter().map(|f| f.id.clone()).collect();
                format!("{:?} {:?} {formats:?}", one.kind, one.preview)
            })
            .collect();
        panic!(
            "gave up waiting for the files; kept: {seen:?}
{}",
            sandbox.log_text()
        )
    });
    let preview: String = copies[0].preview.nfc().collect();
    for name in ["budget 2026.txt", "ñandú.bin"] {
        assert!(
            preview.contains(name),
            "{name} is in the preview: {:?}",
            copies[0].preview
        );
    }
    let list = if cfg!(target_os = "windows") {
        "CF_HDROP"
    } else {
        "public.file-url"
    };
    assert!(
        copies[0].item.format(list).is_some(),
        "the list of files was kept as {list}: {:?}",
        copies[0]
            .item
            .formats
            .iter()
            .map(|one| &one.id)
            .collect::<Vec<_>>()
    );
    calm(&mut panel, &sandbox);
}

#[test]
#[ignore = "uses the system clipboard"]
fn a_copy_the_app_hides_is_never_kept() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let mut panel = sandbox.start();
    clip::set_concealed_text("hunter2-password-manager-secret");
    until("the panel to read and refuse the secret", || {
        sandbox
            .log_text()
            .contains("a copy was dropped")
            .then_some(())
    });
    clip::set_text("a copy after the secret");
    panel.wait_copy("a copy after the secret");
    let copies = panel.copies();
    assert_eq!(texts(&copies), ["a copy after the secret"]);
    let log = sandbox.log_text();
    assert!(!log.contains("hunter2"), "the secret reached the log");
    calm(&mut panel, &sandbox);
}

#[test]
#[ignore = "uses the system clipboard"]
fn the_history_survives_a_restart() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let panel = sandbox.start();
    for text in ["kept before", "also kept before"] {
        clip::set_text(text);
        panel.wait_copy(text);
    }
    assert!(panel.quit().success(), "the panel leaves cleanly when told");
    let mut panel = sandbox.start();
    assert_eq!(
        texts(&panel.copies()),
        ["also kept before", "kept before"],
        "what was copied is still there"
    );
    clip::set_text("kept after");
    panel.wait_copy("kept after");
    clip::set_text("kept before");
    let copies = panel.wait_for("the old copy to rise", |copies| {
        copies.first().is_some_and(|top| top.text == "kept before")
    });
    assert_eq!(
        texts(&copies),
        ["kept before", "kept after", "also kept before"],
        "a repeat across a restart is still not a double"
    );
    calm(&mut panel, &sandbox);
}

#[test]
#[ignore = "uses the system clipboard"]
fn a_damaged_history_is_set_aside_and_a_new_one_works() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let db = sandbox.db();
    std::fs::create_dir_all(db.parent().expect("a folder")).expect("a folder");
    let garbage = vec![0xA5u8; 8192];
    std::fs::write(&db, &garbage).expect("a damaged file");
    let mut panel = sandbox.start();
    assert!(
        panel
            .said()
            .iter()
            .any(|line| line == "trouble history-replaced"),
        "the panel did not say it replaced the history: {:?}",
        panel.said()
    );
    let kept: Vec<_> = std::fs::read_dir(db.parent().expect("a folder"))
        .expect("the folder")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().contains(".corrupt-"))
        .collect();
    assert_eq!(kept.len(), 1, "the old file is kept, once");
    assert_eq!(
        std::fs::read(kept[0].path()).expect("the kept file"),
        garbage
    );
    clip::set_text("into the new history");
    panel.wait_copy("into the new history");
    calm(&mut panel, &sandbox);
}

#[test]
#[ignore = "uses the system clipboard"]
fn a_history_folder_that_is_gone_ends_the_panel_with_its_code() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    sandbox.point_history_at(&sandbox.path().join("a drive that is not there"));
    let mut panel = sandbox.start_without_db();
    let status = panel.wait_exit(Duration::from_secs(30));
    assert_eq!(status.code(), Some(cp_core::elsewhere::ENDS_WHILE_AWAY));
    assert!(
        panel
            .said()
            .iter()
            .any(|line| line == "trouble unreachable")
    );
}

#[test]
#[ignore = "uses the system clipboard"]
fn the_history_lives_where_the_user_chose() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let chosen = sandbox.path().join("chosen");
    std::fs::create_dir_all(&chosen).expect("a folder");
    sandbox.point_history_at(&chosen);
    let mut panel = sandbox.start_where(&chosen);
    clip::set_text("kept in the chosen folder");
    panel.wait_copy("kept in the chosen folder");
    assert!(chosen.join("history.db").is_file());
    assert!(
        !sandbox.data_dir().join("history.db").exists(),
        "nothing was kept in the usual folder"
    );
    calm(&mut panel, &sandbox);
}

#[test]
#[ignore = "uses the system clipboard"]
fn showing_and_hiding_the_panel_leaves_it_working() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let mut panel = sandbox.start();
    for round in 0..3 {
        panel.order("show");
        let flag = sandbox.signals().join("show");
        std::fs::write(&flag, b"").expect("a signal");
        assert!(
            poll(Duration::from_secs(20), || (!flag.exists()).then_some(())).is_some(),
            "the panel never took the show signal"
        );
        let text = format!("copied while shown {round}");
        clip::set_text(&text);
        panel.wait_copy(&text);
        calm(&mut panel, &sandbox);
        panel.order("hide");
        let flag = sandbox.signals().join("hide");
        std::fs::write(&flag, b"").expect("a signal");
        assert!(
            poll(Duration::from_secs(20), || (!flag.exists()).then_some(())).is_some(),
            "the panel never took the hide signal"
        );
        calm(&mut panel, &sandbox);
    }
    assert_eq!(panel.copies().len(), 3);
    assert!(
        !panel.said().iter().any(|line| line.starts_with("trouble")),
        "the panel reported trouble: {:?}",
        panel.said()
    );
    assert!(panel.quit().success());
    until("the clean end in the log", || {
        sandbox
            .log_text()
            .contains("the panel closed cleanly")
            .then_some(())
    });
    assert!(!sandbox.log_text().contains("panic"));
}

#[test]
#[ignore = "uses the system clipboard"]
fn the_panel_stays_open_while_the_full_text_bubble_shows() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    turn_the_bubble_on(&sandbox);
    let mut panel = sandbox.start();
    let long = (0..40)
        .map(|line| format!("a long line of text number {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    clip::set_text(&long);
    panel.wait_copy(&long);
    for _ in 0..2 {
        panel.order("show");
        let flag = sandbox.signals().join("show");
        std::fs::write(&flag, b"").expect("a signal");
        assert!(
            poll(Duration::from_secs(20), || (!flag.exists()).then_some(())).is_some(),
            "the panel never took the show signal"
        );
        std::thread::sleep(Duration::from_secs(3));
        calm(&mut panel, &sandbox);
        let log = sandbox.log_text();
        assert!(
            !log.contains("the panel hid: the keys went to another app"),
            "the panel hid itself after losing the keys:\n{log}"
        );
        assert!(
            !log.contains("the panel hid: another app came to the front"),
            "the panel hid itself after another app came to the front:\n{log}"
        );
        panel.order("hide");
        let flag = sandbox.signals().join("hide");
        std::fs::write(&flag, b"").expect("a signal");
        assert!(
            poll(Duration::from_secs(20), || (!flag.exists()).then_some(())).is_some(),
            "the panel never took the hide signal"
        );
        calm(&mut panel, &sandbox);
    }
    assert!(panel.quit().success());
    until("the clean end in the log", || {
        sandbox
            .log_text()
            .contains("the panel closed cleanly")
            .then_some(())
    });
    assert!(!sandbox.log_text().contains("panic"));
}

#[test]
#[ignore = "uses the system clipboard"]
fn the_panel_lives_through_a_scroll_and_moving_down_with_the_bubble_open() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    turn_the_bubble_on(&sandbox);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock")
        .as_millis() as i64;
    {
        let store = cp_store::Store::open(&sandbox.db()).expect("a seeded history");
        for card in 0..30 {
            let long = (0..12)
                .map(|line| format!("card {card}, a long line of text number {line}"))
                .collect::<Vec<_>>()
                .join("\n");
            store
                .insert_item(
                    &format!("long-{card}"),
                    &cp_core::item::Item::plain(&long),
                    &long,
                    now - i64::from(card) * 1_000,
                )
                .expect("seeded");
        }
    }
    let mut panel = sandbox.start();
    let signal = |name: &str| {
        let flag = sandbox.signals().join(name);
        std::fs::write(&flag, b"").expect("a signal");
        assert!(
            poll(Duration::from_secs(20), || (!flag.exists()).then_some(())).is_some(),
            "the panel never took the {name} signal"
        );
    };
    signal("keys");
    signal("show");
    std::thread::sleep(Duration::from_secs(1));
    signal("down");
    assert!(
        poll(Duration::from_secs(20), || sandbox
            .log_text()
            .contains("the bubble showed")
            .then_some(()))
        .is_some(),
        "the bubble never showed:\n{}",
        sandbox.log_text()
    );
    for turn in 0..12 {
        signal(if turn % 3 == 0 { "down" } else { "scroll" });
        std::thread::sleep(Duration::from_millis(120));
        assert!(
            panel.alive(),
            "the panel ended while the bubble was open:\n{}\n{}",
            panel.said().join("\n"),
            sandbox.log_text()
        );
    }
    std::thread::sleep(Duration::from_secs(2));
    calm(&mut panel, &sandbox);
    let log = sandbox.log_text();
    assert!(
        !log.contains("the panel hid"),
        "the panel hid while the list moved under the bubble:\n{log}"
    );
    signal("hide");
    calm(&mut panel, &sandbox);
    assert!(panel.quit().success());
    until("the clean end in the log", || {
        sandbox
            .log_text()
            .contains("the panel closed cleanly")
            .then_some(())
    });
    let log = sandbox.log_text();
    assert!(
        !log.contains("the bubble stayed a window that could take the keys"),
        "the bubble kept a window that can take the keys:\n{log}"
    );
    #[cfg(target_os = "macos")]
    assert!(
        log.contains("the bubble was dressed and waits off screen"),
        "the bubble was never dressed and parked:\n{log}"
    );
    assert!(!log.contains("panic"));
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "uses the system clipboard"]
fn the_early_bubble_is_dressed_and_waits_off_screen_on_macos() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let mut panel = sandbox.start();
    assert!(
        poll(Duration::from_secs(20), || sandbox
            .log_text()
            .contains("the bubble was dressed and waits off screen")
            .then_some(()))
        .is_some(),
        "the bubble was never dressed and parked:\n{}",
        sandbox.log_text()
    );
    let log = sandbox.log_text();
    assert!(
        !log.contains("the bubble was dressed but is still on screen"),
        "the bubble stayed on screen:\n{log}"
    );
    assert!(panel.quit().success());
    until("the clean end in the log", || {
        sandbox
            .log_text()
            .contains("the panel closed cleanly")
            .then_some(())
    });
    assert!(!sandbox.log_text().contains("panic"));
}

#[test]
#[ignore = "uses the system clipboard"]
fn the_retention_setting_clears_old_copies_but_not_pinned_ones() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let db = sandbox.db();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock")
        .as_millis() as i64;
    {
        let store = cp_store::Store::open(&db).expect("a seeded history");
        store
            .insert_text("a", "two months old", now - 60 * DAY_MS)
            .expect("seeded");
        store
            .insert_text("b", "ten days old", now - 10 * DAY_MS)
            .expect("seeded");
        store
            .insert_text("c", "yesterday", now - DAY_MS)
            .expect("seeded");
        let pinned = store
            .insert_text("d", "old but pinned", now - 60 * DAY_MS)
            .expect("seeded");
        store.set_pinned(pinned, true, now).expect("pinned");
    }
    let config = cp_config::Config {
        keeps_days: Some(7),
        ..cp_config::Config::default()
    };
    cp_config::write(&cp_config::at(&sandbox.data_dir()), &config).expect("a config");
    let mut panel = sandbox.start();
    let copies = panel.wait_for("the old copies to go", |copies| copies.len() == 2);
    let mut left: Vec<&str> = copies.iter().map(|one| one.preview.as_str()).collect();
    left.sort_unstable();
    assert_eq!(left, ["old but pinned", "yesterday"]);
    calm(&mut panel, &sandbox);
}

#[test]
#[ignore = "uses the system clipboard"]
fn the_app_starts_its_panel_and_keeps_what_is_copied() {
    let _clipboard = clip::borrow();
    let sandbox = Sandbox::new();
    let Some(mut app) = panel::App::start(&sandbox) else {
        panic!("build the app first: cargo build -p cp-gui");
    };
    let db = sandbox.data_dir().join("history.db");
    panel::keeps_copies(&db, &|| sandbox.log_text());
    clip::set_text("kept by the whole app");
    until("the copy in the app's history", || {
        panel::copies_in(&db)
            .iter()
            .any(|one| one.text == "kept by the whole app")
            .then_some(())
    });
    assert!(app.alive(), "the app is still up");
    assert!(!sandbox.log_text().contains("panic"));
    app.stop();
    until("the panel to follow the app out", || {
        sandbox
            .log_text()
            .contains("the panel closed cleanly")
            .then_some(())
    });
}
