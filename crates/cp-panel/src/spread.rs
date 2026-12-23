use cp_core::kind::Kind;
use cp_core::language::Language;
use cp_core::words::panel;

pub const COLUMNS: usize = 4;
pub const SHOWN_ROWS: usize = 3;
pub const CELL: f32 = 80.0;
pub const CELL_GAP: f32 = 6.0;
pub const PLAIN_FRAME: f32 = 50.0;
pub const BIGGEST_DECODED: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spread {
    pub id: i64,
    pub paths: Vec<String>,
    pub marked: Vec<bool>,
}

impl Spread {
    pub fn of(id: i64, paths: Vec<String>) -> Option<Self> {
        (paths.len() > 1).then(|| Self {
            id,
            marked: vec![false; paths.len()],
            paths,
        })
    }

    pub fn toggle(&mut self, at: usize) -> Option<bool> {
        let mark = self.marked.get_mut(at)?;
        *mark = !*mark;
        Some(*mark)
    }

    pub fn marked_count(&self) -> usize {
        self.marked.iter().filter(|one| **one).count()
    }

    pub fn picked(&self) -> Option<Vec<String>> {
        let marked = self.marked_count();
        if marked == 0 || marked == self.paths.len() {
            return None;
        }
        Some(
            self.paths
                .iter()
                .zip(&self.marked)
                .filter(|(_, marked)| **marked)
                .map(|(path, _)| path.clone())
                .collect(),
        )
    }

    pub fn places_marked(&self) -> Vec<i32> {
        self.places_marked_in(self)
    }

    pub fn places_marked_in(&self, was: &Self) -> Vec<i32> {
        let marked: Vec<&String> = was
            .paths
            .iter()
            .zip(&was.marked)
            .filter(|(_, marked)| **marked)
            .map(|(path, _)| path)
            .collect();
        (0..)
            .zip(&self.paths)
            .filter(|(_, path)| marked.contains(path))
            .map(|(at, _)| at)
            .collect()
    }

    pub fn place_from(&self, was: &Self, chosen: usize) -> i32 {
        let still_before = was
            .paths
            .iter()
            .take(chosen)
            .filter(|path| self.paths.contains(path))
            .count();
        let last = self.paths.len().saturating_sub(1);
        i32::try_from(still_before.min(last)).unwrap_or(0)
    }
}

pub fn picked_for(spread: Option<&Spread>, id: i64) -> Option<Vec<String>> {
    spread.filter(|one| one.id == id).and_then(Spread::picked)
}

pub fn name_of(path: &str) -> String {
    path.trim_end_matches(['\\', '/'])
        .rsplit(['\\', '/'])
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(path)
        .to_owned()
}

pub fn kind_of(path: &str, is_directory: bool) -> Kind {
    cp_core::kind::classify_file(&name_of(path), is_directory)
}

pub fn decodable(kind: Kind) -> bool {
    kind == Kind::Image
}

pub fn rows_of(count: usize) -> usize {
    count.div_ceil(COLUMNS)
}

pub fn grid_px(count: usize) -> f32 {
    let rows = rows_of(count).clamp(1, SHOWN_ROWS);
    rows as f32 * CELL + (rows - 1) as f32 * CELL_GAP
}

pub fn plain_open_px(count: usize) -> f32 {
    PLAIN_FRAME + grid_px(count)
}

pub fn paste_said(language: Language, marked: usize, count: usize) -> String {
    if marked == 0 || marked >= count {
        return language.fill(panel::SPREAD_PASTE_ALL, &[("count", &count)]);
    }
    language.fill(
        panel::SPREAD_PASTE_SOME,
        &[("marked", &marked), ("count", &count)],
    )
}

pub fn show_said(language: Language, count: i64) -> String {
    language.fill(panel::SPREAD_SHOW, &[("count", &count)])
}

pub fn thumb_name(path: &str, length: u64, modified: u64, side: u32) -> String {
    let said = format!("{path}\u{1f}{length}\u{1f}{modified}\u{1f}{side}");
    format!(
        "spot-{:016x}.png",
        cp_core::hash::content_hash(said.as_bytes())
    )
}

#[cfg(test)]
#[path = "spread_test.rs"]
mod tests;
