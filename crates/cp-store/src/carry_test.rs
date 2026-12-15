use super::*;

fn filled(root: &Path) -> PathBuf {
    let usual = root.join("usual");
    std::fs::create_dir_all(usual.join("blobs").join("ab")).expect("blobs");
    std::fs::create_dir_all(usual.join("logs")).expect("logs");
    std::fs::create_dir_all(usual.join("images")).expect("2.x images");
    std::fs::write(usual.join("history.db"), b"ours").expect("db");
    std::fs::write(usual.join("config.toml"), b"theme").expect("config");
    std::fs::write(usual.join("blobs").join("ab").join("cd"), b"blob").expect("blob");
    std::fs::write(usual.join("logs").join("cp-gui.log"), b"said").expect("log");
    std::fs::write(
        usual.join("logs").join(format!("{THEIR_LOGS}1.log")),
        b"2.x",
    )
    .expect("2.x log");
    std::fs::write(usual.join("clipboard.db"), b"2.x").expect("2.x db");
    std::fs::write(usual.join("images").join("one.png"), b"2.x").expect("2.x image");
    usual
}

#[test]
fn everything_of_ours_goes_and_nothing_of_the_2x_does() {
    let root = tempfile::tempdir().expect("root");
    let usual = filled(root.path());
    let to = root.path().join("chosen");
    let carried = copy_over(&usual, &to, &usual).expect("copied");
    assert_eq!(carried.files, 4);
    assert_eq!(carried.bytes, 4 + 5 + 4 + 4);
    assert!(to.join("blobs").join("ab").join("cd").exists());
    assert!(to.join("logs").join("cp-gui.log").exists());
    assert!(!to.join("clipboard.db").exists());
    assert!(!to.join("images").exists());
    assert!(!to.join("logs").join(format!("{THEIR_LOGS}1.log")).exists());

    assert_eq!(clear_out(&usual, &carried), 0);
    assert!(!usual.join("history.db").exists());
    assert!(!usual.join("blobs").exists());
    assert!(usual.join("clipboard.db").exists(), "the 2.x history stays");
    assert!(usual.join("images").join("one.png").exists());
    assert!(
        usual
            .join("logs")
            .join(format!("{THEIR_LOGS}1.log"))
            .exists()
    );
}

#[test]
fn a_folder_that_already_holds_something_is_refused() {
    let root = tempfile::tempdir().expect("root");
    let usual = filled(root.path());
    let to = root.path().join("busy");
    std::fs::create_dir_all(&to).expect("busy");
    std::fs::write(to.join("notes.txt"), b"theirs").expect("theirs");
    assert!(matches!(
        copy_over(&usual, &to, &usual),
        Err(Error::FolderInUse { .. })
    ));
    assert!(usual.join("history.db").exists());
}

#[test]
fn coming_back_to_the_usual_folder_ignores_what_the_2x_left_there() {
    let root = tempfile::tempdir().expect("root");
    let usual = filled(root.path());
    let to = root.path().join("chosen");
    let out = copy_over(&usual, &to, &usual).expect("out");
    clear_out(&usual, &out);
    std::fs::write(usual.join(cp_core::elsewhere::POINTER), "x").expect("pointer");
    let carried = copy_over(&to, &usual, &usual).expect("back");
    assert_eq!(carried.files, 4);
    assert!(usual.join("history.db").exists());
    assert_eq!(clear_out(&to, &carried), 0);
    assert!(!to.exists(), "the emptied folder is taken away");
}

#[test]
fn the_data_cannot_go_inside_itself() {
    let root = tempfile::tempdir().expect("root");
    let usual = filled(root.path());
    let inside = usual.join("deeper");
    assert!(matches!(
        copy_over(&usual, &inside, &usual),
        Err(Error::IntoItself)
    ));
    assert!(!inside.exists(), "the folder it made to look is gone");
}

#[test]
fn what_arrives_after_the_copy_is_not_swept_away() {
    let root = tempfile::tempdir().expect("root");
    let usual = filled(root.path());
    let to = root.path().join("chosen");
    let carried = copy_over(&usual, &to, &usual).expect("copied");
    std::fs::write(usual.join("late.txt"), b"late").expect("late");
    clear_out(&usual, &carried);
    assert!(usual.join("late.txt").exists());
}

#[test]
fn undoing_takes_back_only_what_was_brought() {
    let root = tempfile::tempdir().expect("root");
    let usual = filled(root.path());
    let to = root.path().join("chosen");
    let carried = copy_over(&usual, &to, &usual).expect("copied");
    undo(&to, &carried, false);
    assert!(!to.exists());
    assert!(usual.join("history.db").exists());
}

#[test]
fn the_usual_folder_with_our_data_in_it_is_not_free() {
    let root = tempfile::tempdir().expect("root");
    let usual = filled(root.path());
    let other = root.path().join("other");
    std::fs::create_dir_all(&other).expect("other");
    std::fs::write(other.join("history.db"), b"theirs").expect("db");
    assert!(matches!(
        copy_over(&other, &usual, &usual),
        Err(Error::FolderInUse { .. })
    ));
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_in_the_data_folder_is_never_followed() {
    let root = tempfile::tempdir().expect("root");
    let usual = filled(root.path());
    let outside = root.path().join("outside");
    std::fs::create_dir_all(&outside).expect("outside");
    std::fs::write(outside.join("secret.txt"), b"not ours").expect("secret");
    std::os::unix::fs::symlink(&outside, usual.join("linked")).expect("top link");
    std::os::unix::fs::symlink(&outside, usual.join("blobs").join("linked")).expect("deep link");
    let to = root.path().join("chosen");
    copy_over(&usual, &to, &usual).expect("copied");
    assert!(!to.join("linked").exists());
    assert!(!to.join("blobs").join("linked").exists());
    assert!(to.join("blobs").join("ab").join("cd").exists());
    assert!(outside.join("secret.txt").exists());
}

#[test]
fn a_folder_with_only_our_names_holds_only_ours() {
    let root = tempfile::tempdir().expect("root");
    let usual = filled(root.path());
    assert!(holds_only_ours(&usual));
    std::fs::write(usual.join("taxes.xlsx"), b"theirs").expect("theirs");
    assert!(!holds_only_ours(&usual));
}

#[test]
fn the_homing_markers_are_never_carried_nor_cleared() {
    use cp_core::elsewhere::{MOVED, POINTER, TAKEN, TUCKED};
    for name in [POINTER, MOVED, TAKEN, TUCKED] {
        assert!(left_alone(name), "{name}");
    }
    assert!(!left_alone("history.db"));
    assert!(!left_alone("config.toml"));

    let root = tempfile::tempdir().expect("root");
    let usual = filled(root.path());
    for name in [MOVED, TAKEN, TUCKED] {
        std::fs::write(usual.join(name), b"marker").expect("marker");
    }
    let to = root.path().join("chosen");
    let carried = copy_over(&usual, &to, &usual).expect("copied");
    assert_eq!(carried.files, 4);
    for name in [MOVED, TAKEN, TUCKED] {
        assert!(!to.join(name).exists(), "{name} was carried");
    }
    clear_out(&usual, &carried);
    for name in [MOVED, TAKEN, TUCKED] {
        assert!(usual.join(name).exists(), "{name} was cleared");
    }
}

#[test]
fn what_could_not_be_cleared_out_is_counted_as_what_stayed() {
    let root = tempfile::tempdir().expect("root");
    let usual = filled(root.path());
    let to = root.path().join("chosen");
    let mut carried = copy_over(&usual, &to, &usual).expect("copied");
    for gone in ["never-there.db", "nor-this.db"] {
        carried.pairs.push((usual.join(gone), to.join(gone)));
    }
    assert_eq!(
        clear_out(&usual, &carried),
        2,
        "the two that could not be removed, and none of the four that could"
    );
}

fn linked(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, link).is_ok();
    #[cfg(windows)]
    return std::os::windows::fs::symlink_dir(target, link).is_ok();
    #[cfg(not(any(unix, windows)))]
    return false;
}

#[test]
fn a_link_is_neither_carried_nor_cleared_out_of_the_folder_it_is_in() {
    let root = tempfile::tempdir().expect("root");
    let usual = filled(root.path());
    let outside = root.path().join("outside");
    std::fs::create_dir_all(&outside).expect("outside");
    let link = usual.join("linked");
    if !linked(&outside, &link) {
        return;
    }

    assert!(is_link(&link));
    assert!(!is_link(&usual.join("history.db")));
    assert!(
        !ours_in(&usual).contains(&link),
        "a link is not ours to carry"
    );

    let to = root.path().join("chosen");
    let carried = copy_over(&usual, &to, &usual).expect("copied");
    assert!(!carried.pairs.iter().any(|(from, _)| *from == link));
    clear_out(&usual, &carried);
    assert!(
        std::fs::symlink_metadata(&link).is_ok(),
        "the link stays where it was"
    );
    assert!(outside.exists());
}
