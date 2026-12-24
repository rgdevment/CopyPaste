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

#[link(name = "user32")]
unsafe extern "system" {
    fn CreateWindowStationW(
        name: *const u16,
        flags: u32,
        access: u32,
        security: *const u8,
    ) -> isize;
    fn SetProcessWindowStation(station: isize) -> i32;
    fn CreateDesktopW(
        name: *const u16,
        device: *const u16,
        mode: *const u8,
        flags: u32,
        access: u32,
        security: *const u8,
    ) -> isize;
    fn SetThreadDesktop(desktop: isize) -> i32;
}

const WHOLE_STATION: u32 = 0x037F;
const ITS_CLIPBOARD: u32 = 0x0004;
const WHOLE_DESKTOP: u32 = 0x01FF;

const ALONE: &str = "CP_WINDOW_STATION_TEST";

// The window station belongs to the whole process, so each of these tests looks from one of its own.
fn in_a_new_window_station(test: &str, access: u32, looking: impl FnOnce() + Send + 'static) {
    if std::env::var_os(ALONE).is_some() {
        return look_from_a_new_window_station(access, looking);
    }
    let said = std::process::Command::new(std::env::current_exe().expect("this very program"))
        .args([
            "--exact",
            &format!("clipboard::tests::{test}"),
            "--nocapture",
        ])
        .env(ALONE, "1")
        .output()
        .expect("ran");
    let told = String::from_utf8_lossy(&said.stdout);
    assert!(
        said.status.success() && told.contains("1 passed"),
        "{told}{}",
        String::from_utf8_lossy(&said.stderr)
    );
}

fn look_from_a_new_window_station(access: u32, looking: impl FnOnce() + Send + 'static) {
    let whole =
        unsafe { CreateWindowStationW(std::ptr::null(), 0, WHOLE_STATION, std::ptr::null()) };
    assert_ne!(whole, 0, "no window station to look at");
    let name: Vec<u16> = "looking".encode_utf16().chain([0]).collect();
    assert_ne!(unsafe { SetProcessWindowStation(whole) }, 0);
    let desktop = unsafe {
        CreateDesktopW(
            name.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            WHOLE_DESKTOP,
            std::ptr::null(),
        )
    };
    assert_ne!(desktop, 0, "no desktop in it");
    let station = unsafe { CreateWindowStationW(std::ptr::null(), 0, access, std::ptr::null()) };
    assert_ne!(station, 0, "the station would not open with {access:#x}");
    assert_ne!(unsafe { SetProcessWindowStation(station) }, 0);
    std::thread::spawn(move || {
        assert_ne!(unsafe { SetThreadDesktop(desktop) }, 0);
        looking();
    })
    .join()
    .expect("the look finished");
}

#[test]
fn a_clipboard_nobody_wrote_yet_says_so_until_the_first_copy() {
    let test = "a_clipboard_nobody_wrote_yet_says_so_until_the_first_copy";
    in_a_new_window_station(test, WHOLE_STATION, || {
        assert_eq!(sequence(), None, "the counter starts at zero");
        assert!(never_written());
        assert!(crate::permissions::Readiness::probe().can_watch());

        let writing = once_free(Clipboard::to_write);
        let text: Vec<u8> = "first"
            .encode_utf16()
            .chain([0])
            .flat_map(u16::to_le_bytes)
            .collect();
        let placed = writing.replace(&[(13, text.as_slice())]);
        drop(writing);
        assert_eq!(placed, crate::writing::Written::Placed { formats: 1 });
        assert!(sequence().is_some());
        assert!(!never_written());
    });
}

#[test]
fn a_clipboard_out_of_reach_is_not_taken_for_one_nobody_wrote() {
    let test = "a_clipboard_out_of_reach_is_not_taken_for_one_nobody_wrote";
    in_a_new_window_station(test, WHOLE_STATION & !ITS_CLIPBOARD, || {
        assert_eq!(sequence(), None);
        assert!(!never_written());
        assert!(!crate::permissions::Readiness::probe().can_watch());
    });
}
