use super::*;
use cp_core::item::{Format, Payload, SYNTHETIC_IMAGE};
use cp_win_sys::clipboard::Clipboard;
use cp_win_sys::formats::{CF_DIB, id_of};
use cp_win_sys::writing::Written;
use image::{DynamicImage, GenericImageView, Rgba, RgbaImage};

fn keep(
    store: &Store,
    item: &Item,
    at: i64,
    from: Option<&str>,
    private: Option<(Option<&str>, cp_config::PrivateFor)>,
) -> Option<i64> {
    super::keep(store, item, at, from, private).map(|kept| kept.id)
}

static ON_THE_CLIPBOARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

const RED: [u8; 3] = [220, 40, 40];
const GREEN: [u8; 3] = [40, 180, 60];
const BLUE: [u8; 3] = [40, 70, 220];
const YELLOW: [u8; 3] = [240, 200, 40];
const GREY: [u8; 3] = [128, 128, 128];
const SHARP: u8 = 8;

struct Chain {
    captured: Item,
    stored: Item,
    thumb: Option<DynamicImage>,
    pasted: Pasted,
}

impl Chain {
    fn thumb(&self) -> &DynamicImage {
        self.thumb.as_ref().expect("the picture got a thumbnail")
    }
}

struct Pasted {
    png: Option<Vec<u8>>,
    jfif: Option<Vec<u8>>,
    dib: Option<Vec<u8>>,
}

fn quadrants(wide: u32, high: u32) -> RgbaImage {
    RgbaImage::from_fn(wide, high, |x, y| {
        let [r, g, b] = match (x < wide / 2, y < high / 2) {
            (true, true) => RED,
            (false, true) => GREEN,
            (true, false) => BLUE,
            (false, false) => YELLOW,
        };
        Rgba([r, g, b, 255])
    })
}

fn solid(wide: u32, high: u32, [r, g, b]: [u8; 3]) -> RgbaImage {
    RgbaImage::from_pixel(wide, high, Rgba([r, g, b, 255]))
}

fn a_red_card_on_nothing(wide: u32, high: u32) -> RgbaImage {
    RgbaImage::from_fn(wide, high, |x, y| {
        let inside = (wide / 4..wide * 3 / 4).contains(&x) && (high / 4..high * 3 / 4).contains(&y);
        if inside {
            Rgba([RED[0], RED[1], RED[2], 255])
        } else {
            Rgba([0, 0, 0, 0])
        }
    })
}

fn bottom_up_bgra(picture: &RgbaImage, alpha: Option<u8>) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(picture.as_raw().len());
    for y in (0..picture.height()).rev() {
        for x in 0..picture.width() {
            let [r, g, b, a] = picture.get_pixel(x, y).0;
            pixels.extend_from_slice(&[b, g, r, alpha.unwrap_or(a)]);
        }
    }
    pixels
}

fn dimensions(picture: &RgbaImage) -> (i32, i32, u32) {
    let wide = i32::try_from(picture.width()).expect("fits");
    let high = i32::try_from(picture.height()).expect("fits");
    (wide, high, picture.width() * picture.height() * 4)
}

fn info_dib(picture: &RgbaImage, alpha: u8) -> Vec<u8> {
    let (wide, high, size) = dimensions(picture);
    let mut out = Vec::new();
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&wide.to_le_bytes());
    out.extend_from_slice(&high.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);
    out.extend_from_slice(&bottom_up_bgra(picture, Some(alpha)));
    out
}

fn v5_dib(picture: &RgbaImage) -> Vec<u8> {
    let (wide, high, size) = dimensions(picture);
    let mut out = Vec::new();
    out.extend_from_slice(&124u32.to_le_bytes());
    out.extend_from_slice(&wide.to_le_bytes());
    out.extend_from_slice(&high.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&3u32.to_le_bytes());
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);
    for mask in [0x00FF_0000u32, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000] {
        out.extend_from_slice(&mask.to_le_bytes());
    }
    out.extend_from_slice(&0x7352_4742u32.to_le_bytes());
    out.extend_from_slice(&[0u8; 36 + 12]);
    out.extend_from_slice(&4u32.to_le_bytes());
    out.extend_from_slice(&[0u8; 12]);
    assert_eq!(out.len(), 124, "a BITMAPV5HEADER is 124 bytes");
    out.extend_from_slice(&bottom_up_bgra(picture, None));
    out
}

fn encoded(picture: &RgbaImage, format: image::ImageFormat) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    let picture = DynamicImage::ImageRgba8(picture.clone());
    let picture = if format == image::ImageFormat::Jpeg {
        DynamicImage::ImageRgb8(picture.to_rgb8())
    } else {
        picture
    };
    picture
        .write_to(&mut out, format)
        .expect("the fixture encodes");
    out.into_inner()
}

fn named(name: &str) -> u32 {
    id_of(name).unwrap_or_else(|| panic!("{name} is a clipboard format"))
}

fn bytes_of<'a>(item: &'a Item, id: &str) -> Option<&'a [u8]> {
    item.formats
        .iter()
        .find(|one| one.id == id)
        .and_then(|one| match &one.payload {
            Payload::Inline(bytes) | Payload::Blob(bytes) => Some(bytes.as_slice()),
            _ => None,
        })
}

fn held(item: &Item) -> Vec<(String, Option<(usize, u64)>)> {
    use std::hash::{Hash, Hasher};
    item.formats
        .iter()
        .map(|Format { id, payload }| {
            let bytes = match payload {
                Payload::Inline(bytes) | Payload::Blob(bytes) => {
                    let mut digest = std::collections::hash_map::DefaultHasher::new();
                    bytes.hash(&mut digest);
                    Some((bytes.len(), digest.finish()))
                }
                _ => None,
            };
            (id.clone(), bytes)
        })
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn through_the_chain(offered: &[(u32, &[u8])]) -> Chain {
    let _turn = ON_THE_CLIPBOARD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    {
        let clipboard = Clipboard::to_write().expect("the clipboard opens to write");
        assert_eq!(
            clipboard.replace(offered),
            Written::Placed {
                formats: offered.len()
            },
            "the copy never reached the clipboard, so what follows would test nothing"
        );
    }
    let captured = {
        let clipboard = Clipboard::open().expect("the clipboard opens");
        cp_win::capture::capture(&clipboard)
            .kept()
            .expect("the copy was captured")
    };
    assert_eq!(captured.kind, Some(Kind::Image));

    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::open(&dir.path().join("history.db")).expect("opened");
    let thumbs = dir.path().join("thumbs");
    let id = keep(&store, &captured, 1_000, None, None).expect("stored");
    let mut made = None;
    for _ in 0..8 {
        made = store.thumb_path(id).expect("the thumbnail is looked up");
        if made.is_some() || !errand(&store, &thumbs, &|_| {}) {
            break;
        }
    }
    let thumb = made
        .or_else(|| store.thumb_path(id).expect("looked up"))
        .map(|made| image::open(&made).expect("the thumbnail is a picture"));
    let stored = store.item(id).expect("read").expect("still kept");

    {
        let clipboard = Clipboard::to_write().expect("the clipboard opens to write");
        assert!(
            matches!(
                cp_win::restore::to_clipboard(&clipboard, &stored),
                cp_win::restore::Restored::Written { .. }
            ),
            "the kept picture went back to the clipboard"
        );
    }
    let pasted = {
        let clipboard = Clipboard::open().expect("the clipboard opens");
        Pasted {
            png: clipboard.bytes(named("PNG")),
            jfif: clipboard.bytes(named("JFIF")),
            dib: clipboard.bytes(CF_DIB),
        }
    };
    Chain {
        captured,
        stored,
        thumb,
        pasted,
    }
}

fn close(seen: [u8; 4], wanted: [u8; 3], slack: u8) -> bool {
    seen[..3]
        .iter()
        .zip(wanted)
        .all(|(one, other)| one.abs_diff(other) <= slack)
}

fn at(picture: &DynamicImage, x: f64, y: f64) -> [u8; 4] {
    let (wide, high) = picture.dimensions();
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    let (x, y) = (
        ((f64::from(wide) * x) as u32).min(wide - 1),
        ((f64::from(high) * y) as u32).min(high - 1),
    );
    picture.get_pixel(x, y).0
}

fn shows_the_quadrants(picture: &DynamicImage, slack: u8, said: &str) {
    for (x, y, wanted, name) in [
        (0.25, 0.25, RED, "red top left"),
        (0.75, 0.25, GREEN, "green top right"),
        (0.25, 0.75, BLUE, "blue bottom left"),
        (0.75, 0.75, YELLOW, "yellow bottom right"),
    ] {
        let seen = at(picture, x, y);
        assert!(
            close(seen, wanted, slack),
            "{said}: the {name} came out as {seen:?}"
        );
        assert_eq!(seen[3], 255, "{said}: the {name} is opaque");
    }
}

fn keeps_its_shape(thumb: &DynamicImage, wide: u32, high: u32) {
    let (thumb_wide, thumb_high) = thumb.dimensions();
    assert!(
        thumb_wide <= wide && thumb_high <= high,
        "a {wide}×{high} picture was never blown up, yet its thumbnail is {thumb_wide}×{thumb_high}"
    );
    let skew =
        (u64::from(thumb_wide) * u64::from(high)).abs_diff(u64::from(thumb_high) * u64::from(wide));
    assert!(
        skew <= u64::from(wide.max(high)),
        "a {wide}×{high} picture kept its shape, yet its thumbnail is {thumb_wide}×{thumb_high}"
    );
}

fn kept_untouched(chain: &Chain) {
    assert_eq!(
        held(&chain.stored),
        held(&chain.captured),
        "drawing the thumbnail never changes what was captured"
    );
}

fn decoded(bytes: &[u8]) -> DynamicImage {
    image::load_from_memory(bytes).expect("a picture")
}

#[test]
fn a_print_screen_bitmap_with_an_empty_alpha_stays_opaque_and_upright_to_the_paste() {
    let picture = quadrants(1280, 720);
    let chain = through_the_chain(&[(CF_DIB, &info_dib(&picture, 0))]);
    let png = bytes_of(&chain.captured, SYNTHETIC_IMAGE).expect("the bitmap became a PNG");
    shows_the_quadrants(&decoded(png), SHARP, "the captured picture");
    shows_the_quadrants(chain.thumb(), SHARP, "the thumbnail");
    keeps_its_shape(chain.thumb(), 1280, 720);
    kept_untouched(&chain);
    assert_eq!(
        chain.pasted.png.as_deref(),
        Some(png),
        "the same PNG goes back"
    );
    let dib = chain.pasted.dib.expect("a bitmap goes back beside it");
    shows_the_quadrants(
        &decoded(&cp_core::dib::as_bmp(&dib).expect("a bitmap file")),
        SHARP,
        "the pasted bitmap",
    );
}

#[test]
fn a_drawing_with_real_transparency_keeps_it_in_its_thumbnail_and_its_paste() {
    let picture = a_red_card_on_nothing(800, 600);
    let chain = through_the_chain(&[(named("CF_DIBV5"), &v5_dib(&picture))]);
    let png = bytes_of(&chain.captured, SYNTHETIC_IMAGE).expect("the bitmap became a PNG");
    for (said, shown) in [
        ("captured", decoded(png)),
        ("thumbnail", chain.thumb().clone()),
    ] {
        assert_eq!(
            at(&shown, 0.02, 0.02)[3],
            0,
            "the {said} corner stays see-through"
        );
        let middle = at(&shown, 0.5, 0.5);
        assert!(close(middle, RED, SHARP), "the {said} middle is {middle:?}");
        assert_eq!(middle[3], 255, "the {said} middle stays opaque");
    }
    keeps_its_shape(chain.thumb(), 800, 600);
    kept_untouched(&chain);
    assert_eq!(
        chain.pasted.png.as_deref(),
        Some(png),
        "the same PNG goes back"
    );
}

#[test]
fn a_screenshot_offered_as_image_png_feeds_the_thumbnail_from_its_own_png() {
    let picture = quadrants(1600, 900);
    let native = encoded(&picture, image::ImageFormat::Png);
    let other = info_dib(&solid(1600, 900, GREY), 255);
    let chain = through_the_chain(&[(CF_DIB, &other), (named(SYNTHETIC_IMAGE), &native)]);
    assert_eq!(
        bytes_of(&chain.captured, SYNTHETIC_IMAGE),
        Some(native.as_slice()),
        "the native PNG is kept byte for byte"
    );
    shows_the_quadrants(
        chain.thumb(),
        SHARP,
        "the thumbnail drawn from the native PNG",
    );
    keeps_its_shape(chain.thumb(), 1600, 900);
    kept_untouched(&chain);
    assert_eq!(chain.pasted.png, Some(native), "the native PNG goes back");
}

#[test]
fn a_snipping_tool_png_beside_its_bitmap_feeds_the_thumbnail_and_goes_back_whole() {
    let picture = quadrants(1366, 768);
    let png = encoded(&picture, image::ImageFormat::Png);
    let other = info_dib(&solid(1366, 768, GREY), 255);
    let chain = through_the_chain(&[(named("PNG"), &png), (CF_DIB, &other)]);
    assert_eq!(
        bytes_of(&chain.captured, "PNG"),
        Some(png.as_slice()),
        "the snip's PNG is kept byte for byte"
    );
    shows_the_quadrants(chain.thumb(), SHARP, "the thumbnail drawn from the PNG");
    keeps_its_shape(chain.thumb(), 1366, 768);
    kept_untouched(&chain);
    assert_eq!(chain.pasted.png, Some(png), "the snip's PNG goes back");
}

#[test]
fn a_jpeg_from_a_browser_is_kept_and_goes_back_as_the_same_jpeg() {
    let picture = quadrants(1200, 800);
    let jpeg = encoded(&picture, image::ImageFormat::Jpeg);
    let chain = through_the_chain(&[(named("JFIF"), &jpeg)]);
    assert_eq!(bytes_of(&chain.captured, "JFIF"), Some(jpeg.as_slice()));
    kept_untouched(&chain);
    assert_eq!(chain.pasted.jfif, Some(jpeg), "the same JPEG goes back");
    assert!(chain.pasted.dib.is_some(), "with a bitmap beside it");
}

#[test]
fn a_tall_scrolling_capture_and_a_panorama_keep_their_shape_in_the_thumbnail() {
    for (wide, high) in [(420, 2600), (3200, 640)] {
        let picture = quadrants(wide, high);
        let chain = through_the_chain(&[(CF_DIB, &info_dib(&picture, 0))]);
        keeps_its_shape(chain.thumb(), wide, high);
        shows_the_quadrants(
            chain.thumb(),
            SHARP,
            &format!("the {wide}×{high} thumbnail"),
        );
        kept_untouched(&chain);
    }
}

#[test]
fn a_picture_smaller_than_a_thumbnail_is_shown_as_it_is() {
    let picture = quadrants(120, 80);
    let chain = through_the_chain(&[(CF_DIB, &info_dib(&picture, 0))]);
    assert_eq!(
        chain.thumb().dimensions(),
        (120, 80),
        "a small picture is never resized"
    );
    shows_the_quadrants(chain.thumb(), SHARP, "the small thumbnail");
    kept_untouched(&chain);
}

#[test]
fn a_big_screenshot_gets_a_smaller_thumbnail_while_what_is_kept_stays_whole() {
    let picture = quadrants(2560, 1440);
    let chain = through_the_chain(&[(CF_DIB, &info_dib(&picture, 0))]);
    let (wide, high) = chain.thumb().dimensions();
    assert!(wide < 2560 && high < 1440, "the thumbnail is {wide}×{high}");
    keeps_its_shape(chain.thumb(), 2560, 1440);
    kept_untouched(&chain);
    let png = bytes_of(&chain.stored, SYNTHETIC_IMAGE).expect("a PNG is kept");
    assert_eq!(
        decoded(png).dimensions(),
        (2560, 1440),
        "the kept picture is full size"
    );
    let pasted = chain.pasted.png.expect("a PNG goes back");
    assert_eq!(
        decoded(&pasted).dimensions(),
        (2560, 1440),
        "and so is the pasted one"
    );
}
