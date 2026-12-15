use super::*;

#[test]
fn what_is_held_past_the_limit_lets_go_of_the_oldest_first() {
    let mut held = Held::default();
    assert!(held.hold(1, 40, 100).is_empty());
    assert!(held.hold(2, 40, 100).is_empty());
    assert_eq!(held.hold(3, 40, 100), [1]);
    assert_eq!(held.used(), 80);
}

#[test]
fn a_touched_picture_outlives_an_untouched_one() {
    let mut held = Held::default();
    held.hold(1, 40, 100);
    held.hold(2, 40, 100);
    held.touch(1);
    assert_eq!(held.hold(3, 40, 100), [2]);
    assert_eq!(held.used(), 80);
}

#[test]
fn a_picture_bigger_than_the_budget_is_still_held_alone() {
    let mut held = Held::default();
    held.hold(1, 40, 100);
    assert_eq!(held.hold(2, 500, 100), [1]);
    assert_eq!(held.used(), 500);
    assert!(held.hold(2, 500, 100).is_empty(), "never lets go of itself");
    assert_eq!(held.used(), 500);
}

#[test]
fn forgetting_a_picture_frees_its_bytes_and_a_stranger_frees_nothing() {
    let mut held = Held::default();
    held.hold(1, 40, 100);
    held.hold(2, 30, 100);
    held.forget(1);
    held.forget(9);
    assert_eq!(held.used(), 30);
    assert!(held.hold(3, 60, 100).is_empty());
}

fn asked(shelf: u64, id: i64) -> Asked {
    Asked {
        shelf,
        id,
        epoch: 0,
        path: format!("{id}.png"),
    }
}

#[test]
fn the_newest_request_is_answered_first() {
    let mut waiting = Waiting::default();
    for id in 1..=3 {
        waiting.push(asked(1, id));
    }
    let order: Vec<i64> = std::iter::from_fn(|| waiting.next())
        .map(|one| one.id)
        .collect();
    assert_eq!(order, [3, 2, 1]);
}

#[test]
fn asking_for_the_same_picture_again_keeps_one_request_and_makes_it_the_newest() {
    let mut waiting = Waiting::default();
    waiting.push(asked(1, 1));
    waiting.push(asked(1, 2));
    waiting.push(asked(2, 1));
    waiting.push(asked(1, 1));
    let order: Vec<(u64, i64)> = std::iter::from_fn(|| waiting.next())
        .map(|one| (one.shelf, one.id))
        .collect();
    assert_eq!(order, [(1, 1), (2, 1), (1, 2)]);
}

#[test]
fn only_the_newest_forty_eight_requests_are_kept() {
    let mut waiting = Waiting::default();
    for id in 0..60 {
        waiting.push(asked(1, id));
    }
    let order: Vec<i64> = std::iter::from_fn(|| waiting.next())
        .map(|one| one.id)
        .collect();
    assert_eq!(order.len(), 48);
    assert_eq!(order.first(), Some(&59));
    assert_eq!(order.last(), Some(&12));
}

#[test]
fn a_png_file_is_read_as_pixels_of_its_size() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("a.png");
    image::RgbaImage::from_pixel(20, 10, image::Rgba([1, 2, 3, 255]))
        .save(&path)
        .expect("drawn");
    let pixels = read(&path.to_string_lossy()).expect("read");
    assert_eq!((pixels.width(), pixels.height()), (20, 10));
}

#[test]
fn a_missing_or_garbage_file_reads_as_nothing() {
    let dir = tempfile::tempdir().expect("a folder");
    let garbage = dir.path().join("b.png");
    std::fs::write(&garbage, b"not a picture").expect("written");
    assert!(read(&garbage.to_string_lossy()).is_none());
    assert!(read(&dir.path().join("none.png").to_string_lossy()).is_none());
}

#[test]
fn a_request_pushed_out_of_the_queue_is_handed_back_so_it_can_be_asked_again() {
    let mut waiting = Waiting::default();
    for id in 0..48 {
        assert_eq!(waiting.push(asked(1, id)), None);
    }
    assert_eq!(waiting.push(asked(1, 48)), Some(asked(1, 0)));
}

#[test]
fn the_requests_of_a_list_that_is_gone_are_dropped_and_the_others_stay() {
    let mut waiting = Waiting::default();
    waiting.push(asked(1, 10));
    waiting.push(asked(2, 20));
    waiting.push(asked(1, 11));
    waiting.drop_shelf(1);
    assert_eq!(waiting.next(), Some(asked(2, 20)));
    assert_eq!(waiting.next(), None);
}

#[test]
fn pictures_that_fill_the_budget_exactly_are_all_kept() {
    let mut held = Held::default();
    assert!(held.hold(1, 10, 20).is_empty());
    assert!(held.hold(2, 10, 20).is_empty());
    assert_eq!(held.used(), 20);
}

#[test]
fn every_list_gets_a_shelf_of_its_own() {
    assert_ne!(next_shelf(), next_shelf());
}

#[test]
fn the_budget_set_is_the_budget_read() {
    let before = held_at_most();
    hold_at_most(12_345);
    assert_eq!(held_at_most(), 12_345);
    hold_at_most(before);
}
