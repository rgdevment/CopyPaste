use super::*;
use crate::pictures::Pixels;

const SIZES: Metrics = Metrics {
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

const SIDE: u32 = 32;
const PIXELS_BYTES: usize = (SIDE * SIDE * 4) as usize;

fn a_picture(byte: u8) -> cp_core::item::Item {
    cp_core::item::Item {
        kind: Some(cp_core::kind::Kind::Image),
        formats: vec![cp_core::item::Format {
            id: "public.png".into(),
            payload: cp_core::item::Payload::Inline(vec![byte, 2, 3]),
        }],
    }
}

fn pictures(dir: &std::path::Path, count: usize) -> (Rc<Store>, Vec<i64>) {
    let store = Store::in_memory().expect("esquema");
    let mut ids = Vec::new();
    for at in 0..count {
        let byte = u8::try_from(at % 251).expect("fits");
        let id = store
            .insert_item(
                &format!("picture {at}"),
                &a_picture(byte),
                "",
                i64::try_from(at).expect("fits"),
            )
            .expect("insert");
        let path = dir.join(format!("{id}.png"));
        image::RgbaImage::from_pixel(SIDE, SIDE, image::Rgba([12, 200, 140, 255]))
            .save(&path)
            .expect("drawn");
        store
            .set_thumb(id, Some(&path.to_string_lossy()), 1)
            .expect("thumb");
        ids.push(id);
    }
    (Rc::new(store), ids)
}

fn open(store: Rc<Store>) -> Rc<Rows> {
    Rows::open(store, Filter::default(), 1_000, SIZES, false, None)
}

fn pixels() -> Pixels {
    Pixels::new(SIDE, SIDE)
}

fn width_at(rows: &Rows, at: usize) -> u32 {
    rows.row_data(at).expect("a card").thumb.size().width
}

#[test]
fn a_picture_that_lands_is_put_on_its_card() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, ids) = pictures(dir.path(), 4);
    let rows = open(store);
    let id = ids[3];
    let at = rows.index_of(id).expect("listed");
    let card = rows.row_data(at).expect("a card");
    assert!(card.has_thumb, "it waits for its picture");
    assert_eq!(card.thumb.size().width, 0, "nothing is drawn yet");
    rows.landed(id, 0, Some(pixels()));
    assert_eq!(width_at(&rows, at), SIDE);
    assert!(rows.row_data(at).expect("a card").has_thumb);
}

#[test]
fn a_picture_of_an_older_epoch_is_ignored() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, ids) = pictures(dir.path(), 4);
    let rows = open(store);
    let id = ids[3];
    let at = rows.index_of(id).expect("listed");
    rows.row_data(at);
    assert!(rows.renew(id));
    rows.row_data(at);
    rows.landed(id, 0, Some(pixels()));
    assert_eq!(width_at(&rows, at), 0, "the old picture is not shown");
    rows.landed(id, 1, Some(pixels()));
    assert_eq!(width_at(&rows, at), SIDE, "the new one is");
}

#[test]
fn a_picture_that_cannot_be_read_leaves_the_row_without_a_thumbnail() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, ids) = pictures(dir.path(), 4);
    let rows = open(store);
    let id = ids[3];
    let at = rows.index_of(id).expect("listed");
    assert!(rows.row_data(at).expect("a card").has_thumb);
    rows.landed(id, 0, None);
    assert!(rows.cards.borrow()[at].is_none(), "its card was let go");
    assert!(rows.row_data(at).is_some_and(|card| !card.has_thumb));
    assert!(rows.row_data(at).is_some_and(|card| !card.has_thumb));
}

#[test]
fn a_video_whose_thumbnail_cannot_be_read_gives_its_height_back() {
    let dir = tempfile::tempdir().expect("a folder");
    let store = Store::in_memory().expect("esquema");
    let item = cp_core::item::Item {
        kind: Some(cp_core::kind::Kind::Video),
        formats: vec![cp_core::item::Format {
            id: "public.mpeg-4".into(),
            payload: cp_core::item::Payload::Inline(vec![7; 8]),
        }],
    };
    let id = store.insert_item("u", &item, "", 1).expect("insert");
    let path = dir.path().join("v.png");
    image::RgbaImage::from_pixel(SIDE, SIDE, image::Rgba([1, 2, 3, 255]))
        .save(&path)
        .expect("drawn");
    store
        .set_thumb(id, Some(&path.to_string_lossy()), 1)
        .expect("thumb");
    let filter = Filter {
        kinds: vec![cp_core::kind::Kind::Video],
        ..Default::default()
    };
    let rows = Rows::open(Rc::new(store), filter, 1_000, SIZES, true, None);
    assert!(rows.row_data(0).expect("a card").has_thumb);
    assert_eq!(rows.span_of(0), Some((0.0, SIZES.tall)));
    rows.landed(id, 0, None);
    let card = rows.row_data(0).expect("a card");
    assert!(!card.has_thumb);
    assert_eq!(rows.span_of(0), Some((0.0, SIZES.plain)));
    assert_eq!(card.shut_px, SIZES.plain);
}

#[test]
fn pictures_landing_past_the_budget_let_go_of_the_oldest_and_ask_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, ids) = pictures(dir.path(), 12);
    let rows = open(store);
    let budget = PIXELS_BYTES * 3;
    crate::pictures::hold_at_most(budget);
    let landed: Vec<i64> = ids.iter().rev().take(8).copied().collect();
    for id in &landed {
        let at = rows.index_of(*id).expect("listed");
        rows.row_data(at);
        rows.landed(*id, 0, Some(pixels()));
        assert!(rows.shown.borrow().held.used() <= budget);
    }
    let first = landed[0];
    let last = landed[landed.len() - 1];
    assert!(rows.shown.borrow().pictures.contains_key(&last));
    assert!(!rows.shown.borrow().pictures.contains_key(&first));
    let at = rows.index_of(first).expect("listed");
    assert!(rows.cards.borrow()[at].is_none(), "its card was let go");
    let card = rows.row_data(at).expect("a card");
    assert!(card.has_thumb);
    assert_eq!(card.thumb.size().width, 0, "it is empty until asked again");
    assert!(rows.shown.borrow().asked.contains(&first));
    crate::pictures::hold_at_most(cp_config::ThumbQuality::Medium.held_bytes());
}

#[test]
fn a_row_asks_for_the_pictures_around_it_too() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, ids) = pictures(dir.path(), 40);
    let rows = open(store);
    let at = rows.index_of(ids[ids.len() - 1]).expect("listed");
    rows.row_data(at);
    let near = at + crate::pictures::AROUND;
    let id = rows.rows.borrow()[near].id;
    assert!(rows.shown.borrow().asked.contains(&id));
    let far = rows.rows.borrow()[near + 1].id;
    assert!(!rows.shown.borrow().asked.contains(&far));
}

#[test]
fn a_card_drawn_again_takes_the_picture_that_already_landed() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, ids) = pictures(dir.path(), 4);
    let rows = open(store);
    let id = ids[3];
    let at = rows.index_of(id).expect("listed");
    rows.row_data(at);
    rows.landed(id, 0, Some(pixels()));
    rows.let_go_of(at);
    assert_eq!(width_at(&rows, at), SIDE);
}

#[test]
fn a_picture_not_drawn_can_be_asked_for_again_unless_it_was_renewed() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, ids) = pictures(dir.path(), 4);
    let rows = open(store);
    let id = ids[3];
    let at = rows.index_of(id).expect("listed");
    rows.row_data(at);
    assert!(rows.shown.borrow().asked.contains(&id));
    rows.not_asked(id, 1);
    assert!(rows.shown.borrow().asked.contains(&id), "another epoch");
    rows.not_asked(id, 0);
    assert!(!rows.shown.borrow().asked.contains(&id));
}

#[test]
fn a_picture_landing_on_a_card_that_draws_none_is_not_put_on_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, ids) = pictures(dir.path(), 4);
    let id = ids[3];
    store
        .set_thumb(id, Some("no-such-picture.png"), 2)
        .expect("thumb");
    let rows = open(store);
    let at = rows.index_of(id).expect("listed");
    assert!(!rows.row_data(at).expect("a card").has_thumb);
    rows.landed(id, 0, Some(pixels()));
    let width = rows.cards.borrow()[at]
        .as_ref()
        .map(|card| card.thumb.size().width);
    assert_eq!(width, Some(0));
}

#[test]
fn a_picture_opened_in_the_mixed_list_grows_its_row() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, ids) = pictures(dir.path(), 2);
    let rows = open(store);
    let at = rows.index_of(ids[1]).expect("listed");
    assert!(rows.row_data(at).expect("a card").has_thumb);
    let shut = rows.span_of(at).expect("the row").1;
    rows.open_at(Some(at));
    assert!(rows.span_of(at).expect("the row").1 > shut);
}
