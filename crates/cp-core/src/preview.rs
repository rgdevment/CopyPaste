use crate::paste_as::{
    Content, Form, Rendered, angled, common_indent, dedent_by, fence_for, fenced_by,
    markdown_link_as, one_line, quoted, render, title_of,
};

pub const PREVIEW_CHARS: usize = 64;

const FIRST_CUT: usize = 4 * 1024;

pub fn folded(text: &str, wanted: usize) -> (String, bool) {
    let mut out = String::new();
    let mut count = 0;
    let mut gap = false;
    for one in text.chars() {
        if one.is_whitespace() || one.is_control() {
            gap = count > 0;
            continue;
        }
        if count == wanted {
            return (out, true);
        }
        if gap {
            out.push(' ');
            count += 1;
            gap = false;
            if count == wanted {
                return (out, true);
            }
        }
        out.push(one);
        count += 1;
    }
    (out, false)
}

pub fn cut_short(form: Form) -> bool {
    matches!(
        form,
        Form::PlainText
            | Form::LinkMarkdown
            | Form::LinkTitled
            | Form::CodeOneLine
            | Form::CodeBlock
            | Form::CodeDedented
            | Form::TokenHeader
            | Form::TokenCurl
            | Form::TextQuote
            | Form::TextUpper
            | Form::TextLower
    )
}

pub fn preview(form: Form, content: &Content) -> Option<Rendered> {
    let whole = match content.text.as_deref() {
        Some(whole) if cut_short(form) && whole.len() > FIRST_CUT => whole,
        _ => return render(form, content),
    };
    let wide = Wide::of(form, whole);
    let all = || Some((rendered_text(render(form, content)?)?, true));
    grown(|room| {
        if room >= whole.len() {
            return all();
        }
        let head = &whole[..boundary_below(whole, room)];
        match cut_from(form, content, head, &wide) {
            Some(shown) => Some((shown, false)),
            None => all(),
        }
    })
}

pub(crate) fn is_json_form(form: Form) -> bool {
    matches!(
        form,
        Form::JsonPretty | Form::JsonMinified | Form::JsonKeys | Form::JsonTable
    )
}

struct Wide<'a> {
    angled: bool,
    fence: String,
    indent: &'a str,
}

impl<'a> Wide<'a> {
    fn of(form: Form, whole: &'a str) -> Self {
        Self {
            angled: form == Form::LinkMarkdown && angled(whole.trim()),
            fence: match form {
                Form::CodeBlock => fence_for(whole.trim()),
                _ => String::new(),
            },
            indent: match form {
                Form::CodeDedented => common_indent(whole),
                _ => "",
            },
        }
    }
}

fn cut_from(form: Form, content: &Content, head: &str, wide: &Wide<'_>) -> Option<String> {
    let text = head.trim();
    Some(match form {
        Form::PlainText => head.to_owned(),
        Form::LinkMarkdown => {
            markdown_link_as(title_of(content).unwrap_or(text), text, wide.angled)
        }
        Form::LinkTitled => format!("{} — {text}", title_of(content)?),
        Form::CodeOneLine => one_line(text),
        Form::CodeBlock => fenced_by(text, &wide.fence),
        Form::CodeDedented => dedent_by(head, wide.indent),
        Form::TokenHeader => format!("Authorization: Bearer {text}"),
        Form::TokenCurl => format!(
            "curl -H 'Authorization: Bearer {}' \"$URL\"",
            text.replace('\'', "'\\''")
        ),
        Form::TextQuote => quoted(head),
        Form::TextUpper => head.to_uppercase(),
        Form::TextLower => head.to_lowercase(),
        _ => return None,
    })
}

fn rendered_text(rendered: Rendered) -> Option<String> {
    match rendered {
        Rendered::Text(text) => Some(text),
        Rendered::Jpeg(_) => None,
    }
}

fn boundary_below(text: &str, at: usize) -> usize {
    let mut at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

pub(crate) fn grown(make: impl Fn(usize) -> Option<(String, bool)>) -> Option<Rendered> {
    let mut room = FIRST_CUT;
    loop {
        let (text, whole) = make(room)?;
        if whole || folded(&text, PREVIEW_CHARS).1 {
            return Some(Rendered::Text(text));
        }
        room = room.saturating_mul(4);
    }
}

pub(crate) struct Capped {
    out: Vec<u8>,
    room: usize,
}

impl std::io::Write for Capped {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let left = self.room.saturating_sub(self.out.len());
        if left == 0 {
            return Err(std::io::ErrorKind::WriteZero.into());
        }
        let taken = bytes.len().min(left);
        self.out.extend_from_slice(&bytes[..taken]);
        Ok(taken)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub(crate) fn written(write: impl Fn(&mut Capped) -> serde_json::Result<()>) -> Option<Rendered> {
    grown(|room| {
        let mut capped = Capped {
            out: Vec::new(),
            room,
        };
        let whole = match write(&mut capped) {
            Ok(()) => true,
            Err(_) if capped.out.len() >= room => false,
            Err(_) => return None,
        };
        let valid = match std::str::from_utf8(&capped.out) {
            Ok(text) => text.len(),
            Err(broken) => broken.valid_up_to(),
        };
        capped.out.truncate(valid);
        Some((String::from_utf8(capped.out).ok()?, whole))
    })
}

pub fn cost_per_mb(form: Form) -> f64 {
    match form {
        Form::JsonPretty | Form::JsonMinified | Form::JsonKeys => 30.0,
        Form::JsonTable => 36.0,
        Form::TokenClaims => 22.0,
        Form::Markdown => 40.0,
        Form::ImageJpeg => 120.0,
        Form::CodeBlock | Form::CodeDedented | Form::TextUpper | Form::TextLower => 8.0,
        Form::CodeOneLine | Form::TextQuote | Form::TokenCurl => 4.0,
        _ => 1.0,
    }
}

pub fn preview_cost_per_mb(form: Form) -> f64 {
    match form {
        Form::JsonPretty | Form::JsonMinified | Form::JsonKeys | Form::JsonTable => 24.0,
        Form::TokenClaims => 20.0,
        Form::Markdown => 40.0,
        Form::ImageJpeg => 120.0,
        Form::CodeBlock | Form::CodeDedented => 2.0,
        Form::LinkDomain => 1.0,
        _ => 0.0,
    }
}

pub fn weight(form: Form, content: &Content) -> usize {
    match form {
        Form::Markdown => content.html.as_deref().map_or(0, str::len),
        Form::ImageJpeg => content.image.map_or(0, <[u8]>::len),
        Form::ImageOcr => content.ocr.map_or(0, str::len),
        Form::Path | Form::FileName => content.paths.iter().map(String::len).sum(),
        _ => content.text.as_deref().map_or(0, str::len),
    }
}

const MB: f64 = 1024.0 * 1024.0;

pub fn render_ms(form: Form, content: &Content) -> f64 {
    cost_per_mb(form) * weight(form, content) as f64 / MB
}

pub fn preview_ms(form: Form, content: &Content) -> f64 {
    preview_cost_per_mb(form) * weight(form, content) as f64 / MB
}

pub fn previews_ms(content: &Content, forms: &[Form]) -> f64 {
    let json = forms
        .iter()
        .find(|form| is_json_form(**form))
        .map_or(0.0, |form| preview_ms(*form, content));
    json + forms
        .iter()
        .filter(|form| !is_json_form(**form))
        .map(|form| preview_ms(*form, content))
        .sum::<f64>()
}
