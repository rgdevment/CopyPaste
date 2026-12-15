use super::*;

fn a_plain_file() -> PathBuf {
    let path = std::env::temp_dir().join(format!("cp-mac-sys-plain-{}.png", std::process::id()));
    std::fs::write(&path, [1, 2, 3]).expect("written");
    path
}

#[test]
fn the_folder_screenshots_go_to_is_always_known() {
    assert!(folder().is_some());
}

#[test]
fn a_plain_file_has_no_capture_mark() {
    let path = a_plain_file();
    assert_eq!(mark_of(&path), None);
    assert!(!is_screen_capture(&path));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_file_that_is_not_there_is_not_a_capture() {
    let path = std::env::temp_dir().join("cp-mac-sys-never-written.png");
    assert_eq!(mark_of(&path), None);
    assert!(!is_screen_capture(&path));
}

#[test]
fn a_folder_that_exists_may_be_watched() {
    let dir = tempfile_dir();
    assert!(may_be_a_folder(&dir));
}

#[test]
fn a_file_or_a_missing_path_is_no_folder() {
    let dir = tempfile_dir();
    let file = dir.join("one.png");
    std::fs::write(&file, b"x").expect("written");
    assert!(!may_be_a_folder(&file));
    assert!(!may_be_a_folder(&dir.join("gone")));
}

fn tempfile_dir() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("cp-shots-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("made");
    dir
}
