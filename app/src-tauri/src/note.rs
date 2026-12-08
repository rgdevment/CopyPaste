use std::path::{Path, PathBuf};

pub fn where_to() -> PathBuf {
    crate::settings::folder()
        .map_or_else(std::env::temp_dir, |dir| dir.join("logs"))
        .join("cp-gui.log")
}

fn guard(at: &Path, mode: u32) {
    let _ = cp_store::restrict(at, mode);
}

pub fn note(what: &str) {
    cp_core::note::note_to(&where_to(), what, &guard);
}

pub const FAULT: &str = "the settings window failed:";

const FAULT_AT_MOST: usize = 160;

pub fn fault_line(what: &str) -> String {
    let kept: String = what
        .chars()
        .filter(|one| one.is_ascii_alphanumeric() || " .:_-$".contains(*one))
        .take(FAULT_AT_MOST)
        .collect();
    format!("{FAULT} {kept}")
}

#[tauri::command]
pub fn note_fault(what: String) {
    note(&fault_line(&what));
}

pub fn catch_panics() {
    cp_core::note::catch_panics(note, image_base);
    cp_core::note::listen(note);
}

#[cfg(target_os = "macos")]
fn image_base() -> Option<usize> {
    cp_mac_sys::image::base()
}

#[cfg(not(target_os = "macos"))]
fn image_base() -> Option<usize> {
    None
}

#[cfg(test)]
#[path = "note_test.rs"]
mod tests;
