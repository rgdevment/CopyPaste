use super::*;

#[test]
fn what_was_captured_is_found_again() {
    let store = Store::in_memory().expect("opened");
    let item = captured("hello");
    store
        .insert_item("uuid-1", &item, "hello", 1)
        .expect("inserted");
    assert_eq!(
        store.find_by_hash(&item).expect("searched"),
        Some(1),
        "what insert_item stores, find_by_hash has to recognise"
    );
}

#[test]
fn a_different_rendering_is_a_different_item() {
    let store = Store::in_memory().expect("opened");
    let plain = captured("hello");
    store
        .insert_item("uuid-1", &plain, "hello", 1)
        .expect("inserted");
    assert!(
        store
            .find_by_hash(&Item::plain("**hello**"))
            .expect("searched")
            .is_none()
    );
}

#[test]
fn a_synthetic_text_is_not_a_captured_one() {
    assert_ne!(
        Item::plain("hello").fingerprint(),
        captured("hello").fingerprint()
    );
}

#[test]
fn copying_the_same_thing_twice_from_google_reactivates_instead_of_duplicating() {
    use cp_core::item::Format;
    let store = Store::in_memory().expect("schema");
    let docs = |guid: &str| Item {
        kind: Some(Kind::Text),
        formats: vec![
            Format {
                id: "public.html".into(),
                payload: Payload::Inline(
                    format!("<b id=\"docs-internal-guid-{guid}\"><span>hello</span></b>")
                        .into_bytes(),
                ),
            },
            Format {
                id: "public.utf8-plain-text".into(),
                payload: Payload::Inline(b"hello".to_vec()),
            },
        ],
    };
    let id = store
        .insert_item("uuid-docs", &docs("4a1e6b2f-7fff-1d3e"), "hello", 1)
        .expect("inserted");
    assert_eq!(
        store
            .find_by_hash(&docs("0c9d8e7f-7fff-aaaa"))
            .expect("searched"),
        Some(id),
        "a different GUID, the same item"
    );
    assert_eq!(
        store.find_by_hash(&Item::plain("hello")).expect("searched"),
        None,
        "plain text copied from where it was pasted is a different item"
    );
}

#[test]
fn the_plain_text_pasted_from_a_rich_item_lands_as_a_second_history_entry() {
    let store = Store::in_memory().expect("schema");
    let rich = captured("hello world");
    let id = store
        .insert_item("uuid-rich", &rich, "hello world", 1)
        .expect("inserted");

    let replayed = Item::plain("hello world");
    assert_eq!(
        store.find_by_hash(&replayed).expect("searched"),
        None,
        "the plain text that paste-as-plain would put on the clipboard does not \
         fingerprint-match the rich item it came from"
    );
    let second_id = store
        .insert_item("uuid-replayed", &replayed, "hello world", 2)
        .expect("inserted");
    assert_ne!(
        id, second_id,
        "the same visible text now lives in two separate history entries instead of \
         reactivating the one it was pasted from"
    );
    assert_eq!(store.count().expect("counted"), 2);

    let original = store.item(id).expect("fetched").expect("still there");
    assert_eq!(
        original.formats.len(),
        2,
        "the original keeps every format it was captured with"
    );
    assert!(
        original.format("public.rtf").is_some(),
        "it can still be pasted rich"
    );
}

#[test]
fn two_different_oversized_captures_keep_their_own_identity() {
    use cp_core::item::Format;
    let store = Store::in_memory().expect("schema");
    let refused = |size: usize| Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: "public.png".into(),
            payload: Payload::TooBig { size },
        }],
    };
    store
        .insert_item("uuid-huge-photo", &refused(90_000_000), "", 1)
        .expect("inserted");
    assert_eq!(
        store.find_by_hash(&refused(120_000_000)).expect("searched"),
        None,
        "the first of them used to answer for every later one, so the second never arrived"
    );
    assert_ne!(
        refused(90_000_000).fingerprint(),
        refused(120_000_000).fingerprint(),
        "and their stored hashes say which capture each one was"
    );
    store
        .insert_item("uuid-other-photo", &refused(120_000_000), "", 2)
        .expect("inserted");
    assert_eq!(store.count().expect("counted"), 2);
}

fn styled(text: &str, html: &str) -> Item {
    Item {
        kind: Some(Kind::Text),
        formats: vec![
            cp_core::item::Format {
                id: "CF_UNICODETEXT".into(),
                payload: Payload::Inline(text.as_bytes().to_vec()),
            },
            cp_core::item::Format {
                id: "HTML Format".into(),
                payload: Payload::Inline(html.as_bytes().to_vec()),
            },
        ],
    }
}

fn formats_of(store: &Store, id: i64) -> Vec<String> {
    let mut ids: Vec<String> = store
        .item(id)
        .expect("read")
        .expect("there")
        .formats
        .into_iter()
        .map(|format| format.id)
        .collect();
    ids.sort();
    ids
}

#[test]
fn restyling_replaces_the_formats_and_keeps_the_card() {
    let store = Store::in_memory().expect("schema");
    let id = store
        .insert_item("uuid-r", &styled("hello", "<b>hello</b>"), "hello", 1)
        .expect("inserted");
    let richer = Item {
        kind: Some(Kind::Text),
        formats: vec![
            cp_core::item::Format {
                id: "CF_UNICODETEXT".into(),
                payload: Payload::Inline(b"hello".to_vec()),
            },
            cp_core::item::Format {
                id: "HTML Format".into(),
                payload: Payload::Inline(b"<i>hello</i>".to_vec()),
            },
            cp_core::item::Format {
                id: "Rich Text Format".into(),
                payload: Payload::Inline(b"{\\rtf1 hello}".to_vec()),
            },
        ],
    };
    store.restyle(id, &richer, 9).expect("restyled");
    assert_eq!(store.count().expect("counted"), 1);
    assert_eq!(
        formats_of(&store, id),
        ["CF_UNICODETEXT", "HTML Format", "Rich Text Format"]
    );
    assert_eq!(
        store
            .payload_of(id, "HTML Format")
            .expect("read")
            .expect("there"),
        b"<i>hello</i>"
    );
    let updated: i64 = store
        .raw()
        .query_row("SELECT updated_at FROM items WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .expect("read");
    assert_eq!(updated, 9);
}

#[test]
fn a_restyled_card_is_still_found_by_its_plain_text_and_by_its_new_copy() {
    let store = Store::in_memory().expect("schema");
    let id = store
        .insert_item("uuid-r", &styled("hello", "<b>hello</b>"), "hello", 1)
        .expect("inserted");
    let other = styled("hello", "<u>hello</u>");
    assert_eq!(
        store.find_kept(&other).expect("searched").map(|f| f.id),
        Some(id)
    );
    store.restyle(id, &other, 2).expect("restyled");
    assert_eq!(
        store.find_kept(&other).expect("searched").map(|f| f.id),
        Some(id)
    );
    let bare = Item {
        kind: Some(Kind::Text),
        formats: vec![cp_core::item::Format {
            id: "CF_UNICODETEXT".into(),
            payload: Payload::Inline(b"hello".to_vec()),
        }],
    };
    assert_eq!(
        store.find_kept(&bare).expect("searched").map(|f| f.id),
        Some(id)
    );
    let hash: i64 = store
        .raw()
        .query_row(
            "SELECT content_hash FROM items WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .expect("read");
    assert_eq!(hash, other.fingerprint() as i64);
}

#[test]
fn restyling_a_deleted_or_missing_card_says_there_is_no_such_item() {
    let store = Store::in_memory().expect("schema");
    let item = styled("hello", "<b>hello</b>");
    let id = store
        .insert_item("uuid-r", &item, "hello", 1)
        .expect("inserted");
    assert!(matches!(
        store.restyle(404, &item, 2),
        Err(crate::Error::NoSuchItem { id: 404 })
    ));
    store.mark_deleted(id, 3).expect("deleted");
    assert!(matches!(
        store.restyle(id, &styled("hello", "<i>hello</i>"), 4),
        Err(crate::Error::NoSuchItem { .. })
    ));
}

fn heavy(text: &str, filler: u8) -> Item {
    Item {
        kind: Some(Kind::Text),
        formats: vec![
            cp_core::item::Format {
                id: "CF_UNICODETEXT".into(),
                payload: Payload::Inline(text.as_bytes().to_vec()),
            },
            cp_core::item::Format {
                id: "HTML Format".into(),
                payload: Payload::Blob(vec![filler; 100_000]),
            },
        ],
    }
}

#[test]
fn a_blob_backed_style_is_forgotten_when_the_restyle_replaces_it() {
    let (_dir, store) = on_disk();
    let id = store
        .insert_item("uuid-heavy", &heavy("hello", 1), "hello", 1)
        .expect("inserted");
    let old = store.blobs_of(id).expect("blobs").pop().expect("one");
    aged(
        &store
            .blobs()
            .expect("a blob store")
            .where_it_is(&old)
            .expect("a path"),
    );
    store.restyle(id, &heavy("hello", 2), 2).expect("restyled");
    let new = store.blobs_of(id).expect("blobs").pop().expect("one");
    assert_ne!(old, new);
    assert!(!store.blob_is_referenced(&old).expect("queried"));
    assert!(
        !store.blobs().expect("a blob store").exists(&old),
        "the bytes nobody points at are gone"
    );
    assert!(store.blobs().expect("a blob store").exists(&new));
}

#[test]
fn a_blob_the_new_style_keeps_is_not_forgotten() {
    let (_dir, store) = on_disk();
    let id = store
        .insert_item("uuid-heavy", &heavy("hello", 1), "hello", 1)
        .expect("inserted");
    let old = store.blobs_of(id).expect("blobs").pop().expect("one");
    store.restyle(id, &heavy("hello", 1), 2).expect("restyled");
    assert!(store.blob_is_referenced(&old).expect("queried"));
    assert!(store.blobs().expect("a blob store").exists(&old));
}

#[test]
fn a_blob_another_card_holds_survives_the_restyle() {
    let (_dir, store) = on_disk();
    let first = store
        .insert_item("uuid-1", &heavy("one", 5), "one", 1)
        .expect("inserted");
    store
        .insert_item("uuid-2", &heavy("two", 5), "two", 2)
        .expect("inserted");
    let shared = store.blobs_of(first).expect("blobs").pop().expect("one");
    aged(
        &store
            .blobs()
            .expect("a blob store")
            .where_it_is(&shared)
            .expect("a path"),
    );
    store.restyle(first, &heavy("one", 6), 3).expect("restyled");
    assert!(store.blob_is_referenced(&shared).expect("queried"));
    assert!(store.blobs().expect("a blob store").exists(&shared));
}

#[test]
fn restyling_with_a_blob_needs_a_blob_store() {
    let store = Store::in_memory().expect("schema");
    let id = store
        .insert_item("uuid-r", &styled("hello", "<b>hello</b>"), "hello", 1)
        .expect("inserted");
    assert!(matches!(
        store.restyle(id, &heavy("hello", 1), 2),
        Err(crate::Error::NeedsBlobStore { .. })
    ));
    assert_eq!(formats_of(&store, id), ["CF_UNICODETEXT", "HTML Format"]);
}
