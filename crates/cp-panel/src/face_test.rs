use super::*;
use crate::tongues::{en, es, zh, zh_hant};

fn seen<'a>(kind: Option<Kind>, body: &'a str) -> Seen<'a> {
    Seen {
        kind,
        found: false,
        thumb: false,
        paints: false,
        body,
        keys: "",
        most: 2,
    }
}

#[test]
fn a_search_hit_a_picture_and_a_colour_win_over_the_kind() {
    let mut one = seen(Some(Kind::Code), "fn main() {}");
    one.found = true;
    assert_eq!(Face::of(&one), Face::Found);
    one.thumb = true;
    assert_eq!(
        Face::of(&one),
        Face::FoundThumb,
        "a picture found by its words keeps its thumbnail"
    );
    one.found = false;
    one.found = false;
    one.thumb = true;
    assert_eq!(Face::of(&one), Face::Thumb);
    one.thumb = false;
    one.paints = true;
    assert_eq!(Face::of(&one), Face::Paint);
}

#[test]
fn a_short_text_takes_one_line_and_a_long_one_two() {
    assert_eq!(
        Face::of(&seen(Some(Kind::Text), "git push")),
        Face::Words(1)
    );
    let long = "Hola equipo: el despliegue del jueves queda a las 10:00, revisen la lista.";
    assert_eq!(Face::of(&seen(Some(Kind::Text), long)), Face::Words(2));
    assert_eq!(Face::of(&seen(None, "4")), Face::Words(1));
}

#[test]
fn code_and_tokens_open_a_block_as_tall_as_their_first_two_lines() {
    assert_eq!(
        Face::of(&seen(Some(Kind::Code), "let a = 1;")),
        Face::Block(1)
    );
    assert_eq!(
        Face::of(&seen(Some(Kind::Code), "let a = 1;\n\n  let b = 2;")),
        Face::Block(2)
    );
    assert_eq!(
        Face::of(&seen(Some(Kind::Token), "eyJhbGciOi")),
        Face::Block(1)
    );
}

#[test]
fn the_other_kinds_have_a_face_of_their_own() {
    let mut json = seen(Some(Kind::Json), "{}");
    json.keys = "severity · time";
    assert_eq!(Face::of(&json), Face::Keys(1));
    json.keys = "severity · time · serviceContext · req · traceID · spanID · traceSource";
    assert_eq!(Face::of(&json), Face::Keys(2));
    assert_eq!(Face::of(&seen(Some(Kind::Link), "https://a.b")), Face::Link);
    assert_eq!(Face::of(&seen(Some(Kind::Folder), "C:\\x")), Face::File);
    assert_eq!(Face::of(&seen(Some(Kind::Audio), "C:\\a.mp3")), Face::Media);
}

#[test]
fn every_face_is_as_tall_as_its_parts() {
    assert_eq!(
        Face::Words(1).shut_px(),
        9.0 + 22.0 + 6.0 + 19.0 + 10.0 + 6.0
    );
    assert_eq!(Face::Words(2).shut_px() - Face::Words(1).shut_px(), LINE);
    assert_eq!(Face::Block(2).body_px(), BLOCK_PAD + 2.0 * MONO_LINE);
    assert_eq!(Face::Thumb.body_px(), THUMB);
    assert_eq!(Face::Thumb.as_str(), "thumb");
    assert_eq!(Face::Keys(2).lines(), 2);
    assert_eq!(Face::Link.lines(), 1);
}

#[test]
fn the_opening_skips_blank_lines_and_drops_the_indent_they_share() {
    let (one, two) = opening_of("\n    if ready {\n        go();\n    }\n");
    assert_eq!(one, "if ready {");
    assert_eq!(two, "    go();");
    assert_eq!(opening_of("solo"), ("solo".to_owned(), String::new()));
    assert_eq!(opening_of(""), (String::new(), String::new()));
}

#[test]
fn the_lines_are_counted_only_when_more_than_are_shown() {
    assert_eq!(lines_said(1, 1, es()), "");
    assert_eq!(lines_said(2, 2, es()), "");
    assert_eq!(lines_said(12, 2, es()), "12 líneas");
    assert_eq!(lines_said(12, 2, en()), "12 lines");
}

#[test]
fn the_aside_joins_what_is_there_and_skips_what_is_not() {
    assert_eq!(aside_said(&["", " firefox ", "×3", ""]), "firefox · ×3");
    assert_eq!(aside_said(&[]), "");
}

#[test]
fn an_open_text_shows_up_to_twelve_lines_and_says_when_there_is_more() {
    let short = opened_of(Face::Words(1), false, "hola", es());
    assert_eq!((short.lines, short.more.as_str()), (1, ""));
    let long = "una línea de texto\n".repeat(20);
    let opened = opened_of(Face::Words(2), false, &long, es());
    assert_eq!(opened.lines, 12);
    assert_eq!(opened.more, "20 líneas · mostrando el comienzo");
}

#[test]
fn an_open_json_is_formatted_and_stops_at_six_lines() {
    let opened = opened_of(
        Face::Keys(1),
        true,
        r#"{"a":1,"b":{"c":2},"d":[1,2],"e":"x"}"#,
        es(),
    );
    assert_eq!(opened.lines, 6);
    assert!(opened.text.starts_with("{\n  \"a\": 1,"), "{}", opened.text);
    assert_eq!(opened.text.lines().count(), 6);
    assert!(opened.more.starts_with("… "), "{}", opened.more);
    let broken = opened_of(Face::Keys(1), true, "{no es json", es());
    assert_eq!(broken.text, "{no es json");
}

#[test]
fn open_code_keeps_its_lines_and_counts_the_rest() {
    let code = (1..=15)
        .map(|n| format!("line {n}"))
        .collect::<Vec<_>>()
        .join("\n");
    let opened = opened_of(Face::Block(2), false, &code, en());
    assert_eq!(opened.lines, 12);
    assert_eq!(opened.more, "… 3 more lines");
    let one = opened_of(Face::Block(1), false, "only", es());
    assert_eq!((one.lines, one.more.as_str()), (1, ""));
}

#[test]
fn an_open_card_is_as_tall_as_its_body_its_note_and_its_keys() {
    let quiet = Opened {
        text: String::new(),
        lines: 3,
        more: String::new(),
    };
    assert_eq!(open_body_px(Face::Words(2), &quiet, 0, 0.0), 3.0 * LINE);
    let noted = Opened {
        text: String::new(),
        lines: 3,
        more: "…".into(),
    };
    assert_eq!(
        open_body_px(Face::Block(2), &noted, 0, 0.0),
        BLOCK_PAD + 3.0 * MONO_LINE + GAP + NOTE
    );
    assert_eq!(
        open_body_px(Face::Block(1), &quiet, 7, 0.0),
        BLOCK_PAD + 7.0 * MONO_LINE
    );
    assert_eq!(open_body_px(Face::File, &quiet, 0, 40.0), 40.0);
    assert_eq!(
        open_px(10.0) - 10.0,
        TOP + META + GAP + GAP + KEYS_ROW + BOTTOM + BETWEEN
    );
}

#[test]
fn a_colour_sits_on_a_single_row_while_closed() {
    assert_eq!(Face::Paint.shut_px(), TOP + META + BOTTOM + BETWEEN);
    assert_eq!(Face::FoundThumb.body_px(), THUMB);
    assert_eq!(Face::FoundThumb.as_str(), "found-thumb");
}

#[test]
fn a_picture_keeps_its_picture_face_while_the_thumbnail_is_on_its_way() {
    let mut picture = seen(Some(Kind::Image), "");
    assert_eq!(Face::of(&picture), Face::Thumb);
    picture.found = true;
    assert_eq!(Face::of(&picture), Face::FoundThumb);
    assert_eq!(Face::of(&seen(Some(Kind::Text), "")), Face::Words(1));
    assert_eq!(Face::of(&seen(Some(Kind::Video), "/a.mov")), Face::Media);
}

#[test]
fn a_closed_text_shows_as_many_lines_as_the_chosen_height_allows() {
    let long = "palabra ".repeat(40);
    let text = seen(Some(Kind::Text), &long);
    assert_eq!(Face::of(&Seen { most: 1, ..text }), Face::Words(1));
    assert_eq!(Face::of(&Seen { most: 2, ..text }), Face::Words(2));
    assert_eq!(Face::of(&Seen { most: 3, ..text }), Face::Words(3));
    assert_eq!(Face::of(&Seen { most: 9, ..text }), Face::Words(3));
    let short = seen(Some(Kind::Text), "git push");
    assert_eq!(Face::of(&Seen { most: 3, ..short }), Face::Words(1));
}

#[test]
fn code_never_shows_more_than_its_two_opening_lines() {
    let code = seen(Some(Kind::Code), "fn main() {\n    run();\n    stop();\n}");
    assert_eq!(Face::of(&Seen { most: 1, ..code }), Face::Block(1));
    assert_eq!(Face::of(&Seen { most: 3, ..code }), Face::Block(2));
}

#[test]
fn json_keys_follow_the_chosen_height_too() {
    let mut json = seen(Some(Kind::Json), "{}");
    let keys = "clave ".repeat(40);
    json.keys = &keys;
    assert_eq!(Face::of(&Seen { most: 1, ..json }), Face::Keys(1));
    assert_eq!(Face::of(&Seen { most: 3, ..json }), Face::Keys(3));
}

#[test]
fn the_chosen_height_is_kept_between_one_and_three_lines() {
    assert_eq!(shut_lines_within(0), 1);
    assert_eq!(shut_lines_within(2), 2);
    assert_eq!(shut_lines_within(7), 3);
}

#[test]
fn an_open_card_says_what_it_left_out_in_chinese() {
    let zh = zh();
    let long = "一行文字\n".repeat(20);
    let words = opened_of(Face::Words(2), false, &long, zh);
    assert_eq!(words.more, "共 20 行 · 仅显示开头");
    let code = "let one = 1;\n".repeat(15);
    let block = opened_of(Face::Block(2), false, &code, zh);
    assert_eq!(block.more, "… 另有 3 行");
    assert_eq!(lines_said(12, 2, zh), "共 12 行");
    assert_eq!(lines_said(1, 1, zh), "");
}

#[test]
fn an_open_card_says_what_it_left_out_in_traditional_chinese() {
    let zh = zh_hant();
    let long = "一行文字\n".repeat(20);
    let words = opened_of(Face::Words(2), false, &long, zh);
    assert_eq!(words.more, "共 20 行 · 僅顯示開頭");
    let code = "let one = 1;\n".repeat(15);
    let block = opened_of(Face::Block(2), false, &code, zh);
    assert_eq!(block.more, "… 另有 3 行");
    assert_eq!(lines_said(12, 2, zh), "共 12 行");
    assert_eq!(lines_said(1, 1, zh), "");
}

#[test]
fn a_row_of_keys_takes_its_own_line_height_per_line() {
    assert_eq!(Face::Keys(3).body_px(), KEYS_LINE * 3.0);
}

#[test]
fn keys_that_are_not_json_open_as_code_does() {
    let body = (1..=10)
        .map(|at| format!("key{at} = {at}"))
        .collect::<Vec<_>>()
        .join("\n");
    let opened = opened_of(Face::Keys(1), false, &body, en());
    assert_eq!(opened.lines, 10);
    assert!(opened.more.is_empty());
}

#[test]
fn an_open_link_shows_itself_without_the_spaces_around_it() {
    let opened = opened_of(Face::Link, false, "  https://example.com/a  ", en());
    assert_eq!(opened.text, "https://example.com/a");
    assert_eq!(opened.lines, 1);
}

#[test]
fn open_words_with_more_to_say_leave_room_for_the_note() {
    let opened = Opened {
        text: String::new(),
        lines: 3,
        more: "and more".into(),
    };
    assert_eq!(
        open_body_px(Face::Words(1), &opened, 0, 0.0),
        LINE * 3.0 + GAP + NOTE
    );
}
