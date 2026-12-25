use crate::age::age_text;
use crate::say::{Language, Text};
use crate::{Card, Chip};
use cp_core::kind::Kind;
use cp_core::language::KindMatch;
use cp_core::paste_as::Form;
use cp_core::search::Excerpt;
use cp_core::token::Claims;
use cp_core::words::{details, forms, kinds, numbers, panel};
use cp_store::{Facet, FoundIn, Listed, Snippet};

pub type MetaOfOne = std::collections::HashMap<String, String>;

const LEAD: usize = 30;
const PER_LINE: usize = if cfg!(target_os = "macos") { 57 } else { 53 };
const SHUT: i32 = 2;
const OPEN_AT_MOST: i32 = 7;

pub fn lines_of(text: &str) -> i32 {
    let wanted = text
        .lines()
        .map(|line| line.chars().count().div_ceil(PER_LINE).max(1) as i32)
        .sum::<i32>();
    wanted.clamp(SHUT, OPEN_AT_MOST)
}

pub fn shown_snippet(row: &Listed) -> Option<&Snippet> {
    row.snippet
        .as_ref()
        .filter(|snippet| matches!(snippet.found_in, FoundIn::Text | FoundIn::Ocr))
}

pub fn was_found(row: &Listed) -> bool {
    shown_snippet(row).is_some_and(|snippet| snippet.excerpt.segments.iter().any(|one| one.matched))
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

pub fn badge_of(claims: Option<&Claims>, meta: Option<&MetaOfOne>, now: i64) -> String {
    if let Some(said) = private_badge(meta, now, crate::private::held()) {
        return said;
    }
    if claims.is_some() {
        "JWT".to_owned()
    } else {
        String::new()
    }
}

pub fn private_badge(
    meta: Option<&MetaOfOne>,
    now: i64,
    span: cp_config::PrivateFor,
) -> Option<String> {
    let meta = meta?;
    meta.get(cp_store::PRIVATE)?;
    let language = crate::say::current();
    if span == cp_config::PrivateFor::UntilClosed && meta.contains_key(cp_store::PRIVATE_WINDOW) {
        return Some(language.say(panel::PRIVATE_UNTIL_CLOSED).to_owned());
    }
    let Some(lasts) = span.lasts_ms() else {
        return Some(language.say(panel::PRIVATE_MARK).to_owned());
    };
    let left = private_left(Some(meta), now, lasts)?;
    Some(language.fill(
        panel::PRIVATE_LEFT,
        &[("left", &crate::age::span_in(language, left))],
    ))
}

pub fn private_left(meta: Option<&MetaOfOne>, now: i64, lasts: i64) -> Option<i64> {
    let since = meta?.get(cp_store::PRIVATE)?;
    let since = since.parse::<i64>().unwrap_or(i64::MIN / 2);
    Some((since + lasts - now).max(0))
}

pub fn alert_of(row: &Listed, claims: Option<&Claims>, now: i64) -> &'static str {
    if row.broken_since.is_some() {
        return crate::say::say(panel::NOT_FOUND);
    }
    let stale = claims
        .and_then(|claims| claims.expired_by(now / 1_000))
        .unwrap_or(false);
    if stale {
        crate::say::say(panel::EXPIRED)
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
    let files_said = files_said_of(crate::say::current(), row);
    let (clock, measures) = if files_said.is_empty() {
        crate::media::said_in(meta)
    } else {
        (String::new(), files_said.clone())
    };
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
    let (lead, hit, tail) = match shown_snippet(row) {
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
    let (under_picture, under_size) = if !files_said.is_empty() || measures.is_empty() {
        (headline.clone(), String::new())
    } else if row.kind == Some(Kind::Image) && row.files.is_some() {
        (headline.clone(), measures.clone())
    } else {
        (measures.clone(), String::new())
    };
    let source = row.app.clone().unwrap_or_default();
    let times = if row.paste_count > 1 {
        row.paste_count.to_string()
    } else {
        String::new()
    };
    let face = face_for(row, row.thumb_path.is_some(), most);
    let (line_one, line_two) = crate::face::opening_of(&body);
    let mixed_aside = match row.kind {
        _ if !files_said.is_empty() => files_said.clone(),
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
    let said = token.clone();
    let mut card = Card {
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
        tags: tags_said(meta).into(),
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
        under_picture: under_picture.into(),
        under_size: under_size.into(),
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
        folder_said: if files_said.is_empty() {
            crate::folder::said_in(meta, crate::say::current())
        } else {
            files_said.clone()
        }
        .into(),
        files_badge: files_badge_of(row).into(),
        files_show: files_in(row)
            .map(|count| crate::spread::show_said(crate::say::current(), count))
            .unwrap_or_default()
            .into(),
        files_count: files_in(row)
            .and_then(|count| i32::try_from(count).ok())
            .unwrap_or(0),
        files_said: files_said.into(),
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
        badge: badge_of(claims.as_ref(), meta, now).into(),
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
        spoken: Default::default(),
    };
    card.spoken = crate::app::spoken::of(&card, &said).into();
    card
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
    if let Some(count) = files_in(row) {
        let body = crate::spread::grid_px(usize::try_from(count).unwrap_or(usize::MAX));
        return if row.broken_since.is_some() {
            crate::face::open_lost_px(body)
        } else {
            crate::face::open_px(body)
        };
    }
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
    let many = files_said_of(crate::say::current(), row);
    if !many.is_empty() {
        return many;
    }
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

pub fn files_in(row: &Listed) -> Option<i64> {
    let holds_files = matches!(
        row.kind,
        Some(Kind::File | Kind::Folder | Kind::Image | Kind::Video | Kind::Audio)
    );
    row.files.filter(|count| holds_files && *count > 1)
}

pub fn files_said_of(language: Language, row: &Listed) -> String {
    files_in(row)
        .map(|count| language.count(details::FILES, count, &[]))
        .unwrap_or_default()
}

pub fn files_badge_of(row: &Listed) -> String {
    files_in(row)
        .map(|count| format!("+{}", count - 1))
        .unwrap_or_default()
}

fn more_than_shown(language: Language, row: &Listed) -> String {
    let lines = row.preview.lines().count();
    if lines <= 1 || says_nothing(row) {
        return String::new();
    }
    let rest = lines - 1;
    language.fill(details::MORE_THAN_SHOWN, &[("rest", &rest)])
}

pub const NAME_ROOM: usize = 80;

pub fn name_worth_keeping(said: &str) -> Option<String> {
    use unicode_segmentation::UnicodeSegmentation;
    let whole = said.split_whitespace().collect::<Vec<_>>().join(" ");
    let name: String = whole.graphemes(true).take(NAME_ROOM).collect();
    (!name.is_empty()).then_some(name)
}

pub fn tags_said(meta: Option<&MetaOfOne>) -> String {
    meta.map(cp_store::tags_from)
        .unwrap_or_default()
        .iter()
        .map(|tag| format!("#{tag}"))
        .collect::<Vec<_>>()
        .join(" ")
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
    match shown_snippet(row) {
        Some(snippet) => snippet.excerpt.plain(),
        None if says_nothing(row) => nothing_visible_in(crate::say::current()).to_owned(),
        None => row.preview.clone(),
    }
}

pub fn nothing_visible_in(language: Language) -> &'static str {
    language.say(details::NOTHING_VISIBLE)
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
    shown_snippet(row).is_none()
        && !matches!(
            row.kind,
            Some(Kind::Image | Kind::File | Kind::Folder | Kind::Audio | Kind::Video)
        )
        && row.preview.chars().count() < cp_store::PREVIEW_CHARS
        && !has_visible_text(&row.preview)
}

pub fn label_of(kind: Option<Kind>) -> &'static str {
    crate::say::say(kind_text(kind))
}

fn kind_text(kind: Option<Kind>) -> Text {
    match kind {
        Some(Kind::Text) | None => kinds::TEXT,
        Some(Kind::Code) => kinds::CODE,
        Some(Kind::Json) => kinds::JSON,
        Some(Kind::Link) => kinds::LINK,
        Some(Kind::Email) => kinds::EMAIL,
        Some(Kind::Phone) => kinds::PHONE,
        Some(Kind::Color) => kinds::COLOR,
        Some(Kind::Ip) => kinds::IP,
        Some(Kind::Uuid) => kinds::UUID,
        Some(Kind::Image) => kinds::IMAGE,
        Some(Kind::File) => kinds::FILE,
        Some(Kind::Folder) => kinds::FOLDER,
        Some(Kind::Audio) => kinds::AUDIO,
        Some(Kind::Video) => kinds::VIDEO,
        Some(Kind::Token) => kinds::TOKEN,
    }
}

#[cfg(test)]
pub fn kind_from_word(word: &str) -> Option<Kind> {
    match hash_of(word, &[]) {
        Hash::Kind(kind) => Some(kind),
        Hash::Tag(_) | Hash::Kept | Hash::Dropped | Hash::Unknown => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Hash {
    Kind(Kind),
    Tag(String),
    Kept,
    Dropped,
    Unknown,
}

fn tag_named(word: &str, known: &[String]) -> Option<String> {
    if let Some(tag) = known.iter().find(|one| cp_store::same_tag(one, word)) {
        return Some(tag.clone());
    }
    let mut starting = starting_with(word, known);
    match (starting.next(), starting.next()) {
        (Some(only), None) => Some(only.clone()),
        _ => None,
    }
}

fn starting_with<'a>(word: &str, known: &'a [String]) -> impl Iterator<Item = &'a String> {
    let wanted = cp_store::key_of(word);
    let some = wanted.len() > cp_store::TAG.len();
    known
        .iter()
        .filter(move |one| some && cp_store::key_of(one).starts_with(&wanted))
}

fn tags_starting(word: &str, known: &[String]) -> usize {
    starting_with(word, known).count()
}

pub const TAG_CHIP: char = '#';

pub fn tag_chip(tag: &str) -> String {
    format!("{TAG_CHIP}{tag}")
}

pub fn chip_tag(key: &str) -> Option<&str> {
    key.strip_prefix(TAG_CHIP)
}

pub fn tag_refused(said: &str) -> bool {
    cp_store::tag_refused(said)
}

fn hash_of(word: &str, known: &[String]) -> Hash {
    let folded = cp_core::language::folded(word);
    if starts_a_color(&folded) {
        return Hash::Kept;
    }
    let matched = cp_core::language::kind_matching(&folded);
    let named = match matched {
        KindMatch::Named(name) => Kind::from_name(name),
        KindMatch::Several | KindMatch::Nothing => Kind::from_name(&folded),
    };
    if let Some(kind) = named {
        return Hash::Kind(kind);
    }
    if let Some(tag) = tag_named(word, known) {
        return Hash::Tag(tag);
    }
    if tags_starting(word, known) > 1 {
        return Hash::Dropped;
    }
    if !folded.chars().all(char::is_alphabetic) || not_a_kind(&folded) {
        return Hash::Kept;
    }
    if matched == KindMatch::Several {
        Hash::Dropped
    } else {
        Hash::Unknown
    }
}

fn not_a_kind(folded: &str) -> bool {
    matches!(folded.len(), 3 | 4 | 6 | 8) && folded.chars().all(|c| c.is_ascii_hexdigit())
}

fn starts_a_color(folded: &str) -> bool {
    cp_store::query::COLORS
        .iter()
        .any(|(color, _)| color.starts_with(folded))
}

fn hashed<'a>(token: &'a str, known: &[String]) -> Option<(&'a str, Hash)> {
    let word = token.strip_prefix('#')?;
    (!word.is_empty()).then(|| (word, hash_of(word, known)))
}

#[cfg(test)]
pub fn harvest(query: &str) -> (Vec<String>, String) {
    harvest_in(query, &[])
}

pub fn harvest_in(query: &str, known: &[String]) -> (Vec<String>, String) {
    let still_typing = !query.ends_with(char::is_whitespace);
    let tokens: Vec<&str> = query.split_whitespace().collect();
    let mut taken = Vec::new();
    let mut kept = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        let last = at + 1 == tokens.len();
        match hashed(token, known) {
            Some((_, Hash::Kind(kind))) if !(last && still_typing) => {
                taken.push(kind.as_str().to_owned());
            }
            Some((_, Hash::Tag(tag))) if !(last && still_typing) => taken.push(tag_chip(&tag)),
            _ => kept.push(*token),
        }
    }
    let mut rest = kept.join(" ");
    if !rest.is_empty() && !still_typing {
        rest.push(' ');
    }
    (taken, rest)
}

#[cfg(test)]
pub fn sweeten(query: &str) -> String {
    sweeten_in(query, &[])
}

pub fn sweeten_in(query: &str, known: &[String]) -> String {
    let spaced = query.ends_with(char::is_whitespace);
    let sweet = query
        .split_whitespace()
        .filter_map(|token| {
            let (sign, rest) = match token.strip_prefix('-') {
                Some(rest) => ("-", rest),
                None => ("", token),
            };
            match hashed(rest, known) {
                Some((_, Hash::Kind(kind))) => Some(format!("{sign}k:{}", kind.as_str())),
                Some((_, Hash::Tag(tag))) if sign.is_empty() => Some(format!("tag:{tag}")),
                Some((_, Hash::Tag(_))) => None,
                Some((_, Hash::Dropped | Hash::Unknown)) => None,
                Some((_, Hash::Kept)) | None => Some(token.to_owned()),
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

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KindHint {
    pub said: String,
    pub ready: bool,
}

pub fn kind_hint(query: &str, known: &[String]) -> KindHint {
    kind_hint_in(crate::say::current(), query, known)
}

fn kind_hint_in(language: Language, query: &str, known: &[String]) -> KindHint {
    let typing = !query.ends_with(char::is_whitespace);
    let last = query
        .split_whitespace()
        .last()
        .and_then(|token| hashed(token, known));
    match last {
        Some((_, Hash::Kind(kind))) if typing => {
            let label = language.say(kind_text(Some(kind)));
            return KindHint {
                said: language.fill(panel::KIND_SUGGEST, &[("kind", &label)]),
                ready: true,
            };
        }
        Some((_, Hash::Tag(tag))) if typing => {
            return KindHint {
                said: language.fill(panel::KIND_SUGGEST, &[("kind", &tag_chip(&tag))]),
                ready: true,
            };
        }
        _ => {}
    }
    let unknown = query.split_whitespace().find_map(|token| {
        match hashed(token.strip_prefix('-').unwrap_or(token), known) {
            Some((word, Hash::Unknown)) => Some(word),
            _ => None,
        }
    });
    match unknown {
        Some(word) => KindHint {
            said: language.fill(panel::KIND_UNKNOWN, &[("name", &shorten(word))]),
            ready: false,
        },
        None => KindHint::default(),
    }
}

pub fn label_of_form(form: Form) -> &'static str {
    crate::say::say(form_text(form))
}

fn form_text(form: Form) -> Text {
    match form {
        Form::PlainText => forms::PLAIN_TEXT,
        Form::Markdown => forms::MARKDOWN,
        Form::JsonPretty => forms::JSON_PRETTY,
        Form::JsonMinified => forms::JSON_MINIFIED,
        Form::JsonKeys => forms::JSON_KEYS,
        Form::JsonTable => forms::JSON_TABLE,
        Form::ColorHex => forms::COLOR_HEX,
        Form::ColorRgb => forms::COLOR_RGB,
        Form::ColorHsl => forms::COLOR_HSL,
        Form::ColorName => forms::COLOR_NAME,
        Form::LinkMarkdown => forms::LINK_MARKDOWN,
        Form::LinkDomain => forms::LINK_DOMAIN,
        Form::LinkTitled => forms::LINK_TITLED,
        Form::CodeOneLine => forms::CODE_ONE_LINE,
        Form::CodeBlock => forms::CODE_BLOCK,
        Form::CodeDedented => forms::CODE_DEDENTED,
        Form::TokenHeader => forms::TOKEN_HEADER,
        Form::TokenClaims => forms::TOKEN_CLAIMS,
        Form::TokenCurl => forms::TOKEN_CURL,
        Form::ImageJpeg => forms::IMAGE_JPEG,
        Form::ImageOcr => forms::IMAGE_OCR,
        Form::Path => forms::PATH,
        Form::FileName => forms::FILE_NAME,
        Form::TextQuote => forms::TEXT_QUOTE,
        Form::TextUpper => forms::TEXT_UPPER,
        Form::TextLower => forms::TEXT_LOWER,
    }
}

pub const AS_IS: &str = "as-is";

pub fn shorthand_of(form: Form) -> Option<&'static str> {
    match form {
        Form::ColorHex => Some("hex"),
        Form::ColorRgb => Some("rgb"),
        Form::ColorHsl => Some("hsl"),
        Form::ColorName => Some(crate::say::say(forms::SHORTHAND_NAME)),
        _ => None,
    }
}

pub fn as_is_label(kind: Option<Kind>) -> &'static str {
    crate::say::say(match kind {
        Some(Kind::Token) => kinds::AS_IS_TOKEN,
        Some(Kind::File) | Some(Kind::Folder) => kinds::AS_IS_FILE,
        Some(Kind::Image) => kinds::AS_IS_IMAGE,
        Some(Kind::Link) => kinds::AS_IS_LINK,
        _ => kinds::AS_IS_OTHER,
    })
}

pub fn form_of(key: &str) -> Option<Form> {
    Form::ALL.into_iter().find(|form| form.as_str() == key)
}

pub fn chips_with_tags(
    facets: &[Facet],
    tags: &[cp_store::TagCount],
    selected: &[String],
    chips: &crate::kept::Chips,
) -> Vec<Chip> {
    let shown = |key: &str| !chips.hidden.iter().any(|hid| same_chip(hid, key));
    let mut kinds: Vec<Chip> = chips_of(facets, selected)
        .into_iter()
        .filter(|chip| shown(&chip.key))
        .collect();
    let mut own: Vec<Chip> = tags
        .iter()
        .filter(|one| one.count > 0)
        .map(|one| {
            let key = tag_chip(&one.tag);
            Chip {
                own: true,
                first_own: false,
                selected: selected.iter().any(|picked| same_chip(picked, &key)),
                label: key.as_str().into(),
                key: key.into(),
                count: compact(one.count).into(),
                has_ways: false,
            }
        })
        .filter(|chip| shown(&chip.key))
        .collect();
    if chips.by_hand {
        by_hand(&mut kinds, &chips.order);
        by_hand(&mut own, &chips.order);
    }
    if let (false, Some(first)) = (kinds.is_empty(), own.first_mut()) {
        first.first_own = true;
    }
    kinds.extend(own);
    kinds
}

pub fn same_chip(one: &str, other: &str) -> bool {
    match (chip_tag(one), chip_tag(other)) {
        (Some(one), Some(other)) => cp_store::same_tag(one, other),
        (None, None) => one == other,
        _ => false,
    }
}

fn by_hand(chips: &mut [Chip], order: &[String]) {
    chips.sort_by_key(|chip| {
        order
            .iter()
            .position(|one| same_chip(one, &chip.key))
            .unwrap_or(usize::MAX)
    });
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
        own: false,
        first_own: false,
    }
}

pub fn compact(count: i64) -> String {
    compact_in(crate::say::current(), count)
}

fn compact_in(language: Language, count: i64) -> String {
    let size = language
        .say(numbers::GROUP_SIZE)
        .trim()
        .parse::<i64>()
        .unwrap_or(1_000)
        .max(2);
    let units: Vec<&str> = language
        .say(numbers::GROUP_UNITS)
        .split(',')
        .map(str::trim)
        .filter(|one| !one.is_empty())
        .collect();
    let mut step = 1i64;
    let mut unit = None;
    for one in &units {
        match step.checked_mul(size) {
            Some(next) if count >= next => {
                step = next;
                unit = Some(*one);
            }
            _ => break,
        }
    }
    let Some(unit) = unit else {
        return count.to_string();
    };
    let decimals_below = language
        .say(numbers::DECIMALS_BELOW)
        .trim()
        .parse::<i64>()
        .unwrap_or(10)
        .max(1);
    let value = if count / step >= decimals_below {
        (count / step).to_string()
    } else {
        let tenths = i128::from(count) * 10 / i128::from(step);
        match tenths % 10 {
            0 => (tenths / 10).to_string(),
            tenth => format!("{}.{tenth}", tenths / 10),
        }
    };
    language.fill(numbers::COMPACT, &[("value", &value), ("unit", &unit)])
}

const SHOWN_QUERY: usize = 24;

pub fn empty_of(query: &str, pinned: bool, kinds: bool) -> (String, String) {
    empty_in(crate::say::current(), query, pinned, kinds)
}

fn empty_in(language: Language, query: &str, pinned: bool, kinds: bool) -> (String, String) {
    let say = |text: Text| language.say(text).to_owned();
    let query = query.trim();
    if query.is_empty() {
        return match (pinned, kinds) {
            (true, _) => (say(panel::NOTHING_PINNED), say(panel::PIN_HINT)),
            (false, true) => (say(panel::NOTHING_OF_KIND), say(panel::DROP_FILTER)),
            (false, false) => (say(panel::NOTHING_YET), say(panel::COPY_HINT)),
        };
    }
    let asked = language.fill(panel::NO_MATCH, &[("query", &shorten(query))]);
    if !query.chars().any(char::is_alphanumeric) {
        return (asked, say(panel::SEARCH_BY_WORDS));
    }
    if pinned || kinds {
        (asked, say(panel::TRY_FEWER_OR_DROP))
    } else {
        (asked, say(panel::TRY_FEWER))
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

fn count_in(language: Language, count: i64) -> String {
    language.count(panel::ITEMS, count, &[])
}

pub fn dress_words(ui: &crate::Panel) {
    use crate::say::say;
    use slint::ComponentHandle;
    let words = ui.global::<crate::Words>();
    let footer = if cfg!(target_os = "macos") {
        panel::FOOTER_MAC
    } else {
        panel::FOOTER
    };
    words.set_hint(say(panel::HINT).into());
    words.set_footer(say(footer).into());
    words.set_sheet_footer(say(panel::SHEET_FOOTER).into());
    words.set_empty_footer(say(panel::EMPTY_FOOTER).into());
    words.set_empty_sure_footer(say(panel::EMPTY_SURE_FOOTER).into());
    words.set_paste_as(say(panel::PASTE_AS).into());
    words.set_paste_it(say(panel::PASTE_IT).into());
    words.set_paste_plain(say(panel::PASTE_PLAIN).into());
    words.set_paste_as_short(say(panel::PASTE_AS_SHORT).into());
    words.set_open_it(say(panel::OPEN_IT).into());
    words.set_name_it(say(panel::NAME_IT).into());
    words.set_name_room(i32::try_from(NAME_ROOM).unwrap_or(i32::MAX));
    words.set_tag_it(say(panel::TAG_IT).into());
    words.set_tags_footer(say(panel::TAGS_FOOTER).into());
    words.set_tags_title(say(panel::TAGS_TITLE).into());
    words.set_tags_hint(say(panel::TAGS_HINT).into());
    words.set_tags_mine(say(panel::TAGS_MINE).into());
    words.set_tags_made(say(panel::TAGS_MADE).into());
    words.set_update_take(say(panel::UPDATE_TAKE).into());
    words.set_update_later(say(panel::UPDATE_LATER).into());
    words.set_copy_it(say(panel::COPY_IT).into());
    words.set_pin(say(panel::PIN).into());
    words.set_unpin(say(panel::UNPIN).into());
    words.set_remove(say(panel::REMOVE).into());
    words.set_empty_it(crate::emptying::asks(crate::say::current()).into());
    words.set_marked_state(say(panel::MARKED_STATE).into());
    words.set_tag_on_state(say(panel::TAG_ON_STATE).into());
    words.set_open_settings(say(panel::OPEN_SETTINGS).into());
    words.set_clear_filters(say(panel::CLEAR_FILTERS).into());
    words.set_only_pinned(say(panel::ONLY_PINNED).into());
    words.set_add_kinds(say(panel::ADD_KINDS).into());
    words.set_change_view(say(panel::CHANGE_VIEW).into());
    crate::app::spoken::wire(&words);
    words.set_open_card(say(panel::OPEN_CARD).into());
    words.set_widen_it(say(panel::WIDEN_IT).into());
    words.set_close_card(say(panel::CLOSE_CARD).into());
    words.set_back(say(panel::BACK).into());
    words.set_previous(say(panel::PREVIOUS).into());
    words.set_next(say(panel::NEXT).into());
    words.set_footer_open(say(panel::FOOTER_OPEN).into());
    words.set_footer_spread(say(panel::FOOTER_SPREAD).into());
    words.set_spot_copy(say(panel::SPOT_COPY).into());
    words.set_spot_drop(say(panel::SPOT_DROP).into());
    words.set_spot_mark(say(panel::SPOT_MARK).into());
    words.set_footer_big(say(panel::FOOTER_BIG).into());
}

#[cfg(test)]
#[path = "view_test.rs"]
mod tests;
