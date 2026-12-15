use super::*;

#[test]
fn the_patience_sits_between_the_two_measured_worlds() {
    let delivered = std::time::Duration::from_millis(9);
    let promised = std::time::Duration::from_secs(60);
    assert!(delivered < PATIENCE, "Finder delivers 16 types in 9 ms");
    assert!(PATIENCE < std::time::Duration::from_secs(1));
    assert!(PATIENCE < promised, "a promise takes 60 s to give up");
}

#[test]
fn a_capture_that_does_not_finish_in_time_is_abandoned() {
    let seen = reading::anything_within(std::time::Duration::from_millis(20), || {
        std::thread::sleep(std::time::Duration::from_secs(60));
        Captured::Nothing
    });
    assert_eq!(seen, None, "the thread is abandoned and not waited for");
}

#[test]
fn only_a_denied_or_asking_pasteboard_is_unreadable() {
    assert_eq!(unreadable_under(None), None);
    assert_eq!(
        unreadable_under(Some(Access::Default)),
        None,
        "the default is what nearly everyone has, and no reason to warn"
    );
    assert_eq!(unreadable_under(Some(Access::AlwaysAllow)), None);
    assert_eq!(unreadable_under(Some(Access::Ask)), Some(Unreadable::Asks));
    assert_eq!(
        unreadable_under(Some(Access::AlwaysDeny)),
        Some(Unreadable::Denied)
    );
}

#[test]
fn asking_for_the_reading_permission_never_fails() {
    let _ = unreadable();
}

#[test]
fn a_web_page_keeps_its_text_and_html_but_never_the_whole_archive() {
    let offered = [
        "com.apple.webarchive",
        "Apple Web Archive pasteboard type",
        "public.html",
        "public.utf8-plain-text",
    ];
    let family = CATALOG.classify(&offered);
    assert_eq!(family, Some(Family::Text));
    let read: Vec<&str> = offered
        .iter()
        .map(|id| CATALOG.canonical(id))
        .filter(|id| reads(family, id, &offered))
        .collect();
    assert_eq!(read, ["public.html", "public.utf8-plain-text"]);
}

#[test]
fn the_costlier_twin_of_an_image_is_only_announced() {
    let offered = ["public.png", "public.tiff"];
    let family = CATALOG.classify(&offered);
    assert!(reads(family, "public.png", &offered));
    assert!(!reads(family, "public.tiff", &offered));
}

#[test]
fn an_empty_clipboard_or_a_declared_type_without_its_data_is_unfinished() {
    let declared = Item {
        kind: Some(Kind::Text),
        formats: vec![Format {
            id: "public.utf8-plain-text".to_string(),
            payload: Payload::Absent,
        }],
    };
    assert!(unfinished(&Captured::Nothing, readable));
    assert!(unfinished(&Captured::Kept(declared), readable));
}

fn readable() -> Option<Unreadable> {
    None
}

fn denied() -> Option<Unreadable> {
    Some(Unreadable::Denied)
}

#[test]
fn an_empty_clipboard_the_system_will_not_let_us_read_is_not_waited_for() {
    assert!(!unfinished(&Captured::Nothing, denied));
}

#[test]
fn a_whole_copy_and_every_other_answer_are_finished() {
    let whole = Item {
        kind: Some(Kind::Text),
        formats: vec![
            Format {
                id: "public.utf8-plain-text".to_string(),
                payload: Payload::stored(b"all here".to_vec()),
            },
            Format {
                id: "public.tiff".to_string(),
                payload: Payload::Announced { size: None },
            },
        ],
    };
    assert!(!unfinished(&Captured::Kept(whole), readable));
    assert!(!unfinished(&Captured::Superseded, readable));
    assert!(!unfinished(&Captured::TooSlow, readable));
    assert!(!unfinished(&Captured::Busy, readable));
}

#[test]
fn a_concealed_or_transient_marker_is_refused_and_plain_text_is_not() {
    let concealed = vec![
        "public.utf8-plain-text".to_string(),
        "org.nspasteboard.ConcealedType".to_string(),
    ];
    let transient = vec![
        "public.utf8-plain-text".to_string(),
        "org.nspasteboard.TransientType".to_string(),
    ];
    let plain = vec!["public.utf8-plain-text".to_string()];
    assert!(marked(&concealed).is_some());
    assert!(marked(&transient).is_some());
    assert!(marked(&plain).is_none());
}

fn stored(id: &str, bytes: &[u8]) -> Format {
    Format {
        id: id.into(),
        payload: Payload::Inline(bytes.to_vec()),
    }
}

fn announced(id: &str) -> Format {
    Format {
        id: id.into(),
        payload: Payload::Announced { size: Some(900) },
    }
}

const TEXT: &str = "public.utf8-plain-text";
const FILE_URL: &str = "public.file-url";

#[test]
fn only_the_image_types_the_catalog_prefers_are_images() {
    assert!(is_image("public.png"));
    assert!(is_image("public.tiff"));
    assert!(!is_image(TEXT));
    assert!(!is_image("public.html"));
    assert!(!is_image(FILE_URL));
}

#[test]
fn a_format_has_bytes_only_when_it_holds_or_announces_some() {
    assert!(has_bytes(&stored(TEXT, b"a")));
    assert!(has_bytes(&announced("public.png")));
    assert!(!has_bytes(&stored(TEXT, b"")));
    assert!(!has_bytes(&Format {
        id: TEXT.into(),
        payload: Payload::Announced { size: Some(0) },
    }));
    assert!(!has_bytes(&Format {
        id: TEXT.into(),
        payload: Payload::Announced { size: None },
    }));
    assert!(!has_bytes(&Format {
        id: TEXT.into(),
        payload: Payload::Absent,
    }));
}

#[test]
fn an_offer_of_no_family_has_no_kind() {
    assert_eq!(refine(None, &[stored(TEXT, b"hello")]), None);
}

#[test]
fn an_image_that_arrived_is_an_image_whatever_text_came_with_it() {
    let formats = [stored("public.png", &[137, 80]), stored(TEXT, b"a caption")];
    assert_eq!(refine(Some(Family::Image), &formats), Some(Kind::Image));
    assert_eq!(
        refine(Some(Family::Image), &formats[..1]),
        Some(Kind::Image)
    );
}

#[test]
fn an_image_that_never_arrived_is_the_text_that_did() {
    let formats = [
        Format {
            id: "public.png".into(),
            payload: Payload::Absent,
        },
        stored(TEXT, b"https://example.com/a"),
    ];
    assert_eq!(refine(Some(Family::Image), &formats), Some(Kind::Link));
}

#[test]
fn an_image_that_was_only_announced_still_counts_as_one_that_is_coming() {
    let formats = [
        announced("public.png"),
        stored(TEXT, b"https://example.com/a"),
    ];
    assert_eq!(refine(Some(Family::Image), &formats), Some(Kind::Image));
}

#[test]
fn an_image_with_no_text_to_fall_back_on_stays_an_image() {
    let nothing = Format {
        id: "public.png".into(),
        payload: Payload::Absent,
    };
    assert_eq!(
        refine(Some(Family::Image), std::slice::from_ref(&nothing)),
        Some(Kind::Image)
    );
    let empty_text = [nothing, stored(TEXT, b"")];
    assert_eq!(refine(Some(Family::Image), &empty_text), Some(Kind::Image));
}

#[test]
fn other_formats_with_bytes_are_not_an_image_nor_the_text_to_fall_back_on() {
    let html = stored("public.html", b"<b>https://example.com/a</b>");
    assert_eq!(
        refine(
            Some(Family::Image),
            &[
                Format {
                    id: "public.png".into(),
                    payload: Payload::Absent
                },
                html.clone()
            ]
        ),
        Some(Kind::Image),
        "html is not the text a missing image falls back to"
    );
    let text_without_bytes = [stored("public.html", b"<b>x</b>"), stored(TEXT, b"")];
    assert_eq!(
        refine(Some(Family::Image), &text_without_bytes),
        Some(Kind::Image),
        "a text with nothing in it is no text"
    );
    let text = [
        Format {
            id: "public.png".into(),
            payload: Payload::Absent,
        },
        stored("public.html", b"<b>x</b>"),
        stored(TEXT, b"https://example.com/a"),
    ];
    assert_eq!(refine(Some(Family::Image), &text), Some(Kind::Link));
}

#[test]
fn a_text_is_classified_by_its_plain_text_and_not_by_another_format() {
    let formats = [
        stored("public.html", b"<b>just markup</b>"),
        stored(TEXT, b"https://example.com/a"),
    ];
    assert_eq!(refine(Some(Family::Text), &formats), Some(Kind::Link));
    let blob = Format {
        id: TEXT.into(),
        payload: Payload::Blob(b"https://example.com/a".to_vec()),
    };
    assert_eq!(refine(Some(Family::Text), &[blob]), Some(Kind::Link));
}

#[test]
fn a_text_that_was_not_read_is_plain_text() {
    assert_eq!(
        refine(Some(Family::Text), &[announced(TEXT)]),
        Some(Kind::Text)
    );
    assert_eq!(refine(Some(Family::Text), &[]), Some(Kind::Text));
}

#[test]
fn files_are_told_apart_by_the_first_url_and_nothing_else() {
    let other = stored("public.url", b"file:///Users/a/folder/");
    let song = stored(
        FILE_URL,
        b"file:///Users/a/song.mp3\nfile:///Users/a/other/",
    );
    assert_eq!(
        refine(Some(Family::Files), &[other.clone(), song]),
        Some(Kind::Audio)
    );
    let folder = stored(FILE_URL, b"file:///Users/a/folder/");
    assert_eq!(
        refine(Some(Family::Files), &[stored(TEXT, b"song.mp3"), folder]),
        Some(Kind::Folder)
    );
    let blob = Format {
        id: FILE_URL.into(),
        payload: Payload::Blob(b"file:///Users/a/clip.mov".to_vec()),
    };
    assert_eq!(refine(Some(Family::Files), &[blob]), Some(Kind::Video));
}

#[test]
fn files_with_no_url_to_read_are_a_file() {
    assert_eq!(refine(Some(Family::Files), &[]), Some(Kind::File));
    assert_eq!(
        refine(Some(Family::Files), &[announced(FILE_URL)]),
        Some(Kind::File)
    );
    assert_eq!(
        refine(
            Some(Family::Files),
            &[stored("public.url", b"file:///a/b.mp3")]
        ),
        Some(Kind::File)
    );
}

#[test]
fn the_copy_that_was_kept_last_is_remembered_until_there_is_none() {
    use std::sync::atomic::Ordering::SeqCst;
    KEPT_AT.store(42, SeqCst);
    assert_eq!(kept_at(), Some(42));
    KEPT_AT.store(0, SeqCst);
    assert_eq!(kept_at(), Some(0));
    KEPT_AT.store(i64::MIN, SeqCst);
    assert_eq!(kept_at(), None);
}
