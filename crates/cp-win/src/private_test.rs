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
fn only_chrome_and_edge_are_browsers_whatever_the_case() {
    for owner in ["chrome", "msedge", "Chrome", "MSEDGE", "MsEdge"] {
        assert!(is_a_browser(owner), "{owner}");
    }
    for owner in ["brave", "chrome2", "firefox", "", "chrome.exe"] {
        assert!(!is_a_browser(owner), "{owner}");
    }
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
