use super::*;

#[test]
fn a_notice_closed_before_its_delay_is_never_shown() {
    let notice = Notice::after(Duration::from_secs(5), "moving");
    std::thread::sleep(Duration::from_millis(50));
    assert!(!notice.close());
}

#[test]
fn a_notice_kept_open_past_its_delay_is_shown() {
    let notice = Notice::after(Duration::from_millis(50), "moving");
    std::thread::sleep(Duration::from_millis(400));
    assert!(notice.close());
}

#[test]
fn dropping_a_notice_without_closing_it_ends_its_thread_promptly() {
    let notice = Notice::after(Duration::from_millis(50), "moving");
    std::thread::sleep(Duration::from_millis(400));
    let started = Instant::now();
    drop(notice);
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[test]
fn a_notice_with_no_delay_is_shown() {
    let notice = Notice::after(Duration::ZERO, "moving");
    std::thread::sleep(Duration::from_millis(400));
    assert!(notice.close());
}
