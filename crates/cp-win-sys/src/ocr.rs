use std::time::{Duration, Instant};

use windows::Graphics::Imaging::{
    BitmapAlphaMode, BitmapDecoder, BitmapInterpolationMode, BitmapPixelFormat, BitmapTransform,
    ColorManagementMode, ExifOrientationMode, SoftwareBitmap,
};
use windows::Media::Ocr::{OcrEngine, OcrLine};
use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};
use windows::core::RuntimeType;
use windows_future::AsyncStatus;
use windows_future::IAsyncOperation;

use cp_core::ocr_lines::{self, Area, Line, Script, Unread};

pub const PATIENCE: Duration = Duration::from_secs(60);

const SMALL: f32 = 20.0;
const COMFORTABLE: f32 = 32.0;
const BLIND_ENLARGING: f32 = 2.0;
const MOST_ENLARGED: f32 = 3.0;
const WORTH_ENLARGING: f32 = 1.25;
const MOST_PIXELS: f32 = 20_000_000.0;
const MOST_PIXELS_BLIND: f32 = 2_000_000.0;
const FALLBACK_LONGEST: u32 = 4096;

struct Reader {
    engine: OcrEngine,
    own: &'static [Script],
}

pub fn is_available() -> bool {
    !readers().is_empty()
}

pub fn text_in(image: &[u8]) -> Result<Option<String>, Unread> {
    text_until(image, Instant::now() + PATIENCE)
}

fn text_until(image: &[u8], until: Instant) -> Result<Option<String>, Unread> {
    let seen = seen_until(image, until).ok_or(Unread)?;
    match ocr_lines::text_of(&seen) {
        None if Instant::now() >= until => Err(Unread),
        text => Ok(text),
    }
}

fn seen_until(image: &[u8], until: Instant) -> Option<Vec<Line>> {
    let readers = readers();
    let (first, rest) = readers.split_first()?;
    let decoder = decoder_of(image, until)?;
    let wide = decoder.PixelWidth().ok()?;
    let high = decoder.PixelHeight().ok()?;
    let longest = OcrEngine::MaxImageDimension().unwrap_or(FALLBACK_LONGEST);
    let fit = fitting(wide, high, longest);
    let mut bitmap = bitmap_at(&decoder, wide, high, fit, until)?;
    let read = lines_of(&first.engine, &bitmap, until);
    let first_failed = read.is_none();
    let mut lines = read.unwrap_or_default();
    if let Some(factor) = enlarging(ocr_lines::middle_height(&lines), wide, high, fit, longest)
        && let Some(bigger) = bitmap_at(&decoder, wide, high, factor, until)
        && let Some(seen) = lines_of(&first.engine, &bigger, until)
        && ocr_lines::letters(&seen) > ocr_lines::letters(&lines)
    {
        lines = seen;
        bitmap = bigger;
    }
    for reader in rest {
        if Instant::now() >= until {
            break;
        }
        if let Some(seen) = lines_of(&reader.engine, &bitmap, until) {
            lines = ocr_lines::merged(lines, seen, reader.own);
        }
    }
    (!first_failed || !lines.is_empty()).then_some(lines)
}

pub(crate) fn fitting(wide: u32, high: u32, longest: u32) -> f32 {
    let side = wide.max(high);
    if side == 0 || side <= longest {
        return 1.0;
    }
    longest as f32 / side as f32
}

pub(crate) fn enlarging(
    middle: Option<f32>,
    wide: u32,
    high: u32,
    fit: f32,
    longest: u32,
) -> Option<f32> {
    if fit < 1.0 {
        return None;
    }
    let side = wide.max(high).max(1) as f32;
    let pixels = (wide.max(1) as f32) * (high.max(1) as f32);
    let wanted = match middle {
        None if pixels <= MOST_PIXELS_BLIND => BLIND_ENLARGING,
        None => return None,
        Some(h) if h < SMALL => (COMFORTABLE / h).min(MOST_ENLARGED),
        Some(_) => return None,
    };
    let factor = wanted
        .min(longest as f32 / side)
        .min((MOST_PIXELS / pixels).sqrt());
    (factor >= WORTH_ENLARGING).then_some(factor)
}

fn readers() -> Vec<Reader> {
    crate::com::join_the_apartment();
    let mut found: Vec<Reader> = Vec::new();
    let mut scripts: Vec<String> = Vec::new();
    let mut keep = |engine: OcrEngine| {
        let Some(script) = engine
            .RecognizerLanguage()
            .and_then(|language| language.Script())
            .ok()
            .map(|s| s.to_string_lossy())
        else {
            return;
        };
        if scripts.contains(&script) {
            return;
        }
        found.push(Reader {
            own: ocr_lines::scripts_written_in(&script),
            engine,
        });
        scripts.push(script);
    };
    if let Ok(engine) = OcrEngine::TryCreateFromUserProfileLanguages() {
        keep(engine);
    }
    if let Ok(languages) = OcrEngine::AvailableRecognizerLanguages() {
        for i in 0..languages.Size().unwrap_or(0) {
            if let Ok(engine) = languages
                .GetAt(i)
                .and_then(|language| OcrEngine::TryCreateFromLanguage(&language))
            {
                keep(engine);
            }
        }
    }
    found
}

fn lines_of(engine: &OcrEngine, bitmap: &SoftwareBitmap, until: Instant) -> Option<Vec<Line>> {
    let result = finished(engine.RecognizeAsync(bitmap).ok()?, until)?;
    let lines = result.Lines().ok()?;
    let mut found = Vec::new();
    for i in 0..lines.Size().ok()? {
        if let Some(line) = lines.GetAt(i).ok().and_then(|line| line_of(&line)) {
            found.push(line);
        }
    }
    Some(found)
}

fn line_of(line: &OcrLine) -> Option<Line> {
    let words = line.Words().ok()?;
    let mut area: Option<Area> = None;
    for i in 0..words.Size().ok()? {
        let Ok(rect) = words.GetAt(i).and_then(|word| word.BoundingRect()) else {
            continue;
        };
        let here = Area {
            left: rect.X,
            top: rect.Y,
            right: rect.X + rect.Width,
            bottom: rect.Y + rect.Height,
        };
        area = Some(match area {
            None => here,
            Some(a) => Area {
                left: a.left.min(here.left),
                top: a.top.min(here.top),
                right: a.right.max(here.right),
                bottom: a.bottom.max(here.bottom),
            },
        });
    }
    let text = ocr_lines::closed_up(&line.Text().ok()?.to_string_lossy());
    (!text.is_empty()).then_some(Line { text, area: area? })
}

fn finished<T: RuntimeType>(operation: IAsyncOperation<T>, until: Instant) -> Option<T> {
    while operation.Status().ok()? == AsyncStatus::Started {
        if Instant::now() > until {
            let _ = operation.Cancel();
            return None;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    operation.GetResults().ok()
}

fn decoder_of(image: &[u8], until: Instant) -> Option<BitmapDecoder> {
    let stream = InMemoryRandomAccessStream::new().ok()?;
    let writer = DataWriter::CreateDataWriter(&stream.GetOutputStreamAt(0).ok()?).ok()?;
    writer.WriteBytes(image).ok()?;
    finished(writer.StoreAsync().ok()?, until)?;
    finished(writer.FlushAsync().ok()?, until)?;
    stream.Seek(0).ok()?;
    finished(BitmapDecoder::CreateAsync(&stream).ok()?, until)
}

fn bitmap_at(
    decoder: &BitmapDecoder,
    wide: u32,
    high: u32,
    factor: f32,
    until: Instant,
) -> Option<SoftwareBitmap> {
    let transform = BitmapTransform::new().ok()?;
    if factor != 1.0 {
        let scaled = |side: u32| ((side as f32 * factor).round() as u32).max(1);
        transform.SetScaledWidth(scaled(wide)).ok()?;
        transform.SetScaledHeight(scaled(high)).ok()?;
        let mode = if factor > 1.0 {
            BitmapInterpolationMode::Cubic
        } else {
            BitmapInterpolationMode::Fant
        };
        transform.SetInterpolationMode(mode).ok()?;
    }
    finished(
        decoder
            .GetSoftwareBitmapTransformedAsync(
                BitmapPixelFormat::Bgra8,
                BitmapAlphaMode::Premultiplied,
                &transform,
                ExifOrientationMode::IgnoreExifOrientation,
                ColorManagementMode::DoNotColorManage,
            )
            .ok()?,
        until,
    )
}

#[cfg(test)]
#[path = "ocr_test.rs"]
mod tests;
