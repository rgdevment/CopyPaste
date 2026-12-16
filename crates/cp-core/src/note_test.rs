use super::*;

fn aside(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("cp-note-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("some.log")
}

fn nothing(_at: &Path, _mode: u32) {}

#[test]
fn every_line_carries_the_day_and_who_wrote_it() {
    let path = aside("shape");
    note_to(&path, "a line worth placing in time", &nothing);
    let held = std::fs::read_to_string(&path).expect("is here");
    let mut parts = held.split_whitespace();
    assert_eq!(
        parts.next().expect("a date").matches('-').count(),
        2,
        "{held}"
    );
    assert_eq!(
        parts.next().expect("a clock").matches(':').count(),
        2,
        "{held}"
    );
    assert_eq!(
        parts.next().and_then(|whose| whose.parse::<u32>().ok()),
        Some(std::process::id()),
        "{held}"
    );
    assert!(held.contains("a line worth placing in time"), "{held}");
    let _ = std::fs::remove_dir_all(path.parent().expect("has a folder"));
}

#[test]
fn the_permissions_are_asked_for_the_folder_and_for_the_file() {
    use std::sync::Mutex;
    let asked: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    let path = aside("guard");
    note_to(&path, "one line", &|_at, mode| {
        asked.lock().expect("nobody poisoned it").push(mode);
    });
    assert_eq!(
        asked.into_inner().expect("nobody poisoned it"),
        vec![0o700, 0o600],
        "the folder first, then the file"
    );
    let _ = std::fs::remove_dir_all(path.parent().expect("has a folder"));
}

#[test]
fn a_log_that_grew_too_much_is_set_aside_not_thrown_away() {
    let path = aside("rotation");
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).expect("a folder to write in");
    }
    std::fs::write(&path, vec![b'x'; (UP_TO + 1) as usize]).expect("a log that is too big");
    note_to(&path, "the line that follows the rotation", &nothing);
    let kept = path.with_extension("log.1");
    assert!(kept.exists(), "what was there has to survive somewhere");
    assert_eq!(
        std::fs::metadata(&kept).expect("is here").len(),
        UP_TO + 1,
        "and survive whole"
    );
    let held = std::fs::read_to_string(&path).expect("is here");
    assert!(
        held.contains("the line that follows the rotation"),
        "{held}"
    );
    assert!(held.len() < 200, "the new log starts empty");
    let _ = std::fs::remove_dir_all(path.parent().expect("has a folder"));
}

#[test]
fn a_log_under_the_ceiling_is_left_where_it_is() {
    let path = aside("no-rotation");
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).expect("a folder to write in");
    }
    std::fs::write(&path, b"short enough").expect("a small log");
    assert!(!rotate(&path, UP_TO));
    assert!(!path.with_extension("log.1").exists());
    let _ = std::fs::remove_dir_all(path.parent().expect("has a folder"));
}

#[test]
fn a_log_that_is_not_there_yet_is_not_rotated() {
    let path = aside("missing");
    assert!(!rotate(&path, UP_TO));
}

#[test]
fn a_panic_keeps_only_a_message_that_was_written_in_the_code() {
    assert_eq!(
        said_in(&"what std writes for a literal"),
        "what std writes for a literal"
    );
    assert_eq!(
        said_in(&String::from("what it writes when there is formatting")),
        WITHHELD
    );
    assert_eq!(said_in(&7_u8), "with nothing said");
}

#[test]
fn a_panic_is_one_line_with_its_thread_its_place_and_its_frames() {
    assert_eq!(
        panic_line(
            Some("main"),
            Some(("src/here.rs", 42, 7)),
            "it broke",
            "+1a ?"
        ),
        "panic in thread 'main' at src/here.rs:42:7: it broke · frames +1a ?"
    );
    assert_eq!(
        panic_line(None, None, "it broke", "none"),
        "panic in thread 'without a name' at an unknown place: it broke · frames none"
    );
}

#[test]
fn a_line_is_one_line_however_long_what_it_says_is() {
    let said = line_of("a message");
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(said.ends_with("a message"), "{said}");
}

#[test]
fn what_is_told_goes_out_as_one_line_and_is_flushed() {
    let mut out: Vec<u8> = Vec::new();
    said_to(&mut out, "the panel is talking");
    assert_eq!(
        String::from_utf8_lossy(&out),
        "the panel is talking
"
    );
}

#[test]
fn telling_twice_keeps_both_lines_in_order() {
    let mut out: Vec<u8> = Vec::new();
    said_to(&mut out, "first");
    said_to(&mut out, "second");
    assert_eq!(
        String::from_utf8_lossy(&out),
        "first
second
"
    );
}

fn said_by(job: impl FnOnce() + std::panic::UnwindSafe) -> String {
    let payload = std::panic::catch_unwind(job).expect_err("it has to panic");
    said_in(payload.as_ref())
}

#[test]
fn a_real_assert_panic_says_something_that_was_written_in_the_code() {
    let said = said_by(|| assert!(std::hint::black_box(false)));
    assert_eq!(said, "assertion failed: std::hint::black_box(false)");
}

#[test]
fn a_real_literal_panic_keeps_its_words() {
    assert_eq!(
        said_by(|| panic!("a literal that is safe")),
        "a literal that is safe"
    );
}

#[test]
fn a_real_panic_that_formats_a_string_is_withheld() {
    let word = std::hint::black_box("café");
    let said = said_by(|| {
        let _ = &word[..4];
    });
    assert_eq!(said, WITHHELD);
    assert!(!said.contains('é'), "{said}");
}

#[test]
fn a_real_unwrap_on_an_error_hides_what_the_error_carried() {
    let said = said_by(|| {
        let _ = std::hint::black_box(Err::<u8, &str>("secret")).unwrap();
    });
    assert_eq!(said, WITHHELD);
    assert!(!said.contains("secret"), "{said}");
}

#[test]
fn a_real_expect_on_nothing_never_breaks_the_hook_and_never_leaks() {
    let said = said_by(|| {
        let _ = std::hint::black_box(None::<u8>).expect("a literal expectation");
    });
    assert!(
        said == "a literal expectation" || said == WITHHELD || said == "with nothing said",
        "{said}"
    );
}

#[test]
fn frames_of_our_own_image_are_offsets_and_never_absolute_addresses() {
    let said = frames_of(&backtrace::Backtrace::new_unresolved(), None);
    assert!(!said.is_empty());
    assert!(said.split(' ').count() <= FRAMES, "{said}");
    for part in said.split(' ') {
        assert!(
            part == "?"
                || part
                    .strip_prefix('+')
                    .is_some_and(|hex| usize::from_str_radix(hex, 16).is_ok()),
            "{said}"
        );
    }
}

#[test]
fn frames_in_the_same_image_become_offsets_from_its_base() {
    let places = [
        (0x1000 + 0x2a, Some(0x1000)),
        (0x1000 + 0x1b00, Some(0x1000)),
    ];
    assert_eq!(offsets(&places, None), "+2a +1b00");
}

#[test]
fn a_frame_from_another_image_is_only_a_question_mark() {
    let places = [
        (0x1000 + 0x2a, Some(0x1000)),
        (0x7fff_0000, Some(0x7ffe_0000)),
    ];
    assert_eq!(offsets(&places, None), "+2a ?");
}

#[test]
fn a_frame_that_does_not_know_its_image_is_placed_by_the_first_one() {
    let places = [(0x1010, Some(0x1000)), (0x1020, None)];
    assert_eq!(offsets(&places, None), "+10 +20");
}

#[test]
fn without_a_base_of_its_own_the_fallback_one_is_used() {
    let places = [(0x5000 + 0x40, None), (0x5000 + 0x80, None)];
    assert_eq!(offsets(&places, Some(0x5000)), "+40 +80");
    assert_eq!(offsets(&places, None), "? ?");
}

#[test]
fn the_base_of_the_first_frame_wins_over_the_fallback() {
    let places = [(0x1010, Some(0x1000)), (0x5040, Some(0x5000))];
    assert_eq!(offsets(&places, Some(0x5000)), "+10 ?");
}

#[test]
fn an_address_below_the_base_is_not_ours() {
    let places = [(0x1010, Some(0x1000)), (0x0fff, None), (0x1000, None)];
    assert_eq!(offsets(&places, None), "+10 ? +0");
}

#[test]
fn an_address_too_far_from_the_base_is_not_ours() {
    let base = 0x1000_0000_usize;
    let places = [
        (base + 1, Some(base)),
        (base + IMAGE_AT_MOST - 1, None),
        (base + IMAGE_AT_MOST, None),
    ];
    assert_eq!(
        offsets(&places, None),
        format!("+1 +{:x} ?", IMAGE_AT_MOST - 1)
    );
}

#[test]
fn no_frames_at_all_is_said_as_none() {
    assert_eq!(offsets(&[], None), "none");
    assert_eq!(offsets(&[], Some(0x1000)), "none");
}

#[test]
fn only_the_first_frames_are_kept() {
    let places: Vec<(usize, Option<usize>)> = (0..FRAMES + 20)
        .map(|at| (0x1000 + at, Some(0x1000)))
        .collect();
    let said = offsets(&places, None);
    assert_eq!(said.split(' ').count(), FRAMES);
    assert!(said.ends_with(&format!("+{:x}", FRAMES - 1)), "{said}");
}

#[test]
fn a_paste_that_needed_few_retries_is_not_worth_a_line() {
    assert_eq!(slow_paste(std::time::Duration::from_millis(599)), None);
    assert_eq!(slow_paste(std::time::Duration::ZERO), None);
}

#[test]
fn a_paste_that_needed_many_retries_says_how_long_it_took() {
    assert_eq!(
        slow_paste(std::time::Duration::from_millis(600)).as_deref(),
        Some("the paste took 600 ms")
    );
    assert_eq!(
        slow_paste(std::time::Duration::from_millis(2_345)).as_deref(),
        Some("the paste took 2345 ms")
    );
}

#[test]
fn only_the_libraries_we_trust_to_be_quiet_about_people_are_heard() {
    for target in [
        "tauri",
        "tauri::app",
        "wry::webview2",
        "tao",
        "winit::platform",
        "wgpu_core::device",
        "wgpu_hal::dx12",
        "reqwest::connect",
        "tauri_plugin_dialog",
        "tauri_plugin_opener::x",
    ] {
        assert!(heard_from(target), "{target}");
    }
    assert!(!heard_from("i_slint_core"));
}

#[test]
fn the_noisy_or_unknown_libraries_are_not_heard() {
    for target in [
        "usvg",
        "resvg::render",
        "symphonia",
        "symphonia_core::probe",
        "fontdb",
        "html5ever::tokenizer",
        "cp_core::note",
        "",
        "tauri_plugin",
        "taurix",
        "winitx::a",
    ] {
        assert!(!heard_from(target), "{target}");
    }
}

#[test]
fn a_library_line_says_if_it_failed_or_only_warned_and_who_said_it() {
    assert_eq!(
        library_line(true, "wgpu::device", "lost"),
        "a library failed, wgpu::device: lost"
    );
    assert_eq!(
        library_line(false, "wry", "careful"),
        "a library warned, wry: careful"
    );
}

#[test]
fn a_library_line_is_one_line_whatever_the_message_holds() {
    let said = library_line(true, "tao", "one\ntwo\r\nthree\tfour\u{0}five");
    assert_eq!(said, "a library failed, tao: one two  three four five");
    assert_eq!(said.lines().count(), 1);
}

#[test]
fn a_library_message_is_cut_at_300_characters() {
    let said = library_line(false, "tao", &"é".repeat(1_000));
    let prefix = "a library warned, tao: ";
    assert_eq!(said.chars().count(), prefix.chars().count() + 300);
    let short = library_line(false, "tao", &"a".repeat(300));
    assert!(short.ends_with(&"a".repeat(300)));
}

#[test]
fn a_plugin_that_handles_files_the_person_picked_is_not_listened_to() {
    assert!(!heard_from("tauri_plugin_fs::commands"));
    assert!(heard_from("tauri_plugin_updater::updater"));
}

#[test]
fn the_clipboard_library_is_not_listened_to() {
    assert!(!heard_from("arboard::platform::windows"));
}

#[test]
fn a_log_of_a_few_kilobytes_is_not_set_aside() {
    let path = aside("kilobytes");
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).expect("a folder to write in");
    }
    std::fs::write(&path, vec![b'x'; 64 * 1024]).expect("a log of a few lines");
    note_to(&path, "one more line", &nothing);
    assert!(!path.with_extension("log.1").exists());
    let _ = std::fs::remove_dir_all(path.parent().expect("has a folder"));
}

thread_local! {
    static NOTED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn noted(what: &str) {
    NOTED.with(|noted| noted.borrow_mut().push(what.to_owned()));
}

#[test]
fn past_the_ceiling_the_libraries_are_told_to_be_too_much_once_and_then_ignored() {
    use log::Log;
    let listener = Listener {
        note: noted,
        heard: std::sync::atomic::AtomicUsize::new(HEARD_AT_MOST - 1),
    };
    for _ in 0..4 {
        listener.log(
            &log::Record::builder()
                .level(log::Level::Warn)
                .target("tauri")
                .args(format_args!("a warning"))
                .build(),
        );
    }
    let said = NOTED.with(|noted| noted.take());
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(said[0], library_line(false, "tauri", "a warning"));
    assert!(said[1].contains("said too much"), "{said:?}");
}
