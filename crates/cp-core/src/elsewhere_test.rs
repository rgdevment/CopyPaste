use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cp-elsewhere-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch");
    dir
}

#[test]
fn with_nothing_chosen_the_usual_folder_is_the_one() {
    let usual = scratch("nothing");
    assert_eq!(chosen(&usual), None);
    assert_eq!(lives(usual.clone(), &[]), Lives::Usual(usual.clone()));
    assert_eq!(lived_in(usual.clone(), &[]), Some(usual));
}

#[test]
fn a_chosen_folder_that_exists_is_where_the_data_lives() {
    let usual = scratch("usual");
    let other = scratch("other");
    choose(&usual, &[], &other).expect("chosen");
    assert_eq!(chosen(&usual), Some(other.clone()));
    assert_eq!(lives(usual.clone(), &[]), Lives::Chosen(other.clone()));
    assert_eq!(lived_in(usual, &[]), Some(other));
}

#[test]
fn a_chosen_folder_that_went_away_is_unreachable_and_never_swapped_for_the_usual_one() {
    let usual = scratch("gone-usual");
    let other = scratch("gone-other");
    choose(&usual, &[], &other).expect("chosen");
    std::fs::remove_dir_all(&other).expect("unplugged");
    assert_eq!(chosen(&usual), Some(other.clone()));
    assert_eq!(lives(usual.clone(), &[]), Lives::Unreachable(other));
    assert_eq!(lived_in(usual, &[]), None);
}

#[test]
fn choosing_the_usual_folder_forgets_the_other_one() {
    let usual = scratch("back-usual");
    let other = scratch("back-other");
    choose(&usual, &[], &other).expect("chosen");
    choose(&usual, &[], &usual).expect("back");
    assert!(!usual.join(POINTER).exists());
    assert_eq!(lived_in(usual.clone(), &[]), Some(usual.clone()));
    choose(&usual, &[], &usual).expect("twice is no trouble");
}

#[test]
fn a_relative_path_in_the_pointer_is_not_followed() {
    let usual = scratch("relative");
    std::fs::write(usual.join(POINTER), "somewhere/else").expect("written");
    assert_eq!(chosen(&usual), None);
}

#[test]
fn a_pointer_left_in_the_other_place_is_found() {
    let usual = scratch("also-usual");
    let packaged = scratch("also-packaged");
    let other = scratch("also-other");
    choose(&packaged, &[], &other).expect("written by the other install");
    assert_eq!(lives(usual.clone(), &[]), Lives::Usual(usual.clone()));
    assert_eq!(
        lives(usual, std::slice::from_ref(&packaged)),
        Lives::Chosen(other)
    );
}

#[test]
fn the_usual_place_wins_over_the_other_one() {
    let usual = scratch("wins-usual");
    let packaged = scratch("wins-packaged");
    let mine = scratch("wins-mine");
    let theirs = scratch("wins-theirs");
    choose(&packaged, &[], &theirs).expect("theirs");
    choose(&usual, &[], &mine).expect("mine");
    assert_eq!(chosen_among(&[usual, packaged]), Some(mine));
}

#[test]
fn choosing_clears_a_different_pointer_in_the_other_place() {
    let usual = scratch("clears-usual");
    let packaged = scratch("clears-packaged");
    let old = scratch("clears-old");
    let new = scratch("clears-new");
    choose(&packaged, &[], &old).expect("old");
    choose(&usual, std::slice::from_ref(&packaged), &new).expect("new");
    assert!(!packaged.join(POINTER).exists());
    assert_eq!(chosen(&usual), Some(new));
}

#[test]
fn choosing_keeps_a_pointer_in_the_other_place_that_says_the_same() {
    let usual = scratch("same-usual");
    let packaged = scratch("same-packaged");
    let dir = scratch("same-dir");
    choose(&packaged, &[], &dir).expect("there");
    choose(&usual, std::slice::from_ref(&packaged), &dir).expect("here");
    assert_eq!(chosen(&packaged), Some(dir));
}

#[test]
fn going_back_forgets_the_pointer_in_every_place() {
    let usual = scratch("every-usual");
    let packaged = scratch("every-packaged");
    let other = scratch("every-other");
    choose(&usual, &[], &other).expect("here");
    choose(&packaged, &[], &other).expect("there");
    choose(&usual, std::slice::from_ref(&packaged), &usual).expect("back");
    assert!(!usual.join(POINTER).exists());
    assert!(!packaged.join(POINTER).exists());
}

#[test]
fn a_folder_with_a_history_file_holds_a_history() {
    let dir = scratch("holds");
    assert!(!holds_history(&dir));
    std::fs::write(dir.join(HISTORY), b"ours").expect("db");
    assert!(holds_history(&dir));
}

#[test]
fn a_folder_holds_ours_with_any_one_of_a_history_a_config_or_a_pointer() {
    let empty = scratch("ours-empty");
    assert!(!holds_ours(&empty));
    for (name, file) in [
        ("ours-history", HISTORY),
        ("ours-config", CONFIG),
        ("ours-pointer", POINTER),
    ] {
        let dir = scratch(name);
        std::fs::write(dir.join(file), b"ours").expect("one of ours");
        assert!(holds_ours(&dir), "{file}");
    }
}

#[test]
fn a_folder_is_the_same_as_itself_even_before_it_exists() {
    let dir = scratch("same");
    let missing = dir.join("not-yet");
    assert!(same_folder(&missing, &missing));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_pointer_that_cannot_be_removed_is_an_error_not_a_success() {
    let usual = scratch("stuck");
    std::fs::create_dir_all(usual.join(POINTER)).expect("a folder where the pointer goes");
    assert!(choose(&usual, &[], &usual).is_err());
    let _ = std::fs::remove_dir_all(usual);
}
