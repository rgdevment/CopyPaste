use super::*;

#[test]
fn with_no_folder_known_it_is_offered_but_missing() {
    assert_eq!(
        looked(None),
        Screenshots {
            offered: true,
            access: "missing",
            folder: None,
        }
    );
}

#[test]
fn a_folder_that_can_be_read_is_granted_and_named() {
    let dir = tempfile::tempdir().expect("a folder");
    assert_eq!(
        looked(Some(dir.path())),
        Screenshots {
            offered: true,
            access: "granted",
            folder: Some(dir.path().display().to_string()),
        }
    );
}

#[test]
fn a_folder_that_is_not_there_is_missing() {
    let dir = tempfile::tempdir().expect("a folder");
    let gone = dir.path().join("gone");
    let said = looked(Some(&gone));
    assert!(said.offered);
    assert_eq!(said.access, "missing");
    assert_eq!(said.folder, Some(gone.display().to_string()));
}

#[cfg(not(target_os = "macos"))]
#[test]
fn off_a_mac_screenshots_are_not_offered() {
    assert_eq!(
        screenshots(),
        Screenshots {
            offered: false,
            access: "unoffered",
            folder: None,
        }
    );
}
