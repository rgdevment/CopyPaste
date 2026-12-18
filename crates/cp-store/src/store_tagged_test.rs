use super::*;
use crate::Facet;
use cp_core::item::{Format, Item, Payload};
use cp_core::kind::Kind;

fn tagged_store() -> (Store, i64, i64) {
    let store = Store::in_memory().expect("store");
    let first = store.insert_text("uuid-1", "grep -rn", 100).expect("first");
    let second = store.insert_text("uuid-2", "ls -la", 200).expect("second");
    (store, first, second)
}

fn listed(store: &Store, filter: &Filter) -> Vec<String> {
    store
        .list(filter, Store::PAGE, None)
        .expect("listed")
        .rows
        .into_iter()
        .map(|row| row.preview)
        .collect()
}

#[test]
fn a_tag_is_trimmed_joined_by_dashes_and_loses_its_hash() {
    assert_eq!(tag_of("  #search cmds "), Some("search-cmds".to_owned()));
    assert_eq!(tag_of("a,b"), Some("ab".to_owned()));
    assert_eq!(tag_of("#"), None);
    assert_eq!(tag_of(" - "), None);
    assert_eq!(tag_of("-work-"), Some("work".to_owned()));
    let long = "x".repeat(TAG_ROOM + 10);
    assert_eq!(tag_of(&long).map(|tag| tag.chars().count()), Some(TAG_ROOM));
}

#[test]
fn several_tags_come_apart_by_commas_once_each() {
    assert_eq!(
        tags_in("work, Cmds ,work,  ,#cmds"),
        vec!["work".to_owned(), "Cmds".to_owned()]
    );
}

#[test]
fn the_key_folds_case_and_accents() {
    assert_eq!(key_of("Árbol"), "tag:arbol");
    assert!(same_tag("#Work", "work"));
    assert!(!same_tag("work", "works"));
}

#[test]
fn a_tag_added_is_read_back_and_bumps_the_version() {
    let (store, first, _) = tagged_store();
    assert!(store.add_tag(first, "search_cmds", 500).expect("added"));
    assert_eq!(store.tags_of(first).expect("read"), vec!["search_cmds"]);
    assert_eq!(store.changed_since(400).expect("changed"), vec!["uuid-1"]);
}

#[test]
fn the_same_tag_twice_is_kept_once_with_its_first_spelling() {
    let (store, first, second) = tagged_store();
    store.add_tag(first, "Work", 500).expect("added");
    store.add_tag(first, "work", 510).expect("again");
    store.add_tag(second, "WORK", 520).expect("other");
    assert_eq!(store.tags_of(first).expect("first"), vec!["Work"]);
    assert_eq!(store.tags_of(second).expect("second"), vec!["Work"]);
}

#[test]
fn a_tag_is_not_added_to_what_is_gone_or_to_nothing() {
    let (store, first, _) = tagged_store();
    store.mark_deleted(first, 300).expect("deleted");
    assert!(!store.add_tag(first, "work", 500).expect("refused"));
    assert!(!store.add_tag(9_999, "work", 500).expect("nobody"));
    assert!(store.tags_of(first).expect("read").is_empty());
}

#[test]
fn dropping_a_tag_takes_only_that_one() {
    let (store, first, _) = tagged_store();
    store.add_tag(first, "work", 500).expect("work");
    store.add_tag(first, "cmds", 500).expect("cmds");
    assert!(store.drop_tag(first, "#WORK", 600).expect("dropped"));
    assert!(!store.drop_tag(first, "work", 610).expect("already gone"));
    assert_eq!(store.tags_of(first).expect("read"), vec!["cmds"]);
}

#[test]
fn the_filter_keeps_what_holds_any_of_the_tags() {
    let (store, first, second) = tagged_store();
    let third = store.insert_text("uuid-3", "pwd", 300).expect("third");
    store.add_tag(first, "work", 500).expect("work");
    store.add_tag(second, "cmds", 500).expect("cmds");
    store.add_tag(third, "home", 500).expect("home");
    let filter = Filter {
        tags: vec!["Work".into(), "cmds".into()],
        ..Default::default()
    };
    assert_eq!(listed(&store, &filter), vec!["ls -la", "grep -rn"]);
    assert_eq!(store.count_matching(&filter).expect("counted"), 2);
}

#[test]
fn the_filter_by_tag_joins_the_words_searched() {
    let (store, first, second) = tagged_store();
    store.add_tag(first, "cmds", 500).expect("first");
    store.add_tag(second, "cmds", 500).expect("second");
    let filter = Filter {
        query: Some("grep ".into()),
        tags: vec!["cmds".into()],
        ..Default::default()
    };
    assert_eq!(listed(&store, &filter), vec!["grep -rn"]);
}

#[test]
fn tag_counts_follow_the_filter_and_leave_out_the_deleted() {
    let (store, first, second) = tagged_store();
    let third = store.insert_text("uuid-3", "grep -v", 300).expect("third");
    for id in [first, second, third] {
        store.add_tag(id, "cmds", 500).expect("cmds");
    }
    store.add_tag(first, "work", 500).expect("work");
    store.mark_deleted(third, 600).expect("deleted");
    let all = store.tag_counts(&Filter::default()).expect("all");
    assert_eq!(
        all,
        vec![
            TagCount {
                tag: "cmds".into(),
                count: 2
            },
            TagCount {
                tag: "work".into(),
                count: 1
            },
        ]
    );
    let searched = Filter {
        query: Some("ls ".into()),
        ..Default::default()
    };
    assert_eq!(
        store.tag_counts(&searched).expect("searched"),
        vec![TagCount {
            tag: "cmds".into(),
            count: 1
        }]
    );
    assert_eq!(store.known_tags().expect("known"), all);
}

#[test]
fn editing_the_text_keeps_the_tags() {
    let (store, first, _) = tagged_store();
    store.add_tag(first, "cmds", 500).expect("cmds");
    store.update_text(first, "grep -rni", 600).expect("edited");
    assert_eq!(store.tags_of(first).expect("read"), vec!["cmds"]);
}

#[test]
fn deleting_an_item_takes_its_tags_with_it() {
    let (store, first, _) = tagged_store();
    store.add_tag(first, "cmds", 500).expect("cmds");
    store.mark_deleted(first, 600).expect("deleted");
    let left: i64 = store
        .raw()
        .query_row("SELECT COUNT(*) FROM item_meta", [], |row| row.get(0))
        .expect("counted");
    assert_eq!(left, 0);
}

#[test]
fn tags_from_reads_only_tag_keys_in_order() {
    let meta = std::collections::HashMap::from([
        ("tag:zeta".to_owned(), "Zeta".to_owned()),
        ("duration".to_owned(), "12".to_owned()),
        ("tag:alpha".to_owned(), "alpha".to_owned()),
    ]);
    assert_eq!(tags_from(&meta), vec!["alpha", "Zeta"]);
}

fn kinded(store: &Store, uuid: &str, text: &str, kind: Kind, at: i64, app: &str) -> i64 {
    let item = Item {
        kind: Some(kind),
        formats: vec![Format {
            id: "public.utf8-plain-text".into(),
            payload: Payload::Inline(text.as_bytes().to_vec()),
        }],
    };
    let id = store.insert_item(uuid, &item, text, at).expect("stored");
    store.set_source(id, app, at).expect("sourced");
    id
}

fn mixed() -> Store {
    let store = Store::in_memory().expect("store");
    let note = kinded(&store, "u1", "a note", Kind::Text, 10, "Code");
    let link = kinded(&store, "u2", "https://a.test", Kind::Link, 20, "Safari");
    let code = kinded(&store, "u3", "fn main() {}", Kind::Code, 30, "Code");
    kinded(&store, "u4", "loose", Kind::Text, 40, "Code");
    for id in [note, link, code] {
        store.add_tag(id, "work", 50).expect("tagged");
    }
    store.set_pinned(link, true, 51).expect("pinned");
    store
}

#[test]
fn tags_combine_with_the_kinds_asked_for() {
    let store = mixed();
    let filter = Filter {
        tags: vec!["work".into()],
        kinds: vec![Kind::Link, Kind::Code],
        ..Default::default()
    };
    assert_eq!(
        listed(&store, &filter),
        vec!["fn main() {}", "https://a.test"]
    );
    let without = Filter {
        tags: vec!["work".into()],
        exclude_kinds: vec![Kind::Link],
        ..Default::default()
    };
    assert_eq!(listed(&store, &without), vec!["fn main() {}", "a note"]);
}

#[test]
fn tags_combine_with_pinned_and_with_the_apps_left_out() {
    let store = mixed();
    let pinned = Filter {
        tags: vec!["work".into()],
        pinned_only: true,
        ..Default::default()
    };
    assert_eq!(listed(&store, &pinned), vec!["https://a.test"]);
    let without = Filter {
        tags: vec!["work".into()],
        exclude_apps: vec!["Code".into()],
        ..Default::default()
    };
    assert_eq!(listed(&store, &without), vec!["https://a.test"]);
}

#[test]
fn a_tag_nobody_holds_matches_nothing() {
    let store = mixed();
    let filter = Filter {
        tags: vec!["nope".into()],
        ..Default::default()
    };
    assert!(listed(&store, &filter).is_empty());
    assert_eq!(store.count_matching(&filter).expect("counted"), 0);
    assert!(store.facets(&filter).expect("facets").is_empty());
}

#[test]
fn the_facets_and_the_count_follow_the_tags() {
    let store = mixed();
    let filter = Filter {
        tags: vec!["WORK".into()],
        ..Default::default()
    };
    assert_eq!(store.count_matching(&filter).expect("counted"), 3);
    let mut facets = store.facets(&filter).expect("facets");
    facets.sort_by_key(|one| one.kind.as_str());
    assert_eq!(
        facets,
        vec![
            Facet {
                kind: Kind::Code,
                count: 1
            },
            Facet {
                kind: Kind::Link,
                count: 1
            },
            Facet {
                kind: Kind::Text,
                count: 1
            },
        ]
    );
}

#[test]
fn the_tag_counts_respect_the_kinds_in_the_filter() {
    let store = mixed();
    store.add_tag(1, "home", 60).expect("home");
    store.add_tag(2, "home", 60).expect("home");
    let filter = Filter {
        kinds: vec![Kind::Text],
        ..Default::default()
    };
    assert_eq!(
        store.tag_counts(&filter).expect("counts"),
        vec![
            TagCount {
                tag: "home".into(),
                count: 1
            },
            TagCount {
                tag: "work".into(),
                count: 1
            },
        ]
    );
    let links = Filter {
        kinds: vec![Kind::Link],
        ..Default::default()
    };
    assert_eq!(store.tag_counts(&links).expect("links").len(), 2);
}

#[test]
fn paging_through_more_tagged_items_than_a_page_loses_none() {
    let store = Store::in_memory().expect("store");
    let total = Store::PAGE * 2 + 7;
    for at in 0..total {
        let id = store
            .insert_text(&format!("u{at}"), &format!("item {at}"), at as i64)
            .expect("stored");
        if at % 2 == 0 {
            store.add_tag(id, "even", 1_000).expect("tagged");
        }
    }
    let filter = Filter {
        tags: vec!["even".into()],
        ..Default::default()
    };
    let mut seen = Vec::new();
    let mut after = None;
    loop {
        let page = store.list(&filter, Store::PAGE, after).expect("page");
        seen.extend(page.rows.into_iter().map(|row| row.id));
        match page.next {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    let wanted = total.div_ceil(2);
    assert_eq!(seen.len(), wanted);
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), wanted);
    assert_eq!(
        store.count_matching(&filter).expect("counted"),
        wanted as i64
    );
}

#[test]
fn a_tag_filter_marks_the_word_in_the_text_of_what_it_keeps() {
    let store = Store::in_memory().expect("store");
    let said = store
        .insert_text("uuid-1", "notes about trabajo today", 100)
        .expect("said");
    let silent = store
        .insert_text("uuid-2", "grep -rn", 200)
        .expect("silent");
    let elsewhere = store
        .insert_text("uuid-3", "trabajo without the tag", 300)
        .expect("elsewhere");
    store.add_tag(said, "trabajo", 400).expect("said");
    store.add_tag(silent, "trabajo", 400).expect("silent");
    let filter = Filter {
        tags: vec!["trabajo".into()],
        ..Default::default()
    };
    let rows = store.list(&filter, Store::PAGE, None).expect("listed").rows;
    let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
    assert_eq!(ids, vec![silent, said], "only what carries the tag");
    assert!(!ids.contains(&elsewhere));
    let marked = rows
        .iter()
        .find(|row| row.id == said)
        .and_then(|row| row.snippet.as_ref())
        .expect("marked");
    assert_eq!(marked.found_in, FoundIn::Text);
    assert!(
        marked
            .excerpt
            .segments
            .iter()
            .any(|one| one.matched && one.text.contains("trabajo"))
    );
    assert!(
        rows.iter()
            .find(|row| row.id == silent)
            .expect("there")
            .snippet
            .is_none()
    );
}

#[test]
fn words_searched_keep_their_own_marks_over_the_tag() {
    let store = Store::in_memory().expect("store");
    let id = store
        .insert_text("uuid-1", "trabajo and grep", 100)
        .expect("text");
    store.add_tag(id, "trabajo", 200).expect("tagged");
    let filter = Filter {
        query: Some("grep ".into()),
        tags: vec!["trabajo".into()],
        ..Default::default()
    };
    let rows = store.list(&filter, Store::PAGE, None).expect("listed").rows;
    let marked = rows[0].snippet.as_ref().expect("marked");
    assert!(
        marked
            .excerpt
            .segments
            .iter()
            .filter(|one| one.matched)
            .all(|one| one.text.contains("grep"))
    );
}

#[test]
fn a_tag_of_several_words_marks_them_together_and_never_apart() {
    let store = Store::in_memory().expect("store");
    let joined = store
        .insert_text("uuid-1", "mi casa y el proyecto de mi-proyecto hoy", 100)
        .expect("joined");
    let spaced = store
        .insert_text("uuid-2", "notas de Mi Proyecto nuevo", 200)
        .expect("spaced");
    let apart = store
        .insert_text("uuid-3", "mi casa y el proyecto", 300)
        .expect("apart");
    for id in [joined, spaced, apart] {
        store.add_tag(id, "mi-proyecto", 400).expect("tagged");
    }
    let filter = Filter {
        tags: vec!["mi-proyecto".into()],
        ..Default::default()
    };
    let rows = store.list(&filter, Store::PAGE, None).expect("listed").rows;
    let marks = |id: i64| -> Vec<String> {
        rows.iter()
            .find(|row| row.id == id)
            .and_then(|row| row.snippet.as_ref())
            .map(|found| {
                found
                    .excerpt
                    .segments
                    .iter()
                    .filter(|one| one.matched)
                    .map(|one| one.text.clone())
                    .collect()
            })
            .unwrap_or_default()
    };
    assert_eq!(marks(joined), ["mi-proyecto"]);
    assert_eq!(marks(spaced), ["Mi Proyecto"]);
    assert!(marks(apart).is_empty(), "{:?}", marks(apart));
}
