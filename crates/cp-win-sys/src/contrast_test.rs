use super::*;

#[test]
fn windows_always_says_whether_a_contrast_theme_is_on() {
    assert!(wants_contrast().is_some());
}

#[test]
fn asking_twice_gives_the_same_answer() {
    assert_eq!(wants_contrast(), wants_contrast());
}

#[test]
fn a_window_colour_reads_as_light_or_dark_by_how_bright_it_looks() {
    let colour = |red: u32, green: u32, blue: u32| red | green << 8 | blue << 16;
    for light in [(255, 255, 255), (255, 250, 239), (255, 255, 0)] {
        assert!(reads_light(colour(light.0, light.1, light.2)), "{light:?}");
    }
    for dark in [(0, 0, 0), (32, 32, 32), (0, 0, 255), (45, 50, 54)] {
        assert!(!reads_light(colour(dark.0, dark.1, dark.2)), "{dark:?}");
    }
}
