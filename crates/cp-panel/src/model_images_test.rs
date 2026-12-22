use super::*;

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

const PICTURES: usize = 300;

fn a_picture(byte: u8) -> cp_core::item::Item {
    cp_core::item::Item {
        kind: Some(cp_core::kind::Kind::Image),
        formats: vec![cp_core::item::Format {
            id: "public.png".into(),
            payload: cp_core::item::Payload::Inline(vec![byte, 2, 3]),
        }],
    }
}

fn drawn(dir: &std::path::Path, name: &str, side: u32) -> String {
    let path = dir.join(name);
    image::RgbaImage::from_pixel(side, side, image::Rgba([12, 200, 140, 255]))
        .save(&path)
        .expect("drawn");
    path.to_string_lossy().into_owned()
}

fn a_history_of_pictures(dir: &std::path::Path) -> (Rc<Store>, Vec<i64>) {
    let store = Store::in_memory().expect("esquema");
    let mut ids = Vec::new();
    for at in 0..PICTURES {
        let byte = u8::try_from(at % 251).expect("fits");
        let id = store
            .insert_item(
                &format!("picture {at}"),
                &a_picture(byte),
                "",
                i64::try_from(at).expect("fits"),
            )
            .expect("insert");
        let thumb = drawn(dir, &format!("{id}.png"), 32);
        store.set_thumb(id, Some(&thumb), 1).expect("thumb");
        ids.push(id);
    }
    (Rc::new(store), ids)
}

fn all_rows(rows: &Rows) -> usize {
    for _ in 0..PICTURES {
        let before = rows.row_count();
        if before == 0 || rows.row_data(before - 1).is_none() || rows.row_count() == before {
            break;
        }
    }
    rows.row_count()
}

fn spans(rows: &Rows, count: usize) -> Vec<Option<(f32, f32)>> {
    (0..count).map(|at| rows.span_of(at)).collect()
}

#[test]
fn a_long_history_of_pictures_keeps_every_row_pictured_down_and_back_up() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, _) = a_history_of_pictures(dir.path());
    let rows = Rows::open(store, Filter::default(), 1_000, SIZES, false, None);
    let count = all_rows(&rows);
    assert!(count >= PAGE, "at least a page of pictures is listed");
    let before = spans(&rows, count);
    for at in (0..count).chain((0..count).rev()) {
        let card = rows.row_data(at).expect("a card");
        assert!(card.has_thumb, "row {at} still shows its picture");
        assert_eq!(card.face.as_str(), "thumb", "row {at} keeps its face");
    }
    assert_eq!(
        spans(&rows, count),
        before,
        "scrolling through pictures moves no row"
    );
}

#[test]
fn a_picture_row_is_as_tall_before_and_after_its_thumbnail_is_drawn() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, _) = a_history_of_pictures(dir.path());
    let rows = Rows::open(store, Filter::default(), 1_000, SIZES, false, None);
    let unseen = rows.span_of(5).expect("a span");
    let card = rows.row_data(5).expect("a card");
    assert!(card.has_thumb);
    assert_eq!(rows.span_of(5), Some(unseen), "drawing it changes nothing");
    assert_eq!(card.shut_px, unseen.1);
}

#[test]
fn a_thumbnail_drawn_again_in_the_same_place_keeps_its_card_pictured() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, ids) = a_history_of_pictures(dir.path());
    let rows = Rows::open(store.clone(), Filter::default(), 1_000, SIZES, false, None);
    let id = ids[ids.len() - 1];
    let at = rows.index_of(id).expect("listed");
    assert!(rows.row_data(at).expect("a card").has_thumb);
    let span = rows.span_of(at);
    let path = drawn(dir.path(), &format!("{id}.png"), 64);
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
    std::fs::File::options()
        .write(true)
        .open(&path)
        .and_then(|file| file.set_modified(later))
        .expect("the redrawn thumbnail is newer");
    store.set_thumb(id, Some(&path), 2).expect("thumb");
    assert!(rows.renew(id));
    let card = rows.row_data(at).expect("a card");
    assert!(card.has_thumb, "the redrawn thumbnail is shown");
    assert_eq!(card.face.as_str(), "thumb");
    assert_eq!(rows.span_of(at), span, "and its row keeps its height");
}

#[test]
fn a_thumbnail_missing_from_the_disk_leaves_a_picture_card_with_nothing_drawn() {
    let dir = tempfile::tempdir().expect("a folder");
    let (store, ids) = a_history_of_pictures(dir.path());
    let id = ids[ids.len() - 1];
    std::fs::remove_file(dir.path().join(format!("{id}.png"))).expect("gone");
    let rows = Rows::open(store, Filter::default(), 1_000, SIZES, false, None);
    let at = rows.index_of(id).expect("listed");
    let card = rows.row_data(at).expect("a card");
    assert!(!card.has_thumb, "nothing on the disk, nothing drawn");
    assert_eq!(
        card.face.as_str(),
        "thumb",
        "it still wears the picture face"
    );
}
