use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cp-gui-moving-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch");
    dir
}

fn lives_in(usual: &Path) -> Option<PathBuf> {
    cp_core::elsewhere::lived_in(usual.to_path_buf(), &[])
}

#[test]
fn a_move_copies_remembers_and_clears_the_old_folder() {
    let root = scratch("there-and-back");
    let usual = root.join("usual");
    let chosen = root.join("chosen");
    std::fs::create_dir_all(&usual).expect("usual");
    std::fs::write(usual.join("history.db"), b"ours").expect("db");

    let moved = carried(&usual, &[], Some(&usual), &chosen).expect("moved");
    assert_eq!(moved.files, 1);
    assert_eq!(moved.stayed, 0);
    assert!(!moved.adopted);
    assert!(chosen.join("history.db").exists());
    assert!(!usual.join("history.db").exists());
    assert_eq!(lives_in(&usual), Some(chosen.clone()));

    carried(&usual, &[], Some(&chosen), &usual).expect("back");
    assert!(usual.join("history.db").exists());
    assert!(!chosen.exists());
    assert_eq!(cp_core::elsewhere::chosen(&usual), None);
}

#[test]
fn a_refused_move_leaves_the_data_where_it_was() {
    let root = scratch("refused");
    let usual = root.join("usual");
    let busy = root.join("busy");
    std::fs::create_dir_all(&usual).expect("usual");
    std::fs::create_dir_all(&busy).expect("busy");
    std::fs::write(usual.join("history.db"), b"ours").expect("db");
    std::fs::write(busy.join("theirs.txt"), b"theirs").expect("theirs");

    assert!(carried(&usual, &[], Some(&usual), &busy).is_err());
    assert!(usual.join("history.db").exists());
    assert_eq!(cp_core::elsewhere::chosen(&usual), None);
}

#[test]
fn a_folder_that_already_holds_a_history_is_taken_up_and_nothing_is_copied_or_removed() {
    let root = scratch("adopt");
    let usual = root.join("usual");
    let earlier = root.join("earlier");
    std::fs::create_dir_all(&usual).expect("usual");
    std::fs::create_dir_all(&earlier).expect("earlier");
    std::fs::write(usual.join("history.db"), b"fresh").expect("fresh");
    std::fs::write(earlier.join("history.db"), b"moved before").expect("earlier");

    let moved = carried(&usual, &[], Some(&usual), &earlier).expect("adopted");
    assert!(moved.adopted);
    assert_eq!(moved.files, 0);
    assert_eq!(
        std::fs::read(usual.join("history.db")).expect("kept"),
        b"fresh"
    );
    assert_eq!(
        std::fs::read(earlier.join("history.db")).expect("theirs"),
        b"moved before"
    );
    assert_eq!(lives_in(&usual), Some(earlier));
}

#[test]
fn with_the_chosen_folder_unreachable_going_back_only_forgets_it() {
    let root = scratch("unreachable");
    let usual = root.join("usual");
    let gone = root.join("gone");
    std::fs::create_dir_all(&usual).expect("usual");
    std::fs::create_dir_all(&gone).expect("gone");
    cp_core::elsewhere::choose(&usual, &[], &gone).expect("chosen");
    std::fs::remove_dir_all(&gone).expect("unplugged");
    assert_eq!(lives_in(&usual), None);

    let moved = carried(&usual, &[], None, &usual).expect("back");
    assert_eq!(moved.files, 0);
    assert!(!moved.adopted);
    assert_eq!(lives_in(&usual), Some(usual));
}

#[test]
fn with_the_chosen_folder_unreachable_a_busy_folder_is_still_refused() {
    let root = scratch("unreachable-busy");
    let usual = root.join("usual");
    let busy = root.join("busy");
    std::fs::create_dir_all(&usual).expect("usual");
    std::fs::create_dir_all(&busy).expect("busy");
    std::fs::write(busy.join("theirs.txt"), b"theirs").expect("theirs");
    assert!(carried(&usual, &[], None, &busy).is_err());
    assert_eq!(cp_core::elsewhere::chosen(&usual), None);
}

#[test]
fn an_unreachable_folder_is_shown_and_the_way_back_is_offered() {
    let usual = PathBuf::from("/usual");
    let shown = described(&usual, &Found::Unreachable(PathBuf::from("/gone")));
    assert!(!shown.usual);
    assert_eq!(shown.unreachable.as_deref(), Some("/gone"));
    let shown = described(&usual, &Found::Usual(usual.clone()));
    assert!(shown.usual);
    assert_eq!(shown.unreachable, None);
}

#[test]
fn only_folders_under_app_data_are_inside_the_package() {
    let roots = [
        PathBuf::from(r"C:\Users\one\AppData\Local"),
        PathBuf::from(r"C:\Users\one\AppData\Roaming"),
    ];
    assert!(under_any(
        Path::new(r"C:\Users\one\AppData\Local\Mine"),
        &roots
    ));
    assert!(under_any(
        Path::new(r"c:\users\ONE\appdata\roaming\x"),
        &roots
    ));
    assert!(under_any(Path::new(r"C:\Users\one\AppData\Local\"), &roots));
    assert!(!under_any(
        Path::new(r"C:\Users\one\AppData\LocalLow\x"),
        &roots
    ));
    assert!(!under_any(Path::new(r"D:\Clipboard"), &roots));
}

#[test]
fn a_history_mixed_with_other_files_is_not_taken_up() {
    let root = scratch("adopt-mixed");
    let usual = root.join("usual");
    let mixed = root.join("mixed");
    std::fs::create_dir_all(&usual).expect("usual");
    std::fs::create_dir_all(&mixed).expect("mixed");
    std::fs::write(usual.join("history.db"), b"ours").expect("ours");
    std::fs::write(mixed.join("history.db"), b"copied").expect("copied");
    std::fs::write(mixed.join("taxes.xlsx"), b"theirs").expect("theirs");
    assert!(carried(&usual, &[], Some(&usual), &mixed).is_err());
    assert_eq!(cp_core::elsewhere::chosen(&usual), None);
}

#[test]
fn with_the_chosen_folder_unreachable_going_back_works_despite_leftovers() {
    let root = scratch("unreachable-leftovers");
    let usual = root.join("usual");
    let gone = root.join("gone");
    std::fs::create_dir_all(usual.join("thumbs")).expect("leftover");
    std::fs::create_dir_all(&gone).expect("gone");
    cp_core::elsewhere::choose(&usual, &[], &gone).expect("chosen");
    std::fs::remove_dir_all(&gone).expect("unplugged");
    carried(&usual, &[], None, &usual).expect("back");
    assert_eq!(lives_in(&usual), Some(usual));
}

#[test]
fn going_back_over_an_older_history_in_the_usual_folder_is_refused() {
    let root = scratch("back-over-older");
    let usual = root.join("usual");
    let chosen = root.join("chosen");
    std::fs::create_dir_all(&usual).expect("usual");
    std::fs::create_dir_all(&chosen).expect("chosen");
    std::fs::write(usual.join("history.db"), b"older").expect("older");
    std::fs::write(chosen.join("history.db"), b"in use").expect("in use");
    cp_core::elsewhere::choose(&usual, &[], &chosen).expect("pointed");
    assert!(carried(&usual, &[], Some(&chosen), &usual).is_err());
    assert_eq!(lives_in(&usual), Some(chosen));
}

#[test]
fn a_setting_changed_while_the_rest_was_copied_goes_along() {
    let root = scratch("changed-meanwhile");
    let usual = root.join("usual");
    let chosen = root.join("chosen");
    std::fs::create_dir_all(&usual).expect("usual");
    std::fs::write(usual.join("history.db"), b"ours").expect("db");
    std::fs::write(cp_config::at(&usual), b"before").expect("config");
    let copied = cp_store::carry::copy_over(&usual, &chosen, &usual).expect("copied");

    std::fs::write(cp_config::at(&usual), b"changed").expect("changed");
    chosen_with_its_settings(&usual, &[], &usual, &chosen).expect("chosen");
    assert_eq!(cp_store::carry::clear_out(&usual, &copied), 0);
    assert_eq!(
        std::fs::read(cp_config::at(&chosen)).expect("kept"),
        b"changed"
    );
    assert_eq!(lives_in(&usual), Some(chosen));
}

#[test]
fn the_new_folder_waits_for_a_setting_that_is_being_saved() {
    let root = scratch("waits-for-a-save");
    let usual = root.join("usual");
    let chosen = root.join("chosen");
    std::fs::create_dir_all(&usual).expect("usual");
    std::fs::create_dir_all(&chosen).expect("chosen");
    std::fs::write(cp_config::at(&usual), b"before").expect("config");

    std::thread::scope(|scope| {
        let saving = crate::settings::saving();
        let moves = scope.spawn(|| chosen_with_its_settings(&usual, &[], &usual, &chosen));
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert_eq!(cp_core::elsewhere::chosen(&usual), None);
        std::fs::write(cp_config::at(&usual), b"changed").expect("changed");
        drop(saving);
        moves.join().expect("no panic").expect("chosen");
    });
    assert_eq!(
        std::fs::read(cp_config::at(&chosen)).expect("kept"),
        b"changed"
    );
    assert_eq!(lives_in(&usual), Some(chosen));
}

#[test]
fn a_folder_with_no_settings_is_chosen_all_the_same() {
    let root = scratch("no-settings");
    let usual = root.join("usual");
    let chosen = root.join("chosen");
    std::fs::create_dir_all(&usual).expect("usual");
    std::fs::create_dir_all(&chosen).expect("chosen");
    chosen_with_its_settings(&usual, &[], &usual, &chosen).expect("chosen");
    assert!(!cp_config::at(&chosen).exists());
    assert_eq!(lives_in(&usual), Some(chosen));
}
