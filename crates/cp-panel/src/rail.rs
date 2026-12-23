const SHORTEST: f32 = 30.0;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Standing {
    pub share: f32,
    pub knob: f32,
}

fn knob(visible: f32, whole: f32) -> f32 {
    if whole <= visible || visible <= SHORTEST {
        return 0.0;
    }
    (visible * visible / whole).max(SHORTEST)
}

pub fn rank(tops: &[f32], y: f32) -> f64 {
    let rows = tops.len().saturating_sub(1);
    let Some(at) = tops
        .partition_point(|top| *top <= y)
        .checked_sub(1)
        .filter(|at| *at < rows)
    else {
        return if y <= 0.0 { 0.0 } else { rows as f64 };
    };
    let (top, next) = (f64::from(tops[at]), f64::from(tops[at + 1]));
    at as f64 + (f64::from(y) - top) / (next - top)
}

fn share_at(tops: &[f32], count: usize, visible: f32, top: f32) -> f64 {
    let above = rank(tops, top);
    let below = (count as f64 - rank(tops, top + visible)).max(0.0);
    if above + below <= 0.0 {
        return 0.0;
    }
    above / (above + below)
}

pub fn standing(tops: &[f32], count: usize, visible: f32, top: f32) -> Standing {
    let loaded = tops.len().saturating_sub(1).max(1);
    let whole = tops.last().copied().unwrap_or(0.0) * count.max(loaded) as f32 / loaded as f32;
    Standing {
        share: share_at(tops, count, visible, top) as f32,
        knob: knob(visible, whole),
    }
}

pub fn top_for(tops: &[f32], count: usize, visible: f32, share: f32) -> f32 {
    let last = (tops.last().copied().unwrap_or(0.0) - visible).max(0.0);
    let (mut low, mut high) = (0.0f32, last);
    if share <= 0.0 {
        return 0.0;
    }
    if share_at(tops, count, visible, last) <= f64::from(share) {
        return last;
    }
    for _ in 0..32 {
        let middle = low + (high - low) / 2.0;
        if share_at(tops, count, visible, middle) < f64::from(share) {
            low = middle;
        } else {
            high = middle;
        }
    }
    high
}

pub fn even_standing(whole: f32, visible: f32, top: f32) -> Standing {
    let reach = whole - visible;
    Standing {
        share: if reach > 0.0 {
            (top / reach).clamp(0.0, 1.0)
        } else {
            0.0
        },
        knob: knob(visible, whole),
    }
}

pub fn rows_wanted(count: usize, share: f32, ahead: usize) -> usize {
    ((count as f64 * f64::from(share)).ceil() as usize + ahead).min(count)
}

#[cfg(test)]
#[path = "rail_test.rs"]
mod tests;
