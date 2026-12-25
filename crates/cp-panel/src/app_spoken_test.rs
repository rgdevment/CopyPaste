use crate::app::marked_tests::press;
use crate::app::tests::{Bench, bench_of, tick, written};
use crate::view::card_of;
use cp_core::kind::Kind;
use cp_store::Listed;
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use slint::platform::Key;
use slint::{ComponentHandle, SharedString};

const TOKEN: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJjbG91ZGZsYXJlIiwic3ViIjoicm9kcmlnbyIsImV4cCI6MTc5MDk1MjkxNn0.bWFyY2EtZGUtcHJ1ZWJhLW5vLXZhbGlkYQ";

fn row(kind: Kind, preview: &str) -> Listed {
    Listed {
        id: 7,
        modified_at: 1_000_000,
        created_at: 1_000_000,
        kind: Some(kind),
        preview: preview.into(),
        app: Some("Mail".into()),
        label: None,
        color: 0,
        thumb_path: None,
        paste_count: 0,
        last_used_at: None,
        broken_since: None,
        pinned: false,
        group: String::new(),
        files: None,
        snippet: None,
    }
}

fn said(row: &Listed) -> String {
    card_of(row, 2_000_000, None, 3).spoken.to_string()
}

#[test]
fn a_card_says_its_name_its_kind_what_it_shows_and_that_it_is_pinned() {
    let mut one = row(Kind::Text, "hola\n\n  mundo");
    assert_eq!(said(&one), "Texto, hola mundo");
    one.label = Some("Saludo".into());
    one.pinned = true;
    assert_eq!(said(&one), "Saludo, Texto, hola mundo, anclado");
}

#[test]
fn a_token_says_whose_it_is_and_never_the_token() {
    let said = said(&row(Kind::Token, TOKEN));
    assert!(said.contains("rodrigo"), "{said}");
    assert!(!said.contains("eyJ"), "{said}");
}

fn found_in(row: &mut Listed, lead: &str, hit: &str, tail: &str) {
    let segment = |text: &str, matched| cp_core::search::Segment {
        text: text.into(),
        matched,
    };
    row.snippet = Some(cp_store::Snippet {
        found_in: cp_store::FoundIn::Text,
        excerpt: cp_core::search::Excerpt {
            segments: vec![
                segment(lead, false),
                segment(hit, true),
                segment(tail, false),
            ],
        },
    });
}

#[test]
fn a_token_found_by_a_search_is_not_read_either() {
    let mut one = row(Kind::Token, TOKEN);
    found_in(&mut one, "", "eyJhbG", "ciOiJIUzI1NiIs");
    let said = said(&one);
    assert!(said.contains("rodrigo"), "{said}");
    assert!(!said.contains("eyJ"), "{said}");
}

#[test]
fn a_copy_found_by_a_search_says_the_part_it_shows() {
    let mut one = row(Kind::Text, "the start, and much later the word sought");
    found_in(&mut one, "later the ", "word", " sought");
    assert_eq!(said(&one), "Texto, later the word sought");
}

#[test]
fn each_kind_of_card_says_what_it_shows() {
    let link = said(&row(Kind::Link, "https://github.com/rgment-dev/CopyPaste"));
    assert_eq!(link, "Enlace, github.com/rgment-dev/CopyPaste");

    let json = said(&row(Kind::Json, r#"{"id": 1, "city": "Lima"}"#));
    assert!(json.contains("id") && json.contains("city"), "{json}");
    assert!(!json.contains('{'), "{json}");

    let mut files = row(Kind::File, "C:/one/first.txt\nC:/one/second.txt");
    files.files = Some(2);
    let files = said(&files);
    assert!(files.starts_with("Archivo, first.txt, 2 "), "{files}");

    let measures = [
        (crate::media::WIDTH.to_owned(), "640".to_owned()),
        (crate::media::HEIGHT.to_owned(), "400".to_owned()),
        (crate::media::DURATION.to_owned(), "65000".to_owned()),
    ]
    .into_iter()
    .collect();
    let video = card_of(
        &row(Kind::Video, "C:/one/trip.mp4"),
        2_000_000,
        Some(&measures),
        3,
    );
    let video = video.spoken.as_str();
    assert!(
        video.contains("trip.mp4") && video.contains("1:05"),
        "{video}"
    );

    let mut image = row(Kind::Image, "words in the picture");
    image.thumb_path = Some("thumb.png".into());
    let image = card_of(&image, 2_000_000, Some(&measures), 3);
    assert!(image.spoken.contains("words in the picture"));
    assert!(image.spoken.contains("640×400"));
}

#[test]
fn a_long_copy_says_no_more_than_the_card_shows() {
    let said = said(&row(Kind::Text, &"palabra ".repeat(300)));
    let most = "Texto, ".len() + 3 * crate::face::WORDS_PER_LINE + 1;
    assert!(said.chars().count() <= most, "{}", said.chars().count());
    assert!(said.ends_with('…'));
}

#[test]
fn a_private_copy_says_so_without_the_time_left() {
    let meta = [(cp_store::PRIVATE.to_owned(), "1000000".to_owned())]
        .into_iter()
        .collect();
    let at = |now| {
        card_of(&row(Kind::Text, "hola"), now, Some(&meta), 3)
            .spoken
            .to_string()
    };
    assert!(at(1_060_000).starts_with("Texto, hola, "));
    assert_eq!(at(1_060_000), at(1_360_000));
}

fn bench() -> Bench {
    let bench = bench_of(6, false, |at| format!("clip {at}"));
    bench.panel.invoke_focus_search();
    bench
}

fn strike(bench: &Bench, held: &[Key], text: impl Into<SharedString>) {
    press(&bench.panel, held, &text.into());
    tick(300);
}

fn rows(labels: &[&str]) -> slint::ModelRc<crate::FormRow> {
    let rows: Vec<_> = labels
        .iter()
        .map(|label| crate::FormRow {
            key: (*label).into(),
            label: (*label).into(),
            preview: Default::default(),
        })
        .collect();
    slint::ModelRc::new(slint::VecModel::from(rows))
}

fn told(bench: &Bench) -> String {
    bench.panel.get_told().to_string()
}

fn alive(bench: &Bench) -> Vec<String> {
    ElementHandle::find_by_element_type_name(&bench.panel, "Spoken")
        .filter_map(|one| one.accessible_label())
        .map(|said| said.to_string())
        .filter(|said| !said.is_empty())
        .collect()
}

fn button(bench: &Bench, label: &str) -> ElementHandle {
    ElementQuery::from_root(&bench.panel)
        .match_accessible_role(AccessibleRole::Button)
        .match_accessible_label(label)
        .find_first()
        .unwrap_or_else(|| panic!("no button says {label}"))
}

#[test]
fn the_arrows_tell_the_marked_card_and_its_place() {
    let bench = bench();
    assert_eq!(told(&bench), "Texto, clip 6, 1 de 6");
    strike(&bench, &[], Key::DownArrow);
    assert_eq!(told(&bench), "Texto, clip 5, 2 de 6");
    crate::wheel::frames(30);
    assert_eq!(alive(&bench), ["Texto, clip 5, 2 de 6"]);
    let chosen: Vec<_> = ElementHandle::find_by_element_type_name(&bench.panel, "CardView")
        .filter(|card| card.accessible_item_selected() == Some(true))
        .filter_map(|card| card.accessible_item_index())
        .collect();
    assert_eq!(chosen, [1]);
}

#[test]
fn the_pointer_tells_nothing() {
    let bench = bench();
    let before = told(&bench);
    bench.panel.set_hovered(3);
    tick(300);
    assert_eq!(told(&bench), before);
}

#[test]
fn a_search_tells_its_first_result_or_that_there_is_none() {
    let bench = bench();
    for one in "clip 2".chars() {
        strike(&bench, &[], SharedString::from(one));
    }
    assert_eq!(told(&bench), "Texto, clip 2, 1 de 1");
    strike(&bench, &[], "9");
    assert_eq!(told(&bench), bench.panel.get_empty_title().as_str());
    assert!(!told(&bench).is_empty());
}

#[test]
fn opening_tells_the_first_card_a_moment_later() {
    let bench = bench();
    crate::showing::appear(&bench.panel);
    crate::wheel::frames(30);
    assert_eq!(told(&bench), "");
    crate::wheel::frames(60);
    assert_eq!(told(&bench), "Texto, clip 6, 1 de 6");
}

#[test]
fn a_sheet_tells_its_title_and_the_chosen_row() {
    let bench = bench();
    bench.panel.set_sheet_title("PEGAR COMO".into());
    bench.panel.set_sheet_rows(rows(&["Plano", "Markdown"]));
    bench.panel.set_sheet_current(0);
    bench.panel.set_sheet_open(true);
    assert_eq!(told(&bench), "PEGAR COMO, Plano, 1 de 2");
    strike(&bench, &[], Key::DownArrow);
    assert_eq!(told(&bench), "Markdown, 2 de 2");
    strike(&bench, &[], Key::Escape);
    assert_eq!(told(&bench), "Texto, clip 6, 1 de 6");
}

#[test]
fn a_copy_without_pasting_is_told() {
    let bench = bench();
    bench.panel.set_count_text("copiado".into());
    bench.panel.set_complaining(true);
    crate::wheel::frames(30);
    assert!(alive(&bench).contains(&"copiado".to_owned()));
}

#[test]
fn every_button_in_view_has_a_name_and_can_be_pressed() {
    let bench = bench();
    bench.panel.invoke_chip_chosen("text".into(), false);
    tick(300);
    let unnamed = ElementQuery::from_root(&bench.panel)
        .match_accessible_role(AccessibleRole::Button)
        .find_all()
        .into_iter()
        .filter(|one| one.accessible_label().is_none_or(|said| said.is_empty()))
        .count();
    assert_eq!(unnamed, 0);
    button(&bench, "quitar los filtros").invoke_accessible_default_action();
    tick(300);
    assert!(!bench.panel.get_filtered());
    button(&bench, "ver solo lo anclado").invoke_accessible_default_action();
    tick(300);
    assert!(bench.panel.get_pinned_on());
    let asked = std::rc::Rc::new(std::cell::Cell::new(false));
    let told = asked.clone();
    bench.panel.on_ask_settings(move || told.set(true));
    button(&bench, "abrir Ajustes").invoke_accessible_default_action();
    assert!(asked.get());
}

#[test]
fn the_paste_as_card_tells_what_it_pastes_and_the_chosen_way() {
    let _ = bench();
    let chooser = crate::Chooser::new().expect("a card");
    super::dress(&chooser.global::<crate::Words>());
    chooser.set_spoken("Texto, hola".into());
    chooser.set_rows(rows(&["Plano", "Markdown"]));
    chooser.set_telling(true);
    let said = || {
        crate::wheel::frames(30);
        ElementHandle::find_by_element_type_name(&chooser, "Spoken")
            .find_map(|one| one.accessible_label())
            .unwrap_or_default()
    };
    assert_eq!(said(), "Texto, hola, Plano, 1 de 2");
    chooser.set_current(1);
    assert_eq!(said(), "Markdown, 2 de 2");
}

#[test]
fn a_reader_that_selects_a_card_marks_it_and_pastes_nothing() {
    let bench = bench();
    let pasted = std::rc::Rc::new(std::cell::Cell::new(0));
    let heard = pasted.clone();
    bench.panel.on_paste(move |_| heard.set(heard.get() + 1));
    let heard = pasted.clone();
    bench
        .panel
        .on_paste_clicked(move |_, _| heard.set(heard.get() + 1));
    ElementHandle::find_by_element_type_name(&bench.panel, "CardView")
        .find(|card| card.accessible_item_index() == Some(2))
        .expect("a third card")
        .invoke_accessible_default_action();
    tick(300);
    assert_eq!(pasted.get(), 0);
    assert_eq!(told(&bench), "Texto, clip 4, 3 de 6");
}

#[test]
fn a_reader_that_selects_a_row_of_a_sheet_does_not_run_it() {
    let bench = bench();
    let ran = std::rc::Rc::new(std::cell::Cell::new(false));
    let heard = ran.clone();
    bench.panel.on_sheet_chosen(move |_| heard.set(true));
    let sheet = rows(&["Cancelar", "Borrar"]);
    let mut last = slint::Model::row_data(&sheet, 1).expect("a row");
    last.preview = "no se puede deshacer".into();
    slint::Model::set_row_data(&sheet, 1, last);
    bench.panel.set_sheet_rows(sheet);
    bench.panel.set_sheet_empties(true);
    bench.panel.set_sheet_open(true);
    tick(300);
    ElementQuery::from_root(&bench.panel)
        .match_accessible_label("Borrar, no se puede deshacer")
        .find_first()
        .expect("the row says what it does")
        .invoke_accessible_default_action();
    tick(300);
    assert!(!ran.get());
    assert_eq!(told(&bench), "Borrar, no se puede deshacer, 2 de 2");
}

#[test]
fn a_hidden_panel_tells_nothing() {
    let bench = bench();
    crate::showing::appear(&bench.panel);
    crate::showing::vanish(&bench.panel, crate::showing::Gone::Asked);
    crate::wheel::frames(120);
    assert_eq!(told(&bench), "");
}

#[test]
fn a_count_that_comes_late_is_told_once_with_the_card() {
    let bench = bench();
    crate::wheel::frames(40);
    bench.panel.set_current(1);
    bench.panel.set_total(63);
    crate::wheel::frames(5);
    assert_eq!(alive(&bench), ["Texto, clip 6, 1 de 6"]);
    bench.panel.set_total(22);
    crate::wheel::frames(40);
    assert_eq!(alive(&bench), ["Texto, clip 5, 2 de 22"]);
}

#[test]
fn a_copy_that_lands_is_not_told_while_the_mark_stays_on_its_card() {
    let bench = bench();
    strike(&bench, &[], Key::DownArrow);
    crate::wheel::frames(40);
    let before = alive(&bench);
    assert_eq!(before, ["Texto, clip 5, 2 de 6"]);
    let store = bench.app.state.borrow().store.clone();
    store
        .insert_text("late", "a late copy", crate::app::now_ms())
        .expect("a copy");
    bench.panel.invoke_arrived(true);
    tick(300);
    crate::wheel::frames(40);
    assert_eq!(told(&bench), "Texto, clip 5, 3 de 7");
    assert_eq!(alive(&bench), before);
}

#[test]
fn typing_on_tells_a_result_again_only_when_it_is_another() {
    let bench = bench();
    for one in "cli".chars() {
        strike(&bench, &[], SharedString::from(one));
    }
    crate::wheel::frames(40);
    let before = alive(&bench);
    strike(&bench, &[], "p");
    crate::wheel::frames(40);
    assert_eq!(alive(&bench), before);
    strike(&bench, &[], " ");
    strike(&bench, &[], "2");
    crate::wheel::frames(40);
    assert_eq!(alive(&bench), ["Texto, clip 2, 1 de 1"]);
}

#[test]
fn pinning_the_marked_card_is_told() {
    let bench = bench();
    strike(&bench, &[Key::Control], "p");
    written(&bench);
    crate::wheel::frames(40);
    assert!(alive(&bench)[0].contains("anclado"), "{:?}", alive(&bench));
}

#[test]
fn letters_in_a_row_are_not_told_until_they_stop() {
    let bench = bench();
    crate::wheel::frames(40);
    let before = alive(&bench);
    for at in 1..5 {
        bench.panel.set_current(at);
        crate::wheel::frames(10);
        assert_eq!(alive(&bench), before);
    }
    crate::wheel::frames(40);
    assert_eq!(alive(&bench), ["Texto, clip 2, 5 de 6"]);
}

fn picked_by_a_reader(bench: &Bench, at: usize) {
    ElementHandle::find_by_element_type_name(&bench.panel, "CardView")
        .find(|card| card.accessible_item_index() == Some(at))
        .expect("a card")
        .invoke_accessible_default_action();
    tick(300);
}

#[test]
fn a_reader_cannot_choose_a_card_behind_the_big_view_or_a_name_being_written() {
    let bench = bench();
    bench.panel.set_expanded(true);
    picked_by_a_reader(&bench, 2);
    assert_eq!(bench.panel.get_current(), 0);
    bench.panel.set_expanded(false);
    bench.panel.set_tags_open(true);
    picked_by_a_reader(&bench, 2);
    assert_eq!(bench.panel.get_current(), 0);
    bench.panel.set_tags_open(false);
    bench.panel.set_naming(1);
    picked_by_a_reader(&bench, 2);
    assert_eq!(bench.panel.get_current(), 0);
}

#[test]
fn a_card_chosen_by_a_reader_takes_the_mark_from_the_version_notice() {
    let bench = bench();
    bench.panel.set_update_line("CoPanda 4".into());
    bench.panel.set_notice_at(1);
    picked_by_a_reader(&bench, 2);
    assert_eq!(bench.panel.get_notice_at(), -1);
    assert_eq!(told(&bench), "Texto, clip 4, 3 de 6");
}

#[test]
fn going_and_coming_back_at_once_leaves_nothing_waiting_to_be_told() {
    let bench = bench();
    crate::wheel::frames(40);
    let before = alive(&bench);
    for at in [1, 0, 1, 0] {
        bench.panel.set_current(at);
        crate::wheel::frames(3);
    }
    crate::wheel::frames(40);
    bench.panel.set_total(9);
    crate::wheel::frames(60);
    assert_eq!(alive(&bench), before);
}

#[test]
fn nothing_found_is_told_once_however_much_is_typed() {
    let bench = bench();
    strike(&bench, &[], "z");
    crate::wheel::frames(40);
    let before = alive(&bench);
    assert_eq!(before, [told(&bench)]);
    strike(&bench, &[], "q");
    crate::wheel::frames(40);
    assert_ne!(told(&bench), before[0]);
    assert_eq!(alive(&bench), before);
}

#[test]
fn a_second_filter_is_told_though_the_first_card_stays() {
    let bench = bench();
    bench.panel.invoke_chip_chosen("text".into(), false);
    tick(300);
    crate::wheel::frames(40);
    bench.panel.set_total(63);
    bench.panel.invoke_chip_chosen("link".into(), true);
    tick(300);
    assert_eq!(slint::Model::row_count(&bench.panel.get_tags()), 2);
    bench.panel.set_total(64);
    crate::wheel::frames(40);
    assert_eq!(alive(&bench), ["Texto, clip 6, 1 de 64"]);
}
