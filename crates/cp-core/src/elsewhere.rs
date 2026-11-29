use std::path::{Path, PathBuf};

pub const POINTER: &str = "lives-in.txt";

pub fn chosen(usual: &Path) -> Option<PathBuf> {
    let said = std::fs::read_to_string(usual.join(POINTER)).ok()?;
    let path = PathBuf::from(said.trim());
    path.is_absolute().then_some(path)
}

pub fn lived_in(usual: PathBuf) -> PathBuf {
    chosen(&usual).filter(|dir| dir.is_dir()).unwrap_or(usual)
}

pub fn same_folder(one: &Path, other: &Path) -> bool {
    one == other
        || matches!(
            (one.canonicalize(), other.canonicalize()),
            (Ok(one), Ok(other)) if one == other
        )
}

pub fn choose(usual: &Path, dir: &Path) -> std::io::Result<()> {
    let pointer = usual.join(POINTER);
    if same_folder(dir, usual) {
        return match std::fs::remove_file(&pointer) {
            Err(why) if why.kind() != std::io::ErrorKind::NotFound => Err(why),
            _ => Ok(()),
        };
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
    std::fs::rename(&fresh, &pointer)
}

#[cfg(test)]
#[path = "elsewhere_test.rs"]
mod tests;
