use super::tests::{SIZES, by_group, grouped_store, store_of_videos};
use super::*;

fn open(store: &Rc<Store>, filter: &Filter, plain: bool) -> Rc<Rows> {
    Rows::open(store.clone(), filter.clone(), 1_000, SIZES, plain, None)
}

fn seen_at(rows: &Rows, store: &Store, at: usize) -> Seen {
    let id = rows.rows.borrow()[at].id;
    store.seen_of(id).expect("a look").expect("still kept")
}

#[derive(Debug, PartialEq)]
struct Drawn {
    id: i32,
    heads: bool,
    pictured: bool,
    span: Option<(f32, f32)>,
}

fn drawn(rows: &Rows) -> Vec<Drawn> {
    let cards = (0..rows.row_count()).filter_map(|at| rows.row_data(at));
    let cards: Vec<Card> = cards.collect();
    let spans = (0..cards.len()).map(|at| rows.span_of(at));
    cards
        .iter()
        .zip(spans)
        .map(|(card, span)| Drawn {
            id: card.id,
            heads: card.heads_group,
            pictured: card.has_thumb,
            span,
        })
        .collect()
}

fn forgetting_each_one_draws_the_list_read_anew(store: &Rc<Store>, filter: &Filter, plain: bool) {
    let count = open(store, filter, plain).row_count();
    for turn in 0..count {
        let rows = open(store, filter, plain);
        drawn(&rows);
        let at = (turn * 5 + 1) % rows.row_count();
        let seen = seen_at(&rows, store, at);
        store.delete_seen(seen, 2_000).expect("deleted");
        assert_eq!(rows.forget(seen), Some(at));
        assert_eq!(rows.forget(seen), None, "it is gone already");
        assert_eq!(drawn(&rows), drawn(&open(store, filter, plain)), "row {at}");
    }
}

#[test]
fn forgetting_a_row_keeps_every_heading_and_height_as_if_read_anew() {
    let store = grouped_store(&[("a.com", 3), ("b.com", 1), ("c.com", 4)]);
    forgetting_each_one_draws_the_list_read_anew(&store, &by_group(), false);
}

#[test]
fn forgetting_a_row_leaves_the_broken_thumbnails_on_their_own_rows() {
    let store = store_of_videos(6);
    let filter = Filter {
        kinds: vec![cp_core::kind::Kind::Video],
        ..Default::default()
    };
    for id in [2, 5] {
        let broken = "/nowhere/to/be/found.png";
        store.set_thumb(id, Some(broken), 1).expect("thumb");
    }
    forgetting_each_one_draws_the_list_read_anew(&store, &filter, true);
}

#[test]
fn an_open_row_stays_open_when_one_above_it_is_forgotten() {
    let store = grouped_store(&[("a.com", 5)]);
    let rows = open(&store, &by_group(), false);
    rows.open_at(Some(3));
    let tall = rows.span_of(3).expect("a span").1;
    rows.forget(seen_at(&rows, &store, 1)).expect("listed");
    assert_eq!(rows.open.get(), Some(2));
    assert_eq!(rows.span_of(2).expect("a span").1, tall);
    rows.forget(seen_at(&rows, &store, 2)).expect("listed");
    assert_eq!(rows.open.get(), None);
}

#[test]
fn a_row_with_the_number_of_another_one_is_not_forgotten() {
    let store = grouped_store(&[("a.com", 2)]);
    let rows = open(&store, &by_group(), false);
    let mut other = seen_at(&rows, &store, 0);
    other.created_at += 1;
    assert_eq!(rows.forget(other), None);
    assert!(!rows.pinned(other, true));
    assert_eq!(rows.loaded(), 2);
}
