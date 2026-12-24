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

fn pictured(dir: &Path) -> i64 {
    let store = crate::Store::open(&dir.join("history.db")).expect("opened");
    let id = store
        .insert_text("uuid-pictured", "a picture", 1)
        .expect("insert");
    let thumb = dir.join("thumbs").join(format!("{id}.png"));
    std::fs::create_dir_all(dir.join("thumbs")).expect("thumbs");
    std::fs::write(&thumb, b"drawn").expect("thumb");
    store
        .set_thumb(id, Some(&thumb.to_string_lossy()), 2)
        .expect("set");
    id
}

fn moved(from: &Path, to: &Path, usual: &Path) {
    let carried = copy_over(from, to, usual).expect("copied");
    assert_eq!(clear_out(from, &carried), 0);
}

fn seen_at(dir: &Path, id: i64) -> (Option<String>, Option<String>) {
    let store = crate::Store::open(&dir.join("history.db")).expect("opened");
    let listed = store
        .list(&crate::Filter::default(), 10, None)
        .expect("listed")
        .rows
        .into_iter()
        .find(|row| row.id == id)
        .expect("the picture");
    (listed.thumb_path, store.thumb_path(id).expect("read"))
}

fn thumb_in(dir: &Path, id: i64) -> Option<String> {
    let at = dir.join("thumbs").join(format!("{id}.png"));
    assert!(at.is_file(), "{at:?}");
    Some(at.to_string_lossy().into_owned())
}

#[test]
fn a_picture_keeps_its_preview_wherever_the_folder_goes_and_when_it_comes_back() {
    let root = tempfile::tempdir().expect("root");
    let usual = root.path().join("usual");
    let id = pictured(&usual);
    let first = root.path().join("first");
    let second = root.path().join("second");
    for (from, to) in [(&usual, &first), (&first, &second), (&second, &usual)] {
        moved(from, to, &usual);
        let there = thumb_in(to, id);
        assert_eq!(seen_at(to, id), (there.clone(), there));
    }
}

#[test]
fn deleting_a_picture_after_a_move_takes_its_own_preview_and_never_the_one_left_behind() {
    let root = tempfile::tempdir().expect("root");
    let usual = root.path().join("usual");
    let chosen = root.path().join("chosen");
    let id = pictured(&usual);
    moved(&usual, &chosen, &usual);
    assert_eq!(pictured(&usual), id, "a new history numbers from the start");

    let store = crate::Store::open(&chosen.join("history.db")).expect("opened");
    store.mark_deleted(id, 3).expect("deleted");
    assert!(!chosen.join("thumbs").join(format!("{id}.png")).exists());
    assert!(usual.join("thumbs").join(format!("{id}.png")).is_file());
}

#[test]
fn a_preview_that_is_not_beside_the_history_keeps_the_path_it_was_given() {
    let root = tempfile::tempdir().expect("root");
    let usual = root.path().join("usual");
    let id = pictured(&usual);
    std::fs::remove_file(usual.join("thumbs").join(format!("{id}.png"))).expect("gone");
    let apart = root.path().join("apart").join("thumbs").join("1.png");
    let said = Some(apart.to_string_lossy().into_owned());
    crate::Store::open(&usual.join("history.db"))
        .expect("opened")
        .set_thumb(id, said.as_deref(), 3)
        .expect("set");
    assert_eq!(seen_at(&usual, id), (said.clone(), said));
}

#[test]
fn deleting_a_picture_whose_preview_is_gone_never_takes_the_one_of_another_history() {
    let root = tempfile::tempdir().expect("root");
    let usual = root.path().join("usual");
    let chosen = root.path().join("chosen");
    for private in [false, true] {
        let id = pictured(&usual);
        moved(&usual, &chosen, &usual);
        std::fs::remove_file(chosen.join("thumbs").join(format!("{id}.png"))).expect("gone");
        assert_eq!(pictured(&usual), id, "a new history numbers from the start");

        let store = crate::Store::open(&chosen.join("history.db")).expect("opened");
        if private {
            store.set_meta(id, crate::PRIVATE, "1").expect("private");
        }
        store.mark_deleted(id, 3).expect("deleted");
        drop(store);

        thumb_in(&usual, id);
        for dir in [&usual, &chosen] {
            std::fs::remove_dir_all(dir).expect("cleared for the next one");
        }
    }
}
