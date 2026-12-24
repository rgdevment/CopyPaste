use super::*;

const LISTED_ROW: f32 = 32.0;

pub const SIZES: Metrics = Metrics {
    body_json: 59.0,
    body_link: 36.0,
    body_folder: 36.0,
    body_papers: 40.0,
    body_media: 36.0,
    head: 23.0,
    tall: 146.0,
    json: 112.0,
    plain: 86.0,
    mixed: 60.0,
    found: 68.0,
    frame: 50.0,
    line: 18.0,
    shut_lines: 2,
    listed: false,
    listed_row: 32.0,
    cell: 184.0,
};

fn store_with(count: usize) -> Rc<Store> {
    let store = Store::in_memory().expect("esquema");
    for at in 0..count {
        store
            .insert_text(&format!("u{at}"), &format!("elemento {at}"), at as i64)
            .expect("insert");
    }
    Rc::new(store)
}

fn open(store: Rc<Store>, now: i64) -> Rc<Rows> {
    Rows::open(store, Filter::default(), now, SIZES, false, None)
}

pub fn store_of_videos(count: usize) -> Rc<Store> {
    let store = Store::in_memory().expect("esquema");
    for at in 0..count {
        let item = cp_core::item::Item {
            kind: Some(cp_core::kind::Kind::Video),
            formats: vec![cp_core::item::Format {
                id: "public.mpeg-4".into(),
                payload: cp_core::item::Payload::Inline(vec![at as u8; 8]),
            }],
        };
        store
            .insert_item(&format!("u{at}"), &item, "", at as i64)
            .expect("insert");
    }
    Rc::new(store)
}

const A_TOKEN: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJjbG91ZGZsYXJlIiwic3ViIjoicm9kcmlnbyIsImF1ZCI6ImNvcHlwYXN0ZSIsImV4cCI6MTc5MDk1MjkxNiwiaWF0IjoxNzkwOTQ1MTE2LCJzY29wZSI6InJlYWQgd3JpdGUiLCJyb2xlIjoiYWRtaW4ifQ.bWFyY2EtZGUtcHJ1ZWJhLW5vLXZhbGlkYQ";

fn store_of_tokens() -> Rc<Store> {
    let store = Store::in_memory().expect("esquema");
    store.insert_text("token", A_TOKEN, 1).expect("insert");
    Rc::new(store)
}

fn only_tokens(store: Rc<Store>, now: i64) -> Rc<Rows> {
    let filter = Filter {
        kinds: vec![cp_core::kind::Kind::Token],
        ..Default::default()
    };
    Rows::open(store, filter, now, SIZES, false, None)
}

#[test]
fn an_open_token_gets_room_for_the_table_of_claims_it_draws() {
    let rows = only_tokens(store_of_tokens(), 1_790_945_716_000);
    assert_eq!(rows.row_count(), 1, "el token se clasifica como token");
    let shut = rows.span_of(0).expect("la fila").1;
    rows.open_at(Some(0));
    let open = rows.span_of(0).expect("la fila").1;
    let claims = 7.0;
    assert_eq!(
        open,
        crate::face::open_px(crate::face::BLOCK_PAD + claims * crate::face::MONO_LINE),
        "abierta debe caber la tabla entera, y midio {open} contra {shut} cerrada"
    );
}

fn only_tall(store: Rc<Store>, now: i64) -> Rc<Rows> {
    let filter = Filter {
        kinds: vec![cp_core::kind::Kind::Video],
        ..Default::default()
    };
    Rows::open(store, filter, now, SIZES, true, None)
}

#[test]
fn the_first_page_comes_with_the_model_and_the_rest_waits_for_the_view() {
    let rows = open(store_with(300), 1_000);
    assert_eq!(rows.row_count(), PAGE);
    assert_eq!(rows.loaded(), PAGE);
    assert_eq!(rows.row_data(0).map(|card| card.id), Some(300));
    let more = rows.load_page();
    assert_eq!(more, PAGE);
    assert_eq!(rows.row_count(), 2 * PAGE);
    assert_eq!(rows.load_page(), 60);
    assert_eq!(rows.load_page(), 0, "there are no more pages");
    assert_eq!(rows.row_count(), 300);
}

#[test]
fn a_row_is_built_once_and_read_back_from_the_cache() {
    let rows = open(store_with(3), 5_000);
    let first = rows.row_data(0).expect("fila");
    assert_eq!(first.body.as_str(), "elemento 2");
    assert_eq!(first.age.as_str(), "ahora");
    assert!(rows.cards.borrow()[0].is_some());
    let again = rows.row_data(0).expect("from the cache");
    assert_eq!((again.id, again.body.as_str()), (first.id, "elemento 2"));
    assert_eq!(rows.row_data(9).map(|card| card.id), None);
}

#[test]
fn the_next_page_is_wanted_only_near_the_end_and_only_once() {
    let rows = open(store_with(300), 0);
    assert!(!rows.needs_more(0));
    assert!(!rows.needs_more(PAGE - AHEAD - 1));
    assert!(rows.needs_more(PAGE - AHEAD));
    assert!(rows.needs_more(PAGE - 1));
    rows.loading.set(true);
    assert!(!rows.needs_more(PAGE - 1), "a page is already on its way");
    rows.loading.set(false);
    while rows.load_page() > 0 {}
    assert!(!rows.needs_more(299), "no queda nada que pedir");
}

#[test]
fn a_row_written_from_the_view_is_what_comes_back() {
    let rows = open(store_with(2), 0);
    let mut card = rows.row_data(1).expect("fila");
    card.body = "editado".into();
    rows.set_row_data(1, card);
    assert_eq!(
        rows.row_data(1).map(|c| c.body.to_string()),
        Some("editado".into())
    );
    rows.set_row_data(9, Card::default());
    assert_eq!(rows.row_count(), 2, "fuera de rango no crea filas");
}

#[test]
fn a_query_that_matches_nothing_is_an_empty_model_not_an_error() {
    let filter = Filter {
        query: Some("nada-de-esto".into()),
        ..Default::default()
    };
    let rows = Rows::open(store_with(10), filter, 0, SIZES, false, None);
    assert_eq!(rows.row_count(), 0);
    assert!(rows.exhausted.get());
}

#[test]
fn every_row_knows_where_it_starts_and_a_thumbnail_makes_it_taller() {
    let store = store_of_videos(3);
    store.set_thumb(2, Some("miniatura.png"), 1).expect("thumb");
    let rows = only_tall(store, 0);
    assert_eq!(rows.span_of(0), Some((0.0, SIZES.plain)));
    assert_eq!(rows.span_of(1), Some((SIZES.plain, SIZES.tall)));
    assert_eq!(
        rows.span_of(2),
        Some((SIZES.plain + SIZES.tall, SIZES.plain))
    );
    assert_eq!(rows.span_of(3), None, "no hay cuarta fila");
}

#[test]
fn a_thumbnail_that_does_not_load_gives_its_height_back_to_the_rows_below() {
    let store = store_of_videos(3);
    store.set_thumb(3, Some("no-existe.png"), 2).expect("thumb");
    let rows = only_tall(store, 0);
    assert_eq!(rows.span_of(0), Some((0.0, SIZES.tall)));
    let card = rows.row_data(0).expect("fila");
    assert!(!card.has_thumb, "the thumbnail is not on disk");
    assert_eq!(rows.span_of(0), Some((0.0, SIZES.plain)));
    assert_eq!(rows.span_of(1), Some((SIZES.plain, SIZES.plain)));
}

#[test]
fn the_open_row_grows_what_its_text_asks_and_nobody_else_pays() {
    use crate::face::{Face, LINE, open_px};
    let store = Store::in_memory().expect("esquema");
    store.insert_text("u0", "corto", 0).expect("insert");
    store
        .insert_text("u1", &"palabra ".repeat(40), 1)
        .expect("insert");
    store.insert_text("u2", "otro corto", 2).expect("insert");
    let rows = open(Rc::new(store), 0);
    let short = Face::Words(1).shut_px();
    let two = Face::Words(2).shut_px();
    let long = open_px(6.0 * LINE);

    assert_eq!(rows.span_of(1), Some((short, two)));

    rows.open_at(Some(1));
    assert_eq!(
        rows.span_of(0),
        Some((0.0, short)),
        "la de arriba no se mueve"
    );
    assert_eq!(
        rows.span_of(1),
        Some((short, long)),
        "crece lo que pide su texto"
    );
    assert_eq!(
        rows.span_of(2),
        Some((short + long, short)),
        "the one below drops by what the open one grew"
    );

    rows.open_at(Some(2));
    assert_eq!(rows.span_of(1), Some((short, two)), "la anterior vuelve");
    assert_eq!(
        rows.span_of(2),
        Some((short + two, open_px(LINE))),
        "incluso un texto corto gana la fila de atajos al abrirse"
    );

    rows.open_at(None);
    assert_eq!(rows.span_of(1), Some((short, two)));
}

#[test]
fn a_thumbnail_that_failed_does_not_get_its_height_back() {
    let store = store_of_videos(3);
    store.set_thumb(3, Some("no-existe.png"), 2).expect("thumb");
    let rows = only_tall(store, 0);
    assert!(rows.row_data(0).is_some_and(|card| !card.has_thumb));
    assert_eq!(rows.span_of(0), Some((0.0, SIZES.plain)));

    rows.open_at(Some(0));
    rows.open_at(None);
    assert_eq!(
        rows.span_of(0),
        Some((0.0, SIZES.plain)),
        "closing it does not give back the height of a thumbnail that is not there"
    );
    assert_eq!(rows.span_of(1), Some((SIZES.plain, SIZES.plain)));
}

#[test]
fn a_row_with_a_thumbnail_does_not_open_in_its_own_view() {
    let store = store_of_videos(2);
    store.set_thumb(2, Some("miniatura.png"), 1).expect("thumb");
    let rows = only_tall(store, 0);
    rows.open_at(Some(0));
    assert_eq!(
        rows.span_of(0),
        Some((0.0, SIZES.tall)),
        "la miniatura ya ocupa lo suyo"
    );
}

#[test]
fn a_row_in_the_mixed_list_is_as_tall_as_its_face() {
    let store = store_with(2);
    store.set_thumb(2, Some("miniatura.png"), 1).expect("thumb");
    let rows = open(store, 0);
    assert_eq!(
        rows.span_of(0),
        Some((0.0, crate::face::Face::Thumb.shut_px())),
        "the row with a thumbnail makes room for the strip it draws"
    );
    assert_eq!(
        rows.span_of(1).map(|(_, span)| span),
        Some(crate::face::Face::Words(1).shut_px()),
        "a short text takes the one line it needs"
    );
}

#[test]
fn revealing_a_row_only_scrolls_when_the_row_is_out_of_sight() {
    let viewport = 400.0;
    assert_eq!(reveal(0.0, 124.0, 0.0, viewport), 0.0, "ya se ve");
    assert_eq!(
        reveal(124.0, 124.0, -124.0, viewport),
        -124.0,
        "arriba del todo"
    );
    assert_eq!(
        reveal(124.0, 124.0, -300.0, viewport),
        -116.0,
        "queda encima: baja con un respiro"
    );
    assert_eq!(
        reveal(4.0, 124.0, -20.0, viewport),
        0.0,
        "arriba del todo no se pasa de largo"
    );
    assert_eq!(
        reveal(500.0, 124.0, 0.0, viewport),
        -232.0,
        "queda debajo: sube lo justo"
    );
    assert_eq!(reveal(500.0, 124.0, 0.0, 0.0), 0.0, "sin alto no se decide");
}

#[test]
fn a_json_only_list_gives_its_rows_the_taller_shut_height() {
    let metrics = SIZES;
    let general = Filter::default();
    let only_json = Filter {
        kinds: vec![cp_core::kind::Kind::Json],
        ..Default::default()
    };
    let mixed = Filter {
        kinds: vec![cp_core::kind::Kind::Json, cp_core::kind::Kind::Text],
        ..Default::default()
    };

    assert_eq!(
        shut_height_for(&general, &metrics, false),
        60.0,
        "mixed kinds share one height, so the list does not jump as you run down it"
    );
    assert_eq!(shut_height_for(&only_json, &metrics, false), 112.0);
    assert_eq!(
        shut_height_for(&only_json, &metrics, true),
        86.0,
        "read raw, a json row is as tall as any other"
    );
    assert_eq!(
        shut_height_for(&mixed, &metrics, false),
        60.0,
        "two kinds is the general layout, and the general height"
    );
}

#[test]
fn only_the_views_that_use_meta_ask_the_store_for_any() {
    let of = |kinds: Vec<cp_core::kind::Kind>| {
        meta_keys_for(&Filter {
            kinds,
            ..Default::default()
        })
    };
    assert_eq!(
        of(vec![]),
        &MIXED_KEYS,
        "the general view shows a clock and a folder count on its second line, so it has to ask"
    );
    assert!(
        of(vec![cp_core::kind::Kind::Json]).is_empty(),
        "json parses the preview"
    );
    assert!(
        of(vec![cp_core::kind::Kind::File]).is_empty(),
        "the format is in the path"
    );
    assert_eq!(of(vec![cp_core::kind::Kind::Video]), &crate::media::KEYS);
    assert_eq!(of(vec![cp_core::kind::Kind::Audio]), &crate::media::KEYS);
    assert_eq!(of(vec![cp_core::kind::Kind::Folder]), &crate::folder::KEYS);
    assert_eq!(
        of(vec![cp_core::kind::Kind::Video, cp_core::kind::Kind::Audio]),
        &MIXED_KEYS,
        "two kinds is the general view, which asks for nothing"
    );
}

fn grouped(group: &str) -> cp_store::Listed {
    cp_store::Listed {
        id: 1,
        modified_at: 0,
        created_at: 0,
        kind: Some(cp_core::kind::Kind::Link),
        preview: String::new(),
        app: None,
        label: None,
        color: 0,
        thumb_path: None,
        paste_count: 0,
        last_used_at: None,
        broken_since: None,
        pinned: false,
        group: group.to_owned(),
        files: None,
        snippet: None,
    }
}

#[test]
fn the_first_row_of_a_group_is_the_one_that_heads_it() {
    let linked = Filter {
        kinds: vec![cp_core::kind::Kind::Link],
        order: cp_store::Order::ByGroup,
        ..Default::default()
    };
    let rows = [
        grouped("docs.rs"),
        grouped("docs.rs"),
        grouped("github.com"),
    ];
    assert!(heads_group(&linked, &rows, 0), "the first row always heads");
    assert!(
        !heads_group(&linked, &rows, 1),
        "same group as the one above"
    );
    assert!(heads_group(&linked, &rows, 2), "the group changed");
    assert!(!heads_group(&linked, &rows, 9), "there is no row there");
}

#[test]
fn a_view_that_does_not_group_draws_no_heading_at_all() {
    let general = Filter::default();
    let rows = [grouped("docs.rs"), grouped("github.com")];
    assert!(!heads_group(&general, &rows, 0));
    assert!(!heads_group(&general, &rows, 1));
}

#[test]
fn choosing_the_newest_way_drops_the_headings_with_the_grouping() {
    let newest = Filter {
        kinds: vec![cp_core::kind::Kind::Link],
        order: cp_store::Order::Recent,
        ..Default::default()
    };
    let rows = [grouped("docs.rs"), grouped("github.com")];
    assert!(
        !heads_group(&newest, &rows, 0),
        "a heading over a list that is not grouped would be a lie"
    );
}

#[test]
fn a_group_nobody_could_name_heads_nothing() {
    let linked = Filter {
        kinds: vec![cp_core::kind::Kind::Link],
        order: cp_store::Order::ByGroup,
        ..Default::default()
    };
    let rows = [grouped(crate::group::UNKNOWN), grouped("")];
    assert!(!heads_group(&linked, &rows, 0));
    assert!(!heads_group(&linked, &rows, 1));
}

#[test]
fn the_row_that_heads_a_group_is_taller_by_exactly_its_heading() {
    let store = Store::in_memory().expect("esquema");
    for (at, group) in ["a.test", "a.test", "b.test"].iter().enumerate() {
        let id = store
            .insert_text(
                &format!("u{at}"),
                &format!("https://{group}/{at}"),
                at as i64,
            )
            .expect("insert");
        store.set_group(id, group).expect("grouped");
    }
    let grouped = Filter {
        order: cp_store::Order::ByGroup,
        ..Default::default()
    };
    let rows = Rows::open(Rc::new(store), grouped, 1_000, SIZES, false, None);
    assert_eq!(rows.row_count(), 3);
    let mut heading = 0;
    for at in 0..rows.row_count() {
        let card = rows.row_data(at).expect("a card");
        let span = rows.span_of(at).expect("a row").1;
        let wanted = if card.heads_group {
            heading += 1;
            crate::face::Face::Link.shut_px() + SIZES.head
        } else {
            crate::face::Face::Link.shut_px()
        };
        assert_eq!(
            span, wanted,
            "row {at} draws its heading as {} and measures {span}",
            card.heads_group
        );
    }
    assert_eq!(heading, 2, "two groups, two headings");
}

#[test]
fn a_filter_on_one_kind_still_comes_back_grouped() {
    let store = Store::in_memory().expect("esquema");
    for at in 0..3 {
        let id = store
            .insert_text(
                &format!("u{at}"),
                &format!("https://una.test/{at}"),
                at as i64,
            )
            .expect("insert");
        store.set_group(id, "una.test").expect("grouped");
    }
    let linked = Filter {
        kinds: vec![cp_core::kind::Kind::Link],
        order: cp_store::Order::ByGroup,
        ..Default::default()
    };
    let rows = Rows::open(Rc::new(store), linked, 1_000, SIZES, false, None);
    assert_eq!(rows.row_count(), 3, "the three links came back");
    let first = rows.row_data(0).expect("a card");
    assert!(first.heads_group, "the first link heads its domain");
    assert_eq!(first.group_said.as_str(), "una.test");
    let second = rows.row_data(1).expect("a card");
    assert!(!second.heads_group, "same domain, no second heading");
}

pub fn grouped_store(groups: &[(&str, usize)]) -> Rc<Store> {
    let store = Store::in_memory().expect("esquema");
    let mut at = 0i64;
    for (key, how_many) in groups {
        for _ in 0..*how_many {
            at += 1;
            let id = store
                .insert_text(&format!("u{at}"), &format!("https://{key}/path/{at}"), at)
                .expect("insert");
            store.set_group(id, key).expect("grouped");
        }
    }
    Rc::new(store)
}

pub fn by_group() -> Filter {
    Filter {
        order: cp_store::Order::ByGroup,
        ..Default::default()
    }
}

#[test]
fn the_heading_a_card_draws_is_the_one_its_row_was_given_room_for() {
    let store = grouped_store(&[("a.com", 3), ("b.com", 2), ("c.com", 4)]);
    let rows = Rows::open(store, by_group(), 1_000, SIZES, false, None);
    let total = rows.row_count();
    assert!(total >= 9, "{total}");

    for index in 0..total {
        let card = rows.row_data(index).expect("a card");
        let (_, span) = rows.span_of(index).expect("a span");
        let body = span - if card.heads_group { SIZES.head } else { 0.0 };
        assert!(
            body > 0.0,
            "row {index} was given {span} px and claims a {} px heading, which leaves nothing for the card",
            SIZES.head
        );
        assert_eq!(
            span,
            body + if card.heads_group { SIZES.head } else { 0.0 },
            "row {index}: the room reserved and the heading drawn have to agree"
        );
    }
}

#[test]
fn exactly_one_card_per_group_carries_the_heading() {
    let store = grouped_store(&[("a.com", 3), ("b.com", 2), ("c.com", 4)]);
    let rows = Rows::open(store, by_group(), 1_000, SIZES, false, None);
    let mut heading_at = Vec::new();
    for index in 0..rows.row_count() {
        if rows.row_data(index).expect("a card").heads_group {
            heading_at.push(index);
        }
    }
    assert_eq!(
        heading_at.len(),
        3,
        "three groups, three headings, at {heading_at:?}"
    );
}

#[test]
fn the_room_a_heading_row_gets_is_the_card_plus_the_heading() {
    let store = grouped_store(&[("a.com", 2), ("b.com", 2)]);
    let rows = Rows::open(store, by_group(), 1_000, SIZES, false, None);
    let mut with_heading = None;
    let mut without = None;
    for index in 0..rows.row_count() {
        let card = rows.row_data(index).expect("a card");
        let (_, span) = rows.span_of(index).expect("a span");
        if card.heads_group {
            with_heading.get_or_insert(span);
        } else {
            without.get_or_insert(span);
        }
    }
    let (with_heading, without) = (
        with_heading.expect("one heads a group"),
        without.expect("one does not"),
    );
    assert_eq!(
        with_heading - without,
        SIZES.head,
        "the row that carries the heading gets exactly one heading more of room"
    );
}

#[test]
fn a_thumbnail_opened_in_the_mixed_list_grows_like_everything_else_there() {
    let store = store_with(2);
    store.set_thumb(2, Some("miniatura.png"), 1).expect("thumb");
    let rows = open(store, 0);
    let shut = rows.span_of(0).expect("la fila").1;
    assert_eq!(shut, crate::face::Face::Thumb.shut_px());
    rows.open_at(Some(0));
    let open = rows.span_of(0).expect("la fila").1;
    assert!(
        open > shut,
        "opening a thumbnail must move the rows below: \
         the model said {open} and the delegate draws it grown"
    );
    assert_eq!(
        open,
        crate::face::open_px(crate::face::OPEN_THUMB + crate::face::GAP + crate::face::NOTE),
        "opening a picture is for looking at it, so the row makes room for the picture the \
         card draws, and the scrolling follows this number"
    );
}

#[test]
fn a_json_opened_in_the_mixed_list_reserves_the_body_it_draws() {
    let store = Store::in_memory().expect("esquema");
    store
        .insert_text("j", r#"{"a": 1, "b": {"c": 2}}"#, 1)
        .expect("insert");
    let rows = open(Rc::new(store), 2);
    let shut = rows.span_of(0).expect("la fila").1;
    assert_eq!(shut, crate::face::Face::Keys(1).shut_px());
    rows.open_at(Some(0));
    let open = rows.span_of(0).expect("la fila").1;
    assert!(
        open > shut + crate::face::KEYS_ROW,
        "unfolded in the general list the card draws its own body, and a height that does not \
         count it cuts the card: {open} against {shut}"
    );
}

#[test]
fn a_card_carries_the_two_heights_the_model_believes() {
    let rows = open(store_with(3), 0);
    let card = rows.row_data(0).expect("una tarjeta");
    assert_eq!(
        card.shut_px,
        rows.span_of(0).expect("la fila").1,
        "the delegate draws with this number, so it has to be the one the model reserved"
    );
    assert!(card.open_px > 0.0);
}

#[test]
fn a_row_whose_thumbnail_will_not_draw_carries_the_height_it_really_takes() {
    let store = store_with(2);
    store
        .set_thumb(2, Some("no-existe-esta-miniatura.png"), 1)
        .expect("thumb");
    let rows = only_tall(store.clone(), 0);
    let _ = rows.row_data(0);

    let rows = Rows::open(store, Filter::default(), 0, SIZES, true, None);
    let card = rows.row_data(0).expect("una tarjeta");
    assert!(
        !card.has_thumb,
        "el archivo no esta, asi que no hay miniatura"
    );
    assert_ne!(
        card.shut_px, SIZES.tall,
        "the delegate draws with this number: promising the height of a picture that never \
         appears leaves a hole and throws the scrolling off by sixty pixels on every such row"
    );
    assert_eq!(
        card.shut_px,
        rows.span_of(0).expect("la fila").1,
        "what the card carries and what the model reserved are the same number or neither can be \
         trusted"
    );
}

#[test]
fn a_card_used_again_is_found_where_it_went_and_not_where_it_was() {
    let store = store_with(5);
    let before = open(store.clone(), 100);
    let used = before.rows.borrow()[3].id;
    let neighbour = before.rows.borrow()[2].id;
    store.record_paste(used, 50).expect("used");

    let after = open(store, 100);

    assert_eq!(after.index_of(used), Some(0));
    assert_eq!(after.index_of(neighbour), Some(3));
    assert_eq!(after.index_of(-1), None);
}

#[test]
fn the_general_list_is_grouped_by_when_it_was_copied() {
    let noon = 1_791_201_600_000;
    let store = Store::in_memory().expect("esquema");
    for (at, when) in [
        ("u0", noon - 60_000),
        ("u1", noon - 5 * 3_600_000),
        ("u2", noon - 6 * 3_600_000),
        ("u3", noon - 20 * 3_600_000),
        ("u4", noon - 40 * 86_400_000),
    ] {
        store.insert_text(at, at, when).expect("insert");
    }
    let rows = Rows::open(
        Rc::new(store),
        Filter::default(),
        noon,
        SIZES,
        false,
        Some(by_the_quarter(|_| 0)),
    );
    let cards: Vec<_> = (0..rows.row_count())
        .map(|at| rows.row_data(at).expect("card"))
        .collect();
    let heads: Vec<(bool, String)> = cards
        .iter()
        .map(|card| (card.heads_group, card.group_said.to_string()))
        .collect();
    assert_eq!(
        heads,
        vec![
            (true, "Ahora".to_owned()),
            (true, "Hoy".to_owned()),
            (false, String::new()),
            (true, "Ayer".to_owned()),
            (true, "Antes".to_owned()),
        ]
    );
    assert_eq!(cards[1].age, "07:00", "inside today the age is the clock");
    assert_eq!(
        rows.span_of(2).map(|(_, span)| span),
        Some(crate::face::Face::Words(1).shut_px()),
        "only the first of a group pays for the heading"
    );
}

fn a_today_card_with(clock: Option<Clock>) -> String {
    let noon = 1_791_201_600_000;
    let store = Store::in_memory().expect("esquema");
    store
        .insert_text("u0", "u0", noon - 5 * 3_600_000)
        .expect("insert");
    let rows = Rows::open(Rc::new(store), Filter::default(), noon, SIZES, false, clock);
    rows.row_data(0).expect("card").age.to_string()
}

#[test]
fn a_clock_told_to_use_twelve_hours_gives_the_cards_a_twelve_hour_age() {
    let twelve = cp_core::hours::Hours::Twelve {
        am: "AM".to_owned(),
        pm: "PM".to_owned(),
        mark_first: false,
    };
    assert_eq!(
        a_today_card_with(Some(by_the_quarter(|_| 0).telling(twelve))),
        "7:00 AM"
    );
}

#[test]
fn a_clock_with_no_hours_told_stays_on_twenty_four() {
    assert_eq!(a_today_card_with(Some(by_the_quarter(|_| 0))), "07:00");
}

#[test]
fn a_search_or_the_pinned_list_is_not_grouped_by_time() {
    let store = store_with(3);
    let searching = Filter {
        query: Some("elemento".into()),
        ..Default::default()
    };
    assert!(!by_time(&searching, false));
    let pinned = Filter {
        pinned_only: true,
        ..Default::default()
    };
    assert!(!by_time(&pinned, false));
    assert!(by_time(&Filter::default(), false));
    assert!(
        !by_time(&Filter::default(), true),
        "the plain way has no groups"
    );
    let rows = Rows::open(store, Filter::default(), 10, SIZES, false, None);
    assert!(
        !rows.row_data(0).expect("card").heads_group,
        "without a clock there is nothing to group by"
    );
}

#[test]
fn a_list_of_pictures_wears_the_card_of_the_general_view() {
    let store = Store::in_memory().expect("esquema");
    let item = cp_core::item::Item {
        kind: Some(cp_core::kind::Kind::Image),
        formats: vec![cp_core::item::Format {
            id: "public.png".into(),
            payload: cp_core::item::Payload::Inline(vec![1; 8]),
        }],
    };
    store.insert_item("u0", &item, "", 1).expect("insert");
    store.set_thumb(1, Some("miniatura.png"), 1).expect("thumb");
    let filter = Filter {
        kinds: vec![cp_core::kind::Kind::Image],
        ..Default::default()
    };
    let rows = Rows::open(Rc::new(store), filter, 2, SIZES, false, None);
    assert_eq!(
        rows.span_of(0),
        Some((0.0, crate::face::Face::Thumb.shut_px()))
    );
}

#[test]
fn a_card_whose_thumbnail_will_not_load_opens_with_the_text_it_falls_back_to() {
    let store = store_with(1);
    store.set_thumb(1, Some("no-existe.png"), 1).expect("thumb");
    let rows = open(store, 0);
    let card = rows.row_data(0).expect("card");
    assert!(!card.has_thumb);
    assert_eq!(card.face, "words");
    assert!(
        card.open_lines > 0 && !card.opened.is_empty(),
        "the open card draws its text, not an empty box of the height the model kept"
    );
}

#[test]
fn a_card_whose_file_is_gone_opens_without_the_keys_to_paste_it() {
    let store = Store::in_memory().expect("esquema");
    let id = store
        .insert_text("u0", "/no/existe.txt", 1)
        .expect("insert");
    store.mark_broken(id, 1).expect("broken");
    let shown = Filter {
        broken: cp_store::Broken::Shown,
        ..Default::default()
    };
    let rows = Rows::open(Rc::new(store), shown, 2, SIZES, false, None);
    rows.open_at(Some(0));
    let open = rows.span_of(0).expect("la fila").1;
    let card = rows.row_data(0).expect("card");
    assert!(card.broken);
    let body = crate::face::LINE * card.open_lines as f32;
    assert_eq!(open, crate::face::open_lost_px(body));
    assert_eq!(
        crate::face::open_px(body) - open,
        crate::face::GAP + crate::face::KEYS_ROW,
        "the row of paste keys is not drawn, so it is not kept either"
    );
}

static ASKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn shifting_clock(millis: i64) -> i64 {
    if millis < 0 {
        -3 * 3_600_000
    } else {
        -4 * 3_600_000
    }
}

fn counted_clock(millis: i64) -> i64 {
    ASKED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    shifting_clock(millis)
}

#[test]
fn the_offset_is_asked_once_per_quarter_of_an_hour() {
    let clock = by_the_quarter(counted_clock);
    let start = ASKED.load(std::sync::atomic::Ordering::SeqCst);
    for minute in 0..15 {
        assert_eq!(clock.offset(1_000 + minute * 60_000), -4 * 3_600_000);
    }
    assert_eq!(
        ASKED.load(std::sync::atomic::Ordering::SeqCst) - start,
        1,
        "fifteen rows in one quarter ask once"
    );
    assert_eq!(clock.offset(15 * 60_000 + 1), -4 * 3_600_000);
    assert_eq!(
        ASKED.load(std::sync::atomic::Ordering::SeqCst) - start,
        2,
        "the next quarter asks again"
    );
}

#[test]
fn a_change_of_offset_on_the_quarter_is_never_blurred() {
    let clock = by_the_quarter(shifting_clock);
    assert_eq!(
        clock.offset(-1),
        -3 * 3_600_000,
        "the instant before keeps the old offset"
    );
    assert_eq!(
        clock.offset(0),
        -4 * 3_600_000,
        "the instant of the change takes the new one"
    );
}

fn store_with_a_picture() -> (Rc<Store>, i64) {
    let store = Store::in_memory().expect("esquema");
    store
        .insert_text("before", "words before", 1)
        .expect("insert");
    let item = cp_core::item::Item {
        kind: Some(cp_core::kind::Kind::Image),
        formats: vec![cp_core::item::Format {
            id: "public.png".into(),
            payload: cp_core::item::Payload::Inline(vec![1, 2, 3]),
        }],
    };
    let id = store.insert_item("picture", &item, "", 2).expect("insert");
    (Rc::new(store), id)
}

fn png_in(dir: &std::path::Path) -> String {
    let path = dir.join("drawn.png");
    image::RgbaImage::from_pixel(8, 8, image::Rgba([12, 200, 140, 255]))
        .save(&path)
        .expect("drawn");
    path.to_string_lossy().into_owned()
}

#[test]
fn a_thumbnail_that_lands_after_the_card_redraws_that_card() {
    let (store, id) = store_with_a_picture();
    let rows = open(store.clone(), 10);
    let at = rows.index_of(id).expect("the picture is listed");
    let waiting = rows.row_data(at).expect("a card");
    assert!(!waiting.has_thumb);
    assert_eq!(waiting.face.as_str(), "thumb", "it already has the shape");
    let before = rows.span_of(at).expect("a span");
    let told = Rc::new(RefCell::new(Vec::new()));
    let seen = told.clone();
    let watched =
        slint::FilterModel::new(slint::ModelRc::from(rows.clone()), move |card: &Card| {
            seen.borrow_mut().push(card.has_thumb);
            true
        });
    assert_eq!(watched.row_count(), rows.row_count());
    told.borrow_mut().clear();
    let dir = tempfile::tempdir().expect("a folder");
    store
        .set_thumb(id, Some(&png_in(dir.path())), 3)
        .expect("thumb");
    assert!(renew_in(&slint::ModelRc::from(rows.clone()), id));
    assert_eq!(
        *told.borrow(),
        [true],
        "the list was told and drew it again"
    );
    let drawn = rows.row_data(at).expect("a card");
    assert!(drawn.has_thumb);
    assert_eq!(drawn.face.as_str(), "thumb");
    assert_eq!(rows.span_of(at), Some(before), "nothing below it moves");
}

#[test]
fn renewing_what_is_not_listed_or_not_rows_changes_nothing() {
    let (store, _) = store_with_a_picture();
    let rows = open(store, 10);
    assert!(!rows.renew(9_999));
    let other: slint::ModelRc<Card> =
        slint::ModelRc::new(slint::VecModel::from(vec![Card::default()]));
    assert!(!renew_in(&other, 1));
}

#[test]
fn an_open_card_that_is_renewed_keeps_its_open_height() {
    let (store, id) = store_with_a_picture();
    let rows = open(store.clone(), 10);
    let at = rows.index_of(id).expect("listed");
    rows.open_at(Some(at));
    let opened = rows.span_of(at).expect("a span");
    let dir = tempfile::tempdir().expect("a folder");
    store
        .set_thumb(id, Some(&png_in(dir.path())), 3)
        .expect("thumb");
    assert!(rows.renew(id));
    assert_eq!(rows.span_of(at), Some(opened));
}

const LISTED: Metrics = Metrics {
    listed: true,
    ..SIZES
};

fn listed_rows(store: Rc<Store>, filter: Filter, plain_way: bool) -> Rc<Rows> {
    Rows::open(store, filter, 1_000, LISTED, plain_way, None)
}

#[test]
fn a_listed_text_row_is_one_short_line_high() {
    let rows = listed_rows(store_with(3), Filter::default(), false);
    for at in 0..3 {
        assert_eq!(rows.span_of(at).map(|span| span.1), Some(LISTED_ROW));
        assert_eq!(rows.row_data(at).map(|card| card.shut_px), Some(LISTED_ROW));
    }
    assert_eq!(rows.span_of(2), Some((2.0 * LISTED_ROW, LISTED_ROW)));
}

#[test]
fn a_listed_row_with_a_thumbnail_is_as_short_as_any_other() {
    let (store, id) = store_with_a_picture();
    let dir = tempfile::tempdir().expect("a folder");
    store
        .set_thumb(id, Some(&png_in(dir.path())), 3)
        .expect("thumb");
    let rows = listed_rows(store, Filter::default(), false);
    let at = rows.index_of(id).expect("listed");
    let card = rows.row_data(at).expect("a card");
    assert!(card.has_thumb);
    assert_eq!(rows.span_of(at).map(|span| span.1), Some(LISTED_ROW));
    assert_eq!(card.shut_px, LISTED_ROW);

    let tall = Rows::open(
        rows.store.clone(),
        Filter {
            kinds: vec![cp_core::kind::Kind::Image],
            ..Default::default()
        },
        1_000,
        LISTED,
        false,
        None,
    );
    assert_eq!(tall.span_of(0).map(|span| span.1), Some(LISTED_ROW));
}

#[test]
fn a_listed_row_that_was_found_is_as_short_as_any_other() {
    let rows = Rows::open(
        store_with(3),
        Filter {
            query: Some("elemento".into()),
            ..Default::default()
        },
        1_000,
        LISTED,
        false,
        None,
    );
    assert_eq!(rows.row_count(), 3);
    for at in 0..3 {
        assert_eq!(rows.span_of(at).map(|span| span.1), Some(LISTED_ROW));
    }
}

#[test]
fn the_open_row_of_a_list_keeps_its_open_height() {
    let store = Store::in_memory().expect("esquema");
    store.insert_text("u0", "corto", 0).expect("insert");
    store
        .insert_text("u1", &"palabra ".repeat(40), 1)
        .expect("insert");
    let rows = listed_rows(Rc::new(store), Filter::default(), false);
    let long = crate::face::open_px(6.0 * crate::face::LINE);
    rows.open_at(Some(0));
    assert_eq!(rows.span_of(0), Some((0.0, long)));
    assert_eq!(rows.span_of(1), Some((long, LISTED_ROW)));
    rows.open_at(None);
    assert_eq!(rows.span_of(0), Some((0.0, LISTED_ROW)));
}

#[test]
fn a_listed_group_head_still_adds_its_heading() {
    let store = Store::in_memory().expect("esquema");
    for (at, group) in ["a.test", "a.test", "b.test"].iter().enumerate() {
        let id = store
            .insert_text(
                &format!("u{at}"),
                &format!("https://{group}/{at}"),
                at as i64,
            )
            .expect("insert");
        store.set_group(id, group).expect("grouped");
    }
    let grouped = Filter {
        order: cp_store::Order::ByGroup,
        ..Default::default()
    };
    let rows = listed_rows(Rc::new(store), grouped, false);
    for at in 0..rows.row_count() {
        let card = rows.row_data(at).expect("a card");
        let wanted = if card.heads_group {
            LISTED_ROW + SIZES.head
        } else {
            LISTED_ROW
        };
        assert_eq!(
            rows.span_of(at).map(|span| span.1),
            Some(wanted),
            "row {at}"
        );
    }
}

#[test]
fn the_shut_height_of_a_list_is_the_same_for_every_view() {
    let only_json = Filter {
        kinds: vec![cp_core::kind::Kind::Json],
        ..Default::default()
    };
    for plain_way in [false, true] {
        assert_eq!(
            shut_height_for(&Filter::default(), &LISTED, plain_way),
            LISTED_ROW
        );
        assert_eq!(shut_height_for(&only_json, &LISTED, plain_way), LISTED_ROW);
    }
    assert_eq!(LISTED_ROW, 32.0);
}

use crate::odd;

const DENSITIES: [cp_config::Density; 4] = [
    cp_config::Density::Compact,
    cp_config::Density::Normal,
    cp_config::Density::Comfortable,
    cp_config::Density::List,
];

fn metrics_of(density: cp_config::Density) -> Metrics {
    Metrics {
        shut_lines: density.shut_lines(),
        listed: density.lists(),
        ..SIZES
    }
}

fn store_of_odd_text() -> (Rc<Store>, usize) {
    let store = Store::in_memory().expect("esquema");
    let texts = odd::texts();
    for (at, (name, text)) in texts.iter().enumerate() {
        let id = store
            .insert_text(&format!("u{at}"), text, at as i64)
            .unwrap_or_else(|why| panic!("{name}: {why:?}"));
        store.set_group(id, ["a", "a", "b"][at % 3]).expect("group");
    }
    (Rc::new(store), texts.len())
}

fn odd_rows(density: cp_config::Density, plain_way: bool, grouped: bool) -> (Rc<Rows>, usize) {
    let (store, count) = store_of_odd_text();
    let filter = Filter {
        order: if grouped {
            cp_store::Order::ByGroup
        } else {
            cp_store::Order::Recent
        },
        ..Default::default()
    };
    let rows = Rows::open(store, filter, 1_000, metrics_of(density), plain_way, None);
    (rows, count)
}

#[test]
fn every_odd_row_of_a_list_is_exactly_one_row_high_and_the_others_stay_finite() {
    let mut failed = Vec::new();
    for density in DENSITIES {
        for plain_way in [false, true] {
            for grouped in [false, true] {
                let (rows, count) = odd_rows(density, plain_way, grouped);
                assert_eq!(rows.row_count(), count);
                for at in 0..count {
                    let card = rows.row_data(at).expect("a card");
                    let (_, span) = rows.span_of(at).expect("a span");
                    let head = if card.heads_group { SIZES.head } else { 0.0 };
                    let ok = if density.lists() {
                        span == LISTED_ROW + head
                    } else {
                        span.is_finite() && span > head
                    };
                    if !ok {
                        failed.push(format!(
                            "{density:?} plain={plain_way} grouped={grouped} row {at}: {span}"
                        ));
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn every_odd_row_keeps_a_finite_positive_open_height_and_closes_back() {
    let mut failed = Vec::new();
    for density in DENSITIES {
        for plain_way in [false, true] {
            let (rows, count) = odd_rows(density, plain_way, false);
            let shut: Vec<f32> = (0..count)
                .filter_map(|at| rows.span_of(at))
                .map(|s| s.1)
                .collect();
            for at in 0..count {
                rows.open_at(Some(at));
                let (_, open) = rows.span_of(at).expect("a span");
                if !(open.is_finite() && open > 0.0) || (density.lists() && open < LISTED_ROW) {
                    failed.push(format!("{density:?} plain={plain_way} row {at}: {open}"));
                }
                rows.open_at(None);
            }
            let again: Vec<f32> = (0..count)
                .filter_map(|at| rows.span_of(at))
                .map(|s| s.1)
                .collect();
            if again != shut {
                failed.push(format!(
                    "{density:?} plain={plain_way}: heights moved after closing"
                ));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn the_tops_of_odd_rows_only_ever_grow() {
    for density in DENSITIES {
        let (rows, count) = odd_rows(density, false, true);
        let mut last = -1.0_f32;
        for at in 0..count {
            let (top, span) = rows.span_of(at).expect("a span");
            assert!(top.is_finite() && top > last, "{density:?} row {at}: {top}");
            assert!(span > 0.0, "{density:?} row {at}");
            last = top;
        }
    }
}

fn store_of_groups() -> Rc<Store> {
    let store = Store::in_memory().expect("esquema");
    for (name, group, at) in [
        ("a1", "a.test", 10),
        ("a2", "a.test", 20),
        ("b1", "b.test", 30),
        ("b2", "b.test", 40),
    ] {
        let id = store
            .insert_text(&format!("u-{name}"), name, at)
            .expect("insert");
        store.set_group(id, group).expect("grouped");
    }
    Rc::new(store)
}

fn grouped_rows() -> Rc<Rows> {
    let filter = Filter {
        order: cp_store::Order::ByGroup,
        ..Default::default()
    };
    Rows::open(store_of_groups(), filter, 100, SIZES, false, None)
}

#[test]
fn searching_is_a_query_with_text_or_a_label_query() {
    let said = |query: Option<&str>| Filter {
        query: query.map(str::to_owned),
        ..Default::default()
    };
    assert!(searching(&said(Some("github"))));
    assert!(!searching(&said(Some(""))));
    assert!(!searching(&said(Some("   "))));
    assert!(!searching(&said(None)));
    let labelled = Filter {
        label_query: Some("work".into()),
        ..Default::default()
    };
    assert!(searching(&labelled));
}

#[test]
fn no_heading_stays_fixed_until_the_first_one_has_scrolled_away() {
    let rows = grouped_rows();
    assert_eq!(rows.row_count(), 4);
    assert_eq!(
        rows.heading_at(0.0),
        None,
        "the first head is still on screen"
    );
}

#[test]
fn the_fixed_heading_names_the_group_of_the_rows_at_the_top() {
    let rows = grouped_rows();
    let (top, _) = rows.span_of(1).expect("the second row");
    let heading = rows.heading_at(top + 0.5).expect("a heading");
    assert_eq!(heading.said, "b.test", "the newest group comes first");
    assert_eq!(heading.push, 0.0);
}

#[test]
fn the_next_head_pushes_the_fixed_one_up_as_it_arrives() {
    let rows = grouped_rows();
    let (second_head, _) = rows.span_of(2).expect("the next group's head");
    let scroll = second_head - SIZES.head / 2.0;
    let heading = rows.heading_at(scroll).expect("a heading");
    assert_eq!(heading.said, "b.test");
    assert_eq!(heading.push, -SIZES.head / 2.0);
    let arrived = rows.heading_at(second_head).expect("a heading");
    assert_eq!(arrived.said, "a.test", "once it arrives it takes over");
    assert_eq!(arrived.push, 0.0);
}

#[test]
fn moving_up_to_a_row_leaves_room_for_the_fixed_heading() {
    let rows = grouped_rows();
    let (top, _) = rows.span_of(1).expect("a row that does not head its group");
    let (below, _) = rows.span_of(3).expect("a row further down");
    let scroll = rows.reveal_of(1, -below, 100.0).expect("the row is there");
    assert_eq!(top + scroll, SIZES.head + EDGE);
}

#[test]
fn moving_up_to_a_row_that_heads_its_group_needs_no_room_for_a_heading() {
    let rows = grouped_rows();
    let (top, _) = rows.span_of(2).expect("a head");
    let (below, _) = rows.span_of(3).expect("a row further down");
    let scroll = rows
        .reveal_of(2, -(below + 200.0), 100.0)
        .expect("the row is there");
    assert_eq!(top + scroll, EDGE);
}

#[test]
fn no_heading_stays_fixed_over_the_ungrouped_rows_at_the_end() {
    let store = store_of_groups();
    for name in ["loose1", "loose2"] {
        store
            .insert_text(&format!("u-{name}"), name, 50)
            .expect("insert");
    }
    let filter = Filter {
        order: cp_store::Order::ByGroup,
        ..Default::default()
    };
    let rows = Rows::open(store, filter, 100, SIZES, false, None);
    assert_eq!(rows.row_count(), 6);
    let (top, _) = rows.span_of(5).expect("the last ungrouped row");
    assert_eq!(
        rows.heading_at(top + 0.5),
        None,
        "the ungrouped rows belong to no group above them"
    );
}

#[test]
fn a_list_that_groups_is_by_group_until_a_search_flattens_it() {
    let typed = |query: &str| Filter {
        query: Some(query.to_owned()),
        ..Default::default()
    };
    assert!(grouped_now(true, false, &Filter::default()));
    assert!(grouped_now(true, false, &typed("  ")));
    assert!(
        !grouped_now(true, false, &typed("github")),
        "a search lists flat"
    );
    assert!(
        !grouped_now(true, true, &Filter::default()),
        "the recent way"
    );
    assert!(
        !grouped_now(false, false, &Filter::default()),
        "a list that never groups"
    );
}

#[test]
fn no_heading_stays_fixed_in_the_list_grouped_by_time() {
    let rows = Rows::open(
        store_with(30),
        Filter::default(),
        100,
        SIZES,
        false,
        Some(by_the_quarter(|millis| millis)),
    );
    let (top, _) = rows.span_of(5).expect("a row below the first head");
    assert_eq!(rows.heading_at(top + 0.5), None);
}

#[test]
fn a_clip_past_the_first_page_is_reached_by_loading_the_pages_before_it() {
    let store = Store::in_memory().expect("esquema");
    let ids: Vec<i64> = (0..300)
        .map(|at| {
            store
                .insert_text(&format!("u{at}"), &format!("elemento {at}"), at as i64)
                .expect("insert")
        })
        .collect();
    let rows = open(Rc::new(store), 1_000);
    assert_eq!(rows.loaded(), PAGE);
    let deep = ids[299 - 250];
    assert_eq!(rows.index_of(deep), None);
    assert_eq!(rows.reach(deep), Some(250));
    assert_eq!(rows.index_of(deep), Some(250));
}

#[test]
fn a_clip_that_is_gone_is_not_reached_and_the_list_is_read_once() {
    let rows = open(store_with(300), 1_000);
    assert_eq!(rows.reach(-1), None);
    assert_eq!(rows.loaded(), 300);
}

#[test]
fn a_clip_too_deep_to_reach_quickly_is_left_alone() {
    let store = Store::in_memory().expect("esquema");
    let count = PAGE * REACHES_PAGES + 10;
    let mut oldest = 0;
    for at in 0..count {
        let id = store
            .insert_text(&format!("u{at}"), &format!("elemento {at}"), at as i64)
            .expect("insert");
        if at == 0 {
            oldest = id;
        }
    }
    let rows = open(Rc::new(store), 1_000_000);
    assert_eq!(rows.reach(oldest), None);
    assert_eq!(rows.loaded(), PAGE * REACHES_PAGES);
}

#[test]
fn a_group_of_files_opens_to_its_grid_and_a_single_one_does_not() {
    let group = cp_store::Listed {
        kind: Some(cp_core::kind::Kind::Image),
        files: Some(8),
        ..grouped("")
    };
    assert_eq!(spread_px(&group), Some(crate::spread::plain_open_px(8)));
    let single = cp_store::Listed {
        files: Some(1),
        ..group.clone()
    };
    assert_eq!(spread_px(&single), None);
    let text = cp_store::Listed {
        kind: Some(cp_core::kind::Kind::Text),
        ..group
    };
    assert_eq!(spread_px(&text), None);
}

fn store_of_a_group(files: i64, thumb: bool) -> (Rc<Store>, i64) {
    let store = Store::in_memory().expect("esquema");
    let item = cp_core::item::Item {
        kind: Some(cp_core::kind::Kind::Image),
        formats: vec![cp_core::item::Format {
            id: "public.file-url".into(),
            payload: cp_core::item::Payload::Inline(b"file:///a.png\nfile:///b.png".to_vec()),
        }],
    };
    let id = store
        .insert_item("group", &item, "/a.png\n/b.png", 1)
        .expect("insert");
    store.set_files(id, files).expect("counted");
    if thumb {
        store.set_thumb(id, Some("missing.png"), 1).expect("thumb");
    }
    (Rc::new(store), id)
}

fn only_images(store: Rc<Store>) -> Rc<Rows> {
    let filter = Filter {
        kinds: vec![cp_core::kind::Kind::Image],
        ..Default::default()
    };
    Rows::open(store, filter, 10, SIZES, true, None)
}

#[test]
fn a_group_in_rows_opens_to_the_height_of_its_grid() {
    for thumb in [false, true] {
        let (store, _) = store_of_a_group(8, thumb);
        let rows = only_images(store);
        rows.open_at(Some(0));
        assert_eq!(
            rows.span_of(0).map(|(_, span)| span),
            Some(crate::spread::plain_open_px(8)),
            "with a thumbnail: {thumb}"
        );
        assert_eq!(
            rows.row_data(0).map(|card| card.open_px),
            Some(crate::spread::plain_open_px(8))
        );
    }
}

#[test]
fn a_regrouped_row_takes_its_new_count_and_height() {
    let (store, id) = store_of_a_group(8, false);
    let rows = only_images(store);
    rows.open_at(Some(0));

    let left = |files| Left {
        files,
        preview: "/a.mp3\n/b.png".into(),
        first_gone: true,
        kind: Some(cp_core::kind::Kind::Audio),
    };
    assert!(rows.regrouped(id, left(5)));

    assert_eq!(
        rows.span_of(0).map(|(_, span)| span),
        Some(crate::spread::plain_open_px(5))
    );
    let card = rows.row_data(0).expect("a card");
    assert_eq!(card.files_count, 5);
    assert_eq!(card.kind, "audio");
    assert!(!rows.regrouped(id + 50, left(2)), "an id not listed");
}

fn store_of_labelled_notes() -> Rc<Store> {
    let store = Store::in_memory().expect("esquema");
    for at in 0..3 {
        let id = store
            .insert_text(
                &format!("u{at}"),
                &format!(
                    "primera linea {at}\nsegunda linea\ntercera linea\ncuarta linea\nquinta linea"
                ),
                at,
            )
            .expect("insert");
        store.set_label(id, Some("zafiro"), 10).expect("label");
    }
    Rc::new(store)
}

fn rows_for(store: &Rc<Store>, query: Option<&str>, metrics: Metrics) -> Rc<Rows> {
    Rows::open(
        store.clone(),
        Filter {
            query: query.map(Into::into),
            ..Default::default()
        },
        1_000,
        metrics,
        false,
        None,
    )
}

fn heights_of(rows: &Rows) -> Vec<f32> {
    (0..rows.row_count())
        .map(|at| rows.span_of(at).expect("a span").1)
        .collect()
}

#[test]
fn a_row_found_only_by_its_label_keeps_its_height_and_a_row_found_in_its_text_does_not() {
    let store = store_of_labelled_notes();
    for metrics in [SIZES, LISTED] {
        let plain = rows_for(&store, None, metrics);
        let by_label = rows_for(&store, Some("zafiro "), metrics);
        assert_eq!(by_label.row_count(), 3);
        assert_eq!(heights_of(&by_label), heights_of(&plain));
        plain.open_at(Some(0));
        by_label.open_at(Some(0));
        assert_eq!(heights_of(&by_label), heights_of(&plain));
    }
    let by_text = rows_for(&store, Some("quinta "), SIZES);
    assert_eq!(by_text.row_count(), 3);
    assert_ne!(
        heights_of(&by_text),
        heights_of(&rows_for(&store, None, SIZES))
    );
}

#[test]
fn a_row_that_ends_right_at_the_bottom_of_the_view_is_already_in_sight() {
    assert_eq!(reveal(276.0, 124.0, 0.0, 400.0), 0.0);
    assert_eq!(reveal(277.0, 124.0, 0.0, 400.0), -9.0);
}

fn plain_text(lines: usize) -> Rc<Store> {
    let store = Store::in_memory().expect("esquema");
    let text = (1..=lines)
        .map(|at| format!("line {at}"))
        .collect::<Vec<_>>()
        .join("\n");
    store.insert_text("u0", &text, 0).expect("insert");
    Rc::new(store)
}

#[test]
fn a_plain_row_opens_to_its_frame_and_one_line_per_line_of_text() {
    let rows = Rows::open(plain_text(3), Filter::default(), 0, SIZES, true, None);
    let card = rows.row_data(0).expect("a card");
    let lines = card.lines as f32;
    assert_eq!(card.open_px, SIZES.frame + lines * SIZES.line);
    assert!(lines > 1.0, "{lines}");
    rows.open_at(Some(0));
    let head = if card.heads_group { SIZES.head } else { 0.0 };
    assert_eq!(
        rows.span_of(0).expect("la fila").1,
        SIZES.frame + lines * SIZES.line + head
    );
}

#[test]
fn an_open_row_that_heads_its_group_keeps_room_for_the_heading() {
    let store = grouped_store(&[("a.com", 2), ("b.com", 2)]);
    let rows = Rows::open(store, by_group(), 1_000, SIZES, false, None);
    let card = rows.row_data(0).expect("a card");
    assert!(card.heads_group);
    rows.open_at(Some(0));
    assert_eq!(
        rows.span_of(0).expect("la fila").1,
        card.open_px + SIZES.head
    );
}

#[test]
fn the_heading_on_top_is_the_group_scrolled_under_it() {
    let store = grouped_store(&[("a.com", 3), ("b.com", 3)]);
    let rows = Rows::open(store, by_group(), 1_000, SIZES, false, None);
    for index in 0..rows.row_count() {
        rows.row_data(index);
    }
    let (top, _) = rows.span_of(1).expect("a row");
    let model = slint::ModelRc::from(rows.clone());
    let heading = heading_in(&model, top + 1.0).expect("a heading");
    assert_eq!(heading.said, rows.rows.borrow()[0].group);
}

#[test]
fn a_scroll_past_the_last_row_has_no_heading() {
    let store = grouped_store(&[("a.com", 2), ("b.com", 2)]);
    let rows = Rows::open(store, by_group(), 1_000, SIZES, false, None);
    let count = rows.row_count();
    let (top, span) = rows.span_of(count - 1).expect("the last row");
    assert!(rows.heading_at(top + span + 1_000.0).is_none());
}

#[test]
fn revealing_a_row_already_in_sight_leaves_the_scroll_alone() {
    let store = grouped_store(&[("a.com", 3)]);
    let rows = Rows::open(store, by_group(), 1_000, SIZES, false, None);
    let (top, _) = rows.span_of(1).expect("a row");
    assert!(top > 0.0);
    assert_eq!(rows.reveal_of(1, 0.0, 2_000.0), Some(0.0));
}

#[cfg(windows)]
fn a_file(path: &str) -> cp_core::item::Item {
    cp_core::item::Item {
        kind: Some(cp_core::kind::Kind::File),
        formats: vec![cp_core::item::Format {
            id: "CF_HDROP".into(),
            payload: cp_core::item::Payload::Inline(cp_win::drop::drop_of(&[path])),
        }],
    }
}

#[cfg(target_os = "macos")]
fn a_file(path: &str) -> cp_core::item::Item {
    cp_core::item::Item {
        kind: Some(cp_core::kind::Kind::File),
        formats: vec![cp_core::item::Format {
            id: "public.file-url".into(),
            payload: cp_core::item::Payload::Inline(format!("file://{path}").into_bytes()),
        }],
    }
}

#[test]
fn an_open_file_in_the_mixed_list_reserves_the_room_of_its_papers() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("notes.yml");
    std::fs::write(&path, "a: 1").expect("a file");
    let path = path.to_string_lossy().into_owned();
    let store = Store::in_memory().expect("esquema");
    store
        .insert_item("f", &a_file(&path), &path, 1)
        .expect("insert");
    let rows = open(Rc::new(store), 2);
    let card = rows.row_data(0).expect("a card");
    let row = rows.rows.borrow()[0].clone();
    assert_eq!(row.kind, Some(cp_core::kind::Kind::File));
    let papers = crate::view::mixed_open_px(&row, false, 2, SIZES.body_papers, SIZES.shut_lines);
    assert_ne!(
        papers,
        crate::view::mixed_open_px(&row, false, 2, 0.0, SIZES.shut_lines)
    );
    assert_eq!(card.open_px, papers);
}

#[test]
fn an_open_plain_row_that_heads_its_group_keeps_room_for_the_heading() {
    let store = grouped_store(&[("a.com", 2), ("b.com", 2)]);
    let rows = Rows::open(store, by_group(), 1_000, SIZES, true, None);
    let card = rows.row_data(0).expect("a card");
    assert!(card.heads_group);
    rows.open_at(Some(0));
    assert_eq!(
        rows.span_of(0).expect("la fila").1,
        card.open_px + SIZES.head
    );
}

#[test]
fn without_a_view_to_reveal_in_the_scroll_stays_where_it_was() {
    let store = grouped_store(&[("a.com", 4)]);
    let rows = Rows::open(store, by_group(), 1_000, SIZES, false, None);
    for index in 0..rows.row_count() {
        rows.row_data(index);
    }
    let (top, _) = rows.span_of(2).expect("a row");
    let scroll = -(top + 10.0);
    assert!(rows.heading_at(-scroll).is_some());
    assert_eq!(rows.reveal_of(2, scroll, 0.0), Some(scroll));
}

#[test]
fn the_room_a_heading_row_gets_before_it_is_drawn_is_the_room_it_keeps() {
    let store = grouped_store(&[("a.com", 2), ("b.com", 2)]);
    let rows = Rows::open(store, by_group(), 1_000, SIZES, false, None);
    let before: Vec<_> = (0..rows.row_count())
        .map(|index| rows.span_of(index))
        .collect();
    for index in 0..rows.row_count() {
        rows.row_data(index);
    }
    let after: Vec<_> = (0..rows.row_count())
        .map(|index| rows.span_of(index))
        .collect();
    assert_eq!(before, after);
}

fn only_videos(store: Rc<Store>) -> Rc<Rows> {
    let filter = Filter {
        kinds: vec![cp_core::kind::Kind::Video],
        ..Default::default()
    };
    Rows::open(store, filter, 10, SIZES, false, None)
}

#[test]
fn a_tag_added_after_opening_shows_in_the_card_once_it_is_renewed() {
    let store = store_with(2);
    let rows = open(store.clone(), 10);
    let id = store
        .list(&Filter::default(), 1, None)
        .expect("listed")
        .rows[0]
        .id;
    let at = rows.index_of(id).expect("listed");
    assert_eq!(rows.row_data(at).expect("a card").tags.as_str(), "");
    store.add_tag(id, "Work", 20).expect("tagged");
    assert!(rows.renew(id));
    assert_eq!(rows.row_data(at).expect("a card").tags.as_str(), "#Work");
    store.add_tag(id, "cmds", 21).expect("tagged");
    store.drop_tag(id, "work", 22).expect("dropped");
    assert!(rows.renew(id));
    assert_eq!(rows.row_data(at).expect("a card").tags.as_str(), "#cmds");
}

#[test]
fn renewing_a_tagged_card_keeps_the_other_meta_it_had() {
    let store = store_of_videos(1);
    let id = store
        .list(&Filter::default(), 1, None)
        .expect("listed")
        .rows[0]
        .id;
    store
        .set_meta(id, crate::media::DURATION, "83000")
        .expect("meta");
    let rows = only_videos(store.clone());
    let card = rows.row_data(0).expect("a card");
    assert_eq!(card.media_clock.as_str(), "1:23");
    assert_eq!(card.tags.as_str(), "");
    store.add_tag(id, "clip", 20).expect("tagged");
    assert!(rows.renew(id));
    let card = rows.row_data(0).expect("a card");
    assert_eq!(card.tags.as_str(), "#clip");
    assert_eq!(card.media_clock.as_str(), "1:23");
}

#[test]
fn the_tags_of_what_was_listed_are_on_its_cards_from_the_start() {
    let store = store_with(3);
    let rows_for = |filter: Filter| Rows::open(store.clone(), filter, 10, SIZES, false, None);
    let first = store
        .list(&Filter::default(), 3, None)
        .expect("listed")
        .rows[1]
        .id;
    store.add_tag(first, "kept", 20).expect("tagged");
    let rows = rows_for(Filter::default());
    let tagged: Vec<String> = (0..3)
        .map(|at| rows.row_data(at).expect("a card").tags.to_string())
        .collect();
    assert_eq!(tagged, ["", "#kept", ""]);
}
