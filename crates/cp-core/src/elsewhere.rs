use std::path::{Path, PathBuf};

pub const POINTER: &str = "lives-in.txt";
pub const HISTORY: &str = "history.db";
pub const ENDS_WHILE_AWAY: i32 = 75;
pub const CONFIG: &str = "config.toml";
pub const MOVED: &str = "MOVED.txt";
pub const TAKEN: &str = ".taken";
pub const TUCKED: &str = ".kept";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub name: &'static str,
    pub db: PathBuf,
    pub wal: Vec<PathBuf>,
    pub layers: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lives {
    Usual(PathBuf),
    Chosen(PathBuf),
    Unreachable(PathBuf),
}

impl Lives {
    pub fn reachable(&self) -> Option<&Path> {
        match self {
            Self::Usual(dir) | Self::Chosen(dir) => Some(dir),
            Self::Unreachable(_) => None,
        }
    }
}

pub fn chosen(usual: &Path) -> Option<PathBuf> {
    chosen_among(std::slice::from_ref(&usual.to_path_buf()))
}

pub fn chosen_among(places: &[PathBuf]) -> Option<PathBuf> {
    places.iter().find_map(|place| said_in(place))
}

fn said_in(place: &Path) -> Option<PathBuf> {
    let said = std::fs::read_to_string(place.join(POINTER)).ok()?;
    let path = PathBuf::from(said.trim());
    path.is_absolute().then_some(path)
}

fn places_of(usual: &Path, also: &[PathBuf]) -> Vec<PathBuf> {
    std::iter::once(usual.to_path_buf())
        .chain(also.iter().cloned())
        .collect()
}

pub fn lives(usual: PathBuf, also: &[PathBuf]) -> Lives {
    match chosen_among(&places_of(&usual, also)) {
        None => Lives::Usual(usual),
        Some(dir) if dir.is_dir() => Lives::Chosen(dir),
        Some(dir) => Lives::Unreachable(dir),
    }
}

pub fn lived_in(usual: PathBuf, also: &[PathBuf]) -> Option<PathBuf> {
    lives(usual, also).reachable().map(Path::to_path_buf)
}

pub fn holds_ours(dir: &Path) -> bool {
    holds_history(dir) || dir.join(CONFIG).is_file() || dir.join(POINTER).is_file()
}

pub fn holds_history(dir: &Path) -> bool {
    dir.join(HISTORY).is_file()
}

pub fn same_folder(one: &Path, other: &Path) -> bool {
    one == other
        || matches!(
            (one.canonicalize(), other.canonicalize()),
            (Ok(one), Ok(other)) if one == other
        )
}

fn forget(pointer: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(pointer) {
        Err(why) if why.kind() != std::io::ErrorKind::NotFound => Err(why),
        _ => Ok(()),
    }
}

pub fn choose(usual: &Path, also: &[PathBuf], dir: &Path) -> std::io::Result<()> {
    if same_folder(dir, usual) {
        for place in places_of(usual, also) {
            forget(&place.join(POINTER))?;
        }
        return Ok(());
    }
    let said = dir.to_str().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "the folder's name cannot be written down",
        )
    })?;
    std::fs::create_dir_all(usual)?;
    let fresh = usual.join(format!("{POINTER}.new"));
    std::fs::write(&fresh, said)?;
    std::fs::rename(&fresh, usual.join(POINTER))?;
    for place in also {
        let stale = place.join(POINTER);
        if std::fs::read_to_string(&stale).is_ok_and(|other| other.trim() != said) {
            let _ = std::fs::remove_file(&stale);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "elsewhere_test.rs"]
mod tests;
