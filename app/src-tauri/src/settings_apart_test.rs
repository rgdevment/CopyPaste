use cp_core::elsewhere::Lives;
use std::path::PathBuf;

fn room() -> PathBuf {
    std::env::temp_dir().join("cp-gui-tests")
}

#[allow(clippy::unnecessary_wraps)]
pub fn folder() -> Option<PathBuf> {
    Some(room().join("data"))
}

pub fn usual_folder() -> Option<PathBuf> {
    folder()
}

#[allow(clippy::unnecessary_wraps)]
pub fn former_folder() -> Option<PathBuf> {
    Some(room().join("former"))
}

pub fn lives() -> Option<Lives> {
    folder().map(Lives::Usual)
}

pub fn pointer_places() -> Vec<PathBuf> {
    Vec::new()
}

#[cfg(any(windows, target_os = "macos"))]
#[test]
fn no_folder_a_test_is_given_is_inside_one_the_person_uses() {
    #[cfg(target_os = "macos")]
    use cp_mac_sys::paths;
    #[cfg(windows)]
    use cp_win_sys::paths;
    let real: Vec<PathBuf> = [paths::usual_dir(), paths::data_dir(), paths::legacy_dir()]
        .into_iter()
        .flatten()
        .collect();
    assert!(!real.is_empty(), "there are real folders to stay out of");
    for one in [
        crate::settings::folder().expect("a folder"),
        crate::settings::usual_folder().expect("a folder"),
        crate::settings::former_folder().expect("a folder"),
        crate::note::where_to(),
    ] {
        assert!(one.starts_with(std::env::temp_dir()), "{one:?}");
        for theirs in &real {
            assert!(!one.starts_with(theirs), "{one:?} is inside {theirs:?}");
            assert!(!theirs.starts_with(&one), "{one:?} holds {theirs:?}");
        }
    }
}
