use super::*;

#[test]
fn the_log_sits_where_the_privacy_note_says_it_does() {
    let where_it_is = where_to();
    assert!(where_it_is.starts_with(folder()));
    assert_eq!(
        where_it_is.file_name().and_then(|name| name.to_str()),
        Some("cp-panel.log")
    );
}

#[test]
fn what_the_tests_note_never_reaches_the_real_log() {
    let where_it_is = where_to();
    assert!(where_it_is.starts_with(std::env::temp_dir()));
    if let Some(real) = crate::here::data_dir() {
        assert!(
            !where_it_is.starts_with(real),
            "a test would leave its lines in the log of whoever runs it"
        );
    }
}

#[test]
fn what_the_log_holds_is_only_readable_by_whoever_copied_it() {
    let dir = std::env::temp_dir().join(format!("cp-panel-guard-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder to write in");
    let path = dir.join("cp-panel.log");
    std::fs::write(&path, b"a line\n").expect("a log");
    guard(&path, 0o600);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path)
            .expect("is here")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "the log is nobody else's business");
    }
    #[cfg(not(unix))]
    assert!(path.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn only_the_helpers_may_fall_without_taking_the_panel_down() {
    assert!(spared(Some(ERRANDS)));
    assert!(spared(Some(COUNTER)));
    assert!(spared(Some(LINGERING)));
    assert!(
        spared(Some(SCREENSHOTS)),
        "a screenshot that cannot be read is no reason to end the panel"
    );
    assert!(
        spared(Some(FORMING)),
        "a form that cannot be made is no reason to end the panel"
    );
    assert!(
        !spared(Some("main")),
        "the window cannot go on without its loop"
    );
    assert!(
        !spared(None),
        "the clipboard watcher and the orders reader have no name, and the panel is useless without them"
    );
}

static ENDED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn count_the_end(_: &str) {
    ENDED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
}

#[test]
fn a_panic_ends_the_panel_unless_a_helper_had_it() {
    let before = std::panic::take_hook();
    end_on_panic(count_the_end);
    let _ = std::thread::spawn(|| panic!("the clipboard watcher broke")).join();
    let after_the_watcher = ENDED.load(std::sync::atomic::Ordering::SeqCst);
    let _ = std::thread::Builder::new()
        .name(ERRANDS.to_owned())
        .spawn(|| panic!("a thumbnail broke"))
        .expect("a thread to break")
        .join();
    let after_the_errands = ENDED.load(std::sync::atomic::Ordering::SeqCst);
    std::panic::set_hook(before);
    assert_eq!(after_the_watcher, 1, "a watcher that broke ends the panel");
    assert_eq!(
        after_the_errands, 1,
        "a thumbnail that broke only takes its own thread"
    );
}

#[test]
fn outside_the_tests_the_log_lives_in_the_logs_folder_of_the_data() {
    if let Some(dir) = crate::here::data_dir() {
        assert_eq!(real_folder(), dir.join("logs"));
    }
    assert_ne!(
        real_folder(),
        folder(),
        "the tests never write where the user reads"
    );
}

#[test]
fn what_is_noted_lands_in_the_log() {
    let said = format!(
        "a line only this test writes, from process {}",
        std::process::id()
    );
    note(&said);
    let log = std::fs::read_to_string(where_to()).expect("the log was written");
    assert!(log.lines().any(|line| line.contains(&said)), "{log}");
}

#[test]
fn a_panic_is_written_to_the_log_with_where_it_came_from() {
    let before = std::panic::take_hook();
    catch_panics();
    let _ = std::thread::Builder::new()
        .name("the-thread-that-broke".to_owned())
        .spawn(|| panic!("a catch_panics test broke on purpose"))
        .expect("a thread to break")
        .join();
    std::panic::set_hook(before);
    let log = std::fs::read_to_string(where_to()).expect("the log was written");
    let line = log
        .lines()
        .rev()
        .find(|line| line.contains("a catch_panics test broke on purpose"))
        .expect("the panic was noted");
    assert!(line.contains(cp_core::note::PANICKED), "{line}");
    assert!(line.contains("the-thread-that-broke"), "{line}");
}

#[cfg(not(target_os = "macos"))]
#[test]
fn only_macos_can_tell_where_its_code_was_loaded() {
    assert_eq!(image_base(), None);
}

const CHILD: &str = "COPYPASTE_NOTE_TEST_CHILD";

#[test]
#[ignore = "runs inside the test that reads what it prints"]
fn what_the_child_prints() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    well(Trouble::ClipboardDenied);
    trouble(
        Trouble::ClipboardDenied,
        "the child could not read the clipboard",
    );
}

#[test]
fn what_the_panel_prints_is_one_line_per_trouble_and_per_relief() {
    let out = std::process::Command::new(std::env::current_exe().expect("this test"))
        .args([
            "--exact",
            "note::tests::what_the_child_prints",
            "--ignored",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .output()
        .expect("a child to run");
    assert!(out.status.success(), "{out:?}");
    let printed = String::from_utf8_lossy(&out.stdout);
    let key = Trouble::ClipboardDenied.key();
    let lines: Vec<&str> = printed.lines().collect();
    let well_at = lines.iter().position(|line| *line == format!("well {key}"));
    let trouble_at = lines
        .iter()
        .position(|line| *line == format!("trouble {key}"));
    assert!(well_at.is_some(), "{printed}");
    assert!(well_at < trouble_at, "{printed}");
}
