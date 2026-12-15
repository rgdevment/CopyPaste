use super::*;

#[test]
fn a_page_in_a_browser_is_a_private_window() {
    assert!(browsed(Some("chrome"), Some(b"https://example.com/\0")));
}

#[test]
fn a_browser_alone_or_a_page_alone_is_not_enough() {
    assert!(!browsed(None, Some(b"https://example.com/\0")));
    assert!(!browsed(Some("chrome"), None));
    assert!(!browsed(None, None));
    assert!(!browsed(Some("notepad"), Some(b"https://example.com/\0")));
    assert!(!browsed(Some("msedge"), Some(b"chrome://settings\0")));
}

#[test]
fn chromium_browsers_are_browsers_whatever_the_case() {
    for owner in [
        "chrome", "msedge", "brave", "vivaldi", "opera", "Chrome", "MSEDGE", "MsEdge", "Brave",
        "VIVALDI", "Opera",
    ] {
        assert!(is_a_browser(owner), "{owner}");
    }
    for owner in [
        "chrome2",
        "firefox",
        "",
        "chrome.exe",
        "bitwarden",
        "electron",
        "opera_gx",
    ] {
        assert!(!is_a_browser(owner), "{owner}");
    }
}

#[test]
fn a_page_in_brave_is_a_private_window() {
    assert!(browsed(Some("brave"), Some(b"https://example.com/\0")));
    assert!(!browsed(Some("firefox"), Some(b"https://example.com/\0")));
}

#[test]
fn an_http_or_https_page_is_a_page() {
    for source in [
        "http://example.com",
        "https://example.com/path?q=1#top",
        "HTTPS://EXAMPLE.COM/",
        "Http://example.com/",
        "https://example.com\0",
        "https://example.com/\0\0\0",
        "https://user:pass@example.com/",
        "https://user@example.com:8080/x",
        "http://localhost:3000",
        "https://[::1]:8443/",
        "https://[2001:db8::1]/",
        "https://example.com?q=1",
        "https://example.com#frag",
    ] {
        assert!(from_a_page(source.as_bytes()), "{source:?}");
    }
}

#[test]
fn what_is_not_a_web_page_is_refused() {
    for source in [
        "",
        "\0",
        "https://",
        "https:///x",
        "http://",
        "https://:8080/",
        "https://.example.com",
        "chrome://settings",
        "chrome-extension://abc/page.html",
        "edge://settings",
        "file:///C:/secret.txt",
        "about:blank",
        "javascript:alert(1)",
        "example.com",
        "ftp://example.com",
        "https://exa mple.com",
        " https://example.com",
        "https://example.com/a b",
        "https://example.com/\n",
        "https://example.com/\t",
        "https://exam\u{7}ple.com",
        "https://example.com/\u{a0}",
    ] {
        assert!(!from_a_page(source.as_bytes()), "{source:?}");
    }
}

#[test]
fn bytes_that_are_not_utf8_are_refused() {
    assert!(!from_a_page(b"https://example.com/\xff\xfe"));
    assert!(!from_a_page(&[0xff, 0xfe, 0]));
    assert!(!from_a_page(b""));
}

#[test]
fn the_page_address_and_its_token_are_left_out_of_what_is_stored() {
    assert!(LEFT_OUT.contains(&SOURCE));
    assert!(LEFT_OUT.contains(&"Chromium internal source RFH token"));
}

fn window() -> Window {
    Window {
        handle: 0x1A2B,
        pid: 4_321,
        started: 133_000_000_000_000_000,
    }
}

#[test]
fn a_window_said_is_read_back_as_the_same_window() {
    let said = window().said();
    assert_eq!(said, "6699:4321:133000000000000000");
    assert_eq!(Window::read(&said), Some(window()));
}

#[test]
fn a_negative_handle_survives_the_round_trip() {
    let odd = Window {
        handle: -5,
        ..window()
    };
    assert_eq!(Window::read(&odd.said()), Some(odd));
}

#[test]
fn what_is_not_a_window_said_is_not_read() {
    for garbage in [
        "", "garbage", "1:2", "a:2:3", "1:b:3", "1:2:c", "1:-2:3", "1:2:-3", "1:2:3:4", "1:2:3:",
        ":2:3", "1:2:",
    ] {
        assert_eq!(Window::read(garbage), None, "{garbage:?}");
    }
}

#[test]
fn a_window_with_a_zero_in_it_is_not_read() {
    for zeros in ["0:2:3", "1:0:3", "1:2:0", "0:0:0"] {
        assert_eq!(Window::read(zeros), None, "{zeros}");
    }
}

#[test]
fn a_copy_is_tied_to_the_front_window_when_that_window_owns_the_clipboard() {
    let tied = tied(Some((0x1A2B, 4_321)), Some(4_321), |pid| {
        assert_eq!(pid, 4_321);
        Some(77)
    });
    assert_eq!(
        tied,
        Some(Window {
            handle: 0x1A2B,
            pid: 4_321,
            started: 77
        })
    );
}

#[test]
fn a_copy_is_not_tied_when_the_owner_is_not_the_front_window() {
    assert_eq!(tied(Some((1, 10)), Some(11), |_| Some(1)), None);
    assert_eq!(tied(Some((1, 10)), None, |_| Some(1)), None);
}

#[test]
fn a_copy_is_not_tied_without_a_front_window_a_real_handle_or_a_start_time() {
    assert_eq!(tied(None, Some(10), |_| Some(1)), None);
    assert_eq!(tied(Some((0, 10)), Some(10), |_| Some(1)), None);
    assert_eq!(tied(Some((1, 0)), Some(0), |_| Some(1)), None);
    assert_eq!(tied(Some((1, 10)), Some(10), |_| None), None);
}

#[test]
fn a_window_that_cannot_be_read_is_not_open() {
    assert!(!still_open(""));
    assert!(!still_open("not a window"));
    assert!(!still_open("0:0:0"));
}

fn ours() -> u32 {
    std::process::id()
}

fn a_window() -> cp_win_sys::window::EditWindow {
    cp_win_sys::window::EditWindow::open("private").expect("a window")
}

fn another_process() -> std::process::Child {
    std::process::Command::new("cmd")
        .args(["/c", "ping -n 30 127.0.0.1 >nul"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("another process")
}

fn said_for(window: &cp_win_sys::window::EditWindow, pid: u32, started: u64) -> String {
    Window {
        handle: window.window().0 as isize,
        pid,
        started,
    }
    .said()
}

#[test]
fn a_front_window_is_tied_to_the_process_that_owns_it_and_when_it_started() {
    let handle = 0x1A2B;
    let said = tie(Some((handle, ours())), Some(ours())).expect("tied");
    let window = Window::read(&said).expect("a window said");
    assert_eq!(window.handle, handle);
    assert_eq!(window.pid, ours());
    assert_eq!(Some(window.started), cp_win_sys::source::started_at(ours()));
    assert!(window.started > 1);
}

#[test]
fn a_front_window_that_does_not_own_the_clipboard_is_not_tied() {
    assert_eq!(tie(Some((0x1A2B, ours())), Some(ours() + 1)), None);
    assert_eq!(tie(Some((0x1A2B, ours())), None), None);
    assert_eq!(tie(None, Some(ours())), None);
}

#[test]
fn the_front_window_now_is_the_one_the_system_says_is_in_front() {
    let window = a_window();
    if cp_win_sys::frontmost::foreground_root() == Some(window.window()) {
        assert_eq!(
            front_now(),
            Some((window.window().0 as isize, ours())),
            "a window of ours in front is named with its handle and our process"
        );
    }
    match front_now() {
        None => {}
        Some((handle, pid)) => {
            assert_ne!(handle, 0);
            assert_ne!(pid, 0);
            let named = windows::Win32::Foundation::HWND(handle as *mut std::ffi::c_void);
            assert_eq!(cp_win_sys::source::process_of(named), Some(pid));
        }
    }
}

#[test]
fn an_open_window_of_the_process_that_started_it_is_still_open() {
    let window = a_window();
    let started = cp_win_sys::source::started_at(ours()).expect("started");
    assert!(still_open(&said_for(&window, ours(), started)));
}

#[test]
fn a_window_that_was_closed_is_no_longer_open() {
    let window = a_window();
    let started = cp_win_sys::source::started_at(ours()).expect("started");
    let said = said_for(&window, ours(), started);
    drop(window);
    assert!(!still_open(&said));
}

#[test]
fn a_handle_now_used_by_another_process_is_not_the_same_window() {
    let window = a_window();
    let mut other = another_process();
    let started = cp_win_sys::source::started_at(other.id()).expect("started");
    let open = still_open(&said_for(&window, other.id(), started));
    let _ = other.kill();
    let _ = other.wait();
    assert!(!open);
}

#[test]
fn a_process_that_started_at_another_time_is_not_the_same_window() {
    let window = a_window();
    let started = cp_win_sys::source::started_at(ours()).expect("started");
    assert!(!still_open(&said_for(&window, ours(), started + 1)));
}
