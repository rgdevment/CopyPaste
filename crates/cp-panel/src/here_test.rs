use super::*;

#[test]
fn what_the_platform_promises_about_file_thumbnails_is_what_it_does() {
    if !THUMBNAILS_FILES {
        assert!(
            thumb_of_file(Path::new("/"), 128).is_none(),
            "si no dibuja miniaturas de archivos, no puede devolver una"
        );
    }
}

#[cfg(target_os = "macos")]
#[test]
fn only_a_file_whose_bytes_are_not_here_is_left_in_the_cloud() {
    const COMPRESSED: u32 = 0x20;
    assert!(platform::dataless(0x4000_0000));
    assert!(platform::dataless(0x4000_0000 | COMPRESSED));
    assert!(!platform::dataless(0));
    assert!(!platform::dataless(COMPRESSED));
}

#[test]
fn a_file_that_is_here_or_nowhere_is_not_in_the_cloud() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("here.png");
    std::fs::write(&path, [1u8, 2, 3]).expect("written");
    assert!(!left_in_the_cloud(&path));
    assert!(!left_in_the_cloud(&dir.path().join("gone.png")));
}

#[test]
fn the_folders_the_panel_writes_into_hang_from_the_same_root() {
    let Some(root) = platform::data_dir() else {
        return;
    };
    let thumbs = platform::thumbs_dir().expect("miniaturas");
    assert!(thumbs.starts_with(&root));
}

#[test]
fn asking_the_system_for_its_theme_answers_the_same_twice() {
    assert_eq!(system_is_light(), system_is_light());
}

#[test]
fn nobody_in_front_reads_as_zero_and_pasting_there_reaches_nobody() {
    let said = std::rc::Rc::new(std::cell::Cell::new(None));
    let heard = said.clone();
    paste_into(0, || {}, move |sent| heard.set(Some(sent)));
    assert_eq!(said.take(), Some(Sent::Nobody));
}

#[test]
fn nobody_in_front_never_hides_the_panel() {
    let mut hidden = false;
    paste_into(0, || hidden = true, |_| {});
    assert!(!hidden);
}

#[cfg(target_os = "macos")]
#[test]
fn a_target_that_cannot_be_named_reaches_nobody() {
    let said = std::rc::Rc::new(std::cell::Cell::new(None));
    let heard = said.clone();
    paste_into(-1, || {}, move |sent| heard.set(Some(sent)));
    assert_eq!(said.take(), Some(Sent::Nobody));
}

#[test]
fn a_handle_from_another_system_is_left_as_it_is_when_the_panel_goes() {
    use raw_window_handle::XlibWindowHandle;
    ground(RawWindowHandle::Xlib(XlibWindowHandle::new(1)));
}

#[cfg(target_os = "macos")]
#[test]
fn what_the_paste_ends_in_is_what_the_panel_is_told() {
    use cp_mac::paste::Outcome;
    assert_eq!(
        platform::sent_of(Outcome::Sent {
            took: std::time::Duration::ZERO,
            via: cp_core::paste::Route::Keystroke,
        }),
        Sent::Done
    );
    assert_eq!(
        platform::sent_of(Outcome::Degraded(Failure::ForegroundTimeout)),
        Sent::Degraded(Failure::ForegroundTimeout)
    );
}

#[cfg(target_os = "macos")]
#[test]
fn a_copy_handed_over_on_a_mac_knows_which_clipboard_it_went_to() {
    assert!(clipboard_now().is_some());
}

#[cfg(target_os = "macos")]
#[test]
fn a_target_that_already_quit_reaches_nobody() {
    let said = std::rc::Rc::new(std::cell::Cell::new(None));
    let heard = said.clone();
    paste_into(i32::MAX as isize, || {}, move |sent| heard.set(Some(sent)));
    assert_eq!(said.take(), Some(Sent::Nobody));
}

#[test]
fn a_handle_from_a_system_this_one_is_not_is_no_window_to_drag_from() {
    use raw_window_handle::XlibWindowHandle;
    assert_eq!(
        drag_out(
            RawWindowHandle::Xlib(XlibWindowHandle::new(1)),
            &[Path::new("/etc/hosts")]
        ),
        Dragged::Elsewhere
    );
}

#[cfg(target_os = "macos")]
#[test]
fn nothing_to_drag_never_starts_a_drag() {
    use raw_window_handle::AppKitWindowHandle;
    let handle = RawWindowHandle::AppKit(AppKitWindowHandle::new(std::ptr::NonNull::dangling()));
    assert_ne!(drag_out(handle, &[]), Dragged::Started);
}

#[cfg(target_os = "windows")]
#[test]
fn nothing_to_drag_never_starts_a_drag() {
    use raw_window_handle::Win32WindowHandle;
    let hwnd = std::num::NonZeroIsize::new(1).expect("one is not zero");
    let handle = RawWindowHandle::Win32(Win32WindowHandle::new(hwnd));
    assert_ne!(drag_out(handle, &[]), Dragged::Started);
}

#[test]
fn no_window_is_aimed_at_nowhere_in_particular() {
    assert_eq!(super::towards(0), crate::landing::Towards::Elsewhere);
}

#[test]
fn nobody_in_front_is_pasted_to_as_anywhere_else() {
    assert_eq!(towards(0), crate::landing::Towards::Elsewhere);
    assert_eq!(towards(-1), crate::landing::Towards::Elsewhere);
}

#[cfg(target_os = "macos")]
fn heard() -> (
    std::rc::Rc<std::cell::RefCell<Vec<Sent>>>,
    impl FnOnce(Sent) + 'static,
) {
    let said = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let kept = said.clone();
    (said, move |sent| kept.borrow_mut().push(sent))
}

#[cfg(target_os = "macos")]
fn steps(
    waits: u32,
    then: cp_mac::paste::Outcome,
) -> (
    std::rc::Rc<std::cell::Cell<u32>>,
    impl FnMut() -> cp_mac::paste::Advance + 'static,
) {
    let asked = std::rc::Rc::new(std::cell::Cell::new(0));
    let counted = asked.clone();
    let step = move || {
        counted.set(counted.get() + 1);
        if counted.get() <= waits {
            cp_mac::paste::Advance::After(std::time::Duration::from_millis(10))
        } else {
            cp_mac::paste::Advance::Done(then.clone())
        }
    };
    (asked, step)
}

#[cfg(target_os = "macos")]
fn sent() -> cp_mac::paste::Outcome {
    cp_mac::paste::Outcome::Sent {
        took: std::time::Duration::ZERO,
        via: cp_core::paste::Route::Keystroke,
    }
}

#[cfg(target_os = "macos")]
#[test]
fn the_paste_goes_on_between_turns_of_the_loop_until_it_is_done() {
    let (said, finished) = heard();
    let (asked, step) = steps(3, sent());
    platform::keep_pasting(step, finished, std::time::Duration::ZERO);
    for _ in 0..50 {
        if !said.borrow().is_empty() {
            break;
        }
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(10));
    }
    assert_eq!(*said.borrow(), vec![Sent::Done]);
    assert_eq!(asked.get(), 4);
}

#[cfg(target_os = "macos")]
#[test]
fn nothing_is_tried_before_the_loop_has_turned_once() {
    let (said, finished) = heard();
    let (asked, step) = steps(0, sent());
    platform::keep_pasting(step, finished, std::time::Duration::from_millis(30));
    assert_eq!(asked.get(), 0);
    assert!(said.borrow().is_empty());
    for _ in 0..50 {
        if !said.borrow().is_empty() {
            break;
        }
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(10));
    }
    assert_eq!(asked.get(), 1);
}

#[cfg(target_os = "macos")]
#[test]
fn a_paste_that_fails_tells_the_panel_why_exactly_once() {
    let (said, finished) = heard();
    let (asked, step) = steps(
        2,
        cp_mac::paste::Outcome::Degraded(Failure::ForegroundTimeout),
    );
    platform::keep_pasting(step, finished, std::time::Duration::ZERO);
    for _ in 0..80 {
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(10));
    }
    assert_eq!(
        *said.borrow(),
        vec![Sent::Degraded(Failure::ForegroundTimeout)]
    );
    assert_eq!(asked.get(), 3, "once it is done nothing is asked again");
}

#[test]
fn the_pointer_lands_on_a_work_area_that_holds_it() {
    let Some(pointer) = pointer() else {
        return;
    };
    let area = pointer.area;
    assert!(
        area.right > area.left && area.bottom > area.top,
        "{pointer:?}"
    );
    assert!(pointer.scale >= 1.0, "{pointer:?}");
}

#[test]
fn the_reading_permission_always_has_an_answer_or_none() {
    let _ = unreadable();
}

#[test]
fn the_panel_can_stay_awake_while_it_watches() {
    let _awake = keep_awake();
}

#[test]
fn the_host_and_what_is_ahead_can_always_be_asked() {
    let host = host();
    let _ = ahead_now(host);
    let _ = activated();
}

#[test]
fn handing_back_to_nobody_does_nothing() {
    hand_back(0);
}

#[cfg(target_os = "windows")]
#[test]
fn the_focus_kept_in_the_window_ahead_is_given_back() {
    assert_eq!(kept_inside((10, 77), 10), 77);
}

#[cfg(target_os = "windows")]
#[test]
fn the_focus_kept_in_another_window_is_not_given_back() {
    assert_eq!(kept_inside((10, 77), 20), 0);
}

#[cfg(target_os = "windows")]
#[test]
fn with_nothing_ahead_no_focus_is_given_back_even_if_the_kept_window_is_zero() {
    assert_eq!(kept_inside((0, 77), 0), 0);
}

#[cfg(target_os = "windows")]
#[test]
fn when_nothing_was_kept_there_is_no_focus_to_give_back() {
    assert_eq!(kept_inside((0, 0), 10), 0);
}

#[cfg(target_os = "windows")]
mod windows_forwarders {
    use super::*;
    use cp_core::item::{Format, Payload, SYNTHETIC_IMAGE, SYNTHETIC_TEXT};
    use cp_core::kind::Kind;

    fn elsewhere() -> RawWindowHandle {
        use raw_window_handle::XlibWindowHandle;
        RawWindowHandle::Xlib(XlibWindowHandle::new(1))
    }

    fn text(what: &str) -> Item {
        Item {
            kind: Some(Kind::Text),
            formats: vec![Format {
                id: SYNTHETIC_TEXT.into(),
                payload: Payload::Inline(what.as_bytes().to_vec()),
            }],
        }
    }

    fn picture() -> Item {
        Item {
            kind: Some(Kind::Image),
            formats: vec![Format {
                id: SYNTHETIC_IMAGE.into(),
                payload: Payload::Inline(vec![0x89, b'P', b'N', b'G']),
            }],
        }
    }

    fn files(paths: &[&str]) -> Item {
        Item {
            kind: Some(Kind::File),
            formats: vec![Format {
                id: "CF_HDROP".into(),
                payload: Payload::Inline(cp_win::drop::drop_of(paths)),
            }],
        }
    }

    #[test]
    fn the_data_lives_somewhere_the_panel_can_name() {
        let root = platform::data_dir().expect("every Windows user has a folder for the data");
        assert!(root.is_absolute(), "{root:?}");
        assert!(
            platform::lives().is_some(),
            "where the history lives can always be told"
        );
    }

    #[test]
    fn the_clipboard_counts_forward_or_says_nothing() {
        let before = sequence();
        assert_eq!(
            before.is_some(),
            cp_win_sys::clipboard::sequence().is_some()
        );
        assert!(before.is_none_or(|count| count > 0), "{before:?}");
        assert!(worn_sequence().is_none_or(|count| count > 0));
    }

    #[test]
    fn a_picture_the_panel_can_write_back_whole_is_told_apart_from_text() {
        assert!(rebuilds_whole(&picture()));
        assert!(!rebuilds_whole(&text("words")));
    }

    #[test]
    fn nothing_lingers_on_windows_so_nothing_was_kept_late() {
        assert_eq!(kept_at(), None);
    }

    #[test]
    fn a_window_is_only_tied_to_the_program_that_owns_it() {
        let ours = std::process::id();
        let window = tie(Some((1, ours)), Some(ours)).expect("a program tied to its own window");
        assert!(!window.is_empty());
        assert!(window.contains(&ours.to_string()), "{window}");
        assert_eq!(tie(None, Some(ours)), None);
        assert_eq!(tie(Some((1, ours)), None), None);
        assert_eq!(tie(Some((1, ours)), Some(ours + 1)), None);
        assert_eq!(tie(Some((0, ours)), Some(ours)), None);
    }

    #[test]
    fn a_window_nobody_wrote_down_is_not_open() {
        assert!(!still_open(""));
        assert!(!still_open("no such window"));
    }

    #[test]
    fn what_was_copied_in_front_is_named_or_not_at_all() {
        for name in [in_front(), copied_from()].into_iter().flatten() {
            assert!(!name.is_empty());
            assert_ne!(name, "xyzzy");
        }
    }

    #[test]
    fn the_files_of_a_copy_are_counted_by_their_list() {
        assert_eq!(files_in(&files(&["C:\\uno.txt"])), 1);
        assert_eq!(
            files_in(&files(&["C:\\uno.txt", "C:\\dos.txt", "C:\\tres.txt"])),
            3
        );
        assert_eq!(files_in(&text("no files here")), 0);
    }

    #[test]
    fn what_is_no_picture_has_no_text_to_read_out() {
        assert_eq!(
            text_in(b"this is not a picture at all"),
            Err(cp_core::ocr_lines::Unread)
        );
        assert_eq!(ocr_available(), cp_win_sys::ocr::is_available());
    }

    #[test]
    fn a_file_that_is_not_there_has_nothing_to_say_about_itself() {
        let dir = tempfile::tempdir().expect("a folder");
        assert!(media_of(&dir.path().join("gone.mp3")).is_empty());
    }

    #[test]
    fn a_sound_says_how_long_it_lasts() {
        let rate = 8_000u32;
        let data = vec![128u8; rate as usize];
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&rate.to_le_bytes());
        wav.extend_from_slice(&rate.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&8u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&(data.len() as u32).to_le_bytes());
        wav.extend_from_slice(&data);
        let dir = tempfile::tempdir().expect("a folder");
        let path = dir.path().join("one-second.wav");
        std::fs::write(&path, wav).expect("written");

        let said = media_of(&path);
        let (key, millis) = said.first().expect("the shell knows how long a sound is");
        assert_eq!(*key, crate::media::DURATION);
        let millis: i64 = millis.parse().expect("milliseconds");
        assert!((900..=1_100).contains(&millis), "{said:?}");
    }

    #[test]
    fn a_picture_file_is_drawn_as_a_png() {
        let dir = tempfile::tempdir().expect("a folder");
        let path = dir.path().join("square.png");
        image::RgbaImage::from_pixel(64, 64, image::Rgba([12, 200, 140, 255]))
            .save(&path)
            .expect("written");
        let drawn = thumb_of_file(&path, 32).expect("the shell draws a picture");
        assert_eq!(&drawn[..4], &[0x89, b'P', b'N', b'G']);
        assert_eq!(thumb_of_file(&dir.path().join("gone.png"), 32), None);
    }

    #[test]
    fn the_offset_from_utc_is_the_clock_and_a_whole_number_of_minutes() {
        assert_eq!(utc_offset_at(1_700_000_000_000) % 60, 0, "in seconds");
        assert_eq!(
            utc_offset_at(1_700_000_000_000),
            cp_win_sys::clock::utc_offset_at(1_700_000_000_000)
        );
    }

    #[test]
    fn the_host_of_the_panel_is_the_program_that_started_it_or_itself() {
        let ours = std::process::id();
        assert_eq!(host(), cp_win_sys::source::parent_of(ours).unwrap_or(ours));
        assert_ne!(host(), 0);
    }

    #[test]
    fn the_test_runner_is_not_the_window_that_has_the_keys() {
        assert!(!activated());
    }

    #[test]
    fn a_window_this_system_did_not_make_is_taken_to_hold_the_front() {
        assert!(holds_front(elsewhere()));
    }

    #[test]
    fn the_bubble_of_windows_is_neither_asked_where_it_is_nor_given_the_keys() {
        assert_eq!(bubble_on_screen(elsewhere()), None);
        assert!(!keys_with_another_of_ours(elsewhere()));
        assert!(!bubble_ordered(elsewhere(), None, true));
    }

    #[test]
    fn what_the_paste_ends_in_is_what_the_panel_is_told() {
        use cp_win::paste::Outcome;
        assert_eq!(
            platform::sent_of(Outcome::Sent {
                took: std::time::Duration::ZERO
            }),
            Sent::Done
        );
        assert_eq!(
            platform::sent_of(Outcome::Degraded(Failure::ForegroundTimeout)),
            Sent::Degraded(Failure::ForegroundTimeout)
        );
    }

    fn heard() -> (
        std::rc::Rc<std::cell::RefCell<Vec<Sent>>>,
        impl FnOnce(Sent) + 'static,
    ) {
        let said = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let kept = said.clone();
        (said, move |sent| kept.borrow_mut().push(sent))
    }

    fn steps(
        waits: u32,
        then: cp_win::paste::Outcome,
    ) -> (
        std::rc::Rc<std::cell::Cell<u32>>,
        impl FnMut() -> cp_win::paste::Advance + 'static,
    ) {
        let asked = std::rc::Rc::new(std::cell::Cell::new(0));
        let counted = asked.clone();
        let step = move || {
            counted.set(counted.get() + 1);
            if counted.get() <= waits {
                cp_win::paste::Advance::After(std::time::Duration::from_millis(10))
            } else {
                cp_win::paste::Advance::Done(then.clone())
            }
        };
        (asked, step)
    }

    fn sent() -> cp_win::paste::Outcome {
        cp_win::paste::Outcome::Sent {
            took: std::time::Duration::ZERO,
        }
    }

    #[test]
    fn the_paste_goes_on_between_turns_of_the_loop_until_it_is_done() {
        let (said, finished) = heard();
        let (asked, step) = steps(3, sent());
        platform::keep_pasting(step, finished, std::time::Duration::ZERO);
        for _ in 0..50 {
            if !said.borrow().is_empty() {
                break;
            }
            i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(10));
        }
        assert_eq!(*said.borrow(), vec![Sent::Done]);
        assert_eq!(asked.get(), 4);
    }

    #[test]
    fn nothing_is_tried_before_the_loop_has_turned_once() {
        let (said, finished) = heard();
        let (asked, step) = steps(0, sent());
        platform::keep_pasting(step, finished, std::time::Duration::from_millis(30));
        assert_eq!(asked.get(), 0);
        assert!(said.borrow().is_empty());
        for _ in 0..50 {
            if !said.borrow().is_empty() {
                break;
            }
            i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(10));
        }
        assert_eq!(asked.get(), 1);
    }

    #[test]
    fn a_paste_that_fails_tells_the_panel_why_exactly_once() {
        let (said, finished) = heard();
        let (asked, step) = steps(
            2,
            cp_win::paste::Outcome::Degraded(Failure::ForegroundTimeout),
        );
        platform::keep_pasting(step, finished, std::time::Duration::ZERO);
        for _ in 0..80 {
            i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(10));
        }
        assert_eq!(
            *said.borrow(),
            vec![Sent::Degraded(Failure::ForegroundTimeout)]
        );
        assert_eq!(asked.get(), 3, "once it is done nothing is asked again");
    }
}
