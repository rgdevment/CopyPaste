use super::*;

fn left(at: &Path) -> SystemTime {
    std::fs::create_dir_all(at.parent().expect("a folder")).expect("made");
    std::fs::write(at, b"what was copied").expect("written");
    last_touched(at).expect("a time")
}

fn a_minute_after(kept_for: Duration) -> SystemTime {
    SystemTime::now() + kept_for + Duration::from_secs(60)
}

#[test]
fn every_kind_of_copy_goes_once_its_hour_is_over() {
    let root = tempfile::tempdir().expect("a folder");
    let all = [
        root.path().join(OPENED).join("a.txt"),
        root.path()
            .join(DRAGGED)
            .join("0011223344556677")
            .join("a.png"),
        root.path()
            .join("8899aabbccddeeff")
            .join("Folder")
            .join("report.docx"),
    ];
    for one in &all {
        left(one);
    }
    assert_eq!(sweep(root.path(), SystemTime::now()), 0);
    assert!(all.iter().all(|one| one.exists()));
    assert_eq!(sweep(root.path(), a_minute_after(KEPT_FOR)), 3);
    assert!(all.iter().all(|one| !one.exists()));
}

#[test]
fn a_private_copy_goes_in_minutes_while_the_others_stay() {
    let root = tempfile::tempdir().expect("a folder");
    let private = root.path().join(PRIVATE);
    let theirs = [
        private.join(OPENED).join("a.txt"),
        private.join(DRAGGED).join("0011223344556677").join("a.png"),
        private.join("8899aabbccddeeff").join("report.docx"),
    ];
    for one in &theirs {
        left(one);
    }
    let open = root.path().join(OPENED).join("b.txt");
    left(&open);
    assert_eq!(sweep(root.path(), SystemTime::now()), 0);
    assert_eq!(sweep(root.path(), a_minute_after(PRIVATE_KEPT_FOR)), 3);
    assert!(theirs.iter().all(|one| !one.exists()));
    assert!(open.exists());
}

#[test]
fn private_copies_go_at_once_when_asked_and_only_they() {
    let root = tempfile::tempdir().expect("a folder");
    let private = root.path().join(PRIVATE).join(OPENED).join("a.txt");
    let open = root.path().join(OPENED).join("b.txt");
    left(&private);
    left(&open);
    drop_private(root.path());
    assert!(!private.exists());
    assert!(open.exists());
    drop_private(root.path());
}

#[test]
fn a_pasted_folder_whose_deepest_file_was_written_lately_stays() {
    let root = tempfile::tempdir().expect("a folder");
    let deep = root
        .path()
        .join("8899aabbccddeeff")
        .join("one")
        .join("two")
        .join("a.docx");
    left(&deep);
    let later = a_minute_after(KEPT_FOR);
    renewed(&deep, later);
    assert_eq!(sweep(root.path(), later), 0);
    assert!(deep.exists());
}

#[test]
fn what_is_not_a_copy_of_ours_is_left_where_it_is() {
    let root = tempfile::tempdir().expect("a folder");
    let theirs = root.path().join("notes").join("a.txt");
    let loose = root.path().join("b.txt");
    left(&theirs);
    left(&loose);
    assert_eq!(sweep(root.path(), a_minute_after(KEPT_FOR)), 0);
    assert!(theirs.exists() && loose.exists());
}

#[test]
fn private_copies_have_a_room_of_their_own() {
    assert!(opened(true).starts_with(root().join(PRIVATE)));
    assert!(dragged(true).starts_with(root().join(PRIVATE)));
    assert!(!opened(false).starts_with(root().join(PRIVATE)));
    assert!(!dragged(false).starts_with(root().join(PRIVATE)));
}
