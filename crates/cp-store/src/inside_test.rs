use super::*;
use crate::Store;
use crate::seek::WORD_COLUMNS;
use cp_core::search::{holds_inside, indexed_words, terms_of};

fn store_with(texts: &[&str]) -> Store {
    let store = Store::in_memory().expect("schema");
    for (at, text) in texts.iter().enumerate() {
        store
            .insert_text(&format!("uuid-{at}"), text, at as i64 + 1)
            .expect("insert");
    }
    store
}

fn inside(vocabulary: &Vocabulary, store: &Store, query: &str) -> Vec<String> {
    let mut terms = terms_of(query);
    vocabulary.fill(store.raw(), &mut terms).expect("filled");
    terms.remove(0).inside
}

#[test]
fn a_word_where_the_fragment_is_only_at_the_start_is_not_listed() {
    let store = store_with(&["pastel colours", "copypaste"]);
    let vocabulary = Vocabulary::default();
    assert_eq!(inside(&vocabulary, &store, "paste"), ["copypaste"]);
}

#[test]
fn a_word_as_long_as_the_fragment_is_not_listed() {
    let store = store_with(&["paste", "apaste"]);
    let vocabulary = Vocabulary::default();
    assert_eq!(inside(&vocabulary, &store, "paste"), ["apaste"]);
}

#[test]
fn a_term_too_short_gets_no_words() {
    let store = store_with(&["copypaste"]);
    let vocabulary = Vocabulary::default();
    assert!(inside(&vocabulary, &store, "pas").is_empty());
}

#[test]
fn a_fragment_held_by_the_most_allowed_words_lists_them_all_sorted_by_term() {
    let store = store_with(&["cpaste", "bpaste", "apaste", "paste"]);
    let vocabulary = Vocabulary::default();
    vocabulary.set_most(3);
    let mut terms = terms_of("paste");
    vocabulary.fill(store.raw(), &mut terms).expect("filled");
    assert_eq!(terms[0].inside, ["apaste", "bpaste", "cpaste"]);
    assert!(!terms[0].inside_wide);
}

#[test]
fn a_fragment_held_by_one_word_more_than_allowed_goes_wide_with_no_list() {
    let store = store_with(&["dpaste", "cpaste", "bpaste", "apaste"]);
    let vocabulary = Vocabulary::default();
    vocabulary.set_most(3);
    let mut terms = terms_of("paste");
    vocabulary.fill(store.raw(), &mut terms).expect("filled");
    assert!(terms[0].inside.is_empty());
    assert!(terms[0].inside_wide);
}

#[test]
fn a_word_repeated_in_many_items_counts_once_towards_the_most() {
    let store = store_with(&["apaste x", "apaste y", "apaste z", "bpaste"]);
    let vocabulary = Vocabulary::default();
    vocabulary.set_most(2);
    assert_eq!(inside(&vocabulary, &store, "paste"), ["apaste", "bpaste"]);
}

#[test]
fn a_word_added_after_the_first_search_on_the_same_connection_is_found() {
    let store = store_with(&["copypaste"]);
    let vocabulary = Vocabulary::default();
    assert_eq!(inside(&vocabulary, &store, "paste"), ["copypaste"]);
    store.insert_text("later", "megapaste", 50).expect("insert");
    assert_eq!(
        inside(&vocabulary, &store, "paste"),
        ["copypaste", "megapaste"]
    );
}

#[test]
fn a_word_written_by_a_second_connection_on_the_same_file_is_found_on_the_first_search() {
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("history.db");
    let first = Store::open(&path).expect("first");
    first.insert_text("a", "copypaste", 1).expect("insert");
    let vocabulary = Vocabulary::default();
    assert_eq!(inside(&vocabulary, &first, "paste"), ["copypaste"]);
    let second = Store::open(&path).expect("second");
    second.insert_text("b", "megapaste", 2).expect("insert");
    assert_eq!(
        inside(&vocabulary, &first, "paste"),
        ["copypaste", "megapaste"]
    );
}

#[test]
fn a_label_set_on_an_existing_item_makes_its_new_word_findable() {
    let store = store_with(&["plain note"]);
    let id: i64 = store
        .raw()
        .query_row("SELECT id FROM items", [], |row| row.get(0))
        .expect("id");
    let vocabulary = Vocabulary::default();
    assert!(inside(&vocabulary, &store, "paste").is_empty());
    store
        .set_label(id, Some("superpaste"), 5)
        .expect("labelled");
    assert_eq!(inside(&vocabulary, &store, "paste"), ["superpaste"]);
}

#[test]
fn a_deleted_item_breaks_nothing_and_the_others_are_still_found() {
    let store = store_with(&["gonepaste", "keptpaste"]);
    let vocabulary = Vocabulary::default();
    let id: i64 = store
        .raw()
        .query_row(
            "SELECT id FROM items WHERE search_text LIKE 'gone%'",
            [],
            |row| row.get(0),
        )
        .expect("id");
    assert_eq!(inside(&vocabulary, &store, "paste").len(), 2);
    store.mark_deleted(id, 9).expect("deleted");
    let words = inside(&vocabulary, &store, "paste");
    assert!(words.contains(&"keptpaste".to_owned()));
    assert_eq!(
        inside(&Vocabulary::default(), &store, "paste"),
        ["keptpaste"]
    );
}

fn indexed_terms(store: &Store) -> std::collections::BTreeSet<String> {
    let mut stmt = store
        .raw()
        .prepare(&format!(
            "SELECT DISTINCT term FROM temp.items_words WHERE col IN {WORD_COLUMNS}"
        ))
        .expect("prepared");
    stmt.query_map([], |row| row.get::<_, String>(0))
        .expect("queried")
        .map(|term| term.expect("a term"))
        .filter(|term| holds_inside(term))
        .collect()
}

fn stored_words(store: &Store) -> std::collections::BTreeSet<String> {
    let mut stmt = store
        .raw()
        .prepare("SELECT search_text, search_label, search_app, search_ocr FROM items")
        .expect("prepared");
    let rows: Vec<[String; 4]> = stmt
        .query_map([], |row| {
            Ok([row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?])
        })
        .expect("queried")
        .map(|row| row.expect("a row"))
        .collect();
    rows.iter()
        .flatten()
        .flat_map(|column| indexed_words(column))
        .filter(|word| holds_inside(word))
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_words_the_catch_up_reads_are_the_terms_the_index_holds_in_every_script() {
    let store = store_with(&[
        "हिन्दीपरीक्षा परीक्षा",
        "ภาษาไทยทดสอบ",
        "مَرْحَبًا بِالْعَالَمِ مرحباكلمة",
        "ＣＯＰＹＰＡＳＴＥ ｆｕｌｌｗｉｄｔｈ",
        "pre\u{E000}fixpaste mid\u{F0001}dlepaste",
        "café naïveté nin\u{303}osgrandes",
        "co-pypaste it's undersc_ored",
    ]);
    let stored = stored_words(&store);
    assert!(!stored.is_empty());
    assert_eq!(stored, indexed_terms(&store));
}

#[test]
fn the_marks_are_the_newest_id_and_the_latest_change_and_never_a_day_to_come() {
    let empty = Store::in_memory().expect("schema");
    assert_eq!(marks_of(empty.raw()).expect("marked"), (0, 0));

    let store = store_with(&["alpha one", "beta two", "gamma three"]);
    assert_eq!(
        marks_of(store.raw()).expect("marked"),
        (3, 3),
        "the id of the newest and the latest time any of them changed"
    );

    let future = i64::MAX / 2;
    store
        .raw()
        .execute("UPDATE items SET updated_at = ?1 WHERE id = 1", [future])
        .expect("moved");
    let before = now_ms();
    let (id, at) = marks_of(store.raw()).expect("marked");
    assert_eq!(id, 3);
    assert!(
        at >= before && at <= now_ms(),
        "a clock that ran ahead is held at now: {at}"
    );
}

#[test]
fn now_is_the_real_clock_in_milliseconds() {
    let real = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("after the epoch")
        .as_millis() as i64;
    let said = now_ms();
    assert!(
        (said - real).abs() < 10_000,
        "now_ms said {said} when it was {real}"
    );
}

fn a_known_that_holds(loaded: usize, growth: usize) -> (Known, Store) {
    let store = store_with(&["megapaste"]);
    let word = "megapaste".len() + 1;
    let known = Known {
        stamp: (0, 0),
        seen_id: 0,
        seen_at: 0,
        loaded,
        text: "a".repeat(loaded + growth - word),
        starts: Vec::new(),
        added: HashSet::new(),
    };
    (known, store)
}

#[test]
fn what_arrived_since_is_added_and_remembered_up_to_where_it_is_worth_it() {
    let (mut known, store) = a_known_that_holds(0, 10);
    let stamp = stamp_of(store.raw()).expect("stamped");
    let before = now_ms();
    assert!(known.catch_up(store.raw(), stamp).expect("caught up"));
    assert_eq!(known.stamp, stamp, "it is now as current as the database");
    assert_eq!(known.seen_id, 1);
    assert!(
        known.seen_at > 0 && known.seen_at <= now_ms().max(before),
        "it saw the change at {}",
        known.seen_at
    );
    assert!(known.added.contains("megapaste"));
    assert_eq!(
        known.loaded, 0,
        "what it loaded at first is not what it caught"
    );
    assert!(known.text.ends_with("megapaste\n"));
}

#[test]
fn a_vocabulary_that_grew_too_much_since_it_was_loaded_is_loaded_again() {
    let caught = |loaded, growth| {
        let (mut known, store) = a_known_that_holds(loaded, growth);
        let stamp = stamp_of(store.raw()).expect("stamped");
        known.catch_up(store.raw(), stamp).expect("caught up")
    };
    let floor = 64 * 1024;
    assert!(caught(1_000, floor), "up to the floor is not too much");
    assert!(!caught(1_000, floor + 1), "one byte past it is");
    assert!(caught(0, floor));
    assert!(!caught(0, floor + 1));

    let big = 400_000;
    assert!(
        caught(big, floor + 5_000),
        "a quarter of a big one is more than the floor"
    );
    assert!(caught(big, big / 4), "exactly a quarter is not too much");
    assert!(!caught(big, big / 4 + 1), "a byte more than a quarter is");
    assert!(!caught(big, big / 4 + 10_000));
}

#[test]
fn a_search_after_a_few_new_words_adds_them_instead_of_loading_everything_again() {
    let store = store_with(&["copypaste"]);
    let vocabulary = Vocabulary::default();
    assert_eq!(inside(&vocabulary, &store, "paste"), ["copypaste"]);
    store.insert_text("later", "megapaste", 50).expect("insert");
    assert_eq!(
        inside(&vocabulary, &store, "paste"),
        ["copypaste", "megapaste"]
    );
    let held = vocabulary.known.borrow();
    let known = held.as_ref().expect("held");
    assert!(
        known.added.contains("megapaste"),
        "it came from catching up and not from a new load"
    );
    assert!(known.loaded < known.text.len());
}

#[test]
fn a_vocabulary_that_had_to_load_again_keeps_nothing_it_had_caught() {
    let store = store_with(&["copypaste"]);
    let vocabulary = Vocabulary::default();
    assert_eq!(inside(&vocabulary, &store, "paste"), ["copypaste"]);
    let words: Vec<String> = (0..5_000).map(|n| format!("zq{n:012}")).collect();
    for (n, chunk) in words.chunks(100).enumerate() {
        store
            .insert_text(&format!("bulk-{n}"), &chunk.join(" "), 100 + n as i64)
            .expect("insert");
    }
    inside(&vocabulary, &store, "paste");
    let held = vocabulary.known.borrow();
    let known = held.as_ref().expect("held");
    assert!(
        known.added.is_empty(),
        "too much to catch: it loaded it all"
    );
    assert_eq!(known.loaded, known.text.len());
}

#[test]
fn a_change_a_little_older_than_the_last_one_seen_is_still_caught_for_the_clocks_sake() {
    let caught = |older_by: i64| {
        let seen = 10_000_000;
        let store = Store::in_memory().expect("schema");
        store
            .insert_text("late", "megapaste", seen - older_by)
            .expect("insert");
        let mut known = Known {
            stamp: (0, 0),
            seen_id: 1,
            seen_at: seen,
            loaded: 0,
            text: String::new(),
            starts: Vec::new(),
            added: HashSet::new(),
        };
        let stamp = stamp_of(store.raw()).expect("stamped");
        assert!(known.catch_up(store.raw(), stamp).expect("caught up"));
        known.added.contains("megapaste")
    };
    assert!(caught(0));
    assert!(caught(2 * 60_000), "two minutes behind is clock skew");
    assert!(caught(5 * 60_000), "five minutes is the most it forgives");
    assert!(!caught(5 * 60_000 + 1), "and not a millisecond more");
}
