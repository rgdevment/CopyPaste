use super::*;
use std::ffi::OsString;
use std::io::{Error, ErrorKind};

fn home() -> PathBuf {
    PathBuf::from("/Users/someone")
}

fn drawn(format: image::ImageFormat) -> Vec<u8> {
    let square = image::RgbaImage::from_pixel(8, 8, image::Rgba([12, 200, 140, 255]));
    let mut out = std::io::Cursor::new(Vec::new());
    let picture = match format {
        image::ImageFormat::Jpeg => {
            image::DynamicImage::ImageRgb8(image::DynamicImage::ImageRgba8(square).to_rgb8())
        }
        _ => image::DynamicImage::ImageRgba8(square),
    };
    picture.write_to(&mut out, format).expect("drawn");
    out.into_inner()
}

fn png_of(tint: u8) -> Vec<u8> {
    let square = image::RgbaImage::from_pixel(8, 8, image::Rgba([tint, 20, 140, 255]));
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(square)
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("drawn");
    out.into_inner()
}

fn since() -> std::time::SystemTime {
    std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(1_000)
}

fn seen(name: &str, size: u64) -> Seen {
    Seen {
        name: OsString::from(name),
        size,
        born: Some(since() + Duration::from_secs(1)),
    }
}

fn name(name: &str) -> OsString {
    OsString::from(name)
}

fn pasteboard_copy_of(bytes: Vec<u8>) -> Item {
    Item {
        kind: Some(Kind::Image),
        formats: vec![
            Format {
                id: "public.png".into(),
                payload: Payload::stored(bytes),
            },
            Format {
                id: "public.tiff".into(),
                payload: Payload::Announced { size: None },
            },
        ],
    }
}

#[test]
fn no_location_means_the_desktop() {
    assert_eq!(folder_from(None, &home(), |_| true), home().join("Desktop"));
}

#[test]
fn a_blank_location_means_the_desktop() {
    assert_eq!(
        folder_from(Some("   "), &home(), |_| true),
        home().join("Desktop")
    );
    assert_eq!(
        folder_from(Some(""), &home(), |_| true),
        home().join("Desktop")
    );
}

#[test]
fn a_lone_tilde_is_the_home_folder() {
    assert_eq!(folder_from(Some("~"), &home(), |_| true), home());
}

#[test]
fn a_tilde_path_is_read_from_home_when_it_is_a_folder() {
    assert_eq!(
        folder_from(Some("~/Pictures/Shots"), &home(), |_| true),
        home().join("Pictures/Shots")
    );
}

#[test]
fn a_tilde_path_that_is_not_a_folder_falls_back_to_the_desktop() {
    assert_eq!(
        folder_from(Some("~/Gone"), &home(), |_| false),
        home().join("Desktop")
    );
}

#[test]
fn an_absolute_location_is_used_when_it_is_a_folder() {
    assert_eq!(
        folder_from(Some("/Volumes/Disk/Shots"), &home(), |path| path
            == Path::new("/Volumes/Disk/Shots")),
        PathBuf::from("/Volumes/Disk/Shots")
    );
}

#[test]
fn an_absolute_location_that_is_not_a_folder_falls_back_to_the_desktop() {
    assert_eq!(
        folder_from(Some("/Volumes/Gone"), &home(), |_| false),
        home().join("Desktop")
    );
}

#[test]
fn a_relative_location_falls_back_to_the_desktop() {
    assert_eq!(
        folder_from(Some("Shots/Here"), &home(), |_| true),
        home().join("Desktop")
    );
}

#[test]
fn names_starting_with_a_dot_are_never_screenshots() {
    assert_eq!(shape_of(".Screenshot.png"), None);
    assert_eq!(shape_of(".Screenshot 2024.png.sb-1234"), None);
}

#[test]
fn png_and_tiff_are_kept_as_they_are_whatever_the_case() {
    assert_eq!(shape_of("a.png"), Some(Shape::AsIs("public.png")));
    assert_eq!(shape_of("a.PNG"), Some(Shape::AsIs("public.png")));
    assert_eq!(shape_of("a.tif"), Some(Shape::AsIs("public.tiff")));
    assert_eq!(shape_of("a.TIFF"), Some(Shape::AsIs("public.tiff")));
}

#[test]
fn jpeg_gif_and_bmp_are_turned_into_png() {
    for one in ["a.jpg", "a.JPEG", "a.gif", "a.bmp"] {
        assert_eq!(shape_of(one), Some(Shape::ToPng), "{one}");
    }
}

#[test]
fn heic_pdf_video_and_extensionless_names_are_left_out() {
    for one in ["a.heic", "a.pdf", "a.mov", "Screenshot"] {
        assert_eq!(shape_of(one), None, "{one}");
    }
}

#[test]
fn an_empty_mark_is_not_a_capture() {
    assert!(!marked_as_capture(&[]));
}

#[test]
fn a_binary_plist_true_is_a_capture() {
    let mut value = b"bplist00".to_vec();
    value.push(0x09);
    assert!(marked_as_capture(&value));
}

#[test]
fn a_binary_plist_false_is_not_a_capture() {
    let mut value = b"bplist00".to_vec();
    value.push(0x08);
    assert!(!marked_as_capture(&value));
}

#[test]
fn a_binary_plist_integer_decides_by_its_value() {
    let mut zero = b"bplist00".to_vec();
    zero.extend_from_slice(&[0x10, 0x00]);
    assert!(!marked_as_capture(&zero));
    let mut one = b"bplist00".to_vec();
    one.extend_from_slice(&[0x10, 0x01]);
    assert!(marked_as_capture(&one));
}

#[test]
fn any_other_mark_counts_as_a_capture() {
    assert!(marked_as_capture(b"1"));
    assert!(marked_as_capture(b"<true/>"));
}

#[test]
fn nothing_is_taken_from_empty_bytes() {
    assert!(item_of("a.png", Vec::new()).is_none());
}

#[test]
fn a_png_is_kept_byte_for_byte_as_an_image() {
    let bytes = png_of(10);
    let item = item_of("Screenshot.png", bytes.clone()).expect("an item");
    assert_eq!(item.kind, Some(Kind::Image));
    assert_eq!(item.formats.len(), 1);
    assert_eq!(item.formats[0].id, "public.png");
    assert_eq!(item.formats[0].payload, Payload::Inline(bytes));
}

#[test]
fn a_tiff_is_kept_as_it_is_under_its_own_id() {
    let bytes = vec![b'I', b'I', 42, 0, 1, 2, 3];
    let item = item_of("a.tiff", bytes.clone()).expect("an item");
    assert_eq!(item.formats[0].id, "public.tiff");
    assert_eq!(item.formats[0].payload, Payload::Inline(bytes));
}

#[test]
fn a_jpeg_becomes_a_png_that_decodes() {
    let jpeg = drawn(image::ImageFormat::Jpeg);
    let item = item_of("a.jpg", jpeg).expect("an item");
    assert_eq!(item.kind, Some(Kind::Image));
    assert_eq!(item.formats[0].id, "public.png");
    let Payload::Inline(bytes) = &item.formats[0].payload else {
        panic!("not inline");
    };
    assert_eq!(
        image::guess_format(bytes).expect("a format"),
        image::ImageFormat::Png
    );
    let decoded = image::load_from_memory(bytes).expect("decodes");
    assert_eq!((decoded.width(), decoded.height()), (8, 8));
}

#[test]
fn a_gif_and_a_bmp_become_a_png_too() {
    for (one, format) in [
        ("a.gif", image::ImageFormat::Gif),
        ("a.bmp", image::ImageFormat::Bmp),
    ] {
        let item = item_of(one, drawn(format)).expect(one);
        assert_eq!(item.formats[0].id, "public.png", "{one}");
    }
}

#[test]
fn garbage_named_like_a_jpeg_is_left_out() {
    assert!(item_of("a.jpg", b"not an image at all".to_vec()).is_none());
}

#[test]
fn a_heic_is_left_out() {
    assert!(item_of("a.heic", vec![1, 2, 3, 4]).is_none());
}

#[test]
fn a_screenshot_file_has_the_fingerprint_of_the_same_image_copied_in_macos() {
    let bytes = png_of(33);
    let file = item_of("Screenshot.png", bytes.clone()).expect("an item");
    assert_eq!(file.fingerprint(), pasteboard_copy_of(bytes).fingerprint());
}

#[test]
fn a_different_image_has_a_different_fingerprint() {
    let one = item_of("a.png", png_of(1)).expect("an item");
    let other = item_of("a.png", png_of(200)).expect("an item");
    assert_ne!(one.fingerprint(), other.fingerprint());
}

#[test]
fn access_follows_the_kind_of_error_listing_gave() {
    assert_eq!(Access::of(&Ok(())), Access::Granted);
    assert_eq!(
        Access::of::<()>(&Err(Error::from(ErrorKind::PermissionDenied))),
        Access::Denied
    );
    assert_eq!(
        Access::of::<()>(&Err(Error::from(ErrorKind::NotFound))),
        Access::Missing
    );
    assert_eq!(
        Access::of::<()>(&Err(Error::from(ErrorKind::Other))),
        Access::Unreadable
    );
}

#[test]
fn access_says_its_name() {
    assert_eq!(Access::Granted.said(), "granted");
    assert_eq!(Access::Denied.said(), "denied");
    assert_eq!(Access::Missing.said(), "missing");
    assert_eq!(Access::Unreadable.said(), "unreadable");
}

#[test]
fn listing_gives_files_with_their_sizes_and_skips_folders() {
    let dir = tempfile::tempdir().expect("a folder");
    std::fs::write(dir.path().join("a.png"), [1, 2, 3]).expect("written");
    std::fs::write(dir.path().join("b.txt"), []).expect("written");
    std::fs::create_dir(dir.path().join("sub")).expect("made");
    let mut found = listed(dir.path()).expect("listed");
    found.sort_by(|one, other| one.name.cmp(&other.name));
    let shapes: Vec<(OsString, u64)> = found.into_iter().map(|one| (one.name, one.size)).collect();
    assert_eq!(
        shapes,
        vec![(OsString::from("a.png"), 3), (OsString::from("b.txt"), 0)]
    );
}

#[test]
fn listing_a_missing_folder_is_not_found() {
    let dir = tempfile::tempdir().expect("a folder");
    let why = listed(&dir.path().join("gone")).expect_err("missing");
    assert_eq!(why.kind(), ErrorKind::NotFound);
}

fn watching(already: &[Seen]) -> Arrivals {
    let mut arrivals = Arrivals::new();
    arrivals.begin(PathBuf::from("/shots"), already, since());
    arrivals
}

#[test]
fn a_new_arrivals_watches_nothing() {
    assert_eq!(Arrivals::new().watching(), None);
}

#[test]
fn what_was_there_at_the_start_never_comes_out() {
    let there = [seen("old.png", 5)];
    let mut arrivals = watching(&there);
    assert_eq!(arrivals.watching(), Some(Path::new("/shots")));
    assert!(arrivals.pass(&there).is_empty());
    assert!(arrivals.pass(&there).is_empty());
    assert!(arrivals.pass(&there).is_empty());
}

#[test]
fn a_new_png_is_ready_on_the_second_pass_with_the_same_size() {
    let mut arrivals = watching(&[]);
    let now = [seen("new.png", 9)];
    assert!(arrivals.pass(&now).is_empty());
    assert_eq!(arrivals.pass(&now), vec![name("new.png")]);
}

#[test]
fn a_growing_file_waits_until_its_size_holds() {
    let mut arrivals = watching(&[]);
    assert!(arrivals.pass(&[seen("new.png", 4)]).is_empty());
    assert!(arrivals.pass(&[seen("new.png", 8)]).is_empty());
    assert!(arrivals.pass(&[seen("new.png", 12)]).is_empty());
    assert_eq!(arrivals.pass(&[seen("new.png", 12)]), vec![name("new.png")]);
}

#[test]
fn an_empty_file_is_never_ready() {
    let mut arrivals = watching(&[]);
    let now = [seen("new.png", 0)];
    for _ in 0..4 {
        assert!(arrivals.pass(&now).is_empty());
    }
}

#[test]
fn files_that_are_not_images_or_start_with_a_dot_are_never_ready() {
    let mut arrivals = watching(&[]);
    let now = [
        seen("notes.txt", 5),
        seen(".hidden.png", 5),
        seen("a.heic", 5),
    ];
    for _ in 0..4 {
        assert!(arrivals.pass(&now).is_empty());
    }
}

#[test]
fn a_settled_file_does_not_come_again() {
    let mut arrivals = watching(&[]);
    let now = [seen("new.png", 9)];
    arrivals.pass(&now);
    let ready = arrivals.pass(&now);
    arrivals.settled(&ready[0]);
    assert!(arrivals.pass(&now).is_empty());
    assert!(arrivals.pass(&now).is_empty());
}

#[test]
fn without_settling_a_ready_file_comes_again() {
    let mut arrivals = watching(&[]);
    let now = [seen("new.png", 9)];
    arrivals.pass(&now);
    assert_eq!(arrivals.pass(&now).len(), 1);
    assert_eq!(arrivals.pass(&now).len(), 1);
}

#[test]
fn an_unmarked_file_is_not_given_up_until_the_patience_runs_out() {
    let mut arrivals = watching(&[]);
    let now = [seen("new.png", 9)];
    arrivals.pass(&now);
    let one = name("new.png");
    for _ in 1..UNMARKED_PATIENCE {
        assert_eq!(arrivals.pass(&now), vec![one.clone()]);
        assert!(!arrivals.not_yet(&one));
    }
    assert!(arrivals.not_yet(&one));
    assert!(arrivals.pass(&now).is_empty());
}

#[test]
fn not_yet_on_a_file_nobody_waits_for_says_it_is_over() {
    let mut arrivals = watching(&[]);
    assert!(arrivals.not_yet(&name("stranger.png")));
}

#[test]
fn a_file_without_a_birth_time_never_comes_out() {
    let unborn = Seen {
        born: None,
        ..seen("old.png", 5)
    };
    let mut arrivals = watching(&[]);
    for _ in 0..4 {
        assert!(arrivals.pass(std::slice::from_ref(&unborn)).is_empty());
    }
}

#[test]
fn a_file_there_at_the_start_that_goes_away_and_comes_back_stays_out() {
    let old = [born("old.png", 5, since() - Duration::from_secs(60))];
    let mut arrivals = watching(&old);
    assert!(arrivals.pass(&[]).is_empty());
    assert!(arrivals.pass(&old).is_empty());
    assert!(arrivals.pass(&old).is_empty());
}

#[test]
fn a_taken_screenshot_that_goes_away_and_comes_back_is_offered_again() {
    let mut arrivals = watching(&[]);
    let now = [seen("new.png", 9)];
    arrivals.pass(&now);
    let ready = arrivals.pass(&now);
    arrivals.settled(&ready[0]);
    assert!(arrivals.pass(&[]).is_empty());
    arrivals.pass(&now);
    assert_eq!(arrivals.pass(&now), vec![name("new.png")]);
}

#[test]
fn nothing_is_remembered_about_files_that_are_not_new_screenshots() {
    let mut arrivals = watching(&[seen("old.txt", 5), seen("there.png", 5)]);
    let now = [
        seen("notes.txt", 5),
        seen(".hidden.png", 5),
        seen("~$draft.docx", 5),
        born("download.png", 5, since() - Duration::from_secs(600)),
        seen("there.png", 5),
    ];
    arrivals.pass(&now);
    assert_eq!(arrivals.passed, HashSet::from([name("there.png")]));
    assert!(arrivals.waiting.is_empty());
}

#[test]
fn what_is_remembered_goes_once_its_file_has_left_the_folder() {
    let mut arrivals = watching(&[seen("there.png", 5)]);
    let now = [seen("there.png", 5), seen("a.png", 3), seen("b.png", 4)];
    arrivals.pass(&now);
    let ready = arrivals.pass(&now);
    arrivals.settled(&ready[0]);
    assert!(!arrivals.passed.is_empty());
    assert!(!arrivals.waiting.is_empty());
    arrivals.pass(&[]);
    assert!(arrivals.passed.is_empty());
    assert!(arrivals.waiting.is_empty());
}

#[test]
fn what_is_ready_comes_out_in_order() {
    let mut arrivals = watching(&[]);
    let now = [seen("b.png", 2), seen("a.png", 2)];
    arrivals.pass(&now);
    assert_eq!(arrivals.pass(&now), vec![name("a.png"), name("b.png")]);
}

#[test]
fn forgetting_stops_watching_and_drops_what_was_known() {
    let mut arrivals = watching(&[seen("old.png", 5)]);
    arrivals.forget();
    assert_eq!(arrivals.watching(), None);
    arrivals.begin(PathBuf::from("/shots"), &[], since());
    let now = [seen("old.png", 5)];
    arrivals.pass(&now);
    assert_eq!(arrivals.pass(&now), vec![name("old.png")]);
}

#[test]
fn beginning_in_another_folder_starts_over() {
    let mut arrivals = watching(&[seen("old.png", 5)]);
    arrivals.pass(&[seen("old.png", 5), seen("new.png", 7)]);
    arrivals.begin(PathBuf::from("/other"), &[seen("new.png", 7)], since());
    assert_eq!(arrivals.watching(), Some(Path::new("/other")));
    let now = [seen("new.png", 7)];
    assert!(arrivals.pass(&now).is_empty());
    assert!(arrivals.pass(&now).is_empty());
}

fn born(name: &str, size: u64, at: std::time::SystemTime) -> Seen {
    Seen {
        born: Some(at),
        ..seen(name, size)
    }
}

#[test]
fn a_file_born_just_before_watching_began_never_comes_out_even_if_it_lands_later() {
    let mut arrivals = watching(&[]);
    let old = [born("old.png", 5, since() - Duration::from_millis(1))];
    for _ in 0..4 {
        assert!(arrivals.pass(&old).is_empty());
    }
}

#[test]
fn a_file_born_the_moment_watching_began_counts_as_new() {
    let mut arrivals = watching(&[]);
    let edge = [born("edge.png", 5, since())];
    assert!(arrivals.pass(&edge).is_empty());
    assert_eq!(arrivals.pass(&edge), vec![name("edge.png")]);
}

#[test]
fn a_file_there_at_the_start_never_comes_out_however_recent_its_birth() {
    let there = [born("there.png", 5, since())];
    let mut arrivals = watching(&there);
    for _ in 0..4 {
        assert!(arrivals.pass(&there).is_empty());
    }
}

#[test]
fn a_file_born_after_watching_began_comes_out_once_steady() {
    let mut arrivals = watching(&[]);
    let new = [born("new.png", 5, since() + Duration::from_secs(1))];
    assert!(arrivals.pass(&new).is_empty());
    assert_eq!(arrivals.pass(&new), vec![name("new.png")]);
}

#[test]
fn listing_tells_when_each_file_was_born() {
    let dir = tempfile::tempdir().expect("a folder");
    std::fs::write(dir.path().join("a.png"), b"x").expect("written");
    let found = listed(dir.path()).expect("listed");
    assert_eq!(found.len(), 1);
    assert!(found[0].born.is_some());
}

#[test]
fn a_png_cut_short_is_not_taken_yet() {
    let mut bytes = png_of(10);
    bytes.truncate(bytes.len() - 4);
    assert!(item_of("Screenshot.png", bytes).is_none());
}

#[test]
fn a_png_that_ends_where_a_png_ends_is_taken() {
    assert!(item_of("Screenshot.png", png_of(10)).is_some());
}

#[test]
fn a_png_with_bytes_after_its_end_is_taken_byte_for_byte() {
    let mut bytes = png_of(10);
    bytes.extend_from_slice(b"trailing bytes");
    let item = item_of("Screenshot.png", bytes.clone()).expect("an item");
    assert_eq!(item.formats[0].payload, Payload::Inline(bytes));
}

#[test]
fn a_file_named_png_that_is_not_a_png_is_left_out() {
    assert!(item_of("Screenshot.png", drawn(image::ImageFormat::Jpeg)).is_none());
}

#[test]
fn a_png_cut_inside_a_chunk_is_not_whole() {
    let whole = png_of(10);
    for cut in [0, 7, 8, 12, 20, 33, whole.len() - 12, whole.len() - 1] {
        assert!(!png_is_whole(&whole[..cut]), "cut at {cut}");
    }
    assert!(png_is_whole(&whole));
}

#[test]
fn a_png_whose_chunk_claims_more_than_the_file_holds_is_not_whole() {
    let mut bytes = PNG_SIGNATURE.to_vec();
    bytes.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]);
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&[0; 16]);
    assert!(!png_is_whole(&bytes));
}
