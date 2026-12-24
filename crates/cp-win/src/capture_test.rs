use super::*;
use crate::drop::drop_of;
use crate::virtual_files::descriptor_of;

static ON_THE_CLIPBOARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn take_the_clipboard() -> std::sync::MutexGuard<'static, ()> {
    ON_THE_CLIPBOARD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[test]
fn the_whole_capture_has_a_ceiling_well_under_the_thirty_seconds() {
    assert!(PATIENCE < std::time::Duration::from_secs(1));
    assert!(PATIENCE > cp_win_sys::reading::PATIENCE);
}

#[test]
fn a_capture_that_does_not_finish_in_time_is_abandoned() {
    let seen = reading::anything_within(std::time::Duration::from_millis(20), || {
        std::thread::sleep(std::time::Duration::from_secs(30));
        Captured::Nothing
    });
    assert_eq!(seen, None, "the thread is abandoned and not waited for");
}

#[test]
fn an_image_is_waited_for_past_the_retries() {
    for image in [
        &["CF_DIB"][..],
        &["PNG", "CF_DIBV5", "CF_DIB"],
        &["HTML Format", "PNG", "CF_DIB"],
    ] {
        assert_eq!(late_for(image), LATE, "{image:?}");
    }
}

#[test]
fn text_and_files_are_not_waited_for_any_longer_than_the_retries() {
    for other in [
        &[][..],
        &["CF_UNICODETEXT"],
        &["CF_UNICODETEXT", "HTML Format"],
        &["CF_UNICODETEXT", "Biff12", "CF_DIB"],
        &["CF_HDROP"],
        &["CF_HDROP", "CF_DIB"],
    ] {
        assert_eq!(late_for(other), std::time::Duration::ZERO, "{other:?}");
    }
}

#[test]
fn the_class_of_a_drop_comes_from_its_first_path() {
    let formats = vec![Format {
        id: "CF_HDROP".into(),
        payload: Payload::Inline(drop_of(&[r"C:\video.mkv"])),
    }];
    assert_eq!(refine(Some(Family::Files), &formats), Some(Kind::Video));
}

#[test]
fn a_folder_is_told_apart_by_its_trailing_separator() {
    let formats = vec![Format {
        id: "CF_HDROP".into(),
        payload: Payload::Inline(drop_of(&[r"C:\Documents\\"])),
    }];
    assert_eq!(refine(Some(Family::Files), &formats), Some(Kind::Folder));
}

#[test]
fn text_is_refined_by_what_it_says() {
    let formats = vec![Format {
        id: "CF_UNICODETEXT".into(),
        payload: Payload::Inline(cp_win_sys::writing::utf16_of("someone@example.test")),
    }];
    assert_eq!(refine(Some(Family::Text), &formats), Some(Kind::Email));
}

#[test]
fn text_that_could_not_be_read_is_still_text() {
    let formats = vec![Format {
        id: "CF_UNICODETEXT".into(),
        payload: Payload::Absent,
    }];
    assert_eq!(refine(Some(Family::Text), &formats), Some(Kind::Text));
}

#[test]
fn an_image_needs_no_refining() {
    assert_eq!(refine(Some(Family::Image), &[]), Some(Kind::Image));
}

#[test]
fn nothing_offered_has_no_class() {
    assert_eq!(refine(None, &[]), None);
}

#[test]
fn a_virtual_file_is_classed_by_the_name_its_descriptor_gives() {
    let formats = vec![Format {
        id: DESCRIPTOR.into(),
        payload: Payload::Inline(descriptor_of(&[("capture.png", Some(9), false)])),
    }];
    assert_eq!(refine(Some(Family::Files), &formats), Some(Kind::Image));
    let folder = vec![Format {
        id: DESCRIPTOR.into(),
        payload: Payload::Inline(descriptor_of(&[("attachments", None, true)])),
    }];
    assert_eq!(refine(Some(Family::Files), &folder), Some(Kind::Folder));
    let real_drop_wins = vec![
        Format {
            id: "CF_HDROP".into(),
            payload: Payload::Inline(drop_of(&[r"C:\video.mkv"])),
        },
        folder[0].clone(),
    ];
    assert_eq!(
        refine(Some(Family::Files), &real_drop_wins),
        Some(Kind::Video)
    );
}

#[test]
fn only_a_virtual_item_with_something_absent_waits_for_the_ole_read() {
    let waiting = Item {
        kind: Some(Kind::File),
        formats: vec![
            Format {
                id: DESCRIPTOR.into(),
                payload: Payload::Inline(descriptor_of(&[("a.txt", Some(1), false)])),
            },
            Format {
                id: virtual_files::contents_id(0),
                payload: Payload::Absent,
            },
        ],
    };
    assert!(awaits_virtual_contents(&waiting));
    let too_big = Item {
        kind: Some(Kind::File),
        formats: vec![Format {
            id: virtual_files::contents_id(0),
            payload: Payload::TooBig { size: 1 << 40 },
        }],
    };
    assert!(
        !awaits_virtual_contents(&too_big),
        "what does not fit is not asked for"
    );
    let plain_absent = Item {
        kind: Some(Kind::Text),
        formats: vec![Format {
            id: "CF_UNICODETEXT".into(),
            payload: Payload::Absent,
        }],
    };
    assert!(!awaits_virtual_contents(&plain_absent));
    assert!(!awaits_virtual_contents(&Item::plain("hello")));
}

#[test]
fn a_drop_with_no_paths_is_still_a_file() {
    let formats = vec![Format {
        id: "CF_HDROP".into(),
        payload: Payload::Absent,
    }];
    assert_eq!(refine(Some(Family::Files), &formats), Some(Kind::File));
}

fn a_dib_of_one_colour() -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&2i32.to_le_bytes());
    out.extend_from_slice(&2i32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);
    out.extend_from_slice(&[0x20, 0x60, 0xA0, 0xFF].repeat(4));
    out
}

#[test]
fn a_picture_on_the_clipboard_crosses_as_a_png_and_not_as_its_raw_bitmap() {
    let _turn = take_the_clipboard();
    let raw = a_dib_of_one_colour();
    {
        let clipboard = Clipboard::to_write().expect("the clipboard opens to write");
        assert_eq!(
            clipboard.replace(&[(cp_win_sys::formats::CF_DIB, &raw)]),
            cp_win_sys::writing::Written::Placed { formats: 1 },
            "the picture never reached the clipboard, so what follows would test nothing"
        );
    }
    let clipboard = Clipboard::open().expect("the clipboard opens");
    let item = capture(&clipboard).kept().expect("a picture was captured");
    assert_eq!(item.kind, Some(Kind::Image));
    let picture = item
        .formats
        .iter()
        .find(|one| one.id == SYNTHETIC_IMAGE)
        .expect("the picture is carried under its own name");
    let bytes = match &picture.payload {
        Payload::Inline(bytes) => bytes.clone(),
        Payload::Blob(bytes) => bytes.clone(),
        other => panic!("the picture arrived as {other:?}"),
    };
    assert_eq!(
        &bytes[..8],
        b"\x89PNG\r\n\x1a\n",
        "a bitmap off the clipboard is transcoded, because nothing else reads a raw DIB"
    );
}

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

#[test]
fn a_wechat_screenshot_keeps_its_native_png_without_transcoding_the_bitmap() {
    let _turn = take_the_clipboard();
    let png = dib::to_png(&a_dib_of_one_colour()).expect("the fixture encodes as PNG");
    let mime = clipboard::register(SYNTHETIC_IMAGE).expect("the MIME format registers");
    let status = clipboard::register("application/x-capturer-status")
        .expect("the screenshot status format registers");
    let screenshot =
        clipboard::register("WeChatScreenshotFormat").expect("the screenshot format registers");
    {
        let clipboard = Clipboard::to_write().expect("the clipboard opens to write");
        assert_eq!(
            clipboard.replace(&[
                (cp_win_sys::formats::CF_DIB, &[0; 40]),
                (status, &[1]),
                (screenshot, &[1]),
                (mime, &png),
            ]),
            cp_win_sys::writing::Written::Placed { formats: 4 },
        );
    }
    let clipboard = Clipboard::open().expect("the clipboard opens");
    let item = capture(&clipboard)
        .kept()
        .expect("a screenshot was captured");
    assert_eq!(item.kind, Some(Kind::Image));
    assert_eq!(
        bytes_of(&item.formats, SYNTHETIC_IMAGE),
        Some(png.as_slice())
    );
}

#[test]
fn a_converted_bitmap_replaces_an_unreadable_mime_png() {
    let gathered = Gathered::Kept {
        item: Item {
            kind: Some(Kind::Image),
            formats: vec![Format {
                id: SYNTHETIC_IMAGE.into(),
                payload: Payload::Absent,
            }],
        },
        bitmap: Some(Bitmap::Raw(a_dib_of_one_colour())),
        private: None,
    };
    let item = gathered
        .finished()
        .kept()
        .expect("the fallback was captured");
    assert_eq!(item.formats.len(), 1);
    assert!(png_bytes_of(&item.formats[0]).starts_with(PNG_SIGNATURE));
}

fn a_stored_dib() -> Vec<Format> {
    vec![Format {
        id: "CF_DIB".into(),
        payload: Payload::stored(a_dib_of_one_colour()),
    }]
}

fn png_bytes_of(format: &Format) -> &[u8] {
    match &format.payload {
        Payload::Inline(bytes) | Payload::Blob(bytes) => bytes,
        other => panic!("the picture arrived as {other:?}"),
    }
}

#[test]
fn a_bitmap_offered_beside_a_png_is_only_announced_without_a_size() {
    let _turn = take_the_clipboard();
    let clipboard = Clipboard::open().expect("the clipboard opens");
    let payload = payload_for(
        &clipboard,
        Some(Family::Image),
        cp_win_sys::formats::CF_DIB,
        "CF_DIB",
        &["PNG", "CF_DIB"],
    );
    assert!(
        matches!(payload, Payload::Announced { size: None }),
        "got {payload:?}"
    );
}

#[test]
fn a_bitmap_already_stored_is_transcoded_from_the_stored_bytes() {
    let formats = a_stored_dib();
    let png = transcoded(&formats, &Bitmap::Kept("CF_DIB")).expect("a PNG comes out");
    assert_eq!(png.id, SYNTHETIC_IMAGE);
    assert_eq!(&png_bytes_of(&png)[..8], PNG_SIGNATURE);
}

#[test]
fn a_bitmap_read_apart_is_transcoded_from_its_raw_bytes() {
    let png = transcoded(&[], &Bitmap::Raw(a_dib_of_one_colour())).expect("a PNG comes out");
    assert_eq!(png.id, SYNTHETIC_IMAGE);
    assert_eq!(&png_bytes_of(&png)[..8], PNG_SIGNATURE);
}

#[test]
fn a_kept_bitmap_that_is_no_longer_stored_gives_no_png() {
    assert!(transcoded(&[], &Bitmap::Kept("CF_DIB")).is_none());
}

#[test]
fn raw_bytes_that_are_not_a_bitmap_give_no_png() {
    assert!(transcoded(&[], &Bitmap::Raw(vec![1, 2, 3])).is_none());
}

#[test]
fn finishing_a_gathered_picture_appends_the_png_after_the_formats_it_had() {
    let item = Item {
        kind: Some(Kind::Image),
        formats: a_stored_dib(),
    };
    let gathered = Gathered::Kept {
        item,
        bitmap: Some(Bitmap::Kept("CF_DIB")),
        private: None,
    };
    let item = gathered.finished().kept().expect("the item is kept");
    let ids: Vec<&str> = item.formats.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(ids, ["CF_DIB", SYNTHETIC_IMAGE]);
}

#[test]
fn finishing_a_gathered_item_without_a_bitmap_adds_nothing() {
    let item = Item {
        kind: Some(Kind::Image),
        formats: a_stored_dib(),
    };
    let gathered = Gathered::Kept {
        item,
        bitmap: None,
        private: None,
    };
    let item = gathered.finished().kept().expect("the item is kept");
    assert_eq!(item.formats.len(), 1);
}

#[test]
fn a_private_gathering_finishes_as_private_and_any_other_as_kept() {
    let item = Item {
        kind: Some(Kind::Image),
        formats: a_stored_dib(),
    };
    let private = Gathered::Kept {
        item: item.clone(),
        bitmap: Some(Bitmap::Kept("CF_DIB")),
        private: Some(Some(42)),
    };
    match private.finished() {
        Captured::Private(kept, owner) => {
            assert_eq!(owner, Some(42));
            let ids: Vec<&str> = kept.formats.iter().map(|one| one.id.as_str()).collect();
            assert_eq!(ids, ["CF_DIB", SYNTHETIC_IMAGE]);
        }
        other => panic!("not private: {other:?}"),
    }
    let ordinary = Gathered::Kept {
        item,
        bitmap: None,
        private: None,
    };
    assert!(matches!(ordinary.finished(), Captured::Kept(_)));
}

#[test]
fn finishing_something_already_decided_returns_it_untouched() {
    let gathered = Gathered::Done(Captured::Nothing);
    assert!(matches!(gathered.finished(), Captured::Nothing));
}

fn cf_html_with_page() -> Vec<u8> {
    b"Version:0.9\r\nStartHTML:0000000052\r\nSourceURL:http://a.test/\r\n<html></html>".to_vec()
}

#[test]
fn a_private_markup_payload_loses_the_page_it_came_from() {
    for name in ["HTML Format", "public.html", "text/html"] {
        let kept = without_its_page(name, Payload::Inline(cf_html_with_page()));
        match kept {
            Payload::Inline(bytes) => {
                assert!(
                    !String::from_utf8_lossy(&bytes).contains("SourceURL"),
                    "{name}"
                );
                assert!(bytes.ends_with(b"<html></html>"), "{name}");
            }
            other => panic!("{name}: {other:?}"),
        }
    }
}

#[test]
fn a_blob_of_markup_loses_its_page_too() {
    let kept = without_its_page("HTML Format", Payload::Blob(cf_html_with_page()));
    assert!(
        matches!(kept, Payload::Inline(ref bytes) | Payload::Blob(ref bytes)
        if !String::from_utf8_lossy(bytes).contains("SourceURL"))
    );
}

#[test]
fn formats_that_are_not_markup_are_left_untouched_by_the_page_strip() {
    for name in ["CF_UNICODETEXT", "Rich Text Format", "PNG"] {
        let kept = without_its_page(name, Payload::Inline(cf_html_with_page()));
        assert_eq!(kept, Payload::Inline(cf_html_with_page()), "{name}");
    }
}

#[test]
fn payloads_without_bytes_and_markup_without_a_page_are_left_untouched() {
    let big = Payload::TooBig { size: 99 };
    assert_eq!(without_its_page("HTML Format", big.clone()), big);
    let plain = Payload::Inline(b"<b>hi</b>".to_vec());
    assert_eq!(without_its_page("HTML Format", plain.clone()), plain);
}

fn a_jpeg_in_four_colours(wide: u32, high: u32) -> Vec<u8> {
    let picture = image::RgbImage::from_fn(wide, high, |x, y| {
        image::Rgb(match (x < wide / 2, y < high / 2) {
            (true, true) => [220, 40, 40],
            (false, true) => [40, 180, 60],
            (true, false) => [40, 70, 220],
            (false, false) => [240, 200, 40],
        })
    });
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(picture)
        .write_to(&mut out, image::ImageFormat::Jpeg)
        .expect("the fixture encodes as JPEG");
    out.into_inner()
}

fn near(seen: image::Rgba<u8>, wanted: [u8; 3]) -> bool {
    seen.0[..3]
        .iter()
        .zip(wanted)
        .all(|(one, other)| one.abs_diff(other) <= 12)
}

#[test]
fn a_jpeg_offered_only_as_jfif_gets_a_thumbnail_and_goes_back_the_same() {
    let _turn = take_the_clipboard();
    use image::GenericImageView;
    let jpeg = a_jpeg_in_four_colours(600, 400);
    let jfif = clipboard::register("JFIF").expect("the JFIF format registers");
    for offered in [
        vec![(jfif, jpeg.as_slice())],
        vec![
            (jfif, jpeg.as_slice()),
            (cp_win_sys::formats::CF_DIB, &[0; 40]),
        ],
    ] {
        {
            let clipboard = Clipboard::to_write().expect("the clipboard opens to write");
            assert_eq!(
                clipboard.replace(&offered),
                cp_win_sys::writing::Written::Placed {
                    formats: offered.len()
                },
                "the copy never reached the clipboard, so what follows would test nothing"
            );
        }
        let item = {
            let clipboard = Clipboard::open().expect("the clipboard opens");
            capture(&clipboard).kept().expect("the JPEG was captured")
        };
        assert_eq!(item.kind, Some(Kind::Image));
        assert_eq!(bytes_of(&item.formats, "JFIF"), Some(jpeg.as_slice()));
        assert_eq!(
            bytes_of(&item.formats, SYNTHETIC_IMAGE),
            None,
            "a JPEG is kept as it came, never transcoded"
        );
        let content = crate::content::content_of(&item, None);
        assert_eq!(content.image, Some(jpeg.as_slice()));
        let image = content.image.expect("the JPEG feeds the thumbnail");
        let size = cp_core::thumbnail::size_of(image).expect("the JPEG has a size");
        assert_eq!((size.width, size.height), (600, 400));
        let thumb = cp_core::thumbnail::of_image(image, cp_core::thumbnail::MAX_SIDE)
            .expect("the JPEG gets a thumbnail");
        let thumb = image::load_from_memory(&thumb).expect("the thumbnail is a picture");
        let (wide, high) = thumb.dimensions();
        for (x, y, wanted) in [
            (wide / 4, high / 4, [220, 40, 40]),
            (wide * 3 / 4, high / 4, [40, 180, 60]),
            (wide / 4, high * 3 / 4, [40, 70, 220]),
            (wide * 3 / 4, high * 3 / 4, [240, 200, 40]),
        ] {
            let seen = thumb.get_pixel(x, y);
            assert!(near(seen, wanted), "the thumbnail at {x},{y} is {seen:?}");
        }
        {
            let clipboard = Clipboard::to_write().expect("the clipboard opens to write");
            assert!(matches!(
                crate::restore::to_clipboard(&clipboard, &item),
                crate::restore::Restored::Written { .. }
            ));
        }
        let clipboard = Clipboard::open().expect("the clipboard opens");
        assert_eq!(
            clipboard.bytes(jfif),
            Some(jpeg.clone()),
            "the same JPEG goes back"
        );
        assert!(
            clipboard.bytes(cp_win_sys::formats::CF_DIB).is_some(),
            "with a bitmap beside it"
        );
    }
}
