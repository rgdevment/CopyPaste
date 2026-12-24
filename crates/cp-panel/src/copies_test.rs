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

#[test]
fn what_the_clipboard_still_points_at_waits_for_the_next_copy() {
    let root = tempfile::tempdir().expect("a folder");
    let pasted = root.path().join("8899aabbccddeeff");
    left(&pasted.join("report.docx"));
    let private = root
        .path()
        .join(PRIVATE)
        .join(DRAGGED)
        .join("0011223344556677");
    let picture = private.join("a.png");
    left(&picture);
    let later = a_minute_after(KEPT_FOR);
    let spared = [pasted.clone(), picture.clone()];
    assert_eq!(sweep_but(root.path(), later, &spared), 0);
    assert!(pasted.exists() && picture.exists());
    assert_eq!(sweep_but(root.path(), later, &[]), 2);
}

#[test]
fn a_hand_over_counts_only_while_the_clipboard_has_not_changed() {
    let item = Item::plain("hello");
    let landing = Landing {
        files: vec![PathBuf::from("a.png")],
        private: true,
        ..Landing::anywhere()
    };
    handed(Some(7), &item, &landing);
    let held = in_hand(Some(7));
    assert!(held.contains(&PathBuf::from("a.png")));
    assert!(held.iter().any(|one| one.starts_with(pasted(true))));
    assert!(in_hand(Some(8)).is_empty());
    assert!(in_hand(None).is_empty());
    handed(None, &item, &landing);
    assert!(in_hand(None).is_empty());
}

#[test]
fn dropping_the_private_ones_waits_for_what_the_clipboard_still_points_at() {
    let root = tempfile::tempdir().expect("a folder");
    let private = root.path().join(PRIVATE);
    let picture = private.join(DRAGGED).join("0011223344556677").join("a.png");
    let pasted = private.join("8899aabbccddeeff");
    let report = pasted.join("report.docx");
    let others = [
        private.join(DRAGGED).join("7766554433221100").join("b.png"),
        private.join(OPENED).join("c.txt"),
        private.join("ffeeddccbbaa9988").join("d.docx"),
    ];
    for one in others.iter().chain([&picture, &report]) {
        left(one);
    }
    let spared = [picture.clone(), pasted];

    drop_private_but(root.path(), &spared);

    assert!(picture.exists() && report.exists());
    assert!(others.iter().all(|one| !one.exists()));
    let_the_owed_go(root.path(), &spared);
    assert!(picture.exists() && report.exists(), "still pointed at");
    let_the_owed_go(root.path(), &spared[..1]);
    assert!(picture.exists() && !report.exists(), "one of them is free");
    assert_eq!(sweep(root.path(), SystemTime::now()), 0);
    assert!(!picture.exists(), "free at last, minutes before its time");
}

#[test]
fn a_private_copy_just_pasted_stays_until_the_clipboard_moves_on() {
    let root = tempfile::tempdir().expect("a folder");
    let picture = root
        .path()
        .join(PRIVATE)
        .join(DRAGGED)
        .join("0011223344556677")
        .join("a.png");
    left(&picture);
    let landing = Landing {
        files: vec![picture.clone()],
        private: true,
        ..Landing::anywhere()
    };
    handed(Some(7), &Item::plain("a picture"), &landing);

    drop_private_but(root.path(), &in_hand(Some(7)));
    let_the_owed_go(root.path(), &in_hand(Some(7)));
    assert!(picture.exists(), "it can still be pasted again");

    let_the_owed_go(root.path(), &in_hand(Some(8)));
    assert!(!picture.exists());
}

#[test]
fn what_waits_in_one_folder_is_not_taken_by_the_round_of_another() {
    let (root, other) = (
        tempfile::tempdir().expect("a folder"),
        tempfile::tempdir().expect("another folder"),
    );
    let pasted = root.path().join(PRIVATE).join("8899aabbccddeeff");
    left(&pasted.join("report.docx"));
    drop_private_but(root.path(), std::slice::from_ref(&pasted));

    let_the_owed_go(other.path(), &[]);
    assert!(pasted.exists());

    let_the_owed_go(root.path(), &[]);
    assert!(!pasted.exists());
}

#[test]
fn dropping_the_private_ones_with_nothing_pointed_at_leaves_no_folder() {
    let root = tempfile::tempdir().expect("a folder");
    let private = root.path().join(PRIVATE);
    left(&private.join(DRAGGED).join("0011223344556677").join("a.png"));
    let elsewhere = root.path().join("8899aabbccddeeff");
    left(&elsewhere.join("report.docx"));

    drop_private_but(root.path(), std::slice::from_ref(&elsewhere));
    let_the_owed_go(root.path(), &[]);

    assert!(!private.exists());
    assert!(elsewhere.exists(), "it is not one of the private ones");
}

#[cfg(windows)]
#[test]
fn a_private_copy_in_use_does_not_keep_the_others() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = tempfile::tempdir().expect("a folder");
    let seen = root.path().join(PRIVATE).join(OPENED);
    let all = ["a.txt", "b.txt", "c.txt"].map(|name| seen.join(name));
    for one in &all {
        left(one);
    }
    let held = std::fs::File::options()
        .read(true)
        .share_mode(1)
        .open(&all[0])
        .expect("held open");
    drop_private(root.path());
    assert!(all[0].exists());
    assert!(!all[1].exists() && !all[2].exists());
    drop(held);
    drop_private(root.path());
    assert!(!all[0].exists());
}
