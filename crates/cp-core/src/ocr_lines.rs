#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    Latin,
    Cyrillic,
    Greek,
    Han,
    Kana,
    Hangul,
    Arabic,
    Hebrew,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub area: Area,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unread;

const SHARED: f32 = 0.5;
const ENOUGH_TO_REPLACE: usize = 2;

pub fn script_of(c: char) -> Option<Script> {
    match c as u32 {
        0x0041..=0x005A | 0x0061..=0x007A | 0x00C0..=0x024F | 0x1E00..=0x1EFF => {
            Some(Script::Latin)
        }
        0x0370..=0x03FF | 0x1F00..=0x1FFF => Some(Script::Greek),
        0x0400..=0x052F => Some(Script::Cyrillic),
        0x0590..=0x05FF => Some(Script::Hebrew),
        0x0600..=0x06FF | 0x0750..=0x077F | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF => {
            Some(Script::Arabic)
        }
        0x3040..=0x30FF | 0x31F0..=0x31FF | 0xFF66..=0xFF9F => Some(Script::Kana),
        0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7AF => Some(Script::Hangul),
        0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x3134F => {
            Some(Script::Han)
        }
        _ => None,
    }
}

pub fn scripts_written_in(code: &str) -> &'static [Script] {
    match code {
        "Latn" => &[Script::Latin],
        "Cyrl" => &[Script::Cyrillic],
        "Grek" => &[Script::Greek],
        "Hans" | "Hant" | "Hani" => &[Script::Han],
        "Jpan" => &[Script::Han, Script::Kana],
        "Kore" => &[Script::Hangul, Script::Han],
        "Arab" => &[Script::Arabic],
        "Hebr" => &[Script::Hebrew],
        _ => &[],
    }
}

fn sits_close(c: char) -> bool {
    matches!(script_of(c), Some(Script::Han | Script::Kana))
        || matches!(c as u32, 0x3000..=0x303F | 0xFF01..=0xFF65)
}

pub fn joined_words<'a>(words: impl IntoIterator<Item = &'a str>) -> String {
    let mut text = String::new();
    for word in words.into_iter().map(str::trim).filter(|w| !w.is_empty()) {
        let close = text.chars().next_back().is_some_and(sits_close)
            && word.chars().next().is_some_and(sits_close);
        if !text.is_empty() && !close {
            text.push(' ');
        }
        text.push_str(word);
    }
    text
}

pub fn closed_up(text: &str) -> String {
    joined_words(text.split_whitespace())
}

pub fn written_in(text: &str, own: &[Script]) -> usize {
    text.chars()
        .filter(|&c| script_of(c).is_some_and(|s| own.contains(&s)))
        .count()
}

pub fn letters(lines: &[Line]) -> usize {
    lines
        .iter()
        .map(|line| line.text.chars().filter(|c| c.is_alphanumeric()).count())
        .sum()
}

pub fn middle_height(lines: &[Line]) -> Option<f32> {
    let mut heights: Vec<f32> = lines
        .iter()
        .map(|line| line.area.bottom - line.area.top)
        .filter(|h| *h > 0.0)
        .collect();
    heights.sort_by(f32::total_cmp);
    heights.get(heights.len() / 2).copied()
}

fn shared(a: &Area, b: &Area) -> bool {
    let wide = a.right.min(b.right) - a.left.max(b.left);
    let high = a.bottom.min(b.bottom) - a.top.max(b.top);
    if wide <= 0.0 || high <= 0.0 {
        return false;
    }
    let size = |x: &Area| (x.right - x.left) * (x.bottom - x.top);
    let smaller = size(a).min(size(b));
    smaller > 0.0 && wide * high >= SHARED * smaller
}

pub fn merged(mut base: Vec<Line>, other: Vec<Line>, own: &[Script]) -> Vec<Line> {
    for line in other {
        let found = written_in(&line.text, own);
        let over: Vec<usize> = (0..base.len())
            .filter(|&i| shared(&base[i].area, &line.area))
            .collect();
        if over.is_empty() {
            if found > 0 {
                let at = base
                    .iter()
                    .position(|b| b.area.top > line.area.top)
                    .unwrap_or(base.len());
                base.insert(at, line);
            }
            continue;
        }
        let had: usize = over.iter().map(|&i| written_in(&base[i].text, own)).sum();
        if found >= ENOUGH_TO_REPLACE && found > had {
            let at = over[0];
            for &i in over.iter().rev() {
                base.remove(i);
            }
            base.insert(at, line);
        }
    }
    base
}

pub fn text_of(lines: &[Line]) -> Option<String> {
    let text = joined_words(lines.iter().map(|line| line.text.as_str()));
    (!text.trim().is_empty()).then_some(text)
}

#[cfg(test)]
#[path = "ocr_lines_test.rs"]
mod tests;
