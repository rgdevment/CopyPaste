use super::*;

#[test]
fn the_backoff_covers_most_of_a_second_without_a_busy_loop() {
    assert_eq!(BACKOFF_MS.first(), Some(&0), "el primer intento no espera");
    let total: u64 = BACKOFF_MS.iter().sum();
    assert!(
        (700..=900).contains(&total),
        "la cobertura total es de {total} ms"
    );
    assert!(
        BACKOFF_MS.windows(2).all(|pair| pair[0] <= pair[1]),
        "el retroceso no puede acortarse"
    );
}

#[test]
fn a_write_that_got_through_is_the_only_one_allowed_to_replace() {
    let Some(writing) = Clipboard::to_write() else {
        return;
    };
    assert!(writing.opened_to_write());
    drop(writing);
    let Some(reading) = Clipboard::open() else {
        return;
    };
    assert!(
        !reading.opened_to_write(),
        "a clipboard opened to read claims it may replace"
    );
}

#[test]
fn a_read_is_only_called_stuck_once_it_is_past_the_ceiling() {
    let floor = STUCK_AFTER.as_millis() as u64;
    assert_eq!(
        stuck_for(1, 1_000, 1_000 + floor - 1),
        None,
        "still working"
    );
    assert_eq!(
        stuck_for(1, 1_000, 1_000 + floor),
        Some(STUCK_AFTER),
        "past the ceiling it is stuck"
    );
}

#[test]
fn nothing_is_stuck_when_no_read_is_counted() {
    assert_eq!(stuck_for(0, 1_000, 9_999_999), None);
    assert_eq!(stuck_for(1, 0, 9_999_999), None, "nobody wrote a start");
}

#[test]
fn a_clock_that_went_backwards_is_not_read_as_an_eternity() {
    assert_eq!(stuck_for(1, 9_000, 1_000), None);
}

#[test]
fn a_second_read_waits_for_the_first_to_close_instead_of_sharing_it() {
    let (opened, heard) = std::sync::mpsc::channel();
    let first = std::thread::spawn(move || {
        let held = loop {
            if let Some(held) = Clipboard::open() {
                break held;
            }
        };
        opened.send(()).expect("the test is listening");
        std::thread::sleep(std::time::Duration::from_millis(200));
        let closing = std::time::Instant::now();
        drop(held);
        closing
    });
    heard.recv().expect("the first read opened");
    let second = loop {
        if Clipboard::open().is_some() {
            break std::time::Instant::now();
        }
    };
    let closed = first.join().expect("the first read finished");
    assert!(
        second >= closed,
        "the second read opened {:?} before the first one closed",
        closed - second
    );
}

#[test]
fn a_format_nobody_ever_wrote_is_not_held() {
    assert!(!holds("CoPanda Never Written By Anyone"));
}

#[test]
fn asking_who_owns_the_clipboard_does_not_need_it_open() {
    let Some(reading) = Clipboard::open() else {
        return;
    };
    let _ = has_owner();
    drop(reading);
    let _ = has_owner();
}

fn once_free<T>(open: impl Fn() -> Option<T>) -> T {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    loop {
        if let Some(held) = open() {
            return held;
        }
        assert!(
            std::time::Instant::now() < until,
            "the clipboard never came free"
        );
    }
}

fn another_thread_opens_with_no_window() -> bool {
    std::thread::spawn(|| {
        let opened = unsafe { OpenClipboard(Some(HWND::default())) }.is_ok();
        if opened {
            let _ = unsafe { CloseClipboard() };
        }
        opened
    })
    .join()
    .expect("the other thread finished")
}

#[test]
fn a_clipboard_held_to_write_refuses_whoever_opens_it_with_no_window() {
    let writing = once_free(Clipboard::to_write);
    assert!(
        !another_thread_opens_with_no_window(),
        "a window-less open elsewhere took the clipboard from the writer"
    );
    let text: Vec<u8> = "held"
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    assert_eq!(
        writing.replace(&[(13, text.as_slice())]),
        crate::writing::Written::Placed { formats: 1 }
    );
}

#[test]
fn a_clipboard_held_to_read_refuses_whoever_opens_it_with_no_window() {
    let reading = once_free(Clipboard::open);
    assert!(
        !another_thread_opens_with_no_window(),
        "a window-less open elsewhere took the clipboard from the reader"
    );
    drop(reading);
}

#[test]
fn a_clipboard_written_and_closed_is_left_with_no_owner_window() {
    let writing = once_free(Clipboard::to_write);
    let text: Vec<u8> = "gone"
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let placed = writing.replace(&[(13, text.as_slice())]);
    let ours = sequence();
    drop(writing);
    let left = owner();
    assert_eq!(placed, crate::writing::Written::Placed { formats: 1 });
    if sequence() == ours {
        assert_eq!(left, None, "the passing window outlived the write");
    }
}
