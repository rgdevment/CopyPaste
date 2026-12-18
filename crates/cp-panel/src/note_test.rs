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

type Hook = Box<dyn Fn(&std::panic::PanicHookInfo<'_>) + Sync + Send + 'static>;

static HOOKED: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct Borrowed {
    before: Option<Hook>,
    _turn: std::sync::MutexGuard<'static, ()>,
}

fn borrow_the_hook() -> Borrowed {
    let turn = HOOKED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    Borrowed {
        before: Some(std::panic::take_hook()),
        _turn: turn,
    }
}

impl Drop for Borrowed {
    fn drop(&mut self) {
        if let Some(before) = self.before.take() {
            std::panic::set_hook(before);
        }
    }
}

fn breaks(thread: std::thread::Builder, said: &'static str) -> std::thread::ThreadId {
    let broken = thread
        .spawn(move || std::panic::panic_any(said))
        .expect("a thread to break");
    let id = broken.thread().id();
    let _ = broken.join();
    id
}

static ENDED: std::sync::Mutex<Vec<std::thread::ThreadId>> = std::sync::Mutex::new(Vec::new());

fn count_the_end(_: &str) {
    ENDED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push(std::thread::current().id());
}

fn ends_by(thread: std::thread::ThreadId) -> usize {
    ENDED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .iter()
        .filter(|one| **one == thread)
        .count()
}

#[test]
fn a_panic_ends_the_panel_unless_a_helper_had_it() {
    let hook = borrow_the_hook();
    end_on_panic(count_the_end);
    let watcher = breaks(std::thread::Builder::new(), "the clipboard watcher broke");
    let errands = breaks(
        std::thread::Builder::new().name(ERRANDS.to_owned()),
        "a thumbnail broke",
    );
    drop(hook);
    assert_eq!(ends_by(watcher), 1, "a watcher that broke ends the panel");
    assert_eq!(
        ends_by(errands),
        0,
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
    let hook = borrow_the_hook();
    catch_panics();
    breaks(
        std::thread::Builder::new().name("the-thread-that-broke".to_owned()),
        "a catch_panics test broke on purpose",
    );
    drop(hook);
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

#[test]
fn what_this_thread_notes_is_heard_and_what_another_thread_notes_is_not() {
    let heard = heard_during(|| {
        note("line from the own thread");
        std::thread::spawn(|| note("line from another thread"))
            .join()
            .expect("the other thread finished");
    });
    assert!(heard.contains("line from the own thread"), "{heard}");
    assert!(!heard.contains("line from another thread"), "{heard}");
}

#[test]
fn lines_are_heard_in_order_one_per_line() {
    let heard = heard_during(|| {
        note("first");
        note("second");
    });
    assert_eq!(heard, "first\nsecond");
}

#[test]
fn nothing_noted_is_heard_as_an_empty_string() {
    assert_eq!(heard_during(|| {}), "");
}

#[test]
fn an_inner_listener_hears_only_its_own_lines_and_the_outer_one_keeps_what_it_heard_around_it() {
    let mut inner = String::new();
    let outer = heard_during(|| {
        note("before inner");
        inner = heard_during(|| note("inside inner"));
        note("after inner");
    });
    assert_eq!(inner, "inside inner");
    assert_eq!(outer, "before inner\nafter inner");
}

#[test]
fn what_is_noted_after_listening_is_not_heard_by_anyone() {
    let _ = heard_during(|| note("while listening"));
    let later = heard_during(|| {});
    assert_eq!(later, "");
}

#[test]
fn the_log_folder_belongs_to_this_process_inside_the_tests_folder() {
    let ours = folder();
    assert_eq!(
        ours.file_name().and_then(|name| name.to_str()),
        Some(std::process::id().to_string().as_str())
    );
    assert_eq!(
        ours.parent(),
        Some(std::env::temp_dir().join("cp-panel-tests").as_path())
    );
}

#[test]
fn a_stale_file_is_swept_and_a_fresh_one_is_kept() {
    let dir = tempfile::tempdir().expect("a folder to sweep");
    let old = dir.path().join("old.log");
    let fresh = dir.path().join("fresh.log");
    std::fs::write(&old, b"old").expect("an old file");
    std::fs::write(&fresh, b"fresh").expect("a fresh file");
    std::fs::File::options()
        .write(true)
        .open(&old)
        .and_then(|file| file.set_modified(std::time::UNIX_EPOCH))
        .expect("the file is made old");
    sweep_stale(dir.path(), STALE_AFTER);
    assert!(!old.exists(), "a day-old file survived the sweep");
    assert!(fresh.exists(), "a fresh file was swept");
}

fn age(folder: &Path) {
    let mut options = std::fs::File::options();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.write(true).custom_flags(0x0200_0000);
    }
    #[cfg(not(windows))]
    options.read(true);
    options
        .open(folder)
        .and_then(|handle| handle.set_modified(std::time::UNIX_EPOCH))
        .expect("the folder is made old");
}

#[test]
fn a_stale_folder_is_swept_with_what_it_holds_and_a_fresh_one_is_kept() {
    let dir = tempfile::tempdir().expect("a folder to sweep");
    let old = dir.path().join("1111");
    let fresh = dir.path().join("2222");
    for folder in [&old, &fresh] {
        std::fs::create_dir(folder).expect("a process folder");
        std::fs::write(folder.join("cp-panel.log"), b"line").expect("a log inside");
    }
    age(&old);
    sweep_stale(dir.path(), STALE_AFTER);
    assert!(!old.exists(), "a day-old folder survived the sweep");
    assert!(
        fresh.join("cp-panel.log").exists(),
        "a fresh folder was swept"
    );
}

#[test]
fn sweeping_a_folder_that_is_not_there_does_nothing() {
    let dir = tempfile::tempdir().expect("a folder");
    sweep_stale(&dir.path().join("missing"), STALE_AFTER);
    assert!(dir.path().exists());
}

#[test]
fn a_listener_whose_work_fell_still_gives_the_outer_one_back() {
    let outer = heard_during(|| {
        note("before the fall");
        let _ = std::panic::catch_unwind(|| {
            heard_during(|| {
                note("inside the fall");
                panic!("the work fell on purpose");
            })
        });
        note("after the fall");
    });
    assert_eq!(outer, "before the fall\nafter the fall");
}
