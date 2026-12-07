use super::Waking;
use super::there::{approves, named, ours, shown, stale};
use std::path::Path;
use std::path::PathBuf;
use windows::ApplicationModel::StartupTaskState;

#[test]
fn only_the_two_bytes_that_mean_the_person_turned_it_off_count_as_off() {
    assert!(!approves(&[3, 0, 0, 0]));
    assert!(!approves(&[6, 0, 0, 0]));
    assert!(approves(&[2, 0, 0, 0]));
    assert!(approves(&[0, 0, 0, 0]));
    assert!(approves(&[1, 0, 0, 0]));
    assert!(approves(&[]));
}

#[test]
fn an_entry_that_names_another_program_is_not_ours() {
    let exe = Path::new(r"C:\Programas\CopyPaste\cp-gui.exe");
    assert!(ours(r"C:\Programas\CopyPaste\cp-gui.exe", exe));
    assert!(ours(r#""C:\Programas\CopyPaste\cp-gui.exe""#, exe));
    assert!(ours(r#"  "c:\programas\copypaste\CP-GUI.EXE"  "#, exe));
    assert!(!ours(r"C:\Otro\cp-gui.exe", exe));
    assert!(!ours(r#""""#, exe));
    assert!(!ours("", exe));
}

#[test]
fn an_entry_with_arguments_is_not_taken_for_the_bare_path() {
    let exe = Path::new(r"C:\Programas\CopyPaste\cp-gui.exe");
    assert!(!ours(r"C:\Programas\CopyPaste\cp-gui.exe --hushed", exe));
    assert!(!ours(
        r#""C:\Programas\CopyPaste\cp-gui.exe" --hushed"#,
        exe
    ));
    assert!(!ours(r#""C:\Programas\CopyPaste\cp-gui.exe"#, exe));
}

#[test]
fn only_a_copy_running_from_windowsapps_counts_as_installed_from_the_store() {
    use super::there::packaged;
    assert!(packaged(Path::new(
        r"C:\Program Files\WindowsApps\CopyPaste_3.0.0.0_x64__abc\CopyPaste.exe"
    )));
    assert!(packaged(Path::new(
        r"C:\Program Files\windowsapps\CopyPaste\CopyPaste.exe"
    )));
    assert!(!packaged(Path::new(r"C:\Programas\CopyPaste\cp-gui.exe")));
    assert!(!packaged(Path::new(r"C:\Users\a\WindowsAppsX\cp-gui.exe")));
}

#[test]
fn a_bare_or_fully_quoted_path_is_named_and_anything_else_is_not() {
    let want = Some(PathBuf::from(r"C:\Programas\CopyPaste\cp-gui.exe"));
    assert_eq!(named(r"C:\Programas\CopyPaste\cp-gui.exe"), want);
    assert_eq!(named(r"  C:\Programas\CopyPaste\cp-gui.exe  "), want);
    assert_eq!(named(r#""C:\Programas\CopyPaste\cp-gui.exe""#), want);
    assert_eq!(named(r#"  "C:\Programas\CopyPaste\cp-gui.exe"  "#), want);
    assert_eq!(
        named(r#""C:\Program Files\CopyPaste\cp-gui.exe""#),
        Some(PathBuf::from(r"C:\Program Files\CopyPaste\cp-gui.exe"))
    );
    assert_eq!(
        named(r#""C:\Programas\CopyPaste\cp-gui.exe" --hushed"#),
        None
    );
    assert_eq!(named(r#""C:\Programas\CopyPaste\cp-gui.exe"#), None);
    assert_eq!(named(r#""""#), None);
    assert_eq!(named(""), None);
    assert_eq!(named("   "), None);
}

#[test]
fn an_entry_is_stale_only_when_it_names_an_absolute_path_that_is_gone() {
    let here = std::env::temp_dir().join("copypaste_waking_stale_probe.exe");
    std::fs::write(&here, b"").unwrap();
    let gone = std::env::temp_dir()
        .join("copypaste_waking_missing_dir")
        .join("cp-gui.exe");
    let present = here.display().to_string();
    let missing = gone.display().to_string();
    assert!(!stale(&present));
    assert!(!stale(&format!("\"{present}\"")));
    assert!(stale(&missing));
    assert!(stale(&format!("\"{missing}\"")));
    assert!(!stale(r"cp-gui.exe"));
    assert!(!stale(r"..\nowhere\cp-gui.exe"));
    assert!(!stale(&format!("\"{missing}\" --hushed")));
    assert!(!stale(&format!("\"{missing}")));
    assert!(!stale(""));
    assert!(!stale(r#""""#));
    std::fs::remove_file(&here).unwrap();
}

#[test]
fn an_unquoted_entry_with_arguments_or_a_non_program_is_never_taken_for_stale() {
    assert!(!stale(r"C:\Nowhere\Other\app.exe /silent"));
    assert!(!stale(r"C:\Nowhere\Other\app.exe --hushed"));
    assert!(!stale(r"C:\Nowhere\Other\script.cmd"));
    assert!(!stale(r"C:\Nowhere\Other"));
    assert!(stale(r"C:\Nowhere\Other\CP-GUI.EXE"));
}

#[test]
fn the_store_task_states_map_to_what_the_panel_shows() {
    let waking = |offered, wakes, theirs, managed| Waking {
        offered,
        wakes,
        theirs,
        managed,
    };
    assert_eq!(
        shown(Some(StartupTaskState::Enabled)),
        waking(true, true, false, false)
    );
    assert_eq!(
        shown(Some(StartupTaskState::Disabled)),
        waking(true, false, false, false)
    );
    assert_eq!(
        shown(Some(StartupTaskState::DisabledByUser)),
        waking(true, false, true, false)
    );
    assert_eq!(
        shown(Some(StartupTaskState::EnabledByPolicy)),
        waking(true, true, false, true)
    );
    assert_eq!(
        shown(Some(StartupTaskState::DisabledByPolicy)),
        waking(true, false, false, true)
    );
    assert_eq!(shown(None), waking(true, false, false, true));
}
