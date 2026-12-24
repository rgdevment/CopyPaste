use super::*;

fn waits(next: Next) -> u64 {
    match next {
        Next::LoadAfter(pause) => pause.as_secs(),
        Next::Close => panic!("it gave up"),
    }
}

#[test]
fn a_page_that_ended_loads_again_and_waits_longer_each_time() {
    let falls = Falls::default();
    let now = Instant::now();
    let pauses: Vec<u64> = (0..TRIES)
        .map(|_| waits(falls.fell("welcome", now)))
        .collect();
    assert_eq!(pauses, [2, 4, 8, 16, 32]);
}

#[test]
fn past_the_last_try_the_window_closes_instead_of_staying_blank() {
    let falls = Falls::default();
    let now = Instant::now();
    for _ in 0..TRIES {
        waits(falls.fell("main", now));
    }
    assert_eq!(falls.fell("main", now), Next::Close);
}

#[test]
fn a_window_opened_again_after_closing_starts_over() {
    let falls = Falls::default();
    let now = Instant::now();
    for _ in 0..=TRIES {
        falls.fell("main", now);
    }
    assert_eq!(waits(falls.fell("main", now)), 2);
}

#[test]
fn each_window_counts_its_own_and_old_falls_are_forgotten() {
    let falls = Falls::default();
    let now = Instant::now();
    waits(falls.fell("main", now));
    waits(falls.fell("main", now));
    assert_eq!(waits(falls.fell("welcome", now)), 2);
    assert_eq!(waits(falls.fell("main", now + WITHIN)), 2);
}

#[test]
fn each_window_goes_back_to_its_own_page() {
    assert_eq!(address("welcome"), "tauri://localhost/index.html#welcome");
    assert_eq!(address("ready"), "tauri://localhost/index.html#ready");
    assert_eq!(address("main"), "tauri://localhost/index.html");
    for label in ["welcome", "ready", "main"] {
        assert!(address(label).parse::<tauri::Url>().is_ok());
    }
}
