use image::ImageDecoder;
use image::metadata::Orientation;

pub const MAX_SIDE: u32 = 256;

#[cfg(target_os = "windows")]
pub const THUMBNAILS_FILES: bool = true;
#[cfg(not(target_os = "windows"))]
pub const THUMBNAILS_FILES: bool = false;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

pub fn size_of(bytes: &[u8]) -> Option<Size> {
    let mut decoder = decoder_of(bytes)?;
    let (width, height) = decoder.dimensions();
    Some(match decoder.orientation() {
        Ok(
            Orientation::Rotate90
            | Orientation::Rotate270
            | Orientation::Rotate90FlipH
            | Orientation::Rotate270FlipH,
        ) => Size {
            width: height,
            height: width,
        },
        _ => Size { width, height },
    })
}

fn decoder_of(bytes: &[u8]) -> Option<impl ImageDecoder> {
    image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_decoder()
        .ok()
}

fn upright(bytes: &[u8]) -> Option<image::DynamicImage> {
    let mut decoded = image::load_from_memory(bytes).ok()?;
    if let Some(Ok(orientation)) = decoder_of(bytes).map(|mut decoder| decoder.orientation()) {
        decoded.apply_orientation(orientation);
    }
    Some(decoded)
}

pub fn of_wave(bars: &[u8], tallest: u8, width: u32, height: u32) -> Option<Vec<u8>> {
    if bars.is_empty() || width == 0 || height == 0 || tallest == 0 {
        return None;
    }
    let ink = image::Rgba([124u8, 134, 201, 255]);
    let mut canvas = image::RgbaImage::new(width, height);
    let gap = 1u32;
    let span = width / u32::try_from(bars.len()).ok()?.max(1);
    let thick = span.saturating_sub(gap).max(1);
    for (at, bar) in bars.iter().enumerate() {
        let left = u32::try_from(at).ok()? * span;
        let tall = (u32::from(*bar) * (height - 1) / u32::from(tallest)).max(1);
        let top = (height - tall) / 2;
        for x in left..(left + thick).min(width) {
            for y in top..(top + tall).min(height) {
                canvas.put_pixel(x, y, ink);
            }
        }
    }
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(canvas)
        .write_to(&mut out, image::ImageFormat::Png)
        .ok()?;
    Some(out.into_inner())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub fn pixels_of(bytes: &[u8], max_side: u32) -> Option<Pixels> {
    let decoded = upright(bytes)?;
    let longest_side = decoded.width().max(decoded.height());
    let scaled = if longest_side > max_side && max_side > 0 {
        decoded.resize(max_side, max_side, image::imageops::FilterType::Triangle)
    } else {
        decoded
    };
    let rgba = scaled.into_rgba8();
    Some(Pixels {
        width: rgba.width(),
        height: rgba.height(),
        rgba: rgba.into_raw(),
    })
}

pub fn of_image(bytes: &[u8], max_side: u32) -> Option<Vec<u8>> {
    let decoded = upright(bytes)?;
    let longest_side = decoded.width().max(decoded.height());
    let scaled = if longest_side > max_side {
        decoded.thumbnail(max_side, max_side)
    } else {
        decoded
    };
    let mut out = std::io::Cursor::new(Vec::new());
    scaled
        .write_to(&mut out, image::ImageFormat::Png)
        .ok()
        .map(|()| out.into_inner())
}

#[cfg(test)]
#[path = "thumbnail_test.rs"]
mod tests;
