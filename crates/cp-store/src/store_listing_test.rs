use super::*;
use cp_core::item::Format;

fn text_item(text: &str, kind: Kind) -> Item {
    Item {
        kind: Some(kind),
        formats: vec![Format {
            id: "public.utf8-plain-text".into(),
            payload: Payload::Inline(text.as_bytes().to_vec()),
        }],
    }
}

fn history() -> Store {
    let store = Store::in_memory().expect("schema");
    let rows = [
        ("uuid-1", "first note", Kind::Text, 10, "Safari"),
        ("uuid-2", "someone@example.test", Kind::Email, 20, "Slack"),
        ("uuid-3", "#FF8800", Kind::Color, 30, "Slack"),
        ("uuid-4", "second note", Kind::Text, 40, "Code"),
        ("uuid-5", "fn main() {}", Kind::Code, 50, "Code"),
    ];
    for (uuid, text, kind, at, app) in rows {
        let id = store
            .insert_item(uuid, &text_item(text, kind), text, at)
            .expect("insert");
        store.set_source(id, app, at).expect("sourced");
    }
    store
}

fn all(store: &Store, filter: &Filter) -> Vec<Listed> {
    store.list(filter, 100, None).expect("listed").rows
}

fn previews(rows: &[Listed]) -> Vec<&str> {
    rows.iter().map(|one| one.preview.as_str()).collect()
}

#[test]
fn the_card_gets_everything_the_row_knows() {
    let store = history();
    let id = all(&store, &Filter::default())[0].id;
    store.set_label(id, Some("Startup"), 60).expect("labelled");
    store.set_color(id, 5, 61).expect("color");
    store.record_paste(id, 62).expect("pasted");
    store.set_pinned(id, true, 0).expect("pinned");
    let card = all(&store, &Filter::default())
        .into_iter()
        .find(|one| one.id == id)
        .expect("is there");
    assert_eq!(card.preview, "fn main() {}");
    assert_eq!(card.kind, Some(Kind::Code));
    assert_eq!(card.app.as_deref(), Some("Code"));
    assert_eq!(card.label.as_deref(), Some("Startup"));
    assert_eq!(card.color, 5);
    assert_eq!(card.paste_count, 1);
    assert_eq!(card.last_used_at, Some(62));
    assert_eq!(card.created_at, 50);
    assert_eq!(card.modified_at, 50, "pasting does not move the clock");
    assert!(card.pinned);
    assert_eq!(card.broken_since, None);
    assert_eq!(card.thumb_path, None);
    assert_eq!(card.snippet, None, "with no term there is no snippet");
}

#[test]
fn searching_marks_the_fragment_that_matched() {
    let store = history();
    let filter = Filter {
        query: Some("sec".into()),
        ..Default::default()
    };
    let rows = all(&store, &filter);
    assert_eq!(rows.len(), 1);
    let snippet = rows[0].snippet.as_ref().expect("a snippet");
    assert_eq!(snippet.found_in, FoundIn::Text);
    let marked: Vec<&str> = snippet
        .excerpt
        .segments
        .iter()
        .filter(|one| one.matched)
        .map(|one| one.text.as_str())
        .collect();
    assert_eq!(marked, vec!["sec"]);
    assert_eq!(snippet.excerpt.plain(), "second note");
}

#[test]
fn a_hit_on_the_label_says_so() {
    let store = history();
    let id = all(&store, &Filter::default())[0].id;
    store
        .set_label(id, Some("Invoice may"), 60)
        .expect("labelled");
    let filter = Filter {
        query: Some("invoice".into()),
        ..Default::default()
    };
    let rows = all(&store, &filter);
    assert_eq!(rows.len(), 1);
    let snippet = rows[0].snippet.as_ref().expect("a snippet");
    assert_eq!(snippet.found_in, FoundIn::Label);
    assert_eq!(snippet.excerpt.plain(), "Invoice may");
}

#[test]
fn a_hit_on_what_was_read_inside_an_image_says_so() {
    let store = Store::in_memory().expect("schema");
    let image = Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: "public.png".into(),
            payload: Payload::Inline(vec![1]),
        }],
    };
    let id = store
        .insert_item("uuid-img", &image, "", 1)
        .expect("insert");
    store
        .set_ocr_text(id, "Order AB-4417 delivery", 2)
        .expect("ocr");
    let filter = Filter {
        query: Some("ab-4417".into()),
        ..Default::default()
    };
    let rows = all(&store, &filter);
    assert_eq!(rows.len(), 1);
    let snippet = rows[0].snippet.as_ref().expect("a snippet");
    assert_eq!(snippet.found_in, FoundIn::Ocr);
    assert_eq!(
        snippet.excerpt.plain(),
        "Order AB-4417 delivery",
        "the snippet shows what was read exactly as is, not folded"
    );
}

#[test]
fn an_old_folded_ocr_is_still_shown_until_it_is_read_again() {
    let store = Store::in_memory().expect("schema");
    let image = Item {
        kind: Some(cp_core::kind::Kind::Image),
        formats: vec![Format {
            id: "public.png".into(),
            payload: Payload::Inline(vec![1]),
        }],
    };
    let id = store
        .insert_item("uuid-old", &image, "", 1)
        .expect("insert");
    store
        .raw()
        .execute(
            "UPDATE items SET search_ocr = 'folded order' WHERE id = ?1",
            [id],
        )
        .expect("the way version 3 left it");
    assert_eq!(
        store.ocr_text(id).expect("read").as_deref(),
        Some("folded order")
    );
    let rows = all(
        &store,
        &Filter {
            query: Some("folded".into()),
            ..Default::default()
        },
    );
    let snippet = rows[0].snippet.as_ref().expect("a snippet");
    assert_eq!(snippet.found_in, FoundIn::Ocr);
    assert_eq!(snippet.excerpt.plain(), "folded order");
}

#[test]
fn a_hit_on_the_source_application_says_so() {
    let store = history();
    let filter = Filter {
        query: Some("slack".into()),
        ..Default::default()
    };
    let rows = all(&store, &filter);
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|one| one.snippet.as_ref().map(|s| s.found_in) == Some(FoundIn::App))
    );
}

#[test]
fn a_class_can_be_left_out() {
    let store = history();
    let filter = Filter {
        exclude_kinds: vec![Kind::Text, Kind::Code],
        ..Default::default()
    };
    assert_eq!(
        previews(&all(&store, &filter)),
        vec!["#FF8800", "someone@example.test"]
    );
}

#[test]
fn the_source_application_filters_by_equality_not_by_search() {
    let store = history();
    let id = all(&store, &Filter::default())[0].id;
    store
        .set_label(id, Some("paste into slack"), 60)
        .expect("labelled");
    let filter = Filter {
        apps: vec!["slack".into()],
        ..Default::default()
    };
    let rows = all(&store, &filter);
    assert_eq!(rows.len(), 2, "only what was copied from Slack, case aside");
    assert!(rows.iter().all(|one| one.app.as_deref() == Some("Slack")));
}

#[test]
fn several_applications_and_a_negated_one() {
    let store = history();
    let either = Filter {
        apps: vec!["Safari".into(), "Code".into()],
        ..Default::default()
    };
    assert_eq!(all(&store, &either).len(), 3);
    let not_code = Filter {
        exclude_apps: vec!["code".into()],
        ..Default::default()
    };
    assert_eq!(all(&store, &not_code).len(), 3);
}

#[test]
fn since_keeps_what_was_copied_from_that_moment_on() {
    let store = history();
    let filter = Filter {
        since: Some(30),
        ..Default::default()
    };
    assert_eq!(all(&store, &filter).len(), 3, "the 30 is included");
}

#[test]
fn since_counts_a_recopy_as_copied_again() {
    let store = history();
    let oldest = all(&store, &Filter::default())
        .last()
        .expect("there is one")
        .id;
    store.reactivate(oldest, 100).expect("copied again");
    let filter = Filter {
        since: Some(100),
        ..Default::default()
    };
    assert_eq!(
        previews(&all(&store, &filter)),
        vec!["first note"],
        "what gets copied again today belongs to today"
    );
}

#[test]
fn broken_items_are_hidden_unless_asked_for() {
    let store = history();
    let id = all(&store, &Filter::default())[0].id;
    store.mark_broken(id, 99).expect("broken");
    assert_eq!(all(&store, &Filter::default()).len(), 4);
    let shown = Filter {
        broken: Broken::Shown,
        ..Default::default()
    };
    assert_eq!(all(&store, &shown).len(), 5);
    let only = Filter {
        broken: Broken::Only,
        ..Default::default()
    };
    let rows = all(&store, &only);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].broken_since, Some(99));
}

#[test]
fn a_scoped_label_query_does_not_match_the_content() {
    let store = history();
    let rows = all(&store, &Filter::default());
    store
        .set_label(rows[1].id, Some("note"), 60)
        .expect("labelled");
    let by_label = Filter {
        label_query: Some("note".into()),
        ..Default::default()
    };
    let found = all(&store, &by_label);
    assert_eq!(found.len(), 1, "«note» is in two contents and one label");
    assert_eq!(found[0].id, rows[1].id);
}

#[test]
fn a_label_query_and_a_text_query_both_apply() {
    let store = history();
    let rows = all(&store, &Filter::default());
    store
        .set_label(rows[0].id, Some("startup"), 60)
        .expect("labelled");
    store
        .set_label(rows[1].id, Some("startup"), 61)
        .expect("labelled");
    let filter = Filter {
        query: Some("main".into()),
        label_query: Some("startup".into()),
        ..Default::default()
    };
    assert_eq!(previews(&all(&store, &filter)), vec!["fn main() {}"]);
}

#[test]
fn a_label_query_with_nothing_usable_finds_nothing() {
    let store = history();
    let filter = Filter {
        label_query: Some("!!!".into()),
        ..Default::default()
    };
    assert!(all(&store, &filter).is_empty());
}

#[test]
fn most_pasted_comes_first_and_ties_break_the_same_way_every_time() {
    let store = history();
    let rows = all(&store, &Filter::default());
    for _ in 0..3 {
        store.record_paste(rows[4].id, 70).expect("pasted");
    }
    store.record_paste(rows[2].id, 71).expect("pasted");
    let filter = Filter {
        order: Order::MostPasted,
        ..Default::default()
    };
    let ordered = all(&store, &filter);
    assert_eq!(ordered[0].id, rows[4].id);
    assert_eq!(ordered[1].id, rows[2].id);
    assert_eq!(
        ordered[2..].iter().map(|one| one.id).collect::<Vec<_>>(),
        vec![rows[0].id, rows[1].id, rows[3].id],
        "at an equal count, the newest one first"
    );
}

#[test]
fn last_used_puts_what_was_never_pasted_at_the_end() {
    let store = history();
    let rows = all(&store, &Filter::default());
    store.record_paste(rows[3].id, 80).expect("pasted");
    store.record_paste(rows[1].id, 90).expect("pasted");
    let filter = Filter {
        order: Order::LastUsed,
        ..Default::default()
    };
    let ordered = all(&store, &filter);
    assert_eq!(ordered[0].id, rows[1].id);
    assert_eq!(ordered[1].id, rows[3].id);
    assert!(ordered[2..].iter().all(|one| one.last_used_at.is_none()));
}

fn walk(store: &Store, filter: &Filter, page: usize) -> Vec<i64> {
    let mut seen = Vec::new();
    let mut after = None;
    loop {
        let got = store.list(filter, page, after).expect("a page");
        seen.extend(got.rows.iter().map(|one| one.id));
        match got.next {
            Some(cursor) => after = Some(cursor),
            None => return seen,
        }
    }
}

#[test]
fn every_order_pages_without_repeating_or_skipping_even_with_ties() {
    let store = Store::in_memory().expect("schema");
    for at in 0..23 {
        let id = store
            .insert_item(
                &format!("uuid-{at}"),
                &text_item(&format!("note {at}"), Kind::Text),
                &format!("note {at}"),
                at % 4,
            )
            .expect("insert");
        for _ in 0..(at % 3) {
            store.record_paste(id, at % 5).expect("pasted");
        }
    }
    for order in [Order::Recent, Order::MostPasted, Order::LastUsed] {
        let filter = Filter {
            order,
            ..Default::default()
        };
        let mut ids = walk(&store, &filter, 4);
        assert_eq!(ids.len(), 23, "{order:?} skipped rows");
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 23, "{order:?} repeated rows");
    }
}

#[test]
fn the_tabs_count_only_the_classes_that_exist_within_the_search() {
    let store = history();
    let facets = store.facets(&Filter::default()).expect("facets");
    assert_eq!(
        facets,
        vec![
            Facet {
                kind: Kind::Text,
                count: 2
            },
            Facet {
                kind: Kind::Code,
                count: 1
            },
            Facet {
                kind: Kind::Color,
                count: 1
            },
            Facet {
                kind: Kind::Email,
                count: 1
            },
        ],
        "by count, and at an equal count by name"
    );
    let within = Filter {
        apps: vec!["Slack".into()],
        kinds: vec![Kind::Text],
        ..Default::default()
    };
    let facets = store.facets(&within).expect("facets");
    assert_eq!(
        facets.iter().map(|one| one.kind).collect::<Vec<_>>(),
        vec![Kind::Color, Kind::Email],
        "the chosen tab does not narrow the others; the app and the term do"
    );
}

#[test]
fn an_item_without_a_class_has_no_tab() {
    let store = Store::in_memory().expect("schema");
    store
        .insert_item(
            "uuid-none",
            &Item {
                kind: None,
                formats: vec![],
            },
            "",
            1,
        )
        .expect("insert");
    assert!(store.facets(&Filter::default()).expect("facets").is_empty());
}

#[test]
fn an_impossible_search_has_no_tabs_either() {
    let store = history();
    let filter = Filter {
        query: Some("!!!".into()),
        ..Default::default()
    };
    assert!(store.facets(&filter).expect("facets").is_empty());
}

#[test]
fn the_applications_come_with_their_counts_most_used_first() {
    let store = history();
    let apps = store.distinct_apps(&Filter::default()).expect("apps");
    assert_eq!(
        apps,
        vec![
            AppCount {
                app: "Code".into(),
                count: 2
            },
            AppCount {
                app: "Slack".into(),
                count: 2
            },
            AppCount {
                app: "Safari".into(),
                count: 1
            },
        ]
    );
}

#[test]
fn two_spellings_of_one_application_are_one_entry() {
    let store = history();
    let id = all(&store, &Filter::default())[0].id;
    store.set_source(id, "slack", 60).expect("sourced");
    let apps = store.distinct_apps(&Filter::default()).expect("apps");
    let slack = apps
        .iter()
        .find(|one| one.app == "Slack")
        .expect("is there");
    assert_eq!(slack.count, 3);
    assert!(apps.iter().all(|one| one.app != "slack"));
}

#[test]
fn deleted_items_count_for_nothing() {
    let store = history();
    let id = all(&store, &Filter::default())[0].id;
    store.mark_deleted(id, 99).expect("removed");
    let facets = store.facets(&Filter::default()).expect("facets");
    assert!(facets.iter().all(|one| one.kind != Kind::Code));
    let apps = store.distinct_apps(&Filter::default()).expect("apps");
    assert_eq!(
        apps.iter()
            .find(|one| one.app == "Code")
            .map(|one| one.count),
        Some(1)
    );
}

#[test]
fn no_order_sorts_the_history_in_memory() {
    let store = history();
    for order in Order::ALL.into_iter().filter(|one| *one != Order::ByGroup) {
        let filter = Filter {
            order,
            ..Default::default()
        };
        let clauses =
            Clauses::of(&filter, &[], true, true).expect("with no term there are still clauses");
        let sql = page_sql(&clauses, order.key());
        let plan: Vec<String> = store
            .db
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
            .expect("prepared")
            .query_map([50i64], |row| row.get::<_, String>(3))
            .expect("a plan")
            .map(|row| row.expect("a row"))
            .collect();
        assert!(
            !plan.iter().any(|step| step.contains("TEMP B-TREE")),
            "{order:?} sorts in memory: {plan:?}"
        );
    }
}

#[test]
fn leaving_a_class_out_keeps_what_has_no_class() {
    let store = history();
    store
        .insert_item(
            "uuid-none",
            &Item {
                kind: None,
                formats: vec![],
            },
            "no class",
            60,
        )
        .expect("insert");
    let filter = Filter {
        exclude_kinds: vec![Kind::Image],
        ..Default::default()
    };
    assert_eq!(
        all(&store, &filter).len(),
        6,
        "excluding images cannot hide what is nothing at all"
    );
}

#[test]
fn an_excluded_class_has_no_tab() {
    let store = history();
    let filter = Filter {
        exclude_kinds: vec![Kind::Text],
        ..Default::default()
    };
    let facets = store.facets(&filter).expect("facets");
    assert!(facets.iter().all(|one| one.kind != Kind::Text));
    assert_eq!(facets.len(), 3);
}

#[test]
fn asking_for_no_rows_is_an_empty_page_not_a_panic() {
    let store = history();
    let page = store.list(&Filter::default(), 0, None).expect("a page");
    assert!(page.rows.is_empty());
    assert_eq!(page.next, None);
    let huge = store
        .list(&Filter::default(), usize::MAX, None)
        .expect("a page");
    assert_eq!(huge.rows.len(), 5);
    assert_eq!(huge.next, None);
}

#[test]
fn listing_a_store_with_nothing_in_it_at_all_is_an_empty_page_with_no_cursor() {
    let store = Store::in_memory().expect("schema");
    let page = store.list(&Filter::default(), 10, None).expect("a page");
    assert!(page.rows.is_empty());
    assert_eq!(page.next, None);
    assert_eq!(store.count().expect("counted"), 0);
}

#[test]
fn a_single_row_on_a_page_exactly_its_size_has_no_next_cursor() {
    let store = Store::in_memory().expect("schema");
    store.insert_text("uuid-only", "alone", 1).expect("insert");
    let page = store.list(&Filter::default(), 1, None).expect("a page");
    assert_eq!(page.rows.len(), 1);
    assert_eq!(
        page.next, None,
        "a page that exactly holds the only row is still the last page"
    );
}

#[test]
fn two_rows_with_a_page_of_one_hand_out_a_cursor_for_exactly_the_second_and_then_stop() {
    let store = Store::in_memory().expect("schema");
    store.insert_text("uuid-first", "first", 1).expect("insert");
    store
        .insert_text("uuid-second", "second", 2)
        .expect("insert");
    let first_page = store.list(&Filter::default(), 1, None).expect("a page");
    assert_eq!(first_page.rows.len(), 1);
    let cursor = first_page.next.expect("a second row is still waiting");
    let second_page = store
        .list(&Filter::default(), 1, Some(cursor))
        .expect("a page");
    assert_eq!(second_page.rows.len(), 1);
    assert_ne!(second_page.rows[0].id, first_page.rows[0].id);
    assert_eq!(
        second_page.next, None,
        "nothing is left after the second row"
    );
}

#[test]
fn a_broken_item_can_be_found_again() {
    let store = history();
    let id = all(&store, &Filter::default())[0].id;
    store.mark_broken(id, 99).expect("broken");
    assert_eq!(all(&store, &Filter::default()).len(), 4);
    store.mark_present(id).expect("came back");
    let rows = all(&store, &Filter::default());
    assert_eq!(rows.len(), 5, "the volume got remounted");
    assert_eq!(rows[0].broken_since, None);
    assert_eq!(
        store.purge_broken_before(i64::MAX).expect("purged"),
        0,
        "and it is no longer within anyone's deadline"
    );
}

#[test]
fn the_footer_count_matches_what_the_list_shows() {
    let store = history();
    let id = all(&store, &Filter::default())[0].id;
    store.mark_broken(id, 99).expect("broken");
    assert_eq!(
        store.count().expect("total"),
        5,
        "the total keeps counting broken ones"
    );
    assert_eq!(
        store.count_matching(&Filter::default()).expect("counted"),
        4,
        "what the footer shows is what the list shows"
    );
    let filter = Filter {
        query: Some("note".into()),
        apps: vec!["safari".into()],
        ..Default::default()
    };
    assert_eq!(store.count_matching(&filter).expect("counted"), 1);
    let impossible = Filter {
        query: Some("!!!".into()),
        ..Default::default()
    };
    assert_eq!(store.count_matching(&impossible).expect("counted"), 0);
    let facets: i64 = store
        .facets(&Filter::default())
        .expect("facets")
        .iter()
        .map(|one| one.count)
        .sum();
    assert_eq!(facets, 4, "and the tabs add up to the same");
    assert_eq!(
        store
            .distinct_apps(&Filter::default())
            .expect("apps")
            .iter()
            .map(|one| one.count)
            .sum::<i64>(),
        4,
        "apps do not count broken ones either"
    );
}

#[test]
fn every_order_has_a_stable_name_that_comes_back() {
    for order in Order::ALL {
        assert_eq!(Order::from_name(order.as_str()), Some(order));
    }
    let mut names: Vec<&str> = Order::ALL.iter().map(|order| order.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 4);
    assert_eq!(Order::from_name("Recent"), None, "the name is exact");
}

#[test]
fn a_cursor_from_another_order_is_refused_not_misread() {
    let store = history();
    let recent = store.list(&Filter::default(), 2, None).expect("a page");
    let cursor = recent.next.expect("there is more");
    let pasted = Filter {
        order: Order::MostPasted,
        ..Default::default()
    };
    assert!(matches!(
        store.list(&pasted, 2, Some(cursor.clone())),
        Err(Error::WrongCursor { .. })
    ));
    let text = cursor.encode();
    assert_eq!(
        Cursor::decode(&text),
        Some(cursor),
        "it goes out and comes back as text"
    );
    assert_eq!(Cursor::decode("recent:1"), None);
    assert_eq!(Cursor::decode("sideways:0:1:2"), None);
    assert_eq!(Cursor::decode("recent:x:1:2"), None);
    assert_eq!(
        Cursor::decode("recent:0:x:2"),
        None,
        "a numeric order wants a number"
    );
    let grouped = Cursor::decode("by-group:0:ejemplo.test:7").expect("a group cursor");
    assert_eq!(Cursor::decode(&grouped.encode()), Some(grouped));
    let colons = Cursor::decode("by-group:1:carpeta:de:red:7").expect("a key may hold colons");
    assert_eq!(Cursor::decode(&colons.encode()), Some(colons));
}

#[test]
fn the_preview_is_capped_but_the_excerpt_still_sees_the_whole_text() {
    let store = Store::in_memory().expect("schema");
    let text = format!("{}needle", "hay ".repeat(1_000));
    store.insert_text("uuid-long", &text, 1).expect("insert");
    let rows = store
        .list(&Filter::default(), 10, None)
        .expect("listed")
        .rows;
    assert_eq!(rows[0].preview.chars().count(), PREVIEW_CHARS);
    let filter = Filter {
        query: Some("needle".into()),
        ..Default::default()
    };
    let rows = store.list(&filter, 10, None).expect("listed").rows;
    let snippet = rows[0].snippet.as_ref().expect("a snippet");
    assert!(
        snippet
            .excerpt
            .segments
            .iter()
            .any(|one| one.matched && one.text == "needle"),
        "the needle is past the cap on the preview"
    );
}

#[test]
fn an_emoji_straddling_the_character_count_cap_is_not_split_in_half() {
    let store = Store::in_memory().expect("schema");
    let text = format!("{}🎉tail", "a".repeat(PREVIEW_CHARS - 1));
    store
        .insert_text("uuid-emoji-cap", &text, 1)
        .expect("insert");
    let rows = store
        .list(&Filter::default(), 10, None)
        .expect("listed")
        .rows;
    assert_eq!(
        rows[0].preview.chars().count(),
        PREVIEW_CHARS,
        "SUBSTR on a TEXT column counts characters, not bytes, so the emoji is either \
         whole or left out entirely, never cut in the middle"
    );
}

#[test]
fn the_applications_follow_the_search_but_not_their_own_filter() {
    let store = history();
    let within = Filter {
        query: Some("note".into()),
        apps: vec!["Safari".into()],
        ..Default::default()
    };
    let apps = store.distinct_apps(&within).expect("apps");
    assert_eq!(
        apps.iter().map(|one| one.app.as_str()).collect::<Vec<_>>(),
        vec!["Code", "Safari"],
        "both apps with a note, even though the filter asks for only Safari"
    );
    let impossible = Filter {
        query: Some("!!!".into()),
        ..Default::default()
    };
    assert!(store.distinct_apps(&impossible).expect("apps").is_empty());
}

#[test]
fn pinning_can_be_undone_and_moves_the_version() {
    let store = history();
    let id = all(&store, &Filter::default())[0].id;
    store.set_pinned(id, true, 70).expect("pinned");
    assert!(all(&store, &Filter::default())[0].pinned);
    assert!(
        store
            .changed_since(60)
            .expect("changes")
            .contains(&"uuid-5".to_string())
    );
    store.set_pinned(id, false, 71).expect("unpinned");
    assert!(!all(&store, &Filter::default())[0].pinned);
}

#[test]
fn a_thumbnail_path_can_be_set_and_shows_on_the_card() {
    let store = history();
    let id = all(&store, &Filter::default())[0].id;
    store
        .set_thumb(id, Some("thumbs/5.png"), 70)
        .expect("a thumbnail");
    assert_eq!(
        all(&store, &Filter::default())[0].thumb_path.as_deref(),
        Some("thumbs/5.png")
    );
    store.set_thumb(id, None, 71).expect("no thumbnail");
    assert_eq!(all(&store, &Filter::default())[0].thumb_path, None);
}

#[test]
fn an_item_comes_back_with_the_formats_it_was_stored_with() {
    let (_dir, store) = on_disk();
    let big = Item {
        kind: Some(Kind::Image),
        formats: vec![
            Format {
                id: "public.png".into(),
                payload: Payload::Blob(vec![7; 200_000]),
            },
            Format {
                id: "public.tiff".into(),
                payload: Payload::Announced { size: Some(4_000) },
            },
            Format {
                id: "com.apple.icns".into(),
                payload: Payload::Absent,
            },
        ],
    };
    let id = store.insert_item("uuid-item", &big, "", 1).expect("insert");
    let back = store.item(id).expect("read").expect("is there");
    assert_eq!(back.kind, Some(Kind::Image));
    assert_eq!(back.formats.len(), 3);
    assert!(
        matches!(back.format("public.png").expect("png").payload, Payload::Blob(ref b) if b.len() == 200_000)
    );
    assert_eq!(
        back.format("public.tiff").expect("tiff").payload,
        Payload::Announced { size: Some(4_000) }
    );
    assert_eq!(
        back.format("com.apple.icns").expect("icns").payload,
        Payload::Absent
    );
    assert_eq!(store.item(404).expect("read"), None);
    store.mark_deleted(id, 2).expect("removed");
    assert_eq!(store.item(id).expect("read"), None, "lo borrado no vuelve");
}

#[test]
fn a_text_inserted_directly_is_classified_like_a_capture() {
    let store = Store::in_memory().expect("schema");
    store.insert_text("uuid-c", "#FF8800", 1).expect("insert");
    store.insert_text("uuid-t", "una nota", 2).expect("insert");
    let rows = store
        .list(&Filter::default(), 10, None)
        .expect("listed")
        .rows;
    assert_eq!(rows[0].kind, Some(Kind::Text));
    assert_eq!(rows[1].kind, Some(Kind::Color));
}

#[test]
fn every_filter_at_once_narrows_to_the_one_row() {
    let store = history();
    let rows = all(&store, &Filter::default());
    let target = rows
        .iter()
        .find(|one| one.preview == "second note")
        .expect("is there");
    store
        .set_label(target.id, Some("key"), 60)
        .expect("labelled");
    store.set_color(target.id, 2, 61).expect("color");
    store.set_pinned(target.id, true, 62).expect("pinned");
    store.add_tag(target.id, "chosen", 63).expect("tagged");
    let filter = Filter {
        query: Some("note".into()),
        label_query: Some("key".into()),
        tags: vec!["chosen".into()],
        kinds: vec![Kind::Text, Kind::Code],
        exclude_kinds: vec![Kind::Email],
        apps: vec!["Code".into(), "Safari".into()],
        exclude_apps: vec!["Slack".into()],
        colors: vec![2],
        pinned_only: true,
        since: Some(20),
        broken: Broken::Shown,
        order: Order::MostPasted,
        without: rows
            .iter()
            .map(|one| one.id)
            .filter(|id| *id != target.id)
            .collect(),
    };
    let found = all(&store, &filter);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, target.id);
    assert_eq!(store.count_matching(&filter).expect("counted"), 1);
    assert_eq!(
        store.facets(&filter).expect("facets"),
        vec![Facet {
            kind: Kind::Text,
            count: 1
        }]
    );
}

#[test]
fn editing_a_pinned_item_keeps_its_pin_label_colour_and_app() {
    let store = history();
    let id = all(&store, &Filter::default())[0].id;
    store.set_label(id, Some("fixed"), 60).expect("labelled");
    store.set_color(id, 3, 61).expect("color");
    store.set_pinned(id, true, 62).expect("pinned");
    store
        .update_text(id, "different content", 63)
        .expect("edited");
    let card = all(&store, &Filter::default())
        .into_iter()
        .find(|one| one.id == id)
        .expect("is there");
    assert!(card.pinned);
    assert_eq!(card.label.as_deref(), Some("fixed"));
    assert_eq!(card.color, 3);
    assert_eq!(card.app.as_deref(), Some("Code"));
}

#[test]
fn a_row_with_a_class_nobody_knows_lists_as_no_class() {
    let store = history();
    store
        .db
        .execute(
            "UPDATE items SET kind = 'hologram' WHERE uuid = 'uuid-5'",
            [],
        )
        .expect("a newer database");
    let rows = all(&store, &Filter::default());
    assert_eq!(rows[0].kind, None);
    assert!(store.facets(&Filter::default()).expect("facets").len() == 3);
}

#[test]
fn walking_the_pages_reads_the_same_order_as_one_big_page() {
    let store = Store::in_memory().expect("schema");
    for at in 0..23 {
        let id = store
            .insert_item(
                &format!("uuid-{at}"),
                &text_item(&format!("note {at}"), Kind::Text),
                &format!("note {at}"),
                at % 4,
            )
            .expect("insert");
        for _ in 0..(at % 3) {
            store.record_paste(id, at % 5).expect("pasted");
        }
    }
    for order in Order::ALL {
        let filter = Filter {
            order,
            ..Default::default()
        };
        let whole: Vec<i64> = all(&store, &filter).iter().map(|one| one.id).collect();
        assert_eq!(walk(&store, &filter, 4), whole, "{order:?}");
    }
}

#[test]
fn nothing_a_person_can_type_as_an_application_breaks_the_query() {
    let store = history();
    for app in ["'; DROP TABLE items; --", "\"", "%", "Straße"] {
        let filter = Filter {
            apps: vec![app.into()],
            ..Default::default()
        };
        store
            .list(&filter, 10, None)
            .unwrap_or_else(|why| panic!("«{app}» broke the listing: {why}"));
    }
    assert_eq!(
        store.count().expect("counted"),
        5,
        "the table is still there"
    );
}

#[test]
fn the_ordering_expression_is_the_one_the_index_was_built_for() {
    const SCHEMA: &str = include_str!("schema.rs");
    let bare = TOUCHED.replace("items.", "");
    assert!(
        SCHEMA.contains(&bare),
        "items_by_touch has to spell «{bare}» or sqlite plans a scan"
    );
}

#[test]
fn pasting_does_not_move_the_retention_clock() {
    let store = history();
    let one = all(&store, &Filter::default())[0].id;
    let was = all(&store, &Filter::default())[0].modified_at;
    store.record_paste(one, 10_000).expect("pasted");
    let after = all(&store, &Filter::default())
        .into_iter()
        .find(|row| row.id == one)
        .expect("still there");
    assert_eq!(after.modified_at, was, "expiry and d: read this one");
    assert_eq!(after.last_used_at, Some(10_000));
}

#[test]
fn what_you_paste_rises_to_the_top_of_the_recent_order() {
    let store = history();
    let rows = all(&store, &Filter::default());
    let buried = rows.last().expect("there are rows").id;
    assert_ne!(rows[0].id, buried, "it starts at the bottom");

    store.record_paste(buried, 100).expect("pasted");

    let ordered = all(&store, &Filter::default());
    assert_eq!(
        ordered[0].id, buried,
        "pasting moves it up, not just its count"
    );
    assert_eq!(ordered[0].paste_count, 1);
}

#[test]
fn the_meta_of_a_whole_page_comes_in_one_query() {
    let store = history();
    let rows = all(&store, &Filter::default());
    store.set_meta(rows[0].id, "duration", "138").expect("set");
    store.set_meta(rows[0].id, "width", "1920").expect("set");
    store.set_meta(rows[0].id, "artist", "nadie").expect("set");
    store.set_meta(rows[1].id, "duration", "3").expect("set");

    let ids: Vec<i64> = rows.iter().map(|one| one.id).collect();
    let found = store.meta_for(&ids, &["duration", "width"]).expect("meta");

    assert_eq!(found.len(), 2, "only the two that have any of those keys");
    let first = &found[&rows[0].id];
    assert_eq!(first.get("duration").map(String::as_str), Some("138"));
    assert_eq!(first.get("width").map(String::as_str), Some("1920"));
    assert!(first.get("artist").is_none(), "a key nobody asked for");
    assert_eq!(found[&rows[1].id].len(), 1);
}

#[test]
fn asking_for_nothing_reads_nothing() {
    let store = history();
    let rows = all(&store, &Filter::default());
    store.set_meta(rows[0].id, "duration", "138").expect("set");
    assert!(store.meta_for(&[], &["duration"]).expect("meta").is_empty());
    assert!(store.meta_for(&[rows[0].id], &[]).expect("meta").is_empty());
}

#[test]
fn an_item_with_no_meta_at_all_is_simply_absent() {
    let store = history();
    let rows = all(&store, &Filter::default());
    let ids: Vec<i64> = rows.iter().map(|one| one.id).collect();
    let found = store.meta_for(&ids, &["duration"]).expect("meta");
    assert!(found.is_empty(), "nobody wrote any, so nobody answers");
}

#[test]
fn deleting_an_item_takes_its_meta_with_it() {
    let store = history();
    let rows = all(&store, &Filter::default());
    store.set_meta(rows[0].id, "duration", "138").expect("set");
    store.mark_deleted(rows[0].id, 99).expect("deleted");
    let found = store.meta_for(&[rows[0].id], &["duration"]).expect("meta");
    assert!(found.is_empty(), "erasing a row leaves no meta behind");
}

#[test]
fn what_is_missing_a_measurement_can_be_found_without_touching_the_rest() {
    let store = history();
    let rows = all(&store, &Filter::default());
    let kinds: Vec<&str> = vec!["text", "email", "color"];
    let of_those = rows
        .iter()
        .filter(|row| {
            row.kind
                .map(|kind| kinds.contains(&kind.as_str()))
                .unwrap_or(false)
        })
        .count();
    assert!(of_those > 1, "the fixture has a few of those kinds");

    let waiting = store
        .missing_meta(&kinds, "pixels-wide", 100)
        .expect("asked");
    assert_eq!(waiting.len(), of_those, "nobody has been measured yet");

    store
        .set_meta(waiting[0], "pixels-wide", "1920")
        .expect("measured");
    let after = store
        .missing_meta(&kinds, "pixels-wide", 100)
        .expect("asked");
    assert_eq!(after.len(), of_those - 1, "the measured one drops out");
    assert!(!after.contains(&waiting[0]));
}

#[test]
fn a_kind_nobody_asked_about_is_never_queued() {
    let store = history();
    let only_colour = store
        .missing_meta(&["color"], "duration-ms", 100)
        .expect("asked");
    let every_row = all(&store, &Filter::default()).len();
    assert!(only_colour.len() < every_row, "only the colours");
    assert!(
        store
            .missing_meta(&[], "duration-ms", 100)
            .expect("asked")
            .is_empty(),
        "asking about no kind at all reads nothing"
    );
}

#[test]
fn a_deleted_row_is_not_sent_back_to_be_measured() {
    let store = history();
    let rows = all(&store, &Filter::default());
    store.mark_deleted(rows[0].id, 99).expect("deleted");
    let waiting = store
        .missing_meta(&["text", "email", "color"], "pixels-wide", 100)
        .expect("asked");
    assert!(!waiting.contains(&rows[0].id), "it is gone, not unmeasured");
}

const VOCABULARY: [&str; 12] = [
    "report",
    "invoice",
    "meeting",
    "password",
    "address",
    "phone",
    "project",
    "client",
    "https://example.test/path",
    "SELECT * FROM table",
    "Straße",
    "mail@example.test",
];

fn filled(total: usize) -> Store {
    let store = Store::in_memory().expect("schema");
    for at in 0..total {
        let word = VOCABULARY[at % VOCABULARY.len()];
        let other = VOCABULARY[(at * 7) % VOCABULARY.len()];
        store
            .insert_text(
                &format!("uuid-{at}"),
                &format!("{word} {at} about {other} with some surrounding text"),
                at as i64,
            )
            .expect("insert");
    }
    store
}

#[test]
#[ignore = "inserts up to 100k rows; run with cargo test -p cp-store -- --ignored"]
fn listing_searching_counting_and_faceting_stay_fast_at_scale() {
    for total in [10_000usize, 100_000] {
        let store = filled(total);

        let start = std::time::Instant::now();
        let page = store.list(&Filter::default(), 100, None).expect("listed");
        let listing = start.elapsed();
        assert_eq!(page.rows.len(), 100);

        let start = std::time::Instant::now();
        let found = store
            .list(
                &Filter {
                    query: Some("invoice".into()),
                    ..Default::default()
                },
                100,
                None,
            )
            .expect("listed");
        let searching = start.elapsed();
        assert!(!found.rows.is_empty());

        let start = std::time::Instant::now();
        let counted = store.count().expect("counted");
        let counting = start.elapsed();
        assert_eq!(counted, total as i64);

        let start = std::time::Instant::now();
        let facets = store.facets(&Filter::default()).expect("facets");
        let faceting = start.elapsed();
        assert!(!facets.is_empty());

        println!(
            "  {total:>7} rows -> list {listing:>10?} · search {searching:>10?} \
             · count {counting:>10?} · facets {faceting:>10?}"
        );

        for (what, took) in [
            ("listing the first page", listing),
            ("searching a common word", searching),
            ("counting everything", counting),
            ("faceting the whole history", faceting),
        ] {
            assert!(
                took < std::time::Duration::from_secs(2),
                "{what} at {total} rows took {took:?}, which is not a usable interactive speed"
            );
        }
    }
}

#[test]
fn ungrouped_only_offers_the_kinds_it_can_group_and_only_while_they_have_no_group() {
    let store = Store::in_memory().expect("schema");
    let link = store
        .insert_item(
            "uuid-link",
            &text_item("https://example.test", Kind::Link),
            "https://example.test",
            1,
        )
        .expect("insert");
    let folder = store
        .insert_item(
            "uuid-folder",
            &text_item("C:\\stuff", Kind::Folder),
            "C:\\stuff",
            2,
        )
        .expect("insert");
    store
        .insert_item(
            "uuid-text",
            &text_item("just a note", Kind::Text),
            "just a note",
            3,
        )
        .expect("insert");

    let waiting: Vec<i64> = store
        .ungrouped(10)
        .expect("asked")
        .into_iter()
        .map(|(id, _, _)| id)
        .collect();
    assert_eq!(
        waiting,
        vec![folder, link],
        "newest first, and the plain text never qualifies regardless of its empty group"
    );

    store.set_group(link, "example.test").expect("grouped");
    let waiting: Vec<i64> = store
        .ungrouped(10)
        .expect("asked")
        .into_iter()
        .map(|(id, _, _)| id)
        .collect();
    assert_eq!(
        waiting,
        vec![folder],
        "once it has a group it stops waiting to be grouped"
    );
}

#[test]
fn ungrouped_with_no_room_asked_for_finds_nothing() {
    let store = Store::in_memory().expect("schema");
    store
        .insert_item(
            "uuid-link",
            &text_item("https://example.test", Kind::Link),
            "https://example.test",
            1,
        )
        .expect("insert");
    assert_eq!(store.ungrouped(0).expect("asked"), Vec::new());
}

#[test]
fn ungrouped_cuts_a_long_preview_without_splitting_a_character() {
    let store = Store::in_memory().expect("schema");
    let preview: String = "🎉".repeat(500);
    let id = store
        .insert_item(
            "uuid-emoji-path",
            &text_item(&preview, Kind::File),
            &preview,
            1,
        )
        .expect("insert");
    let (_, _, shown) = store
        .ungrouped(10)
        .expect("asked")
        .into_iter()
        .find(|(one, _, _)| *one == id)
        .expect("is here");
    assert_eq!(
        shown.chars().count(),
        400,
        "cut at 400 characters, not bytes"
    );
    assert!(shown.chars().all(|c| c == '🎉'), "no character was split");
}

#[test]
fn every_order_including_by_group_pages_without_repeating_or_skipping_when_most_rows_tie() {
    let store = Store::in_memory().expect("schema");
    for at in 0..30 {
        let id = store
            .insert_item(
                &format!("uuid-{at}"),
                &text_item(&format!("note {at}"), Kind::Text),
                &format!("note {at}"),
                at,
            )
            .expect("insert");
        if at % 4 == 0 {
            store.set_group(id, "shared").expect("grouped");
        }
    }
    let filter = Filter {
        order: Order::ByGroup,
        ..Default::default()
    };
    let mut ids = walk(&store, &filter, 4);
    assert_eq!(ids.len(), 30, "ByGroup skipped rows");
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 30, "ByGroup repeated rows");
}

fn jira_history() -> Store {
    let store = Store::in_memory().expect("schema");
    let note = "abre el ticket en Jira mañana";
    store
        .insert_item("uuid-note", &text_item(note, Kind::Text), note, 10)
        .expect("note");
    let link = "https://jira.empresa.test/browse/AB-1";
    store
        .insert_item("uuid-link", &text_item(link, Kind::Link), link, 20)
        .expect("link");
    let image = Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: "public.png".into(),
            payload: Payload::Inline(vec![1]),
        }],
    };
    let id = store
        .insert_item("uuid-shot", &image, "", 30)
        .expect("image");
    store.set_ocr_text(id, "Jira board", 31).expect("ocr");
    store
}

fn searched(store: &Store, query: &str) -> Vec<Option<Kind>> {
    let filter = Filter {
        query: Some(query.into()),
        ..Default::default()
    };
    all(store, &filter).iter().map(|one| one.kind).collect()
}

#[test]
fn what_matched_in_the_words_comes_before_what_was_read_in_an_image() {
    let store = jira_history();
    assert_eq!(
        searched(&store, "jira"),
        vec![Some(Kind::Link), Some(Kind::Text), Some(Kind::Image)],
        "the newest image still waits behind the texts, which go by date"
    );
}

#[test]
fn a_word_followed_by_a_space_is_still_a_prefix() {
    let store = jira_history();
    assert_eq!(
        searched(&store, "jira "),
        vec![Some(Kind::Link), Some(Kind::Text), Some(Kind::Image)]
    );
    assert_eq!(searched(&store, "jir"), searched(&store, "jira"));
    assert_eq!(searched(&store, "jir "), searched(&store, "jira"));
    let filter = Filter {
        query: Some("jira ".into()),
        ..Default::default()
    };
    assert_eq!(store.count_matching(&filter).expect("counted"), 3);
}

#[test]
fn paging_walks_from_the_words_into_the_images_without_repeating() {
    let store = jira_history();
    let filter = Filter {
        query: Some("jira".into()),
        ..Default::default()
    };
    let mut seen = Vec::new();
    let mut after = None;
    loop {
        let page = store.list(&filter, 1, after).expect("a page");
        seen.extend(page.rows.iter().map(|one| one.kind));
        match page.next {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    assert_eq!(
        seen,
        vec![Some(Kind::Link), Some(Kind::Text), Some(Kind::Image)]
    );
}

#[test]
fn a_quote_in_the_query_does_not_break_the_ranking() {
    let store = Store::in_memory().expect("schema");
    let text = "it's done";
    store
        .insert_item("uuid-q", &text_item(text, Kind::Text), text, 1)
        .expect("insert");
    assert_eq!(searched(&store, "it's"), vec![Some(Kind::Text)]);
    assert_eq!(searched(&store, "it's "), vec![Some(Kind::Text)]);
}

fn notes(rows: &[(&str, i64)]) -> Store {
    let store = Store::in_memory().expect("schema");
    for (at, (text, when)) in rows.iter().enumerate() {
        store
            .insert_item(
                &format!("uuid-{at}"),
                &text_item(text, Kind::Text),
                text,
                *when,
            )
            .expect("insert");
    }
    store
}

fn found(store: &Store, filter: &Filter) -> Vec<String> {
    all(store, filter)
        .into_iter()
        .map(|one| one.preview)
        .collect()
}

fn asked(query: &str) -> Filter {
    Filter {
        query: Some(query.into()),
        ..Default::default()
    }
}

#[test]
fn the_newest_text_comes_first_even_when_an_older_one_matches_better() {
    let store = notes(&[
        ("sopa cormanilo, revisar", 1),
        (
            "entonces en la sopa, se activaran los pagos relacionados con vg team y meat, \
             pero si es desde Porter sera cormanilo y lo demás queda igual que siempre",
            5,
        ),
        ("algo sin nada que ver", 9),
    ]);
    assert_eq!(
        found(&store, &asked("sopa cormanilo")),
        vec![
            all(&store, &asked("porter"))[0].preview.clone(),
            "sopa cormanilo, revisar".to_owned(),
        ],
        "the newer long text goes before the short note that matches better"
    );
}

#[test]
fn a_word_spelled_out_goes_before_a_word_that_only_starts_the_same_even_when_older() {
    let store = notes(&[("reunión del lunes", 1), ("reuniones del lunes", 2)]);
    assert_eq!(
        found(&store, &asked("reunion")),
        vec!["reunión del lunes", "reuniones del lunes"]
    );
}

#[test]
fn an_order_chosen_by_hand_is_kept_while_searching() {
    let store = notes(&[
        ("sopa", 1),
        ("sopa y mucho más texto alrededor de la sopa", 2),
    ]);
    let mut filter = asked("sopa");
    filter.order = Order::LastUsed;
    let first = all(&store, &filter)[0].id;
    store.record_paste(first, 50).expect("pasted");
    assert_eq!(all(&store, &filter)[0].id, first);
    filter.order = Order::MostPasted;
    assert_eq!(all(&store, &filter)[0].id, first);
}

#[test]
fn a_typo_finds_the_word_only_when_nothing_matches_exactly() {
    let store = notes(&[
        ("si es desde Porter sera cormanilo", 1),
        ("la sopa de hoy", 2),
    ]);
    assert_eq!(
        found(&store, &asked("cormanillo")),
        vec!["si es desde Porter sera cormanilo"]
    );
    assert_eq!(
        found(&store, &asked("cromanilo ")),
        vec!["si es desde Porter sera cormanilo"]
    );
    assert_eq!(
        found(&store, &asked("sopa cormanillo")),
        Vec::<String>::new(),
        "every word still has to be there"
    );
    assert_eq!(
        store.count_matching(&asked("cormanillo")).expect("counted"),
        1
    );
    let rows = all(&store, &asked("porter cormanillo"));
    let marked: Vec<&str> = rows[0]
        .snippet
        .as_ref()
        .expect("a snippet")
        .excerpt
        .segments
        .iter()
        .filter(|one| one.matched)
        .map(|one| one.text.as_str())
        .collect();
    assert_eq!(
        marked,
        vec!["Porter", "cormanilo"],
        "the guessed word is marked"
    );
}

#[test]
fn a_typo_is_not_guessed_when_the_word_exists() {
    let store = notes(&[("la sopa de hoy", 1), ("la ropa de hoy", 2)]);
    assert_eq!(found(&store, &asked("sopa")), vec!["la sopa de hoy"]);
    assert!(found(&store, &asked("zzzz")).is_empty());
    assert!(
        found(&store, &asked("sap ")).is_empty(),
        "three letters are too few to guess"
    );
}

#[test]
fn a_typo_while_still_typing_finds_the_word_it_starts() {
    let store = notes(&[("si es desde Porter sera cormanilo", 1)]);
    assert_eq!(
        found(&store, &asked("cromani")),
        vec!["si es desde Porter sera cormanilo"]
    );
}

#[test]
fn a_typo_swapping_the_first_two_letters_is_still_guessed() {
    let store = notes(&[("the password expired", 1)]);
    assert_eq!(
        found(&store, &asked("apssword")),
        vec!["the password expired"]
    );
}

#[test]
fn a_stray_letter_before_the_first_one_is_still_guessed() {
    let store = notes(&[("the password expired", 1)]);
    assert_eq!(
        found(&store, &asked("xpassword")),
        vec!["the password expired"]
    );
}

#[test]
fn a_typo_in_the_first_letter_is_deliberately_not_guessed() {
    let store = notes(&[("the password expired", 1)]);
    assert!(found(&store, &asked("bassword")).is_empty());
    assert_eq!(
        found(&store, &asked("passwrd")),
        vec!["the password expired"]
    );
}

#[test]
fn a_typo_after_a_non_ascii_first_letter_is_guessed() {
    let store = notes(&[
        ("el ñandu comio", 1),
        ("el rey llegó", 2),
        ("привет мир", 3),
    ]);
    assert_eq!(found(&store, &asked("ñanud")), vec!["el ñandu comio"]);
    assert_eq!(found(&store, &asked("пирвет")), vec!["привет мир"]);
}

#[test]
fn every_typo_in_a_query_is_guessed_from_its_own_first_letters() {
    let store = notes(&[("the password message", 1), ("a message only", 2)]);
    assert_eq!(
        found(&store, &asked("pasword mesage")),
        vec!["the password message"]
    );
}

#[test]
fn paging_by_relevance_neither_repeats_nor_skips() {
    let rows: Vec<(String, i64)> = (0..25)
        .map(|at| (format!("sopa {}", "y más ".repeat(at % 7)), at as i64))
        .collect();
    let borrowed: Vec<(&str, i64)> = rows.iter().map(|(t, at)| (t.as_str(), *at)).collect();
    let store = notes(&borrowed);
    let filter = asked("sopa");
    let whole: Vec<i64> = all(&store, &filter).iter().map(|one| one.id).collect();
    let mut walked = Vec::new();
    let mut after = None;
    loop {
        let page = store.list(&filter, 4, after).expect("a page");
        walked.extend(page.rows.iter().map(|one| one.id));
        match page.next {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    assert_eq!(walked, whole);
    assert_eq!(walked.len(), 25);
}

fn by_group() -> Filter {
    Filter {
        order: Order::ByGroup,
        ..Default::default()
    }
}

fn add_grouped(store: &Store, name: &str, group: &str, at: i64) -> i64 {
    let id = store
        .insert_item(
            &format!("uuid-{name}"),
            &text_item(name, Kind::Text),
            name,
            at,
        )
        .expect("insert");
    store.set_group(id, group).expect("grouped");
    id
}

fn grouped_history() -> (Store, Vec<(&'static str, i64)>) {
    let store = Store::in_memory().expect("schema");
    let rows = [
        ("z-old", "z.test", 10),
        ("loose", "", 15),
        ("a-old", "a.test", 20),
        ("unknown", "?", 25),
        ("z-mid", "z.test", 30),
        ("m-only", "m.test", 40),
        ("a-new", "a.test", 50),
    ];
    let ids = rows
        .iter()
        .map(|(name, group, at)| (*name, add_grouped(&store, name, group, *at)))
        .collect();
    (store, ids)
}

fn id_of(ids: &[(&str, i64)], name: &str) -> i64 {
    ids.iter()
        .find(|(one, _)| *one == name)
        .expect("is there")
        .1
}

#[test]
fn by_group_lists_groups_by_their_newest_item_and_items_newest_first_with_the_ungrouped_last() {
    let (store, ids) = grouped_history();
    let listed: Vec<i64> = all(&store, &by_group()).iter().map(|one| one.id).collect();
    let first_six: Vec<i64> = ["a-new", "a-old", "m-only", "z-mid", "z-old"]
        .iter()
        .map(|name| id_of(&ids, name))
        .collect();
    assert_eq!(
        &listed[..5],
        &first_six[..],
        "newest group first, not alphabetical"
    );
    let mut loose: Vec<i64> = listed[5..].to_vec();
    loose.sort_unstable();
    let mut expected = vec![id_of(&ids, "loose"), id_of(&ids, "unknown")];
    expected.sort_unstable();
    assert_eq!(loose, expected, "the ungrouped close the list as one block");
}

#[test]
fn pasting_an_old_item_moves_its_whole_group_to_the_top() {
    let (store, ids) = grouped_history();
    store
        .record_paste(id_of(&ids, "z-old"), 100)
        .expect("pasted");
    let listed: Vec<i64> = all(&store, &by_group()).iter().map(|one| one.id).collect();
    assert_eq!(
        &listed[..2],
        &[id_of(&ids, "z-old"), id_of(&ids, "z-mid")],
        "the pasted group leads, its pasted item first"
    );
    assert_eq!(listed[2], id_of(&ids, "a-new"), "the rest keep their order");
}

#[test]
fn by_group_pages_of_any_size_list_the_same_order_as_one_page() {
    let store = Store::in_memory().expect("schema");
    let rows = [
        ("t1", "tie.one", 50),
        ("t2", "tie.two", 50),
        ("t3", "tie.two", 40),
        ("t4", "tie.one", 30),
        ("s1", "split.test", 45),
        ("s2", "split.test", 44),
        ("s3", "split.test", 43),
        ("s4", "split.test", 20),
        ("l1", "", 60),
        ("l2", "?", 61),
        ("o1", "other.test", 70),
    ];
    for (name, group, at) in rows {
        add_grouped(&store, name, group, at);
    }
    let whole = walk(&store, &by_group(), 100);
    assert_eq!(whole.len(), rows.len());
    for page in [1, 2, 3] {
        assert_eq!(
            walk(&store, &by_group(), page),
            whole,
            "pages of {page} list the same order"
        );
    }
}

#[test]
fn a_group_key_with_a_colon_pages_like_any_other() {
    let store = Store::in_memory().expect("schema");
    for (name, group, at) in [
        ("c1", "host:8080", 10),
        ("c2", "host:8080", 30),
        ("c3", "a:b:c", 20),
        ("c4", "a:b:c", 40),
        ("c5", "plain", 25),
    ] {
        add_grouped(&store, name, group, at);
    }
    let whole = walk(&store, &by_group(), 100);
    assert_eq!(whole.len(), 5);
    for page in [1, 2] {
        assert_eq!(walk(&store, &by_group(), page), whole, "pages of {page}");
    }
}

#[test]
fn by_group_with_a_search_still_lists_what_matches() {
    let (store, ids) = grouped_history();
    let filter = Filter {
        query: Some("a-old".into()),
        ..by_group()
    };
    let found = all(&store, &filter);
    assert!(
        found.iter().any(|one| one.id == id_of(&ids, "a-old")),
        "the match is listed"
    );
    assert!(
        found.iter().all(|one| one.id != id_of(&ids, "m-only")),
        "what does not match is not"
    );
}

#[test]
fn by_group_pages_are_sorted_per_page_in_memory() {
    let store = history();
    let clauses =
        Clauses::of(&by_group(), &[], true, true).expect("with no term there are still clauses");
    let sql = grouped_sql(&clauses, false);
    let plan: Vec<String> = store
        .db
        .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
        .expect("prepared")
        .query_map([50i64], |row| row.get::<_, String>(3))
        .expect("a plan")
        .map(|row| row.expect("a row"))
        .collect();
    assert!(
        plan.iter().any(|step| step.contains("TEMP B-TREE")),
        "the window sorts every filtered row on each page: {plan:?}"
    );
}

#[test]
fn the_most_recent_clip_comes_first_even_when_an_older_one_says_the_word_more() {
    let mut rows: Vec<(String, i64)> = vec![
        ("github github github github github issues".into(), 1),
        ("github github github pull requests".into(), 2),
        ("mira github".into(), 9),
    ];
    rows.push(("sin relación".into(), 10));
    let borrowed: Vec<(&str, i64)> = rows.iter().map(|(t, at)| (t.as_str(), *at)).collect();
    let store = notes(&borrowed);
    assert_eq!(
        found(&store, &asked("github")),
        vec![
            "mira github",
            "github github github pull requests",
            "github github github github github issues",
        ]
    );
}

#[test]
fn clips_without_words_stay_at_the_bottom_of_a_search_by_date() {
    let store = jira_history();
    let oldest = "jira, el más viejo";
    store
        .insert_item("uuid-old", &text_item(oldest, Kind::Text), oldest, 1)
        .expect("note");
    let rows = all(&store, &asked("jira"));
    assert_eq!(rows.len(), 4);
    assert_eq!(
        rows.iter().map(|one| one.created_at).collect::<Vec<_>>(),
        vec![20, 10, 1, 30],
        "the texts go by date and the image read by OCR, though the newest, comes last"
    );
}

#[test]
fn walking_a_search_with_cursors_keeps_the_order_of_one_shot() {
    let rows: Vec<(String, i64)> = (0..23)
        .map(|at| {
            (
                format!("github {}", "github ".repeat(at % 5)),
                (at * 7 % 23) as i64,
            )
        })
        .collect();
    let borrowed: Vec<(&str, i64)> = rows.iter().map(|(t, at)| (t.as_str(), *at)).collect();
    let store = notes(&borrowed);
    for query in ["github", "gith "] {
        let filter = asked(query);
        let once: Vec<i64> = all(&store, &filter).iter().map(|one| one.id).collect();
        assert_eq!(once.len(), 23);
        let dates: Vec<i64> = all(&store, &filter)
            .iter()
            .map(|one| one.created_at)
            .collect();
        assert!(
            dates.windows(2).all(|pair| pair[0] >= pair[1]),
            "newest first"
        );
        let walked = walk(&store, &filter, 4);
        assert_eq!(walked, once, "{query}");
    }
}

#[test]
fn words_that_start_the_words_of_a_clip_find_it_with_or_without_a_trailing_space() {
    let store = notes(&[("config production", 1), ("otra cosa", 2)]);
    assert_eq!(
        found(&store, &asked("conf prod")),
        vec!["config production"]
    );
    assert_eq!(
        found(&store, &asked("conf prod ")),
        vec!["config production"]
    );
    assert_eq!(
        store.count_matching(&asked("conf prod ")).expect("counted"),
        1
    );
}

fn cjk_history(rows: &[&str]) -> Store {
    let store = Store::in_memory().expect("schema");
    for (at, text) in rows.iter().enumerate() {
        store
            .insert_item(
                &format!("uuid-{at}"),
                &text_item(text, Kind::Text),
                text,
                at as i64 + 1,
            )
            .expect("insert");
    }
    store
}

fn found_for(store: &Store, query: &str) -> Vec<String> {
    all(store, &asked(query))
        .into_iter()
        .map(|one| one.preview)
        .collect()
}

#[test]
fn a_character_in_the_middle_of_a_chinese_phrase_is_found() {
    let store = cjk_history(&["这是加粗文本，这是斜体文本", "另一段内容"]);
    assert_eq!(found_for(&store, "粗"), vec!["这是加粗文本，这是斜体文本"]);
    assert_eq!(
        found_for(&store, "斜体"),
        vec!["这是加粗文本，这是斜体文本"]
    );
    assert_eq!(store.count_matching(&asked("粗")).expect("counted"), 1);
}

#[test]
fn units_that_are_not_next_to_each_other_do_not_make_a_phrase() {
    let store = cjk_history(&["这是加粗文本，这是斜体文本"]);
    assert!(found_for(&store, "粗体").is_empty());
    assert_eq!(
        found_for(&store, "加粗"),
        vec!["这是加粗文本，这是斜体文本"]
    );
}

#[test]
fn a_voiced_kana_is_not_found_by_the_plain_one() {
    let store = cjk_history(&["テスト", "デスト"]);
    assert_eq!(found_for(&store, "テスト"), vec!["テスト"]);
    assert_eq!(found_for(&store, "デスト"), vec!["デスト"]);
    assert_eq!(found_for(&store, "テ"), vec!["テスト"]);
}

#[test]
fn a_hangul_syllable_is_found_inside_a_word_and_not_inside_another() {
    let store = cjk_history(&["회의는 길었다", "회사는 멀다"]);
    assert_eq!(found_for(&store, "의"), vec!["회의는 길었다"]);
    assert_eq!(found_for(&store, "회사"), vec!["회사는 멀다"]);
}

#[test]
fn a_hangul_syllable_still_being_typed_finds_the_ones_it_grows_into() {
    let store = cjk_history(&["한국어 자료", "학교 앞"]);
    assert_eq!(found_for(&store, "하"), vec!["학교 앞", "한국어 자료"]);
    assert_eq!(found_for(&store, "한"), vec!["한국어 자료"]);
}

#[test]
fn every_term_of_a_cjk_query_has_to_match() {
    let store = cjk_history(&["数据库 连接失败", "数据库 正常", "网络 失败"]);
    assert_eq!(found_for(&store, "数据库 失败"), vec!["数据库 连接失败"]);
}

#[test]
fn a_cjk_label_is_searchable_by_a_character_in_it() {
    let store = cjk_history(&["nada que ver"]);
    let id = all(&store, &Filter::default())[0].id;
    store
        .set_label(id, Some("重要的会议"), 9)
        .expect("labelled");
    let rows = all(&store, &asked("会议"));
    assert_eq!(rows.len(), 1);
    let snippet = rows[0].snippet.as_ref().expect("a snippet");
    assert_eq!(snippet.found_in, FoundIn::Label);
    assert_eq!(found_for(&store, "要"), vec!["nada que ver"]);
    store.set_label(id, None, 10).expect("cleared");
    assert!(found_for(&store, "要").is_empty());
}

#[test]
fn cjk_read_inside_an_image_is_searchable_by_a_character_in_it() {
    let store = Store::in_memory().expect("schema");
    let image = Item {
        kind: Some(Kind::Image),
        formats: vec![Format {
            id: "public.png".into(),
            payload: Payload::Inline(vec![1]),
        }],
    };
    let id = store
        .insert_item("uuid-img", &image, "", 1)
        .expect("insert");
    store.set_ocr_text(id, "订单编号 データ", 2).expect("ocr");
    for query in ["编号", "单", "デ", "データ"] {
        let rows = all(&store, &asked(query));
        assert_eq!(rows.len(), 1, "{query}");
        let snippet = rows[0].snippet.as_ref().expect("a snippet");
        assert_eq!(snippet.found_in, FoundIn::Ocr, "{query}");
    }
    assert!(found_for(&store, "テ").is_empty());
}

#[test]
fn an_edited_text_is_searchable_by_a_character_in_its_new_words() {
    let store = cjk_history(&["旧的内容"]);
    let id = all(&store, &Filter::default())[0].id;
    store.update_text(id, "新的加粗文本", 9).expect("edited");
    assert_eq!(found_for(&store, "粗"), vec!["新的加粗文本"]);
    assert!(found_for(&store, "旧").is_empty());
}

#[test]
fn a_long_cjk_query_with_no_hits_finds_nothing_instead_of_guessing_characters() {
    let store = cjk_history(&["这是加粗文本", "数据库连接", "회의는 길었다"]);
    assert!(found_for(&store, "完全不存在的内容").is_empty());
    assert!(found_for(&store, "不存在的内容 数据库").is_empty());
    assert_eq!(
        store
            .count_matching(&asked("完全不存在的内容"))
            .expect("counted"),
        0
    );
}

#[test]
fn latin_beside_cjk_is_still_found_by_its_prefix_and_with_a_typo() {
    let store = cjk_history(&["api接口 documentation", "kubernetes 集群"]);
    assert_eq!(found_for(&store, "api"), vec!["api接口 documentation"]);
    assert_eq!(found_for(&store, "接口"), vec!["api接口 documentation"]);
    assert_eq!(
        found_for(&store, "documentaton"),
        vec!["api接口 documentation"]
    );
    assert_eq!(found_for(&store, "kuber"), vec!["kubernetes 集群"]);
}

fn stems_in_store(store: &Store, id: i64) -> (String, String) {
    store
        .raw()
        .query_row(
            "SELECT search_stems_en, search_stems_es FROM items WHERE id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("asked")
}

fn walked(store: &Store, filter: &Filter) -> Vec<String> {
    let mut seen = Vec::new();
    let mut after = None;
    loop {
        let page = store.list(filter, 1, after).expect("listed");
        seen.extend(page.rows.into_iter().map(|one| one.preview));
        after = page.next;
        if after.is_none() {
            return seen;
        }
        assert!(seen.len() < 50, "the cursor never ends");
    }
}

fn tiers_of_copy() -> Store {
    notes(&[
        ("copy the file", 1),
        ("copyright notice here", 2),
        ("please copy this", 3),
        ("copyrights and the license", 4),
        ("the copies are ready", 5),
        ("we copied it", 6),
    ])
}

#[test]
fn the_exact_word_goes_before_the_word_that_starts_the_same_and_before_the_stem() {
    let store = tiers_of_copy();
    assert_eq!(
        found(&store, &asked("copy")),
        vec![
            "please copy this",
            "copy the file",
            "copyrights and the license",
            "copyright notice here",
            "we copied it",
            "the copies are ready",
        ],
        "newest first inside each of the three tiers"
    );
}

#[test]
fn a_page_of_one_walks_every_row_once_in_the_order_of_the_tiers() {
    let store = tiers_of_copy();
    let all_at_once = found(&store, &asked("copy"));
    assert_eq!(walked(&store, &asked("copy")), all_at_once);
    assert_eq!(all_at_once.len(), 6);
}

#[test]
fn a_page_of_one_walks_a_prefix_before_a_stem_even_when_the_stem_is_newer() {
    let store = notes(&[("copying files", 1), ("copied files", 2), ("copy files", 3)]);
    assert_eq!(
        walked(&store, &asked("copy")),
        ["copy files", "copying files", "copied files"]
    );
}

#[test]
fn an_english_text_is_not_found_by_a_spanish_word_that_shares_nothing_with_it() {
    let store = notes(&[
        ("I have nine apples and the pears are good", 1),
        ("el niño juega en el patio", 2),
    ]);
    assert_eq!(
        found(&store, &asked("niños")),
        vec!["el niño juega en el patio"]
    );
}

#[test]
fn a_short_text_with_no_clear_language_is_found_by_the_stems_of_both() {
    let store = notes(&[("nine apples", 1), ("el niño juega", 2)]);
    assert_eq!(
        found(&store, &asked("niños")),
        vec!["el niño juega", "nine apples"],
        "two words with no telltale are stemmed both ways, so the English one answers too"
    );
}

#[test]
fn the_exact_word_goes_before_a_stem_across_languages() {
    let store = notes(&[
        ("Nine lives", 1),
        ("niño", 2),
        ("el niño juega en el patio", 0),
    ]);
    let order = found(&store, &asked("nino"));
    assert_eq!(order[0], "niño");
    assert!(order.contains(&"Nine lives".to_owned()));
}

#[test]
fn a_lone_word_is_found_by_another_form_of_it() {
    let store = notes(&[("copied", 1)]);
    assert_eq!(found(&store, &asked("copying")), vec!["copied"]);
    assert_eq!(found(&store, &asked("copies")), vec!["copied"]);
    assert!(found(&store, &asked("copper")).is_empty());
}

#[test]
fn a_label_gives_the_item_the_stems_of_its_words() {
    let store = notes(&[("meeting at noon", 1)]);
    let id = all(&store, &Filter::default())[0].id;
    assert!(found(&store, &asked("facturas")).is_empty());
    store
        .set_label(id, Some("Pagar las facturas"), 5)
        .expect("labelled");
    assert!(stems_in_store(&store, id).1.contains("factur"));
    assert_eq!(found(&store, &asked("facturar")), vec!["meeting at noon"]);
    store.set_label(id, None, 6).expect("unlabelled");
    assert!(!stems_in_store(&store, id).1.contains("factur"));
    assert!(found(&store, &asked("facturar")).is_empty());
}

#[test]
fn a_recognised_text_gives_the_item_the_stems_of_its_words() {
    let store = notes(&[("screenshot", 1)]);
    let id = all(&store, &Filter::default())[0].id;
    store
        .set_ocr_text(
            id,
            "The invoices were paid yesterday and the receipts are here",
            5,
        )
        .expect("read");
    assert!(stems_in_store(&store, id).0.contains("invoic"));
    assert_eq!(found(&store, &asked("invoice")), vec!["screenshot"]);
    store.set_ocr_text(id, "", 6).expect("read again");
    assert!(!stems_in_store(&store, id).0.contains("invoic"));
    assert!(found(&store, &asked("invoice")).is_empty());
}

#[test]
fn an_edited_text_swaps_its_stems_and_keeps_those_of_its_label() {
    let store = notes(&[("the invoices were paid", 1)]);
    let id = all(&store, &Filter::default())[0].id;
    store.set_label(id, Some("Reuniones"), 2).expect("labelled");
    assert!(stems_in_store(&store, id).0.contains("invoic"));
    store
        .update_text(id, "the reports were sent", 3)
        .expect("edited");
    let (english, spanish) = stems_in_store(&store, id);
    assert!(english.contains("report"));
    assert!(!english.contains("invoic"));
    assert!(spanish.contains("reunion") || english.contains("reunion"));
    assert!(found(&store, &asked("invoicing")).is_empty());
    assert_eq!(found(&store, &asked("reporting")).len(), 1);
}

#[test]
fn an_erased_item_loses_its_stems_and_is_no_longer_found() {
    let store = notes(&[("we copied it", 1)]);
    let id = all(&store, &Filter::default())[0].id;
    assert!(!stems_in_store(&store, id).0.is_empty());
    store.mark_deleted(id, 9).expect("erased");
    assert_eq!(stems_in_store(&store, id), (String::new(), String::new()));
    assert!(found(&store, &asked("copying")).is_empty());
}

#[test]
fn a_typo_never_guesses_a_token_that_only_exists_as_a_stem() {
    let store = notes(&[("dying", 1)]);
    let id = all(&store, &Filter::default())[0].id;
    assert_eq!(stems_in_store(&store, id).0, "die");
    let vocab: i64 = store
        .raw()
        .query_row(
            "SELECT count(*) FROM temp.items_words WHERE term = 'die' AND col = 'search_stems_en'",
            [],
            |row| row.get(0),
        )
        .expect("asked");
    assert_eq!(vocab, 1, "the stem is in the index");
    assert!(found(&store, &asked("diee")).is_empty());
    assert_eq!(found(&store, &asked("dyng")), vec!["dying"]);
}

#[test]
fn the_word_found_by_its_stem_is_marked_in_the_snippet() {
    let store = notes(&[("I copied it yesterday", 1)]);
    let rows = all(&store, &asked("copying"));
    let snippet = rows[0].snippet.as_ref().expect("a snippet");
    assert_eq!(snippet.found_in, FoundIn::Text);
    let marked: Vec<&str> = snippet
        .excerpt
        .segments
        .iter()
        .filter(|one| one.matched)
        .map(|one| one.text.as_str())
        .collect();
    assert_eq!(marked, ["copied"]);
}

#[test]
fn a_stem_found_in_a_label_is_marked_in_the_label() {
    let store = notes(&[("meeting at noon", 1)]);
    let id = all(&store, &Filter::default())[0].id;
    store
        .set_label(id, Some("Pagar las facturas"), 2)
        .expect("labelled");
    let rows = all(&store, &asked("facturar"));
    let snippet = rows[0].snippet.as_ref().expect("a snippet");
    assert_eq!(snippet.found_in, FoundIn::Label);
    assert!(
        snippet
            .excerpt
            .segments
            .iter()
            .any(|one| one.matched && one.text == "facturas")
    );
}

fn marked_in(snippet: &Snippet) -> Vec<&str> {
    snippet
        .excerpt
        .segments
        .iter()
        .filter(|one| one.matched)
        .map(|one| one.text.as_str())
        .collect()
}

#[test]
fn a_fragment_inside_a_word_ranks_after_the_exact_word_and_after_a_prefix_match() {
    let store = notes(&[("copypaste it", 30), ("pasted note", 20), ("paste it", 10)]);
    assert_eq!(
        found(&store, &asked("paste")),
        vec!["paste it", "pasted note", "copypaste it"]
    );
}

#[test]
fn the_snippet_marks_only_the_fragment_inside_the_word() {
    let store = notes(&[("use copypaste today", 1)]);
    let rows = all(&store, &asked("paste"));
    assert_eq!(rows.len(), 1);
    let snippet = rows[0].snippet.as_ref().expect("a snippet");
    assert_eq!(marked_in(snippet), vec!["paste"]);
    assert_eq!(snippet.excerpt.plain(), "use copypaste today");
}

#[test]
fn three_letters_do_not_find_the_middle_of_a_word() {
    let store = notes(&[("copypaste", 1)]);
    assert!(found(&store, &asked("pas")).is_empty());
    assert_eq!(found(&store, &asked("copy")), vec!["copypaste"]);
}

#[test]
fn a_whole_word_and_a_fragment_inside_another_must_both_hold() {
    let store = notes(&[
        ("copy it with copypaste", 1),
        ("copy only", 2),
        ("only copypaste", 3),
        ("paste only", 4),
    ]);
    assert_eq!(
        found(&store, &asked("copy paste")),
        vec!["only copypaste", "copy it with copypaste"]
    );
}

#[test]
fn paging_across_the_inside_tier_returns_every_item_once() {
    let mut rows: Vec<(String, i64)> = Vec::new();
    for n in 0..4 {
        rows.push((format!("paste {n}"), n * 3));
        rows.push((format!("pasted {n}"), n * 3 + 1));
        rows.push((format!("copypaste {n}"), n * 3 + 2));
    }
    let refs: Vec<(&str, i64)> = rows.iter().map(|(text, at)| (text.as_str(), *at)).collect();
    let store = notes(&refs);
    let filter = asked("paste");
    let listed: Vec<i64> = all(&store, &filter).iter().map(|one| one.id).collect();
    assert_eq!(listed.len(), 12);
    for page in [1, 3, 5, 12] {
        assert_eq!(walk(&store, &filter, page), listed, "page of {page}");
    }
    assert_eq!(store.count_matching(&filter).expect("counted"), 12);
}

fn wide_history() -> Store {
    let store = Store::in_memory().expect("schema");
    let rows = [
        ("copying the file", Kind::Text, 10, "Safari"),
        ("we copied it", Kind::Text, 20, "Slack"),
        ("copyingly done", Kind::Text, 30, "Slack"),
        ("recopying now", Kind::Text, 40, "Slack"),
        ("xcopying later", Kind::Code, 50, "Code"),
        ("mycopying", Kind::Text, 60, "Safari"),
        ("zcopying again", Kind::Text, 70, "Slack"),
        ("a footnote about recopying", Kind::Text, 80, "Slack"),
        ("recopying copypaste", Kind::Text, 90, "Safari"),
        ("nothing related here", Kind::Text, 100, "Slack"),
        ("copying copying", Kind::Text, 110, "Code"),
    ];
    for (n, (text, kind, at, app)) in rows.into_iter().enumerate() {
        let id = store
            .insert_item(&format!("uuid-{n}"), &text_item(text, kind), text, at)
            .expect("insert");
        store.set_source(id, app, at).expect("sourced");
    }
    store
}

fn same_in_both_modes(filter: &Filter, wide_with: usize) {
    let store = wide_history();
    store.set_inside_most(256);
    let rows = all(&store, filter);
    let ids: Vec<i64> = rows.iter().map(|one| one.id).collect();
    let count = store.count_matching(filter).expect("counted");
    let facets = store.facets(filter).expect("facets");
    let walks: Vec<Vec<i64>> = [1, 2, 5].iter().map(|n| walk(&store, filter, *n)).collect();
    assert!(!ids.is_empty());
    assert_eq!(count as usize, ids.len());
    store.set_inside_most(wide_with);
    assert_eq!(all(&store, filter), rows);
    assert_eq!(store.count_matching(filter).expect("counted"), count);
    assert_eq!(store.facets(filter).expect("facets"), facets);
    for (size, walked) in [1, 2, 5].iter().zip(&walks) {
        assert_eq!(&walk(&store, filter, *size), walked, "page of {size}");
        assert_eq!(walked, &ids, "page of {size}");
    }
}

#[test]
fn a_fragment_held_by_too_many_words_ranks_pages_counts_and_shows_the_same_as_the_word_list() {
    same_in_both_modes(&asked("copying"), 3);
}

#[test]
fn only_one_wide_term_of_two_changes_nothing() {
    same_in_both_modes(&asked("copying note"), 3);
}

#[test]
fn every_term_wide_changes_nothing() {
    same_in_both_modes(&asked("copying paste"), 0);
}

#[test]
fn a_wide_term_with_an_app_filter_changes_nothing() {
    let filter = Filter {
        query: Some("copying".into()),
        apps: vec!["slack".into()],
        ..Default::default()
    };
    same_in_both_modes(&filter, 3);
}

#[test]
fn a_wide_term_with_a_kind_filter_changes_nothing() {
    let filter = Filter {
        query: Some("copying".into()),
        kinds: vec![Kind::Code],
        ..Default::default()
    };
    same_in_both_modes(&filter, 3);
}

#[test]
fn a_wide_term_still_ranks_the_exact_word_then_the_prefix_then_the_stem_then_inside() {
    let store = wide_history();
    store.set_inside_most(3);
    let listed = found(&store, &asked("copying"));
    assert_eq!(listed[0], "copying copying");
    assert_eq!(listed[1], "copying the file");
    assert_eq!(listed[2], "copyingly done");
    assert_eq!(listed[3], "we copied it");
    assert_eq!(listed.len(), 10);
}

#[test]
fn a_wide_fragment_still_lets_a_misspelled_word_beside_it_be_guessed() {
    let store = notes(&[("copypaste configuration", 2), ("copypaste only", 1)]);
    store.set_inside_most(0);
    assert_eq!(
        found(&store, &asked("paste configuratoin")),
        vec!["copypaste configuration"]
    );
}
