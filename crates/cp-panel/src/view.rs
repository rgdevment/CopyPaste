use crate::age::age_text;
use crate::say::Language;
use crate::{Card, Chip};
use cp_core::kind::Kind;
use cp_core::paste_as::Form;
use cp_core::search::Excerpt;
use cp_core::token::Claims;
use cp_store::{Facet, Listed};

pub type MetaOfOne = std::collections::HashMap<String, String>;

const LEAD: usize = 30;
const PER_LINE: usize = 57;
const SHUT: i32 = 2;
const OPEN_AT_MOST: i32 = 7;

pub fn lines_of(text: &str) -> i32 {
    let wanted = text
        .lines()
        .map(|line| line.chars().count().div_ceil(PER_LINE).max(1) as i32)
        .sum::<i32>();
    wanted.clamp(SHUT, OPEN_AT_MOST)
}

pub fn was_found(row: &Listed) -> bool {
    row.snippet
        .as_ref()
        .is_some_and(|snippet| snippet.excerpt.segments.iter().any(|one| one.matched))
}

pub fn parts_of(excerpt: &Excerpt) -> (String, String, String) {
    let at = excerpt.segments.iter().position(|one| one.matched);
    let Some(at) = at else {
        return (flat(&excerpt.plain()), String::new(), String::new());
    };
    let lead: String = excerpt.segments[..at]
        .iter()
        .map(|one| one.text.as_str())
        .collect();
    let tail: String = excerpt.segments[at + 1..]
        .iter()
        .map(|one| one.text.as_str())
        .collect();
    (
        trim_left(&flat(&lead)),
        flat(&excerpt.segments[at].text),
        flat(&tail),
    )
}

fn flat(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut spaced = false;
    for one in text.chars() {
        if one.is_whitespace() {
            if !spaced {
                out.push(' ');
                spaced = true;
            }
            continue;
        }
        out.push(one);
        spaced = false;
    }
    out
}

fn trim_left(lead: &str) -> String {
    let count = lead.chars().count();
    if count <= LEAD {
        return lead.to_owned();
    }
    let kept: String = lead.chars().skip(count - LEAD).collect();
    format!("…{}", kept.trim_start())
}

pub fn badge_of(claims: Option<&Claims>) -> &'static str {
    if claims.is_some() { "JWT" } else { "" }
}

pub fn alert_of(row: &Listed, claims: Option<&Claims>, now: i64) -> &'static str {
    if row.broken_since.is_some() {
        return crate::say::pick("No encontrado", "Not found", "未找到", "未找到");
    }
    let stale = claims
        .and_then(|claims| claims.expired_by(now / 1_000))
        .unwrap_or(false);
    if stale {
        crate::say::pick("CADUCADO", "EXPIRED", "已过期", "已過期")
    } else {
        ""
    }
}

fn claims_in(row: &Listed) -> Option<Claims> {
    (row.kind == Some(Kind::Token))
        .then(|| cp_core::token::claims_of(&row.preview))
        .flatten()
}

pub fn card_of(row: &Listed, now: i64, meta: Option<&MetaOfOne>, most: i32) -> Card {
    let kind = row.kind.map(Kind::as_str).unwrap_or("text");
    let claims = claims_in(row);
    let token = (row.kind == Some(Kind::Token))
        .then(|| crate::token::said_of(&row.preview, now, crate::say::current()))
        .flatten()
        .unwrap_or_default();
    let (clock, measures) = crate::media::said_in(meta);
    let link = (row.kind == Some(Kind::Link))
        .then(|| crate::link::parts_of(&row.preview))
        .flatten();
    let folder = folder_of(row);
    let papers = (row.kind == Some(Kind::File))
        .then(|| crate::papers::papers_of(&row.preview))
        .flatten();
    let shape = (row.kind == Some(Kind::Json))
        .then(|| crate::shape::said_of(&row.preview, crate::say::current()))
        .flatten()
        .unwrap_or_else(|| crate::shape::Said {
            root: String::new(),
            counted: String::new(),
            keys: String::new(),
            pairs: String::new(),
        });
    let body = body_of(row);
    let (lead, hit, tail) = match &row.snippet {
        Some(snippet) => parts_of(&snippet.excerpt),
        None => (String::new(), String::new(), String::new()),
    };
    let headline = headline_of(row, &body, folder.as_ref());
    let knows = Knows {
        shape: &shape,
        token: &token,
        folder: folder.as_ref(),
        papers: papers.as_ref(),
        clock: &clock,
        measures: &measures,
    };
    let aside = aside_of(row, &knows, meta);
    let (headline, aside) = top_line(headline, aside, label_of(row.kind));
    let source = row.app.clone().unwrap_or_default();
    let times = if row.paste_count > 1 {
        row.paste_count.to_string()
    } else {
        String::new()
    };
    let face = face_for(row, row.thumb_path.is_some(), most);
    let (line_one, line_two) = crate::face::opening_of(&body);
    let mixed_aside = match row.kind {
        Some(Kind::Json) => shape.counted.clone(),
        Some(Kind::Token) => crate::face::aside_said(&[&token.who, &token.life]),
        Some(Kind::Folder) => crate::folder::said_in(meta, crate::say::current()),
        _ => String::new(),
    };
    let lines_said = match row.kind {
        Some(Kind::Text | Kind::Code) | None => crate::face::lines_said(
            row.preview.lines().count(),
            face.lines(),
            crate::say::current(),
        ),
        _ => String::new(),
    };
    let aside_said =
        crate::face::aside_said(&[&mixed_aside, &source, &used_text(&times), &lines_said]);
    let opened = opened_for(row, face);
    let claim_rows = i32::try_from(token.names.lines().count()).unwrap_or(0);
    let claims_spoken = crate::token::spoken(&token);
    Card {
        claims_spoken: claims_spoken.into(),
        opened: opened.text.into(),
        open_lines: opened.lines,
        more_said: opened.more.into(),
        claim_rows,
        face: face.as_str().into(),
        shut_lines: face.lines(),
        line_one: line_one.into(),
        line_two: line_two.into(),
        aside_said: aside_said.into(),
        id: row.id as i32,
        kind: kind.into(),
        under: under_line(&aside, &source, &times).into(),
        under_named: under_line(&headline, &source, &times).into(),
        headline: headline.into(),
        name: row.label.clone().unwrap_or_default().into(),
        claims: !token.names.is_empty(),
        claim_names: token.names.into(),
        claim_values: token.values.into(),
        title: label_of(row.kind).into(),
        source: source.into(),
        times: times.clone().into(),
        age: age_text(now, touched_of(row)).into(),
        lines: open_lines_of(row, &body, now),
        shut_px: Default::default(),
        open_px: Default::default(),
        body_lines: lines_of(&body),
        squeezed: squeezed_of(&body).into(),
        shape_root: shape.root.into(),
        shape_said: shape.counted.into(),
        shape_keys: if shape.pairs.is_empty() {
            shape.keys
        } else {
            shape.pairs
        }
        .into(),
        media_clock: clock.into(),
        media_measures: measures.into(),
        papers_format: papers
            .as_ref()
            .map(|one| one.format.clone())
            .unwrap_or_default()
            .into(),
        papers_family: papers.as_ref().map_or("plain", |one| one.family).into(),
        folder_name: folder
            .as_ref()
            .map(|one| one.name.clone())
            .unwrap_or_default()
            .into(),
        folder_parent: folder
            .as_ref()
            .map(|one| one.parent.clone())
            .unwrap_or_default()
            .into(),
        folder_said: crate::folder::said_in(meta, crate::say::current()).into(),
        link_domain: link
            .as_ref()
            .map(|one| one.domain.clone())
            .unwrap_or_default()
            .into(),
        heads_group: false,
        group_said: Default::default(),
        link_path: link
            .as_ref()
            .map(|one| one.path.clone())
            .unwrap_or_default()
            .into(),
        body: body.into(),
        found: !hit.is_empty(),
        badge: badge_of(claims.as_ref()).into(),
        alert: alert_of(row, claims.as_ref(), now).into(),
        lead: lead.into(),
        hit: hit.into(),
        tail: tail.into(),
        mono: matches!(row.kind, Some(Kind::Json | Kind::Code | Kind::Token)),
        can_open: crate::opening::can_open(row.kind, &paths_of(row))
            || crate::opening::can_open_link(row.kind, &row.preview),
        can_drag: crate::dragging::can_drag(row.kind, &paths_of(row)),
        paint: shown_as_colour(row).unwrap_or_default(),
        paint_said: paint_said(row).into(),
        paints: shown_as_colour(row).is_some(),
        thumb: slint::Image::default(),
        has_thumb: row.thumb_path.is_some(),
        pinned: row.pinned,
        broken: row.broken_since.is_some(),
        blank: says_nothing(row),
    }
}

pub fn face_for(row: &Listed, thumb: bool, most: i32) -> crate::face::Face {
    let keys = if row.kind == Some(Kind::Json) {
        crate::shape::said_of(&row.preview, crate::say::current())
            .map(|said| {
                if said.pairs.is_empty() {
                    said.keys
                } else {
                    said.pairs
                }
            })
            .unwrap_or_default()
    } else {
        String::new()
    };
    crate::face::Face::of(&crate::face::Seen {
        kind: row.kind,
        found: was_found(row),
        thumb,
        paints: shown_as_colour(row).is_some(),
        body: &body_of(row),
        keys: &keys,
        most,
    })
}

pub fn opened_for(row: &Listed, face: crate::face::Face) -> crate::face::Opened {
    crate::face::opened_of(
        face,
        row.kind == Some(Kind::Json),
        &body_of(row),
        crate::say::current(),
    )
}

pub fn mixed_open_px(row: &Listed, thumb: bool, now: i64, room: f32, most: i32) -> f32 {
    let face = face_for(row, thumb, most);
    let opened = opened_for(row, face);
    let claims = if row.kind == Some(Kind::Token) {
        i32::try_from(crate::token::rows_in(
            &row.preview,
            now,
            crate::say::current(),
        ))
        .unwrap_or(0)
    } else {
        0
    };
    let body = crate::face::open_body_px(face, &opened, claims, room);
    if row.broken_since.is_some() {
        crate::face::open_lost_px(body)
    } else {
        crate::face::open_px(body)
    }
}

pub fn folder_of(row: &Listed) -> Option<crate::folder::Parts> {
    matches!(row.kind, Some(Kind::Folder | Kind::File))
        .then(|| crate::folder::parts_of(&row.preview))
        .flatten()
}

pub fn headline_of(row: &Listed, body: &str, folder: Option<&crate::folder::Parts>) -> String {
    match row.kind {
        Some(Kind::File | Kind::Folder) => match folder {
            Some(parts) => crate::face::one_line(&parts.name),
            None => squeezed_of(body),
        },
        _ => squeezed_of(body),
    }
}

pub fn open_lines_of(row: &Listed, body: &str, now: i64) -> i32 {
    let claims = if row.kind == Some(Kind::Token) {
        let seen = crate::token::rows_in(&row.preview, now, crate::say::current());
        i32::try_from(seen).unwrap_or(0)
    } else {
        0
    };
    if claims > 0 {
        return 1 + claims + 1;
    }
    lines_of(body)
}

pub fn touched_of(row: &Listed) -> i64 {
    row.last_used_at.unwrap_or(0).max(row.modified_at)
}

pub fn under_line(said: &str, source: &str, times: &str) -> String {
    [said.trim(), source.trim(), &used_text(times)]
        .into_iter()
        .filter(|one| !one.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

fn used_text(times: &str) -> String {
    if times.trim().is_empty() {
        return String::new();
    }
    format!("×{}", times.trim())
}

pub fn top_line(headline: String, aside: String, label: &str) -> (String, String) {
    if !headline.trim().is_empty() {
        return (headline, aside);
    }
    if !aside.trim().is_empty() {
        return (aside, String::new());
    }
    (label.to_owned(), String::new())
}

pub struct Knows<'a> {
    pub shape: &'a crate::shape::Said,
    pub token: &'a crate::token::Said,
    pub folder: Option<&'a crate::folder::Parts>,
    pub papers: Option<&'a crate::papers::Papers>,
    pub clock: &'a str,
    pub measures: &'a str,
}

pub fn aside_of(row: &Listed, knows: &Knows<'_>, meta: Option<&MetaOfOne>) -> String {
    let Knows {
        shape,
        token,
        folder,
        papers,
        clock,
        measures,
    } = knows;
    let joined = |parts: &[&str]| -> String {
        parts
            .iter()
            .map(|one| one.trim())
            .filter(|one| !one.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
    };
    match row.kind {
        Some(Kind::Json) => joined(&[&shape.root, &shape.counted]),
        Some(Kind::Video | Kind::Audio) => joined(&[clock, measures]),
        Some(Kind::Image) => joined(&[measures]),
        Some(Kind::File) => {
            let format = papers.map(|one| one.format.as_str()).unwrap_or_default();
            let parent = folder.map(|one| one.parent.as_str()).unwrap_or_default();
            joined(&[format, parent.trim_end_matches(['\\', '/'])])
        }
        Some(Kind::Folder) => {
            let parent = folder.map(|one| one.parent.as_str()).unwrap_or_default();
            joined(&[
                parent.trim_end_matches(['\\', '/']),
                &crate::folder::said_in(meta, crate::say::current()),
            ])
        }
        Some(Kind::Token) => joined(&[&token.who, &token.life]),
        Some(Kind::Text | Kind::Code) => more_than_shown(crate::say::current(), row),
        _ => String::new(),
    }
}

fn more_than_shown(language: Language, row: &Listed) -> String {
    let lines = row.preview.lines().count();
    if lines <= 1 || says_nothing(row) {
        return String::new();
    }
    let rest = lines - 1;
    if language == Language::TraditionalChinese {
        return format!("另有 {rest} 行");
    }
    if language == Language::Chinese {
        return format!("另有 {rest} 行");
    }
    if language == Language::English {
        format!("+{rest} more lines")
    } else {
        format!("+{rest} líneas más")
    }
}

pub const NAME_ROOM: usize = 80;

pub fn name_worth_keeping(said: &str) -> Option<String> {
    use unicode_segmentation::UnicodeSegmentation;
    let whole = said.split_whitespace().collect::<Vec<_>>().join(" ");
    let name: String = whole.graphemes(true).take(NAME_ROOM).collect();
    (!name.is_empty()).then_some(name)
}

pub fn paths_of(row: &Listed) -> Vec<String> {
    row.preview
        .lines()
        .next()
        .map(|one| vec![one.to_owned()])
        .unwrap_or_default()
}

pub fn shown_as_colour(row: &Listed) -> Option<slint::Color> {
    if row.kind != Some(Kind::Color) {
        return None;
    }
    let said = cp_core::paint::rgba_of(row.preview.lines().next()?)?;
    Some(slint::Color::from_argb_u8(
        said.alpha, said.red, said.green, said.blue,
    ))
}

pub fn paint_said(row: &Listed) -> String {
    let Some(said) = row
        .kind
        .filter(|kind| *kind == Kind::Color)
        .and_then(|_| cp_core::paint::rgba_of(row.preview.lines().next()?))
    else {
        return String::new();
    };
    if said.alpha == 255 {
        format!("rgb({}, {}, {})", said.red, said.green, said.blue)
    } else {
        format!(
            "rgba({}, {}, {}, {:.2})",
            said.red,
            said.green,
            said.blue,
            f32::from(said.alpha) / 255.0
        )
    }
}

pub fn squeezed_of(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut spaced = true;
    for one in text.chars() {
        if one.is_whitespace() {
            if !spaced {
                out.push(' ');
                spaced = true;
            }
            continue;
        }
        out.push(one);
        spaced = false;
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

pub fn body_of(row: &Listed) -> String {
    match &row.snippet {
        Some(snippet) => snippet.excerpt.plain(),
        None if says_nothing(row) => nothing_visible_in(crate::say::current()).to_owned(),
        None => row.preview.clone(),
    }
}

pub fn nothing_visible_in(language: impl Into<Language> + Copy) -> &'static str {
    let language = language.into();
    crate::say::pick_in(
        language,
        "Sin texto visible",
        "No visible text",
        "没有可见文本",
        "沒有可見文字",
    )
}

fn invisible(one: char) -> bool {
    matches!(
        one,
        '\u{00AD}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{2069}'
            | '\u{FEFF}'
    )
}

pub fn has_visible_text(text: &str) -> bool {
    text.chars()
        .any(|one| !one.is_whitespace() && !one.is_control() && !invisible(one))
}

pub fn says_nothing(row: &Listed) -> bool {
    row.snippet.is_none()
        && !matches!(
            row.kind,
            Some(Kind::Image | Kind::File | Kind::Folder | Kind::Audio | Kind::Video)
        )
        && row.preview.chars().count() < cp_store::PREVIEW_CHARS
        && !has_visible_text(&row.preview)
}

pub fn label_of(kind: Option<Kind>) -> &'static str {
    let (es, en, zh, zh_hant) = label_pair(kind);
    crate::say::pick(es, en, zh, zh_hant)
}

fn label_pair(kind: Option<Kind>) -> (&'static str, &'static str, &'static str, &'static str) {
    match kind {
        Some(Kind::Text) | None => ("Texto", "Text", "文本", "文字"),
        Some(Kind::Code) => ("Código", "Code", "代码", "程式碼"),
        Some(Kind::Json) => ("JSON", "JSON", "JSON", "JSON"),
        Some(Kind::Link) => ("Enlace", "Link", "链接", "連結"),
        Some(Kind::Email) => ("Correo", "Email", "电子邮件", "電子郵件"),
        Some(Kind::Phone) => ("Teléfono", "Phone", "电话号码", "電話號碼"),
        Some(Kind::Color) => ("Color", "Colour", "颜色", "顏色"),
        Some(Kind::Ip) => ("IP", "IP", "IP", "IP"),
        Some(Kind::Uuid) => ("UUID", "UUID", "UUID", "UUID"),
        Some(Kind::Image) => ("Imagen", "Image", "图片", "圖片"),
        Some(Kind::File) => ("Archivo", "File", "文件", "檔案"),
        Some(Kind::Folder) => ("Carpeta", "Folder", "文件夹", "資料夾"),
        Some(Kind::Audio) => ("Audio", "Audio", "音频", "音訊"),
        Some(Kind::Video) => ("Video", "Video", "视频", "影片"),
        Some(Kind::Token) => ("Token", "Token", "令牌", "令牌"),
    }
}

pub fn kind_from_word(word: &str) -> Option<Kind> {
    let folded: String = word
        .to_lowercase()
        .chars()
        .map(|one| match one {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' => 'u',
            other => other,
        })
        .collect();
    let name = match folded.as_str() {
        "令牌" => "token",
        "视频" | "影片" => "video",
        "音频" | "音訊" => "audio",
        "文件夹" | "資料夾" => "folder",
        "文件" | "檔案" => "file",
        "图片" | "图像" | "圖片" | "圖像" => "image",
        "颜色" | "顏色" => "color",
        "电话" | "电话号码" | "電話" | "電話號碼" => "phone",
        "电子邮件" | "邮箱" | "邮件" | "電子郵件" | "郵箱" | "郵件" => "email",
        "链接" | "网址" | "連結" | "網址" => "link",
        "代码" | "程式碼" => "code",
        "文本" | "文字" => "text",
        "texto" => "text",
        "codigo" => "code",
        "enlace" | "link" => "link",
        "correo" => "email",
        "telefono" => "phone",
        "imagen" => "image",
        "archivo" => "file",
        "carpeta" => "folder",
        "video" => "video",
        "audio" => "audio",
        "color" => "color",
        other => other,
    };
    Kind::from_name(name)
}

pub fn harvest(query: &str) -> (Vec<String>, String) {
    let still_typing = !query.ends_with(char::is_whitespace);
    let tokens: Vec<&str> = query.split_whitespace().collect();
    let mut taken = Vec::new();
    let mut kept = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        let last = at + 1 == tokens.len();
        match token.strip_prefix('#').and_then(kind_from_word) {
            Some(kind) if !(last && still_typing) => taken.push(kind.as_str().to_owned()),
            _ => kept.push(*token),
        }
    }
    let mut rest = kept.join(" ");
    if !rest.is_empty() && !still_typing {
        rest.push(' ');
    }
    (taken, rest)
}

pub fn sweeten(query: &str) -> String {
    let spaced = query.ends_with(char::is_whitespace);
    let sweet = query
        .split_whitespace()
        .map(|token| {
            let (sign, rest) = match token.strip_prefix('-') {
                Some(rest) => ("-", rest),
                None => ("", token),
            };
            match rest.strip_prefix('#').and_then(kind_from_word) {
                Some(kind) => format!("{sign}k:{}", kind.as_str()),
                None => token.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    if spaced && !sweet.is_empty() {
        sweet + " "
    } else {
        sweet
    }
}

pub fn label_of_form(form: Form) -> &'static str {
    let (es, en, zh, zh_hant) = form_pair(form);
    crate::say::pick(es, en, zh, zh_hant)
}

fn form_pair(form: Form) -> (&'static str, &'static str, &'static str, &'static str) {
    match form {
        Form::PlainText => ("En texto plano", "As plain text", "纯文本", "純文字"),
        Form::Markdown => ("Como Markdown", "As Markdown", "Markdown", "Markdown"),
        Form::JsonPretty => ("Formateado", "Formatted", "格式化", "格式化"),
        Form::JsonMinified => ("Minificado", "Minified", "压缩", "壓縮"),
        Form::JsonKeys => ("Solo las claves", "Keys only", "仅键名", "僅鍵名"),
        Form::JsonTable => ("Como tabla", "As a table", "表格", "表格"),
        Form::ColorHex => ("En hex", "In hex", "HEX 格式", "HEX 格式"),
        Form::ColorRgb => ("En rgb()", "In rgb()", "RGB 格式", "RGB 格式"),
        Form::ColorHsl => ("En hsl()", "In hsl()", "HSL 格式", "HSL 格式"),
        Form::ColorName => ("Por su nombre", "By its name", "颜色名称", "顏色名稱"),
        Form::LinkMarkdown => ("En Markdown", "In Markdown", "Markdown", "Markdown"),
        Form::LinkDomain => ("Solo el dominio", "Domain only", "仅域名", "僅域名"),
        Form::LinkTitled => ("Con su título", "With its title", "带标题", "帶標題"),
        Form::CodeOneLine => (
            "Sin saltos de línea",
            "Without line breaks",
            "移除换行",
            "移除換行",
        ),
        Form::CodeBlock => (
            "Bloque Markdown",
            "Markdown block",
            "Markdown 代码块",
            "Markdown 程式碼塊",
        ),
        Form::CodeDedented => (
            "Sin indentación",
            "Without indentation",
            "移除缩进",
            "移除縮進",
        ),
        Form::TokenHeader => ("Como cabecera", "As a header", "请求头", "請求頭"),
        Form::TokenClaims => ("Su contenido", "Its contents", "令牌内容", "令牌內容"),
        Form::TokenCurl => ("Como curl", "As curl", "curl 命令", "curl 命令"),
        Form::ImageJpeg => ("Como JPEG", "As JPEG", "JPEG 图片", "JPEG 圖片"),
        Form::ImageOcr => (
            "El texto que leyó",
            "The text it read",
            "识别出的文本",
            "識別出的文字",
        ),
        Form::Path => ("Su ruta", "Its path", "文件路径", "檔案路徑"),
        Form::FileName => ("Su nombre", "Its name", "文件名", "檔案名"),
        Form::TextQuote => ("Como cita", "As a quote", "引用", "引用"),
        Form::TextUpper => ("TODO EN MAYÚSCULAS", "ALL CAPS", "全部大写", "全部大寫"),
        Form::TextLower => (
            "todo en minúsculas",
            "all lowercase",
            "全部小写",
            "全部小寫",
        ),
    }
}

pub const AS_IS: &str = "as-is";

pub fn shorthand_of(form: Form) -> Option<&'static str> {
    match form {
        Form::ColorHex => Some("hex"),
        Form::ColorRgb => Some("rgb"),
        Form::ColorHsl => Some("hsl"),
        Form::ColorName => Some(crate::say::pick("nombre", "name", "名称", "名稱")),
        _ => None,
    }
}

pub fn as_is_label(kind: Option<Kind>) -> &'static str {
    let (es, en, zh, zh_hant) = match kind {
        Some(Kind::Token) => ("El token", "The token", "原始令牌", "原始令牌"),
        Some(Kind::File) | Some(Kind::Folder) => ("El archivo", "The file", "原始文件", "原始檔案"),
        Some(Kind::Image) => ("La imagen", "The image", "原始图片", "原始圖片"),
        Some(Kind::Link) => ("El enlace", "The link", "原始链接", "原始連結"),
        _ => ("Tal cual", "As it is", "按原样", "按原樣"),
    };
    crate::say::pick(es, en, zh, zh_hant)
}

pub fn form_of(key: &str) -> Option<Form> {
    Form::ALL.into_iter().find(|form| form.as_str() == key)
}

pub fn chips_of(facets: &[Facet], selected: &[String]) -> Vec<Chip> {
    let mut kinds: Vec<&Facet> = facets.iter().filter(|facet| facet.count > 0).collect();
    kinds.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then(a.kind.as_str().cmp(b.kind.as_str()))
    });
    kinds
        .into_iter()
        .map(|facet| {
            let key = facet.kind.as_str();
            chip(
                key,
                label_of(Some(facet.kind)),
                facet.count,
                selected.iter().any(|one| one == key),
            )
        })
        .collect()
}

fn chip(key: &str, label: &str, count: i64, selected: bool) -> Chip {
    let of_kind = cp_core::kind::Kind::from_name(key)
        .map(|kind| crate::layout::layout_for(&[kind]))
        .unwrap_or(crate::layout::Layout::Everything);
    Chip {
        key: key.into(),
        label: label.into(),
        count: compact(count).into(),
        selected,
        has_ways: !crate::ways::ways_of(of_kind).is_empty(),
    }
}

pub fn compact(count: i64) -> String {
    compact_in(crate::say::current(), count)
}

fn compact_in(language: Language, count: i64) -> String {
    if language == Language::TraditionalChinese && count >= 10_000 {
        let (value, unit) = if count >= 100_000_000 {
            (count as f64 / 100_000_000.0, "億")
        } else {
            (count as f64 / 10_000.0, "萬")
        };
        return format!("{}{unit}", format!("{value:.1}").trim_end_matches(".0"));
    }
    if language == Language::Chinese && count >= 10_000 {
        let (value, unit) = if count >= 100_000_000 {
            (count as f64 / 100_000_000.0, "亿")
        } else {
            (count as f64 / 10_000.0, "万")
        };
        return format!("{}{unit}", format!("{value:.1}").trim_end_matches(".0"));
    }
    if count >= 10_000 {
        format!("{}k", count / 1_000)
    } else if count >= 1_000 {
        format!("{:.1}k", count as f64 / 1_000.0)
    } else {
        count.to_string()
    }
}

const SHOWN_QUERY: usize = 24;

pub fn empty_of(query: &str, pinned: bool, kinds: bool) -> (String, String) {
    empty_in(crate::say::current(), query, pinned, kinds)
}

fn empty_in(
    language: impl Into<Language> + Copy,
    query: &str,
    pinned: bool,
    kinds: bool,
) -> (String, String) {
    let language = language.into();
    let say = |es: &'static str, en: &'static str, zh: &'static str, zh_hant: &'static str| {
        crate::say::pick_in(language, es, en, zh, zh_hant).to_owned()
    };
    let query = query.trim();
    if query.is_empty() {
        return match (pinned, kinds) {
            (true, _) => (
                say(
                    "No hay nada anclado",
                    "Nothing is pinned",
                    "还没有固定内容",
                    "還沒有固定內容",
                ),
                say(
                    "Ancla lo que uses seguido y se queda a mano",
                    "Pin what you use often and it stays within reach",
                    "固定常用内容，方便随时取用",
                    "固定常用內容，方便隨時取用",
                ),
            ),
            (false, true) => (
                say(
                    "No hay nada de este tipo",
                    "Nothing of this kind",
                    "没有此类型的内容",
                    "沒有此類型的內容",
                ),
                say(
                    "Quita el filtro para ver todo",
                    "Drop the filter to see everything",
                    "移除筛选条件以查看全部内容",
                    "移除篩選條件以查看全部內容",
                ),
            ),
            (false, false) => (
                say(
                    "Todavía no hay nada",
                    "Nothing here yet",
                    "这里还没有内容",
                    "這裡還沒有內容",
                ),
                say(
                    "Lo que copies aparece aquí",
                    "What you copy shows up here",
                    "复制的内容会出现在这里",
                    "複製的內容會出現在這裡",
                ),
            ),
        };
    }
    let shown = shorten(query);
    let asked = crate::say::pick_in(
        language,
        "Nada coincide con «{}»",
        "Nothing matches “{}”",
        "没有与“{}”匹配的内容",
        "沒有與「{}」匹配的內容",
    )
    .replace("{}", &shown);
    if !query.chars().any(char::is_alphanumeric) {
        return (
            asked,
            say(
                "La búsqueda va por palabras: los signos solos no se buscan",
                "Search goes by words: punctuation alone is not searched",
                "搜索按文字匹配，无法仅搜索标点符号",
                "搜尋按文字匹配，無法僅搜尋標點符號",
            ),
        );
    }
    if pinned || kinds {
        (
            asked,
            say(
                "Prueba con menos letras o quita el filtro",
                "Try fewer letters, or drop the filter",
                "尝试缩短关键词，或移除筛选条件",
                "嘗試縮短關鍵詞，或移除篩選條件",
            ),
        )
    } else {
        (
            asked,
            say(
                "Prueba con menos letras",
                "Try fewer letters",
                "尝试缩短关键词",
                "嘗試縮短關鍵詞",
            ),
        )
    }
}

fn shorten(query: &str) -> String {
    if query.chars().count() <= SHOWN_QUERY {
        return query.to_owned();
    }
    let kept: String = query.chars().take(SHOWN_QUERY).collect();
    format!("{}…", kept.trim_end())
}

pub fn count_text(count: i64) -> String {
    count_in(crate::say::current(), count)
}

fn count_in(language: impl Into<Language>, count: i64) -> String {
    match (count, language.into()) {
        (0, Language::Spanish) => "sin elementos".into(),
        (0, Language::English) => "nothing kept".into(),
        (0, Language::TraditionalChinese) => "沒有紀錄".into(),
        (0, Language::Chinese) => "没有记录".into(),
        (1, Language::Spanish) => "1 elemento".into(),
        (1, Language::English) => "1 item".into(),
        (n, Language::TraditionalChinese) => format!("{n} 條紀錄"),
        (n, Language::Chinese) => format!("{n} 条记录"),
        (n, Language::Spanish) => format!("{n} elementos"),
        (n, Language::English) => format!("{n} items"),
    }
}

const FOOTER_ES: &str = if cfg!(target_os = "macos") {
    "pegar · ⌥⏎: más formas"
} else {
    "pegar · alt+enter: más formas"
};
const FOOTER_EN: &str = if cfg!(target_os = "macos") {
    "paste · ⌥⏎: more forms"
} else {
    "paste · alt+enter: more forms"
};

const FOOTER_ZH: &str = if cfg!(target_os = "macos") {
    "粘贴 · ⌥⏎：更多格式"
} else {
    "粘贴 · Alt+Enter：更多格式"
};

const FOOTER_ZH_HANT: &str = if cfg!(target_os = "macos") {
    "貼上 · ⌥⏎：更多格式"
} else {
    "貼上 · Alt+Enter：更多格式"
};

pub fn dress_words(ui: &crate::Panel) {
    use slint::ComponentHandle;
    let words = ui.global::<crate::Words>();
    words.set_hint(
        crate::say::pick(
            "Busca o filtra con #",
            "Search, or filter with #",
            "搜索，或用 # 筛选",
            "搜尋，或用 # 篩選",
        )
        .into(),
    );
    words.set_footer(crate::say::pick(FOOTER_ES, FOOTER_EN, FOOTER_ZH, FOOTER_ZH_HANT).into());
    words.set_sheet_footer(
        crate::say::pick(
            "↑↓ elegir · 1-9 · ⏎ pegar · esc",
            "↑↓ choose · 1-9 · ⏎ paste · esc",
            "↑↓ 选择 · 1-9 · ⏎ 粘贴 · Esc 关闭",
            "↑↓ 選擇 · 1-9 · ⏎ 貼上 · Esc 關閉",
        )
        .into(),
    );
    words.set_paste_as(
        crate::say::pick("pegar como", "paste as", "选择粘贴格式", "選擇貼上格式").into(),
    );
    words.set_paste_it(crate::say::pick("Pegar", "Paste", "粘贴", "貼上").into());
    words.set_paste_plain(crate::say::pick("Plano", "Plain", "纯文本", "純文字").into());
    words.set_paste_as_short(
        crate::say::pick("Pegar como", "Paste as", "选择粘贴格式", "選擇貼上格式").into(),
    );
    words.set_open_it(crate::say::pick("abrir", "open", "打开", "打開").into());
    words.set_name_it(crate::say::pick("poner nombre", "give it a name", "命名", "命名").into());
    words.set_name_room(i32::try_from(NAME_ROOM).unwrap_or(i32::MAX));
    words.set_update_take(crate::say::pick("Actualizar", "Update", "更新", "更新").into());
    words.set_update_later(crate::say::pick("Ahora no", "Not now", "暂时不要", "暫時不要").into());
    words.set_copy_it(
        crate::say::pick(
            "copiar sin pegar",
            "copy without pasting",
            "仅复制，不粘贴",
            "僅複製，不貼上",
        )
        .into(),
    );
    words.set_pin(crate::say::pick("anclar", "pin", "固定", "固定").into());
    words.set_unpin(crate::say::pick("desanclar", "unpin", "取消固定", "取消固定").into());
    words.set_remove(crate::say::pick("borrar", "delete", "删除", "刪除").into());
    words.set_empty_it(crate::emptying::asks(crate::say::current()).into());
    words.set_one_kind(crate::say::pick("uno", "one", "单类型", "單類型").into());
    words.set_many_kinds(crate::say::pick("varios", "many", "多类型", "多類型").into());
}

#[cfg(test)]
#[path = "view_test.rs"]
mod tests;
