use super::*;
use std::sync::Mutex;
use std::sync::mpsc::{Sender, channel};

const LONG: Duration = Duration::from_secs(5);

fn answering(answer: Answer) -> Reader {
    Reader::new(move |_| answer.clone(), GIVES_UP_AFTER)
}

fn held(gives_up_after: Duration) -> (Sender<Answer>, Reader) {
    let (release, gate) = channel::<Answer>();
    let gate = Mutex::new(gate);
    let reader = Reader::new(
        move |image| {
            if !image.is_empty() {
                return Ok(Some("at once".into()));
            }
            gate.lock().expect("the gate").recv().unwrap_or(Err(Unread))
        },
        gives_up_after,
    );
    (release, reader)
}

#[test]
fn nothing_under_way_lands_nothing() {
    let mut reader = answering(Ok(None));
    assert!(reader.free());
    assert_eq!(reader.landed(Duration::ZERO), None);
}

#[test]
fn what_the_reading_answers_lands_with_the_item_it_was_for() {
    for (answer, found) in [
        (Ok(Some("words".to_owned())), Ok(Some("words".to_owned()))),
        (Ok(None), Ok(None)),
        (Err(Unread), Err("the system could not read it")),
    ] {
        let mut reader = answering(answer);
        reader.begin(7, 42, vec![1]);
        assert_eq!(
            reader.landed(LONG),
            Some(Landed {
                id: 7,
                was: 42,
                found
            })
        );
        assert!(reader.free());
    }
}

#[test]
fn a_reading_still_running_stays_until_it_answers() {
    let (release, mut reader) = held(GIVES_UP_AFTER);
    reader.begin(3, 9, Vec::new());
    assert_eq!(reader.landed(Duration::from_millis(20)), None);
    assert!(!reader.free());

    release.send(Ok(Some("late".into()))).expect("listening");

    assert_eq!(
        reader.landed(LONG),
        Some(Landed {
            id: 3,
            was: 9,
            found: Ok(Some("late".into()))
        })
    );
    assert!(reader.free());
}

#[test]
fn a_reading_that_panics_lands_as_failed_and_frees_the_reader() {
    let mut reader = Reader::new(|_| panic!("the provider died"), GIVES_UP_AFTER);
    reader.begin(1, 2, vec![1]);
    assert_eq!(
        reader.landed(LONG).map(|landed| landed.found),
        Some(Err("reading it did not survive"))
    );
    assert!(reader.free());
}

#[test]
fn a_reading_that_never_ends_is_given_up_on_and_another_can_begin() {
    let (release, mut reader) = held(Duration::ZERO);
    reader.begin(1, 2, Vec::new());
    assert_eq!(
        reader.landed(Duration::ZERO).map(|landed| landed.found),
        Some(Err("reading it never ended"))
    );
    assert!(reader.free());

    reader.begin(4, 5, vec![1]);
    assert_eq!(
        reader.landed(LONG),
        Some(Landed {
            id: 4,
            was: 5,
            found: Ok(Some("at once".into()))
        })
    );
    drop(release);
}

#[test]
fn an_answer_that_came_is_kept_even_past_the_time_to_give_up() {
    let mut reader = Reader::new(|_| Ok(Some("words".into())), Duration::ZERO);
    reader.begin(1, 2, vec![1]);
    assert_eq!(
        reader.landed(LONG).map(|landed| landed.found),
        Some(Ok(Some("words".into())))
    );
}

#[test]
fn once_too_many_readings_hang_no_more_begin_until_one_of_them_ends() {
    let (release, mut reader) = held(Duration::ZERO);
    for id in 0..MOST_HUNG as i64 {
        assert!(reader.free(), "reading {id} may begin");
        reader.begin(id, 0, Vec::new());
        assert!(reader.landed(Duration::ZERO).is_some());
    }
    assert!(!reader.free());

    release.send(Ok(None)).expect("listening");

    let limit = Instant::now() + LONG;
    while !reader.free() {
        assert!(Instant::now() < limit, "the reader never came free");
        std::thread::sleep(Duration::from_millis(5));
    }
}
