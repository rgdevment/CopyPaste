use crate::placing::Area;
use crate::say::Language;
use cp_core::kind::Kind;
use cp_core::words::panel;
use std::time::Duration;

pub const RESTS: Duration = Duration::from_millis(250);
pub const MOST_CHARS: usize = 4_000;
const SHUT_CHARS_PER_LINE: usize = crate::face::WORDS_PER_LINE;
const GAP: f64 = 8.0;
const EDGE: f64 = 8.0;
const TAIL_ROOM: f64 = 24.0;

pub fn worth(kind: Option<Kind>, text: &str, shut_lines: i32) -> bool {
    if !matches!(kind, None | Some(Kind::Text | Kind::Code | Kind::Json)) {
        return false;
    }
    let said = text.trim();
    let shut = usize::try_from(shut_lines.max(1)).unwrap_or(1);
    said.lines().count() > shut || said.chars().count() > SHUT_CHARS_PER_LINE * shut
}

pub fn lines_in(text: &str) -> i64 {
    i64::try_from(text.trim().lines().count().max(1)).unwrap_or(i64::MAX)
}

pub fn trimmed(text: &str) -> String {
    let said = text.trim();
    match said.char_indices().nth(MOST_CHARS) {
        Some((cut, _)) => format!("{}…", &said[..cut]),
        None => said.to_owned(),
    }
}

pub fn head_of(language: Language, text: &str) -> String {
    language.count(panel::BUBBLE_LINES, lines_in(text), &[])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pointed {
    Elsewhere,
    Back,
    Still,
}

pub fn pointed(row: i32, marked: i32, was_under: Option<i32>) -> Pointed {
    if row != marked {
        Pointed::Elsewhere
    } else if was_under != Some(row) {
        Pointed::Back
    } else {
        Pointed::Still
    }
}

pub fn left_behind(under: Option<i32>, marked: i32, hovered: i32) -> bool {
    hovered >= 0 && hovered == marked && under != Some(marked)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub tail_left: bool,
    pub tail_y: f64,
}

pub fn stepped(at: (f64, f64), size: (f64, f64), pixels: f64) -> Area {
    Area {
        left: at.0 / pixels,
        top: at.1 / pixels,
        right: (at.0 + size.0) / pixels,
        bottom: (at.1 + size.1) / pixels,
    }
}

pub fn place(panel: Area, card_middle: f64, size: (f64, f64), screen: Area, unit: f64) -> Spot {
    let (width, height) = size;
    let gap = GAP * unit;
    let edge = EDGE * unit;
    let right = panel.right + gap;
    let left = panel.left - gap - width;
    let tail_left = right + width <= screen.right || left < screen.left;
    let x = if tail_left { right } else { left };
    let y = (card_middle - TAIL_ROOM * unit)
        .min(screen.bottom - edge - height)
        .max(screen.top + edge);
    Spot {
        x: x.min(screen.right - width).max(screen.left),
        y,
        tail_left,
        tail_y: (card_middle - y).clamp(0.0, height),
    }
}

#[cfg(test)]
#[path = "bubble_test.rs"]
mod tests;
