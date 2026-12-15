use super::*;

#[test]
fn a_late_answer_is_picked_up_by_a_later_wait_on_the_same_read() {
    let (release, gate) = std::sync::mpsc::channel::<()>();
    let pending = begin(move || {
        let _ = gate.recv();
        42
    });
    assert_eq!(pending.wait(Duration::from_millis(20)), None, "not yet");
    release.send(()).expect("the source answers");
    assert_eq!(
        pending.wait(Duration::from_secs(5)),
        Some(42),
        "sin leer dos veces"
    );
    assert_eq!(
        pending.wait(Duration::from_millis(20)),
        None,
        "and once handed over, there is no more"
    );
}

#[test]
fn waiting_tells_a_read_still_running_from_one_whose_answer_is_spent() {
    let (release, gate) = std::sync::mpsc::channel::<()>();
    let pending = begin(move || {
        let _ = gate.recv();
        42
    });
    assert!(
        matches!(
            pending.waited(Duration::from_millis(20)),
            Waited::StillRunning
        ),
        "still working"
    );
    release.send(()).expect("the source answers");
    assert!(matches!(
        pending.waited(Duration::from_secs(5)),
        Waited::Answered(42)
    ));
    assert!(
        matches!(pending.waited(Duration::from_secs(5)), Waited::Gone),
        "a spent channel is not an expired deadline"
    );
}

#[test]
fn a_read_that_panics_is_gone_not_still_running() {
    let pending = begin(|| -> u8 { panic!("the provider died") });
    assert!(matches!(
        pending.waited(Duration::from_secs(5)),
        Waited::Gone
    ));
}

use std::sync::atomic::{AtomicBool, Ordering};

fn wait_until_free(busy: &AtomicBool) {
    let limit = std::time::Instant::now() + Duration::from_secs(5);
    while busy.load(Ordering::Acquire) {
        assert!(std::time::Instant::now() < limit, "nunca se liberó");
        std::thread::yield_now();
    }
}

#[test]
fn an_answer_within_patience_is_returned_and_frees_the_flag() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let answer = alone_within(&BUSY, Duration::from_secs(5), || Some(7));
    assert_eq!(answer, Some(7), "debía responder");
    assert!(!BUSY.load(Ordering::Acquire), "quedó ocupado");
}

#[test]
fn work_that_finds_nothing_gives_none_and_frees_the_flag() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let answer = alone_within(&BUSY, Duration::from_secs(5), || None::<u8>);
    assert_eq!(answer, None, "no había nada");
    assert!(!BUSY.load(Ordering::Acquire), "quedó ocupado");
}

#[test]
fn hung_work_gives_none_after_about_the_patience() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let (release, gate) = std::sync::mpsc::channel::<()>();
    let started = std::time::Instant::now();
    let answer = alone_within(&BUSY, Duration::from_millis(100), move || {
        let _ = gate.recv();
        Some(1)
    });
    let elapsed = started.elapsed();
    assert_eq!(answer, None, "debía rendirse");
    assert!(elapsed >= Duration::from_millis(100), "esperó de menos");
    assert!(elapsed < Duration::from_secs(3), "esperó de más");
    release.send(()).expect("the work is still listening");
    wait_until_free(&BUSY);
}

#[test]
fn a_second_call_waits_its_patience_while_the_first_hangs_and_never_runs() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    static RAN: AtomicBool = AtomicBool::new(false);
    let (release, gate) = std::sync::mpsc::channel::<()>();
    let first = alone_within(&BUSY, Duration::from_millis(50), move || {
        let _ = gate.recv();
        Some(1)
    });
    assert_eq!(first, None, "el primero sigue colgado");
    let started = std::time::Instant::now();
    let second = alone_within(&BUSY, Duration::from_millis(100), || {
        RAN.store(true, Ordering::Release);
        Some(2)
    });
    let elapsed = started.elapsed();
    assert_eq!(second, None, "debía rendirse");
    assert!(elapsed >= Duration::from_millis(100), "esperó de menos");
    assert!(elapsed < Duration::from_secs(3), "esperó de más");
    assert!(!RAN.load(Ordering::Acquire), "no debía ejecutarse");
    release.send(()).expect("the work is still listening");
    wait_until_free(&BUSY);
}

#[test]
fn a_second_call_made_while_the_first_is_slow_runs_when_it_frees_up() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let (release, gate) = std::sync::mpsc::channel::<()>();
    let first = alone_within(&BUSY, Duration::from_millis(50), move || {
        let _ = gate.recv();
        Some(1)
    });
    assert_eq!(first, None, "el primero sigue lento");
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        release.send(()).expect("the work is still listening");
    });
    let second = alone_within(&BUSY, Duration::from_secs(5), || Some(2));
    assert_eq!(second, Some(2), "debía esperar su turno");
    letting_go.join().expect("the releaser ends");
}

#[test]
fn work_that_panics_still_frees_the_flag() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let answer = alone_within(&BUSY, Duration::from_secs(5), || -> Option<u8> {
        panic!("the provider died")
    });
    assert_eq!(answer, None, "no hay respuesta");
    wait_until_free(&BUSY);
    let again = alone_within(&BUSY, Duration::from_secs(5), || Some(4));
    assert_eq!(again, Some(4), "debía volver a correr");
}

#[test]
fn once_the_hung_work_is_released_a_new_call_runs_again() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let (release, gate) = std::sync::mpsc::channel::<()>();
    let first = alone_within(&BUSY, Duration::from_millis(50), move || {
        let _ = gate.recv();
        Some(1)
    });
    assert_eq!(first, None, "el primero sigue colgado");
    release.send(()).expect("the work is still listening");
    wait_until_free(&BUSY);
    let again = alone_within(&BUSY, Duration::from_secs(5), || Some(3));
    assert_eq!(again, Some(3), "debía volver a correr");
}

#[test]
fn work_that_answers_within_the_patience_is_handed_back() {
    assert_eq!(anything_within(Duration::from_secs(5), || 7), Some(7));
}
