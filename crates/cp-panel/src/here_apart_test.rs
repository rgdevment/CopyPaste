use super::platform;
use cp_core::elsewhere::Lives;
use std::path::{Path, PathBuf};

pub fn room() -> PathBuf {
    crate::note::where_to().with_file_name("apart")
}

#[allow(clippy::unnecessary_wraps)]
pub fn data_dir() -> Option<PathBuf> {
    Some(room().join("data"))
}

pub fn lives() -> Option<Lives> {
    data_dir().map(Lives::Usual)
}

pub fn thumbs_dir() -> Option<PathBuf> {
    Some(data_dir()?.join("thumbs"))
}

#[allow(clippy::unnecessary_wraps)]
pub fn screenshots_folder() -> Option<PathBuf> {
    Some(room().join("screenshots"))
}

fn real() -> Vec<PathBuf> {
    [
        platform::data_dir(),
        platform::lives().and_then(|one| one.reachable().map(Path::to_path_buf)),
        platform::thumbs_dir(),
        platform::screenshots_folder(),
        Some(std::env::temp_dir().join("CopyPaste")),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[test]
fn no_folder_a_test_is_given_is_inside_one_the_person_uses() {
    let ours = [
        data_dir().expect("a folder"),
        thumbs_dir().expect("a folder"),
        screenshots_folder().expect("a folder"),
        crate::copies::root(),
        crate::note::where_to(),
    ];
    assert!(
        platform::data_dir().is_some(),
        "there are real folders to stay out of"
    );
    for one in &ours {
        assert!(one.starts_with(std::env::temp_dir()), "{one:?}");
        for theirs in real() {
            assert!(!one.starts_with(&theirs), "{one:?} is inside {theirs:?}");
            assert!(!theirs.starts_with(one), "{one:?} holds {theirs:?}");
        }
    }
}

#[test]
fn the_panel_asks_here_and_is_given_the_folders_apart() {
    assert_eq!(crate::here::data_dir(), data_dir());
    assert_eq!(crate::here::thumbs_dir(), thumbs_dir());
    assert_eq!(crate::here::screenshots_folder(), screenshots_folder());
    assert_eq!(crate::here::lives(), lives());
}
