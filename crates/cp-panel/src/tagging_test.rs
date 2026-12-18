use super::*;
use crate::tongues::{en, es};

fn owned(tags: &[&str]) -> Vec<String> {
    tags.iter().map(|one| (*one).to_owned()).collect()
}

fn counted(tags: &[(&str, i64)]) -> Vec<TagCount> {
    tags.iter()
        .map(|(tag, count)| TagCount {
            tag: (*tag).to_owned(),
            count: *count,
        })
        .collect()
}

#[test]
fn with_nothing_typed_every_tag_is_listed_and_those_worn_are_ticked() {
    let made = sheet(&owned(&["cmds"]), &counted(&[("work", 5), ("cmds", 2)]), "");
    assert_eq!(made.create, None);
    assert_eq!(
        made.rows,
        vec![
            Row {
                tag: "work".into(),
                count: 5,
                on: false
            },
            Row {
                tag: "cmds".into(),
                count: 2,
                on: true
            },
        ]
    );
}

#[test]
fn typing_narrows_the_list_and_offers_to_create_what_is_new() {
    let known = counted(&[("work", 5), ("homework", 1), ("cmds", 2)]);
    let made = sheet(&[], &known, "WOR");
    let tags: Vec<&str> = made.rows.iter().map(|row| row.tag.as_str()).collect();
    assert_eq!(tags, vec!["work", "homework"]);
    assert_eq!(made.create, Some("WOR".into()));
}

#[test]
fn a_tag_typed_in_full_is_not_offered_twice() {
    let made = sheet(&[], &counted(&[("Work", 1)]), "#work");
    assert_eq!(made.create, None);
    assert_eq!(made.rows.len(), 1);
}

#[test]
fn typing_only_symbols_offers_nothing_to_create() {
    let made = sheet(&[], &counted(&[("work", 1)]), " # ");
    assert_eq!(made.create, None);
    assert_eq!(made.rows.len(), 1);
}

#[test]
fn the_list_shows_at_most_eight_tags() {
    let known: Vec<TagCount> = (0..20)
        .map(|at| TagCount {
            tag: format!("tag{at}"),
            count: 1,
        })
        .collect();
    assert_eq!(sheet(&[], &known, "").rows.len(), SHOWN);
}

#[test]
fn the_first_pick_creates_when_there_is_something_to_create() {
    let made = sheet(&owned(&["work"]), &counted(&[("work", 1)]), "wo-new");
    assert_eq!(pick(&made, 0), Some(Pick::Create("wo-new".into())));
    let made = sheet(&owned(&["work"]), &counted(&[("work", 1), ("cmds", 1)]), "");
    assert_eq!(pick(&made, 0), Some(Pick::Drop("work".into())));
    assert_eq!(pick(&made, 1), Some(Pick::Add("cmds".into())));
    assert_eq!(pick(&made, 2), None);
}

#[test]
fn the_rows_carry_the_count_and_the_tick() {
    let made = sheet(&owned(&["cmds"]), &counted(&[("cmds", 1_234)]), "");
    let rows = rows_of(&made);
    assert_eq!(rows[0].name.as_str(), "cmds");
    assert!(rows[0].on);
    assert!(!rows[0].count.is_empty());
}

#[test]
fn creating_and_refusing_are_said_in_every_tongue() {
    let made = sheet(&[], &[], "deploy");
    for language in [en(), es()] {
        assert!(create_said(language, &made).contains("#deploy"));
        assert!(taken(language, "red").contains("red"));
        assert!(!failed(language).is_empty());
    }
    assert!(create_said(en(), &Sheet::default()).is_empty());
}

#[test]
fn tags_made_in_the_settings_join_the_list_with_no_items() {
    let mut known = counted(&[("work", 2)]);
    with_listed(
        &mut known,
        &owned(&["text", "#WORK", "#deploy", "#", "#deploy"]),
    );
    assert_eq!(known, counted(&[("work", 2), ("deploy", 0)]));
    let made = sheet(&[], &known, "Deploy");
    assert_eq!(made.create, None, "a listed tag is picked, not made again");
    assert_eq!(made.rows[0].count, 0);
}

#[test]
fn the_cursor_finds_a_tag_wherever_the_counts_moved_it() {
    let made = sheet(&[], &counted(&[("work", 3), ("home", 1)]), "");
    assert_eq!(place_of(&made, "HOME"), Some(1));
    let typed = sheet(&[], &counted(&[("work", 3), ("homework", 1)]), "work-x");
    assert_eq!(place_of(&typed, "work"), None, "filtered out");
    let creating = sheet(&[], &counted(&[("work", 3)]), "wor");
    assert_eq!(place_of(&creating, "work"), Some(1), "past the create row");
}

#[test]
fn the_item_keeps_its_own_tags_in_sight_past_the_most_used() {
    let known: Vec<TagCount> = (0..12)
        .map(|at| TagCount {
            tag: format!("tag{at:02}"),
            count: 20 - at,
        })
        .collect();
    let mine = vec!["tag11".to_owned()];
    let sheet = sheet(&mine, &known, "");
    assert_eq!(sheet.rows.len(), SHOWN);
    assert!(sheet.rows.iter().any(|row| row.tag == "tag11" && row.on));
    assert_eq!(sheet.rows.last().map(|row| row.tag.as_str()), Some("tag11"));
    assert_eq!(
        sheet.rows.first().map(|row| row.tag.as_str()),
        Some("tag00")
    );
}
