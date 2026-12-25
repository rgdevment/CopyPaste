use super::*;

fn png(width: u32, height: u32) -> Vec<u8> {
    let buffer = image::RgbaImage::from_fn(width, height, |x, y| {
        image::Rgba([(x % 256) as u8, (y % 256) as u8, 128, 255])
    });
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(buffer)
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("png");
    out.into_inner()
}

#[test]
fn the_size_is_read_without_decoding_the_whole_image() {
    let bytes = png(1920, 1080);
    assert_eq!(
        size_of(&bytes),
        Some(Size {
            width: 1920,
            height: 1080
        })
    );
}

#[test]
fn a_thumbnail_keeps_the_proportions() {
    let bytes = png(1600, 400);
    let thumb = of_image(&bytes, MAX_SIDE).expect("thumbnail");
    let size = size_of(&thumb).expect("size");
    assert_eq!(size.width, MAX_SIDE);
    assert_eq!(size.height, MAX_SIDE / 4, "4:1 is still 4:1");
}

#[test]
fn a_tall_image_is_bounded_by_its_height() {
    let bytes = png(300, 1200);
    let size = size_of(&of_image(&bytes, MAX_SIDE).expect("thumbnail")).expect("size");
    assert_eq!(size.height, MAX_SIDE);
    assert!(size.width < MAX_SIDE);
}

#[test]
fn an_image_that_already_fits_is_not_enlarged() {
    for (width, height) in [(1, 1), (64, 64), (MAX_SIDE, MAX_SIDE), (100, 250)] {
        let bytes = png(width, height);
        let size = size_of(&of_image(&bytes, MAX_SIDE).expect("thumbnail")).expect("size");
        assert_eq!(
            size,
            Size { width, height },
            "a thumbnail bigger than its original takes more space and looks worse"
        );
    }
}

#[test]
fn a_thumbnail_weighs_much_less_than_the_original() {
    let bytes = png(2000, 2000);
    let thumb = of_image(&bytes, MAX_SIDE).expect("thumbnail");
    assert!(
        thumb.len() * 10 < bytes.len(),
        "thumbnail of {} bytes for an original of {}",
        thumb.len(),
        bytes.len()
    );
}

fn red_then_blue(orientation: Option<u8>) -> Vec<u8> {
    let photo = image::RgbImage::from_fn(64, 32, |x, _| {
        image::Rgb(if x < 32 { [255, 0, 0] } else { [0, 0, 255] })
    });
    let mut out = std::io::Cursor::new(Vec::new());
    photo
        .write_to(&mut out, image::ImageFormat::Jpeg)
        .expect("jpeg");
    let mut bytes = out.into_inner();
    if let Some(orientation) = orientation {
        let mut exif = vec![0xFF, 0xE1, 0, 34];
        exif.extend_from_slice(b"Exif\0\0II*\0\x08\0\0\0\x01\0");
        exif.extend_from_slice(&[0x12, 0x01, 3, 0, 1, 0, 0, 0, orientation, 0, 0, 0]);
        exif.extend_from_slice(&[0; 4]);
        bytes.splice(2..2, exif);
    }
    bytes
}

fn ends_of(thumb: &Pixels) -> [bool; 2] {
    let red = |at: usize| thumb.rgba[at] > 200 && thumb.rgba[at + 2] < 60;
    [red(0), red(thumb.rgba.len() - 4)]
}

#[test]
fn a_photo_taken_with_the_phone_upright_is_drawn_upright() {
    let sideways = red_then_blue(Some(6));
    let tall = Some(Size {
        width: 32,
        height: 64,
    });
    assert_eq!(size_of(&sideways), tall);
    let thumb = of_image(&sideways, MAX_SIDE).expect("thumbnail");
    assert_eq!(size_of(&thumb), tall, "it is turned once and not twice");
    let drawn = pixels_of(&thumb, 0).expect("pixels");
    assert_eq!(ends_of(&drawn), [true, false], "red on top");
    let turned = red_then_blue(Some(8));
    let drawn = pixels_of(&turned, 0).expect("pixels");
    assert_eq!(ends_of(&drawn), [false, true], "red at the bottom");
}

#[test]
fn a_photo_that_says_nothing_or_nonsense_about_its_side_stays_as_it_is() {
    for orientation in [None, Some(1), Some(0), Some(9)] {
        let photo = red_then_blue(orientation);
        let wide = Size {
            width: 64,
            height: 32,
        };
        assert_eq!(size_of(&photo), Some(wide), "{orientation:?}");
        let drawn = pixels_of(&photo, 0).expect("pixels");
        assert_eq!((drawn.width, drawn.height), (64, 32), "{orientation:?}");
        assert_eq!(ends_of(&drawn), [true, false], "{orientation:?}");
    }
}

#[test]
fn something_that_is_not_an_image_is_refused_not_guessed() {
    assert!(size_of(b"this is not an image").is_none());
    assert!(of_image(b"this is not an image", MAX_SIDE).is_none());
    assert!(size_of(&[]).is_none());
}

#[test]
fn a_truncated_image_does_not_panic() {
    let bytes = png(500, 500);
    let half = &bytes[..bytes.len() / 2];
    assert!(of_image(half, MAX_SIDE).is_none());
}

#[test]
fn a_wide_image_that_exceeds_only_the_width_is_still_scaled_down() {
    let bytes = png(100, 10);
    let size = size_of(&of_image(&bytes, 50).expect("thumbnail")).expect("size");
    assert_eq!(
        size,
        Size {
            width: 50,
            height: 5
        }
    );
}

#[test]
fn a_tall_image_that_exceeds_only_the_height_is_still_scaled_down() {
    let bytes = png(10, 100);
    let size = size_of(&of_image(&bytes, 50).expect("thumbnail")).expect("size");
    assert_eq!(
        size,
        Size {
            width: 5,
            height: 50
        }
    );
}

#[test]
fn scaling_to_the_size_it_already_has_changes_nothing() {
    use image::{DynamicImage, RgbaImage};
    let mut img = RgbaImage::new(64, 40);
    for (x, y, p) in img.enumerate_pixels_mut() {
        *p = image::Rgba([(x * 3) as u8, (y * 7) as u8, 90, 255]);
    }
    let decoded = DynamicImage::ImageRgba8(img);
    let untouched = decoded.clone();
    let through_thumbnail = decoded.thumbnail(64, 64);
    assert_eq!(
        untouched.to_rgba8().into_raw(),
        through_thumbnail.to_rgba8().into_raw(),
        "with a side equal to the maximum, thumbnail does not alter a single pixel"
    );
}

#[test]
fn a_wave_is_drawn_as_a_png_of_the_size_it_was_asked_for() {
    let bars: Vec<u8> = (0..48).map(|at| (at * 2) as u8).collect();
    let png = of_wave(&bars, 100, 384, 64).expect("drawn");
    let size = size_of(&png).expect("read back");
    assert_eq!((size.width, size.height), (384, 64));
}

#[test]
fn a_wave_with_nothing_to_draw_draws_nothing() {
    assert!(of_wave(&[], 100, 384, 64).is_none());
    assert!(
        of_wave(&[50], 0, 384, 64).is_none(),
        "no tallest to scale by"
    );
    assert!(of_wave(&[50], 100, 0, 64).is_none());
    assert!(of_wave(&[50], 100, 384, 0).is_none());
}

#[test]
fn a_silent_wave_still_draws_a_line_so_the_row_is_not_empty() {
    let png = of_wave(&[0, 0, 0, 0], 100, 64, 16).expect("drawn");
    let decoded = image::load_from_memory(&png).expect("a png");
    let inked = decoded
        .to_rgba8()
        .pixels()
        .filter(|one| one.0[3] > 0)
        .count();
    assert!(inked > 0, "silence is a flat line, not an empty picture");
}

fn inked_rows(png: &[u8]) -> Vec<String> {
    let decoded = image::load_from_memory(png).expect("a png").to_rgba8();
    (0..decoded.height())
        .map(|y| {
            (0..decoded.width())
                .map(|x| {
                    if decoded.get_pixel(x, y).0[3] > 0 {
                        '#'
                    } else {
                        '.'
                    }
                })
                .collect()
        })
        .collect()
}

#[test]
fn each_bar_of_a_wave_is_as_tall_as_its_share_and_centred_in_its_own_column() {
    let png = of_wave(&[100, 50], 100, 10, 9).expect("drawn");
    assert_eq!(
        inked_rows(&png),
        [
            "####......",
            "####......",
            "####.####.",
            "####.####.",
            "####.####.",
            "####.####.",
            "####......",
            "####......",
            "..........",
        ],
        "two columns of five pixels, each bar one pixel narrower than its column"
    );
}

#[test]
fn pixels_of_a_small_image_keep_their_size() {
    let pixels = pixels_of(&png(40, 30), 2400).expect("pixels");
    assert_eq!((pixels.width, pixels.height), (40, 30));
    assert_eq!(pixels.rgba.len(), 40 * 30 * 4);
}

#[test]
fn pixels_of_a_large_image_are_scaled_to_the_largest_side() {
    let pixels = pixels_of(&png(400, 100), 100).expect("pixels");
    assert_eq!((pixels.width, pixels.height), (100, 25));
    assert_eq!(pixels.rgba.len(), 100 * 25 * 4);
}

#[test]
fn pixels_of_an_image_exactly_at_the_largest_side_keep_every_pixel() {
    let at_the_limit = pixels_of(&png(40, 30), 40).expect("pixels");
    let well_under = pixels_of(&png(40, 30), 2400).expect("pixels");
    assert_eq!(at_the_limit, well_under);
}

#[test]
fn pixels_of_with_no_largest_side_keep_the_whole_image() {
    let pixels = pixels_of(&png(40, 30), 0).expect("pixels");
    assert_eq!((pixels.width, pixels.height), (40, 30));
}

#[test]
fn pixels_of_garbage_are_nothing() {
    assert!(pixels_of(b"not an image at all", 2400).is_none());
    assert!(pixels_of(&[], 2400).is_none());
}
