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

pub fn widen(ui: &crate::Panel, store: &cp_store::Store, loaded: usize, index: i32) {
    use slint::Model;
    let Some(card) = usize::try_from(index)
        .ok()
        .and_then(|at| ui.get_cards().row_data(at))
    else {
        return;
    };
    let shown = match store.item(i64::from(card.id)) {
        Ok(Some(item)) => {
            let content = crate::here::content_of(&item, None);
            shown_of(
                item.kind,
                content.text.as_deref(),
                &content.paths,
                content.image,
            )
        }
        Ok(None) => Shown::default(),
        Err(why) => {
            crate::note::note(&format!("{} could not be read to widen it: {why}", card.id));
            Shown::default()
        }
    };
    ui.set_big(crate::Big {
        id: card.id,
        text: shown.text.into(),
        mono: shown.mono,
        pictured: shown.pixels.is_some(),
        picture: shown.pixels.as_ref().map(image_of).unwrap_or_default(),
        measures: shown.measures.into(),
        domain: shown.domain.into(),
        rest: Default::default(),
    });
    ui.set_at_said(
        at_said(
            crate::say::current(),
            usize::try_from(index).unwrap_or(0),
            i64::from(ui.get_total()),
            loaded,
        )
        .into(),
    );
}

#[cfg(test)]
#[path = "big_test.rs"]
mod tests;
