use crate::say::Language;
use cp_core::kind::Kind;
use cp_core::thumbnail::Pixels;
use cp_core::words::panel;

pub const LARGEST_SIDE: u32 = 2400;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shown {
    pub text: String,
    pub mono: bool,
    pub pixels: Option<Pixels>,
    pub measures: String,
    pub domain: String,
}

pub fn shown_of(
    kind: Option<Kind>,
    text: Option<&str>,
    paths: &[String],
    image: Option<&[u8]>,
) -> Shown {
    if let Some(pixels) = image.and_then(|bytes| cp_core::thumbnail::pixels_of(bytes, LARGEST_SIDE))
    {
        let measures = image.and_then(cp_core::thumbnail::size_of).map_or_else(
            || format!("{}×{}", pixels.width, pixels.height),
            |size| format!("{}×{}", size.width, size.height),
        );
        return Shown {
            pixels: Some(pixels),
            measures,
            ..Shown::default()
        };
    }
    let said = text
        .filter(|said| !said.trim().is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| paths.join("\n"));
    let domain = if kind == Some(Kind::Link) {
        crate::link::parts_of(&said)
            .map(|parts| parts.domain)
            .unwrap_or_default()
    } else {
        String::new()
    };
    Shown {
        mono: matches!(kind, Some(Kind::Code | Kind::Json | Kind::Token)),
        text: said,
        domain,
        ..Shown::default()
    }
}

pub fn at_said(language: Language, index: usize, total: i64, loaded: usize) -> String {
    let at = index + 1;
    let count = total
        .max(i64::try_from(loaded).unwrap_or(i64::MAX))
        .max(i64::try_from(at).unwrap_or(1));
    language.fill(panel::AT_OF, &[("at", &at), ("count", &count)])
}

pub fn image_of(pixels: &Pixels) -> slint::Image {
    let mut buffer =
        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(pixels.width, pixels.height);
    buffer.make_mut_bytes().copy_from_slice(&pixels.rgba);
    slint::Image::from_rgba8(buffer)
}

#[cfg(test)]
#[path = "big_test.rs"]
mod tests;
