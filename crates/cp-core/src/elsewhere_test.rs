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
    assert_eq!(lived_in(usual.clone()), usual);
}

#[test]
fn a_chosen_folder_that_exists_is_where_the_data_lives() {
    let usual = scratch("usual");
    let other = scratch("other");
    choose(&usual, &other).expect("chosen");
    assert_eq!(chosen(&usual), Some(other.clone()));
    assert_eq!(lived_in(usual), other);
}

#[test]
fn a_chosen_folder_that_went_away_falls_back_to_the_usual_one() {
    let usual = scratch("gone-usual");
    let other = scratch("gone-other");
    choose(&usual, &other).expect("chosen");
    std::fs::remove_dir_all(&other).expect("unplugged");
    assert_eq!(chosen(&usual), Some(other));
    assert_eq!(lived_in(usual.clone()), usual);
}

#[test]
fn choosing_the_usual_folder_forgets_the_other_one() {
    let usual = scratch("back-usual");
    let other = scratch("back-other");
    choose(&usual, &other).expect("chosen");
    choose(&usual, &usual).expect("back");
    assert!(!usual.join(POINTER).exists());
    assert_eq!(lived_in(usual.clone()), usual);
    choose(&usual, &usual).expect("twice is no trouble");
}

#[test]
fn a_relative_path_in_the_pointer_is_not_followed() {
    let usual = scratch("relative");
    std::fs::write(usual.join(POINTER), "somewhere/else").expect("written");
    assert_eq!(chosen(&usual), None);
}
