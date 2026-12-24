use super::*;

#[test]
fn the_system_offers_an_engine() {
    assert!(is_available(), "Windows trae OCR desde la 10");
}

#[test]
fn what_is_not_an_image_is_unread_and_not_an_image_without_text() {
    assert_eq!(text_in(&[]), Err(Unread));
    assert_eq!(text_in(b"esto no es una imagen"), Err(Unread));
}

#[test]
fn an_image_whose_time_ran_out_is_unread_and_not_an_image_without_text() {
    // a process that ends while Windows still sets itself up for a reading can hang for ever
    assert!(matches!(text_in(SMALL_TEXT), Ok(Some(_))));
    assert_eq!(text_until(SMALL_TEXT, Instant::now()), Err(Unread));
}

#[test]
fn an_image_without_text_reads_as_nothing() {
    let blank = image::RgbaImage::from_pixel(64, 64, image::Rgba([255, 255, 255, 255]));
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(blank)
        .write_to(&mut png, image::ImageFormat::Png)
        .expect("png");
    assert_eq!(text_in(&png.into_inner()), Ok(None));
}

#[test]
fn the_patience_is_generous_but_finite() {
    assert!(PATIENCE >= std::time::Duration::from_secs(1));
    assert!(PATIENCE <= std::time::Duration::from_secs(60));
}

fn png_of(canvas: image::RgbaImage) -> Vec<u8> {
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(canvas)
        .write_to(&mut png, image::ImageFormat::Png)
        .expect("png");
    png.into_inner()
}

const SMALL_TEXT: &[u8] = include_bytes!("../fixtures/texto-9px.png");

fn near(got: Option<f32>, want: f32) {
    let got = got.expect("debería ampliar");
    assert!((got - want).abs() < 1e-3, "se esperaba {want}, salió {got}");
}

#[test]
fn an_image_that_fits_is_not_shrunk() {
    assert_eq!(fitting(800, 600, 4096), 1.0);
    assert_eq!(fitting(4096, 4096, 4096), 1.0);
}

#[test]
fn an_image_too_big_shrinks_its_longest_side_to_the_limit() {
    assert_eq!(fitting(8192, 1000, 4096), 0.5);
    assert_eq!(fitting(1000, 12000, 6000), 0.5);
}

#[test]
fn an_image_with_no_size_is_left_alone() {
    assert_eq!(fitting(0, 0, 4096), 1.0);
}

#[test]
fn an_image_with_no_text_is_enlarged_blindly_twice() {
    near(enlarging(None, 100, 100, 1.0, 4096), 2.0);
}

#[test]
fn small_text_is_enlarged_to_a_comfortable_size() {
    near(enlarging(Some(16.0), 100, 100, 1.0, 4096), 2.0);
    near(enlarging(Some(12.0), 100, 100, 1.0, 4096), 32.0 / 12.0);
}

#[test]
fn tiny_text_is_not_enlarged_beyond_the_most() {
    near(enlarging(Some(8.0), 100, 100, 1.0, 4096), 3.0);
}

#[test]
fn text_that_is_big_enough_is_not_enlarged() {
    assert_eq!(enlarging(Some(20.0), 100, 100, 1.0, 4096), None);
    assert_eq!(enlarging(Some(30.0), 100, 100, 1.0, 4096), None);
}

#[test]
fn an_image_already_shrunk_is_not_enlarged() {
    assert_eq!(enlarging(Some(8.0), 100, 100, 0.8, 4096), None);
    assert_eq!(enlarging(None, 100, 100, 0.5, 4096), None);
}

#[test]
fn enlarging_never_passes_the_engine_dimension() {
    near(enlarging(None, 3000, 100, 1.0, 4096), 4096.0 / 3000.0);
    near(enlarging(Some(8.0), 3000, 100, 1.0, 4096), 4096.0 / 3000.0);
}

#[test]
fn enlarging_never_passes_the_pixel_budget() {
    let want = (MOST_PIXELS / 6_000_000.0).sqrt();
    near(enlarging(Some(8.0), 3000, 2000, 1.0, 10_000), want);
}

#[test]
fn a_big_image_with_no_text_is_not_enlarged_blindly() {
    assert_eq!(enlarging(None, 4000, 3000, 1.0, 10_000), None);
    assert_eq!(enlarging(None, 1920, 1080, 1.0, 10_000), None);
    near(enlarging(None, 1200, 800, 1.0, 10_000), 2.0);
}

#[test]
fn an_enlargement_not_worth_the_work_is_skipped() {
    assert_eq!(enlarging(Some(8.0), 3500, 100, 1.0, 4096), None);
    assert_eq!(enlarging(None, 4000, 4000, 1.0, 4096), None);
}

#[test]
fn small_text_in_a_real_image_is_read() {
    let text = text_in(SMALL_TEXT)
        .expect("debería leer la imagen")
        .expect("debería leer el texto pequeño");
    assert!(
        text.contains("portapapeles"),
        "faltó la primera línea: {text}"
    );
    assert!(text.contains("12345"), "faltó la segunda línea: {text}");
}

#[test]
fn an_image_taller_than_the_engine_allows_is_still_read() {
    let longest = OcrEngine::MaxImageDimension().expect("límite del motor");
    let text = image::load_from_memory(SMALL_TEXT)
        .expect("fixture")
        .to_rgba8();
    let big = image::imageops::resize(
        &text,
        text.width() * 3,
        text.height() * 3,
        image::imageops::FilterType::Lanczos3,
    );
    let mut canvas = image::RgbaImage::from_pixel(
        big.width() + 100,
        longest + 2000,
        image::Rgba([255, 255, 255, 255]),
    );
    image::imageops::overlay(&mut canvas, &big, 50, 50);
    let read = text_in(&png_of(canvas))
        .expect("debería leer una imagen más alta que el límite")
        .expect("la imagen tiene texto");
    assert!(
        read.contains("12345") && read.contains("numbers"),
        "faltó la segunda línea: {read}"
    );
}

#[test]
fn the_engine_is_still_there_after_the_thread_that_first_asked_left_its_apartment() {
    let first = std::thread::spawn(|| {
        let _apartment = crate::com::Apartment::enter();
        is_available()
    })
    .join()
    .expect("the first thread ends");
    let later = std::thread::spawn(is_available)
        .join()
        .expect("the second thread ends");
    assert_eq!(first, later);
    let again = std::thread::spawn(|| {
        let _apartment = crate::com::Apartment::enter();
        is_available()
    })
    .join()
    .expect("the third thread ends");
    assert_eq!(first, again);
}
