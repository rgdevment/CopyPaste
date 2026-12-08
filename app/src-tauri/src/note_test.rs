use super::*;

#[test]
fn the_log_sits_where_the_privacy_note_says_it_does() {
    let path = where_to();
    assert_eq!(
        path.file_name().and_then(|it| it.to_str()),
        Some("cp-gui.log")
    );
    if let Some(dir) = crate::settings::folder() {
        assert!(path.starts_with(dir));
    }
}

#[test]
fn the_tray_keeps_its_own_log_apart_from_the_panel() {
    let path = where_to();
    assert_ne!(
        path.file_name().and_then(|it| it.to_str()),
        Some("cp-panel.log"),
        "two processes writing the same file would interleave their lines"
    );
    if crate::settings::folder().is_some() {
        assert_eq!(
            path.parent().and_then(|dir| dir.file_name()),
            Some(std::ffi::OsStr::new("logs"))
        );
    }
}

#[test]
fn a_fault_keeps_only_plain_letters_digits_and_a_few_marks() {
    assert_eq!(
        fault_line("TypeError at main.js:10:5"),
        "the settings window failed: TypeError at main.js:10:5"
    );
    assert_eq!(
        fault_line("a_b-c$d.e:f"),
        "the settings window failed: a_b-c$d.e:f"
    );
}

#[test]
fn a_fault_drops_whatever_could_carry_what_the_person_wrote() {
    let said = fault_line("Bad “quote” /home/x\\y <b>é</b> 'a'\n\"b\" (c) [d] {e} @f #g");
    assert_eq!(
        said,
        "the settings window failed: Bad quote homexy bb ab c d e f g"
    );
}

#[test]
fn a_fault_is_one_line_of_at_most_160_characters_after_its_prefix() {
    let said = fault_line(&"a".repeat(1_000));
    assert_eq!(said.chars().count(), FAULT.chars().count() + 1 + 160);
    assert_eq!(said.lines().count(), 1);
    assert_eq!(fault_line(""), format!("{FAULT} "));
}
