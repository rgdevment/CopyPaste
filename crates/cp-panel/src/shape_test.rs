use super::*;
use crate::tongues::{en, es, zh, zh_hant};

#[test]
fn what_is_not_json_has_no_shape() {
    assert!(shape_of("").is_none());
    assert!(shape_of("   ").is_none());
    assert!(shape_of("hola").is_none());
    assert!(shape_of("\"solo una cadena\"").is_none());
    assert!(shape_of("42").is_none());
}

#[test]
fn an_object_gives_its_first_level_keys_in_order() {
    let shape =
        shape_of(r#"{"id":4417,"cliente":{"nombre":"Acme"},"total":148900}"#).expect("json");
    assert_eq!(shape.root, Root::Object);
    assert_eq!(shape.named, vec!["id", "cliente", "total"]);
    assert_eq!(shape.counted, 3);
    assert!(shape.whole);
}

#[test]
fn keys_deeper_down_are_not_counted_as_first_level() {
    let shape = shape_of(r#"{"a":{"b":{"c":1}},"d":[{"e":2}]}"#).expect("json");
    assert_eq!(shape.named, vec!["a", "d"]);
    assert_eq!(shape.counted, 2);
    assert_eq!(shape.deep, 3, "tres llaves abiertas a la vez, no cuatro");
}

#[test]
fn an_indented_object_reads_the_same_as_a_flat_one() {
    let flat = shape_of(r#"{"annotations":[1,2],"id":7}"#).expect("json");
    let pretty =
        shape_of("{\n  \"annotations\": [\n    1,\n    2\n  ],\n  \"id\": 7\n}").expect("json");
    assert_eq!(flat.named, pretty.named);
    assert_eq!(flat.counted, pretty.counted);
    assert_eq!(flat.deep, pretty.deep);
    assert_eq!(flat.whole, pretty.whole);
}

#[test]
fn an_array_counts_its_elements() {
    assert_eq!(shape_of("[]").expect("json").counted, 0);
    assert_eq!(shape_of("[1]").expect("json").counted, 1);
    assert_eq!(shape_of("[1,2,3]").expect("json").counted, 3);
    let objects = shape_of(r#"[{"at":1},{"at":2}]"#).expect("json");
    assert_eq!(objects.root, Root::Array);
    assert_eq!(objects.counted, 2);
    assert!(objects.named.is_empty(), "an array has no keys of its own");
}

#[test]
fn a_text_cut_in_the_middle_says_so_and_keeps_what_it_read() {
    let shape = shape_of(r#"{"id":4417,"cliente":{"nombre":"Ac"#).expect("json");
    assert!(!shape.whole, "it never closed");
    assert_eq!(shape.named, vec!["id", "cliente"]);
    assert_eq!(shape.counted, 2, "only what the text allowed");
}

#[test]
fn a_cut_array_still_counts_the_element_it_was_reading() {
    let shape = shape_of(r#"[{"at":1},{"at":2},{"at"#).expect("json");
    assert!(!shape.whole);
    assert_eq!(shape.counted, 3);
}

#[test]
fn a_brace_inside_a_string_is_not_a_level() {
    let shape = shape_of(r#"{"plantilla":"{{nombre}}","otra":"]["}"#).expect("json");
    assert_eq!(shape.named, vec!["plantilla", "otra"]);
    assert_eq!(
        shape.deep, 1,
        "nothing nested, only text that looks like it"
    );
    assert!(shape.whole);
}

#[test]
fn an_escaped_quote_does_not_end_the_string() {
    let shape = shape_of(r#"{"dijo":"ella dijo \"hola\"","luego":2}"#).expect("json");
    assert_eq!(shape.named, vec!["dijo", "luego"]);
    assert_eq!(shape.counted, 2);
    assert!(shape.whole);
}

#[test]
fn a_colon_inside_a_string_does_not_make_a_key() {
    let shape = shape_of(r#"{"url":"https://ejemplo.test:8080/x"}"#).expect("json");
    assert_eq!(shape.named, vec!["url"]);
    assert_eq!(shape.counted, 1);
}

#[test]
fn a_key_with_an_accent_or_an_emoji_survives_whole() {
    let shape = shape_of(r#"{"año":2026,"día":"martes","🔑":1}"#).expect("json");
    assert_eq!(shape.named, vec!["año", "día", "🔑"]);
}

#[test]
fn only_the_first_handful_of_keys_is_kept_but_all_are_counted() {
    let many: String = (0..30)
        .map(|at| format!("\"k{at}\":{at}"))
        .collect::<Vec<_>>()
        .join(",");
    let shape = shape_of(&format!("{{{many}}}")).expect("json");
    assert_eq!(shape.counted, 30);
    assert_eq!(shape.named.len(), NAMES_UP_TO);
    assert_eq!(shape.named[0], "k0");
}

#[test]
fn trailing_space_after_the_close_is_still_whole() {
    assert!(shape_of("{\"a\":1}  \n").expect("json").whole);
}

#[test]
fn what_the_row_says_about_an_object_it_read_whole() {
    let said = said_of(r#"{"id":1,"cliente":{"plan":"pro"}}"#, es()).expect("json");
    assert_eq!(said.root, "{ }");
    assert_eq!(said.counted, "2 claves en 2 niveles");
    assert_eq!(said.keys, "id · cliente");
    assert_eq!(said.pairs, "id: 1, cliente: {…}");
}

#[test]
fn what_the_row_says_when_the_text_was_cut() {
    let said = said_of(r#"{"id":1,"cliente":{"plan":"pr"#, es()).expect("json");
    assert_eq!(said.counted, "2+ claves en 2 niveles");
    assert_eq!(said.pairs, "id: 1, cliente: {…");
    assert_eq!(
        said_of(r#"{"id":1,"c"#, en()).expect("json").counted,
        "1+ key"
    );
}

#[test]
fn one_of_something_is_said_in_the_singular() {
    assert_eq!(
        said_of(r#"{"solo":1}"#, es()).expect("json").counted,
        "1 clave"
    );
    assert_eq!(said_of("[7]", es()).expect("json").counted, "1 elemento");
    assert_eq!(
        said_of(r#"{"solo":1}"#, en()).expect("json").counted,
        "1 key"
    );
    assert_eq!(said_of("[7]", en()).expect("json").counted, "1 item");
}

#[test]
fn a_flat_object_does_not_mention_levels() {
    let said = said_of(r#"{"a":1,"b":2}"#, es()).expect("json");
    assert_eq!(said.counted, "2 claves", "one level is not worth saying");
}

#[test]
fn an_array_is_counted_in_elements_and_shows_no_keys() {
    let said = said_of(r#"[{"at":1},{"at":2},{"at":3}]"#, es()).expect("json");
    assert_eq!(said.root, "[ ]");
    assert_eq!(said.counted, "3 elementos en 2 niveles");
    assert_eq!(said.keys, "");
    assert_eq!(said.pairs, "{…}, {…}, {…}");
}

#[test]
fn what_is_not_json_says_nothing_at_all() {
    assert!(said_of("hola", es()).is_none());
}

#[test]
fn each_first_level_value_is_summed_up_beside_its_key() {
    let said = said_of(
        r#"{ "severity": "ERROR", "time": "2026-10-05T14:32:11.512Z", "req": {"ms": 41}, "ok": true, "n": null, "list": [1, 2] }"#,
        es(),
    )
    .expect("json");
    assert_eq!(
        said.pairs,
        r#"severity: "ERROR", time: "2026-10-05T14:32:11.512…, req: {…}, ok: true, n: null, list: […]"#
    );
}

#[test]
fn an_array_of_plain_values_shows_them_in_order() {
    let said = said_of(r#"[1, "dos", true]"#, es()).expect("json");
    assert_eq!(said.pairs, r#"1, "dos", true"#);
    assert_eq!(said.counted, "3 elementos");
    assert_eq!(said_of("  [ ]", es()).expect("json").pairs, "");
}

#[test]
fn a_brace_or_a_comma_inside_a_string_does_not_cut_its_value() {
    let said = said_of(r#"{"a": "x, {y}", "b": 2}"#, es()).expect("json");
    assert_eq!(said.pairs, r#"a: "x, {y}", b: 2"#);
}

#[test]
fn what_the_row_says_about_json_in_chinese() {
    let zh = zh();
    let deep = said_of(r#"{"id":1,"cliente":{"plan":"pro"}}"#, zh).expect("json");
    assert_eq!(deep.counted, "2 个键，深度 2 层");
    assert_eq!(said_of(r#"{"id":1}"#, zh).expect("json").counted, "1 个键");
    assert_eq!(said_of("[1,2,3]", zh).expect("json").counted, "3 项");
}

#[test]
fn what_the_row_says_about_json_in_traditional_chinese() {
    let zh = zh_hant();
    let deep = said_of(r#"{"id":1,"cliente":{"plan":"pro"}}"#, zh).expect("json");
    assert_eq!(deep.counted, "2 個鍵，深度 2 層");
    assert_eq!(said_of(r#"{"id":1}"#, zh).expect("json").counted, "1 個鍵");
    assert_eq!(said_of("[1,2,3]", zh).expect("json").counted, "3 項");
}

#[test]
fn a_value_just_as_long_as_its_room_is_shown_whole() {
    let fits = "a".repeat(VALUE_ROOM);
    assert_eq!(summary_of(&fits), fits);
    let over = "a".repeat(VALUE_ROOM + 1);
    assert_eq!(summary_of(&over), format!("{}…", "a".repeat(VALUE_ROOM)));
}

#[test]
fn a_key_inside_a_nested_object_is_not_counted_on_the_first_level() {
    let shape = shape_of(r#"{"a":{"b":1}}"#).expect("json");
    assert_eq!(shape.counted, 1);
    assert_eq!(shape.named, ["a"]);
}

#[test]
fn spaces_around_a_colon_or_inside_an_empty_array_count_nothing() {
    let spaced = shape_of(r#"{"a" : 1, "b" : 2}"#).expect("json");
    assert_eq!(spaced.counted, 2);
    assert_eq!(spaced.named, ["a", "b"]);
    assert_eq!(shape_of("[ ]").expect("json").counted, 0);
}

#[test]
fn a_cut_object_shows_no_more_pairs_than_it_has_room_for() {
    let pairs: Vec<String> = (1..=NAMES_UP_TO + 1)
        .map(|at| format!("\"k{at}\":{at}"))
        .collect();
    let cut = format!("{{{}", pairs.join(","));
    let shape = shape_of(&cut).expect("json");
    assert!(!shape.whole);
    assert_eq!(shape.pairs.len(), NAMES_UP_TO);
}

#[test]
fn commas_inside_a_nested_array_are_not_elements_of_the_outer_one() {
    assert_eq!(shape_of("[[1,2,3],[4]]").expect("json").counted, 2);
}
