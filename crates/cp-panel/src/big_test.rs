use super::*;

#[test]
fn a_text_shows_whole() {
    let said = "one\ntwo\nthree";
    let shown = shown_of(Some(Kind::Text), Some(said), &[], None);
    assert_eq!(shown.text, said);
    assert!(!shown.mono);
    assert!(shown.pixels.is_none());
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let buffer = image::RgbaImage::from_fn(width, height, |x, y| {
        image::Rgba([(x % 256) as u8, (y % 256) as u8, 7, 255])
    });
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(buffer)
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("png");
    out.into_inner()
}

#[test]
fn a_huge_text_is_never_cut() {
    let said = "abc é\n".repeat(40_000);
    assert!(said.chars().count() >= 200_000);
    let shown = shown_of(Some(Kind::Text), Some(&said), &[], None);
    assert_eq!(shown.text, said);
}

#[test]
fn code_json_and_tokens_are_mono_and_the_rest_are_not() {
    for kind in [Kind::Code, Kind::Json, Kind::Token] {
        assert!(shown_of(Some(kind), Some("x"), &[], None).mono, "{kind:?}");
    }
    for kind in [Some(Kind::Text), Some(Kind::Link), Some(Kind::File), None] {
        assert!(!shown_of(kind, Some("x"), &[], None).mono, "{kind:?}");
    }
}

#[test]
fn a_link_shows_its_domain_and_nothing_else_does() {
    let link = shown_of(
        Some(Kind::Link),
        Some("https://www.Example.com/a?b=1"),
        &[],
        None,
    );
    assert_eq!(link.domain, "example.com");
    assert_eq!(link.text, "https://www.Example.com/a?b=1");
    let text = shown_of(Some(Kind::Text), Some("https://example.com"), &[], None);
    assert_eq!(text.domain, "");
}

#[test]
fn files_show_their_paths_one_per_line() {
    let paths = vec!["C:/a/one.txt".to_owned(), "C:/a/two.txt".to_owned()];
    let shown = shown_of(Some(Kind::File), None, &paths, None);
    assert_eq!(shown.text, "C:/a/one.txt\nC:/a/two.txt");
    let blank = shown_of(Some(Kind::File), Some("  \n"), &paths, None);
    assert_eq!(blank.text, "C:/a/one.txt\nC:/a/two.txt");
}

#[test]
fn an_image_gives_pixels_and_its_measures() {
    let shown = shown_of(Some(Kind::Image), None, &[], Some(&png(40, 30)));
    let pixels = shown.pixels.expect("pixels");
    assert_eq!((pixels.width, pixels.height), (40, 30));
    assert_eq!(shown.measures, "40×30");
    assert!(shown.text.is_empty());
}

#[test]
fn a_large_image_is_scaled_but_measures_its_real_size() {
    let wide = LARGEST_SIDE + 600;
    let shown = shown_of(Some(Kind::Image), None, &[], Some(&png(wide, 100)));
    let pixels = shown.pixels.expect("pixels");
    assert!(pixels.width.max(pixels.height) <= LARGEST_SIDE);
    assert_eq!(pixels.width, LARGEST_SIDE);
    assert_eq!(shown.measures, format!("{wide}×100"));
}

#[test]
fn bytes_that_are_no_image_fall_back_to_the_text() {
    let shown = shown_of(Some(Kind::Image), Some("hello"), &[], Some(b"junk"));
    assert!(shown.pixels.is_none());
    assert_eq!(shown.text, "hello");
}

#[test]
fn the_place_in_the_list_uses_the_larger_of_total_and_loaded() {
    let en = crate::tongues::en();
    assert_eq!(at_said(en, 0, 10, 4), "1 of 10");
    assert_eq!(at_said(en, 2, 3, 40), "3 of 40");
    assert_eq!(at_said(en, 5, -1, 0), "6 of 6");
    assert_eq!(at_said(en, 7, 5, 6), "8 of 8");
}

#[test]
fn pixels_become_an_image_of_the_same_size() {
    let pixels = Pixels {
        width: 3,
        height: 2,
        rgba: vec![200; 3 * 2 * 4],
    };
    let image = image_of(&pixels);
    assert_eq!((image.size().width, image.size().height), (3, 2));
}
