use super::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;

const LONG: Duration = Duration::from_secs(30);
const SOON: Duration = Duration::from_secs(10);

#[test]
fn takers_shorter_than_the_grace_never_overlap() {
    let turns = Turns::new(LONG);
    let inside = AtomicUsize::new(0);
    let most = AtomicUsize::new(0);
    let taken = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| {
                for _ in 0..100 {
                    let _turn = turns.take();
                    most.fetch_max(inside.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                    thread::yield_now();
                    inside.fetch_sub(1, Ordering::SeqCst);
                    taken.fetch_add(1, Ordering::SeqCst);
                }
            });
        }
    });
    assert_eq!(most.load(Ordering::SeqCst), 1);
    assert_eq!(taken.load(Ordering::SeqCst), 600);
}

#[test]
fn a_dropped_turn_frees_the_waiter_long_before_the_grace() {
    let turns = Turns::new(LONG);
    let first = turns.take();
    let started = Instant::now();
    thread::scope(|scope| {
        let waiter = scope.spawn(|| drop(turns.take()));
        thread::sleep(Duration::from_millis(100));
        assert!(!waiter.is_finished());
        drop(first);
    });
    assert!(started.elapsed() < SOON);
}

#[test]
fn a_holder_is_taken_over_once_the_grace_is_past_and_not_before() {
    let grace = Duration::from_millis(200);
    let turns = Turns::new(grace);
    let started = Instant::now();
    let _stuck = turns.take();
    let _next = turns.take();
    assert!(started.elapsed() >= grace);
    assert!(started.elapsed() < SOON);
}

#[test]
fn a_holder_that_was_taken_over_cannot_free_the_turn_of_the_next() {
    let turns = Turns::new(Duration::from_secs(2));
    let stuck = turns.take();
    let next = turns.take();
    drop(stuck);
    let third = AtomicBool::new(false);
    thread::scope(|scope| {
        scope.spawn(|| {
            let _turn = turns.take();
            third.store(true, Ordering::SeqCst);
        });
        thread::sleep(Duration::from_millis(100));
        assert!(!third.load(Ordering::SeqCst));
        drop(next);
    });
    assert!(third.load(Ordering::SeqCst));
}

#[test]
fn a_take_is_immediate_once_every_turn_is_dropped() {
    let turns = Turns::new(LONG);
    drop(turns.take());
    drop(turns.take());
    let started = Instant::now();
    drop(turns.take());
    assert!(started.elapsed() < SOON);
}
