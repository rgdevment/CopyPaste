use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cp-gui-moving-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch");
    dir
}

#[test]
fn a_move_copies_remembers_and_clears_the_old_folder() {
    let root = scratch("there-and-back");
    let usual = root.join("usual");
    let chosen = root.join("chosen");
    std::fs::create_dir_all(&usual).expect("usual");
    std::fs::write(usual.join("history.db"), b"ours").expect("db");

    let moved = carried(&usual, &usual, &chosen).expect("moved");
    assert_eq!(moved.files, 1);
    assert_eq!(moved.stayed, 0);
    assert!(chosen.join("history.db").exists());
    assert!(!usual.join("history.db").exists());
    assert_eq!(cp_core::elsewhere::lived_in(usual.clone()), chosen);

    carried(&usual, &chosen, &usual).expect("back");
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

    assert!(carried(&usual, &usual, &busy).is_err());
    assert!(usual.join("history.db").exists());
    assert_eq!(cp_core::elsewhere::chosen(&usual), None);
}
