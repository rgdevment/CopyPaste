use super::*;

const DOCS: &str = "<meta charset=\"utf-8\"><b style=\"font-weight:normal;\" \
        id=\"docs-internal-guid-4a1e6b2f-7fff-1d3e-8c5a-2b3c4d5e6f70\"><span>hi</span></b>";

#[test]
fn the_guid_google_writes_on_every_copy_leaves_the_identity() {
    let again = DOCS.replace(
        "4a1e6b2f-7fff-1d3e-8c5a-2b3c4d5e6f70",
        "0c9d8e7f-7fff-aaaa-bbbb-000000000001",
    );
    assert_ne!(DOCS, again);
    assert_eq!(
        stable("public.html", DOCS.as_bytes()),
        stable("public.html", again.as_bytes())
    );
    assert_eq!(
        stable("HTML Format", DOCS.as_bytes()),
        stable("HTML Format", again.as_bytes()),
        "on Windows the same HTML arrives under another name"
    );
    let kept = stable("public.html", DOCS.as_bytes());
    assert!(
        std::str::from_utf8(&kept)
            .unwrap()
            .contains("id=\"docs-internal-guid-\"><span>hi</span>"),
        "the marker is left without its variable part, and the rest untouched"
    );
}

#[test]
fn markup_without_anything_volatile_is_borrowed_not_copied() {
    let html = b"<b>hi</b>";
    assert!(matches!(stable("public.html", html), Cow::Borrowed(_)));
    assert_eq!(stable("public.html", html).as_ref(), html);
}

#[test]
fn only_markup_is_looked_at() {
    let text = b"paste docs-internal-guid-1234 as is";
    assert!(matches!(
        stable("public.utf8-plain-text", text),
        Cow::Borrowed(_)
    ));
    assert!(matches!(stable("public.png", text), Cow::Borrowed(_)));
    assert!(matches!(stable("public.html", text), Cow::Owned(_)));
    assert!(matches!(stable("text/html", text), Cow::Owned(_)));
    assert!(is_markup("HTML Format"));
    assert!(!is_markup("public.rtf"));
    assert!(!is_markup("com.apple.webarchive"));
}

#[test]
fn a_rendering_of_the_content_does_not_carry_its_identity() {
    for id in [
        "public.rtf",
        "com.apple.flat-rtfd",
        "com.apple.webarchive",
        "com.adobe.pdf",
        "Rich Text Format",
        "text/rtf",
    ] {
        assert!(!bears_identity(id), "{id}");
    }
    for id in [
        "public.utf8-plain-text",
        "public.html",
        "HTML Format",
        "public.png",
        "public.tiff",
        "public.file-url",
        "text/plain",
        "image/png",
    ] {
        assert!(bears_identity(id), "{id}");
    }
}

#[test]
fn every_occurrence_goes_and_what_follows_the_guid_stays() {
    let html = b"<b id=\"docs-internal-guid-ab-12\">x</b><i id=\"docs-internal-guid-cd\">y</i>z";
    let kept = stable("public.html", html);
    assert_eq!(
        kept.as_ref(),
        b"<b id=\"docs-internal-guid-\">x</b><i id=\"docs-internal-guid-\">y</i>z"
    );
    let at_the_end = b"<b id=\"docs-internal-guid-ffff";
    assert_eq!(
        stable("public.html", at_the_end).as_ref(),
        b"<b id=\"docs-internal-guid-"
    );
    let upper = b"id=\"docs-internal-guid-ABCDEF\">";
    assert_eq!(
        stable("public.html", upper).as_ref(),
        b"id=\"docs-internal-guid-\">",
        "the GUID may come in uppercase"
    );
}

mod provenance {
    use super::super::{PROVENANCE, is_provenance};
    use crate::item::{Format, Item, Payload};

    fn with(id: &str, bytes: &[u8]) -> Format {
        Format {
            id: id.into(),
            payload: Payload::Inline(bytes.to_vec()),
        }
    }

    fn item(formats: Vec<Format>) -> Item {
        Item {
            kind: None,
            formats,
        }
    }

    const HTML: &[u8] = b"Version:0.9\r\n<html><body>hello</body></html>";

    fn chrome_normal() -> Item {
        item(vec![
            with("HTML Format", HTML),
            with("CF_UNICODETEXT", "hello".as_bytes()),
            with("Chromium internal source RFH token", b"1234"),
            with("Chromium internal source URL", b"https://example.com/"),
            with("CF_LOCALE", &[9, 4, 0, 0]),
            with("CF_TEXT", b"hello"),
            with("CF_OEMTEXT", b"hello"),
        ])
    }

    fn chrome_private() -> Item {
        item(vec![
            with("HTML Format", HTML),
            with("CF_UNICODETEXT", "hello".as_bytes()),
            with("CanIncludeInClipboardHistory", &[0, 0, 0, 0]),
            with("CF_LOCALE", &[9, 4, 0, 0]),
            with("CF_TEXT", b"hello"),
            with("CF_OEMTEXT", b"hello"),
        ])
    }

    #[test]
    fn the_formats_that_only_say_where_a_copy_came_from_are_known_whatever_their_case() {
        for one in PROVENANCE {
            assert!(is_provenance(one));
            assert!(is_provenance(&one.to_ascii_uppercase()));
        }
        assert!(!is_provenance("CF_UNICODETEXT"));
        assert!(!is_provenance("HTML Format"));
    }

    #[test]
    fn a_chrome_copy_and_its_private_window_version_share_a_fingerprint() {
        assert_eq!(
            chrome_normal().fingerprint(),
            chrome_private().fingerprint()
        );
    }

    #[test]
    fn provenance_formats_do_not_change_the_fingerprint_of_what_else_is_there() {
        let bare = item(vec![with("CF_UNICODETEXT", b"hi")]);
        let marked = item(vec![
            with("CF_UNICODETEXT", b"hi"),
            with("CanUploadToCloudClipboard", &[0, 0, 0, 0]),
        ]);
        assert_eq!(bare.fingerprint(), marked.fingerprint());
    }

    #[test]
    fn different_text_still_has_a_different_fingerprint_with_or_without_provenance() {
        let other = item(vec![
            with("HTML Format", HTML),
            with("CF_UNICODETEXT", "goodbye".as_bytes()),
            with("CanIncludeInClipboardHistory", &[0, 0, 0, 0]),
        ]);
        assert_ne!(other.fingerprint(), chrome_private().fingerprint());
        assert_ne!(other.fingerprint(), chrome_normal().fingerprint());
    }

    #[test]
    fn an_item_holding_only_provenance_bytes_is_still_comparable_and_hashes_by_them() {
        let only = item(vec![with("Chromium internal source URL", b"https://a/")]);
        let other = item(vec![with("Chromium internal source URL", b"https://b/")]);
        assert!(only.is_comparable());
        assert_ne!(only.fingerprint(), other.fingerprint());
        assert_eq!(
            only.fingerprint(),
            item(vec![with("Chromium internal source URL", b"https://a/")]).fingerprint()
        );
    }
}

mod source_url {
    use super::super::{stable, without_source_url};
    use crate::item::{Format, Item, Payload};

    const BODY_START: &str = "<html>\r\n<body>\r\n<!--StartFragment-->";
    const BODY_END: &str = "<!--EndFragment-->\r\n</body>\r\n</html>";

    fn cf_html(eol: &str, url: Option<&str>, fragment: &str, selection: bool) -> Vec<u8> {
        let header = |start: usize, end: usize, from: usize, to: usize| {
            let mut head = format!("Version:0.9{eol}");
            head.push_str(&format!("StartHTML:{start:010}{eol}EndHTML:{end:010}{eol}"));
            head.push_str(&format!(
                "StartFragment:{from:010}{eol}EndFragment:{to:010}{eol}"
            ));
            if selection {
                head.push_str(&format!(
                    "StartSelection:{from:010}{eol}EndSelection:{to:010}{eol}"
                ));
            }
            if let Some(url) = url {
                head.push_str(&format!("SourceURL:{url}{eol}"));
            }
            head
        };
        let size = header(0, 0, 0, 0).len();
        let from = size + BODY_START.len();
        let to = from + fragment.len();
        let end = to + BODY_END.len();
        let mut out = header(size, end, from, to).into_bytes();
        out.extend_from_slice(BODY_START.as_bytes());
        out.extend_from_slice(fragment.as_bytes());
        out.extend_from_slice(BODY_END.as_bytes());
        out
    }

    fn number(bytes: &[u8], name: &str) -> usize {
        let text = std::str::from_utf8(bytes).unwrap();
        let at = text.find(name).unwrap() + name.len();
        text[at..at + 10].parse().unwrap()
    }

    fn fragment(bytes: &[u8]) -> &[u8] {
        &bytes[number(bytes, "StartFragment:")..number(bytes, "EndFragment:")]
    }

    fn with(id: &str, bytes: Vec<u8>) -> Format {
        Format {
            id: id.into(),
            payload: Payload::Inline(bytes),
        }
    }

    fn item(bytes: Vec<u8>) -> Item {
        Item {
            kind: None,
            formats: vec![with("HTML Format", bytes)],
        }
    }

    #[test]
    fn removing_the_source_url_keeps_the_fragment_byte_identical() {
        let url = "http://localhost:8080/";
        let before = cf_html("\r\n", Some(url), "<b>hello</b>", false);
        let after = without_source_url(&before).expect("had a source url");
        assert_eq!(
            before.len() - after.len(),
            format!("SourceURL:{url}\r\n").len()
        );
        assert!(!String::from_utf8_lossy(&after).contains("SourceURL"));
        assert_eq!(fragment(&before), b"<b>hello</b>");
        assert_eq!(fragment(&after), fragment(&before));
        assert_eq!(number(&after, "EndHTML:"), after.len());
        assert_eq!(&after[number(&after, "StartHTML:")..][..6], b"<html>");
        assert_eq!(after, cf_html("\r\n", None, "<b>hello</b>", false));
    }

    #[test]
    fn selection_offsets_are_moved_back_too() {
        let before = cf_html("\r\n", Some("https://example.com/a?b=c"), "text", true);
        let after = without_source_url(&before).expect("had a source url");
        assert_eq!(fragment(&after), b"text");
        assert_eq!(
            &after[number(&after, "StartSelection:")..number(&after, "EndSelection:")],
            b"text"
        );
        assert_eq!(after, cf_html("\r\n", None, "text", true));
    }

    #[test]
    fn markup_with_no_source_url_is_left_alone() {
        let plain = cf_html("\r\n", None, "<i>x</i>", false);
        assert_eq!(without_source_url(&plain), None);
    }

    #[test]
    fn something_that_is_not_cf_html_is_left_alone() {
        assert_eq!(without_source_url(b"<b>SourceURL:x\r\n</b>"), None);
        assert_eq!(without_source_url(b"SourceURL:x\r\n<b>hi</b>"), None);
        assert_eq!(without_source_url(b"Version:0.9\r\nSourceURL:x\r\n"), None);
        assert_eq!(without_source_url(b""), None);
    }

    #[test]
    fn a_source_url_after_the_markup_starts_is_not_a_header_line() {
        let html = b"Version:0.9\r\nStartHTML:0000000030\r\n<p>\r\nSourceURL:x\r\n</p>";
        assert_eq!(without_source_url(html), None);
    }

    #[test]
    fn lines_ending_in_line_feed_only_work_the_same() {
        let before = cf_html("\n", Some("http://a.test/"), "<u>lf</u>", true);
        let after = without_source_url(&before).expect("had a source url");
        assert_eq!(fragment(&after), b"<u>lf</u>");
        assert_eq!(after, cf_html("\n", None, "<u>lf</u>", true));
    }

    #[test]
    fn a_source_url_as_the_last_header_line_is_found() {
        let before = cf_html("\r\n", Some("http://a.test/"), "<s>z</s>", false);
        assert!(
            String::from_utf8_lossy(&before).contains("SourceURL:http://a.test/\r\n<html>"),
            "the builder puts it last"
        );
        let after = without_source_url(&before).expect("had a source url");
        assert!(after.starts_with(b"Version:0.9\r\n"));
        assert_eq!(fragment(&after), b"<s>z</s>");
    }

    #[test]
    fn a_source_url_without_its_line_ending_before_the_markup_is_removed() {
        let before = b"Version:0.9\r\nStartHTML:0000000030\r\nSourceURL:x<p>hi</p>".to_vec();
        let after = without_source_url(&before).expect("had a source url");
        assert_eq!(
            after,
            b"Version:0.9\r\nStartHTML:0000000030\r\n<p>hi</p>".to_vec()
        );
    }

    #[test]
    fn an_offset_that_lies_before_the_removed_line_stays() {
        let before =
            b"Version:0.9\r\nStartHTML:0000000005\r\nEndHTML:0000000100\r\nSourceURL:abc\r\n<p>"
                .to_vec();
        let after = without_source_url(&before).expect("had a source url");
        assert_eq!(number(&after, "StartHTML:"), 5);
        assert_eq!(number(&after, "EndHTML:"), 100 - "SourceURL:abc\r\n".len());
    }

    #[test]
    fn stable_markup_ignores_the_source_url_line() {
        let with_url = cf_html("\r\n", Some("http://a.test/"), "<b>hi</b>", false);
        let without = cf_html("\r\n", None, "<b>hi</b>", false);
        assert_eq!(
            stable("HTML Format", &with_url),
            stable("HTML Format", &without)
        );
        assert_ne!(
            stable("CF_UNICODETEXT", &with_url),
            stable("CF_UNICODETEXT", &without)
        );
    }

    #[test]
    fn a_copy_with_the_page_and_the_same_copy_without_it_share_a_fingerprint() {
        let with_url = item(cf_html(
            "\r\n",
            Some("http://localhost:8080/"),
            "<b>hi</b>",
            false,
        ));
        let without = item(cf_html("\r\n", None, "<b>hi</b>", false));
        assert_eq!(with_url.fingerprint(), without.fingerprint());
    }

    #[test]
    fn different_pages_for_the_same_body_share_a_fingerprint_and_different_bodies_do_not() {
        let one = item(cf_html(
            "\r\n",
            Some("https://one.test/"),
            "<b>hi</b>",
            false,
        ));
        let two = item(cf_html(
            "\r\n",
            Some("https://another.example/long/path"),
            "<b>hi</b>",
            false,
        ));
        let other = item(cf_html(
            "\r\n",
            Some("https://one.test/"),
            "<b>bye</b>",
            false,
        ));
        assert_eq!(one.fingerprint(), two.fingerprint());
        assert_ne!(one.fingerprint(), other.fingerprint());
    }
}

fn wide(text: &str, nuls: usize) -> Vec<u8> {
    let mut bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    bytes.extend(std::iter::repeat_n(0u8, nuls * 2));
    bytes
}

#[test]
fn the_text_explorer_rewrites_is_the_same_text_before_and_after() {
    let once = wide("Informe trimestral final", 1);
    let twice = wide("Informe trimestral final", 2);
    let none = wide("Informe trimestral final", 0);
    assert_eq!(once.len(), 50);
    assert_eq!(twice.len(), 52);
    assert_eq!(none.len(), 48);
    assert_eq!(until_terminator("CF_UNICODETEXT", &once), none.as_slice());
    assert_eq!(until_terminator("CF_UNICODETEXT", &twice), none.as_slice());
    assert_eq!(until_terminator("CF_UNICODETEXT", &none), none.as_slice());
    assert_eq!(
        stable("CF_UNICODETEXT", &twice),
        stable("CF_UNICODETEXT", &once)
    );
    assert_eq!(stable("CF_UNICODETEXT", &once).as_ref(), none.as_slice());
}

#[test]
fn wide_text_without_a_terminator_is_borrowed_whole() {
    let none = wide("hola", 0);
    assert!(matches!(stable("CF_UNICODETEXT", &none), Cow::Borrowed(_)));
    assert_eq!(stable("CF_UNICODETEXT", &none).as_ref(), none.as_slice());
}

#[test]
fn a_character_whose_high_byte_is_zero_is_not_a_terminator() {
    let a = [0x41, 0x00];
    assert_eq!(until_terminator("CF_UNICODETEXT", &a), a.as_slice());
    let ab = wide("AB", 0);
    assert_eq!(until_terminator("CF_UNICODETEXT", &ab), ab.as_slice());
    let misaligned = [0x41, 0x00, 0x00, 0x42, 0x00];
    assert_eq!(
        until_terminator("CF_UNICODETEXT", &misaligned),
        misaligned.as_slice(),
        "a 00 00 that straddles two code units is not a terminator"
    );
}

#[test]
fn an_odd_length_wide_buffer_keeps_its_last_byte() {
    let odd = [0x41, 0x00, 0x42];
    assert_eq!(until_terminator("CF_UNICODETEXT", &odd), odd.as_slice());
    let odd_after = [0x41, 0x00, 0x00, 0x00, 0x42];
    assert_eq!(
        until_terminator("CF_UNICODETEXT", &odd_after),
        &[0x41, 0x00]
    );
}

#[test]
fn an_empty_or_only_terminator_wide_buffer_is_empty() {
    assert!(until_terminator("CF_UNICODETEXT", &[]).is_empty());
    assert!(until_terminator("CF_UNICODETEXT", &[0, 0, 0, 0]).is_empty());
}

#[test]
fn eight_bit_text_is_cut_at_its_first_zero_byte() {
    assert_eq!(until_terminator("CF_TEXT", b"hello\0\0"), b"hello");
    assert_eq!(until_terminator("CF_OEMTEXT", b"hello\0"), b"hello");
    assert_eq!(until_terminator("CF_TEXT", b"hello"), b"hello");
    assert_eq!(
        stable("CF_TEXT", b"hello\0\0").as_ref(),
        stable("CF_TEXT", b"hello\0").as_ref()
    );
}

#[test]
fn only_the_plain_text_names_are_plain_text() {
    for id in [
        "CF_UNICODETEXT",
        "CF_TEXT",
        "CF_OEMTEXT",
        "public.utf8-plain-text",
        "text/plain",
    ] {
        assert!(is_plain_text(id), "{id}");
    }
    for id in [
        "HTML Format",
        "public.html",
        "public.rtf",
        "CF_DIB",
        "cf_unicodetext",
    ] {
        assert!(!is_plain_text(id), "{id}");
    }
}

#[test]
fn markup_is_not_cut_at_a_zero_byte() {
    let html = b"<b>hi</b>\0<i>there</i>";
    assert_eq!(stable("HTML Format", html).as_ref(), html);
    assert_eq!(stable("public.html", html).as_ref(), html);
    let other = [1u8, 0, 0, 2];
    assert_eq!(stable("public.png", &other).as_ref(), other);
}

#[test]
fn only_what_is_not_a_picture_or_a_list_of_paths_is_named_by_its_text() {
    use crate::kind::Kind;
    assert!(named_by_its_text(None));
    for kind in Kind::ALL {
        let expected = !matches!(
            kind,
            Kind::Image | Kind::File | Kind::Folder | Kind::Audio | Kind::Video
        );
        assert_eq!(named_by_its_text(Some(kind)), expected, "{kind:?}");
    }
}

#[test]
fn text_without_a_terminator_in_its_format_keeps_every_byte() {
    assert_eq!(
        until_terminator("public.utf8-plain-text", b"hello\0junk"),
        b"hello\0junk"
    );
    assert_eq!(until_terminator("text/plain", b"hello\0"), b"hello\0");
    assert_ne!(
        stable("public.utf8-plain-text", b"a\0b").as_ref(),
        stable("public.utf8-plain-text", b"a\0c").as_ref()
    );
}
