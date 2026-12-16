use super::*;

fn line(text: &str, top: f32, bottom: f32) -> Line {
    Line {
        text: text.to_string(),
        area: Area {
            left: 0.0,
            top,
            right: 100.0,
            bottom,
        },
    }
}

fn texts(lines: &[Line]) -> Vec<&str> {
    lines.iter().map(|l| l.text.as_str()).collect()
}

#[test]
fn each_script_is_recognised_by_its_letters() {
    let cases = [
        ('a', Script::Latin),
        ('Z', Script::Latin),
        ('é', Script::Latin),
        ('ñ', Script::Latin),
        ('Ж', Script::Cyrillic),
        ('я', Script::Cyrillic),
        ('α', Script::Greek),
        ('א', Script::Hebrew),
        ('ب', Script::Arabic),
        ('あ', Script::Kana),
        ('カ', Script::Kana),
        ('한', Script::Hangul),
        ('ㅎ', Script::Hangul),
        ('剪', Script::Han),
        ('貼', Script::Han),
    ];
    for (c, script) in cases {
        assert_eq!(script_of(c), Some(script), "{c} debería ser {script:?}");
    }
}

#[test]
fn digits_and_punctuation_belong_to_no_script() {
    for c in ['0', '9', ' ', '.', ',', '!', '-', '、', '。', '「', '！'] {
        assert_eq!(script_of(c), None, "{c:?} no debería tener escritura");
    }
}

#[test]
fn a_script_code_lists_the_scripts_it_is_written_in() {
    assert_eq!(scripts_written_in("Latn"), &[Script::Latin]);
    assert_eq!(scripts_written_in("Cyrl"), &[Script::Cyrillic]);
    assert_eq!(scripts_written_in("Hans"), &[Script::Han]);
    assert_eq!(scripts_written_in("Hant"), &[Script::Han]);
    assert_eq!(scripts_written_in("Jpan"), &[Script::Han, Script::Kana]);
    assert_eq!(scripts_written_in("Kore"), &[Script::Hangul, Script::Han]);
    assert_eq!(scripts_written_in("Grek"), &[Script::Greek]);
    assert_eq!(scripts_written_in("Arab"), &[Script::Arabic]);
    assert_eq!(scripts_written_in("Hebr"), &[Script::Hebrew]);
}

#[test]
fn an_unknown_script_code_lists_nothing() {
    assert!(scripts_written_in("Zzzz").is_empty());
    assert!(scripts_written_in("").is_empty());
    assert!(scripts_written_in("latn").is_empty());
}

#[test]
fn latin_words_are_separated_by_a_space() {
    assert_eq!(
        joined_words(["Hello", "world", "again"]),
        "Hello world again"
    );
}

#[test]
fn adjacent_han_and_kana_join_without_a_space() {
    assert_eq!(joined_words(["剪贴", "板"]), "剪贴板");
    assert_eq!(joined_words(["日本", "ご"]), "日本ご");
    assert_eq!(joined_words(["ひら", "カタ"]), "ひらカタ");
}

#[test]
fn latin_next_to_han_keeps_its_space() {
    assert_eq!(joined_words(["Hello", "世界"]), "Hello 世界");
    assert_eq!(joined_words(["世界", "Hello"]), "世界 Hello");
}

#[test]
fn ideographic_punctuation_sits_close_to_the_characters() {
    assert_eq!(joined_words(["世界", "、", "你好", "。"]), "世界、你好。");
    assert_eq!(joined_words(["你好", "！"]), "你好！");
}

#[test]
fn empty_and_blank_words_are_skipped() {
    assert_eq!(joined_words(["a", "", "  ", "b"]), "a b");
    assert_eq!(joined_words(["", "  "]), "");
    assert_eq!(joined_words(Vec::<&str>::new()), "");
}

#[test]
fn words_are_trimmed_before_they_are_joined() {
    assert_eq!(joined_words(["  one ", " two"]), "one two");
}

#[test]
fn written_in_counts_only_the_characters_of_those_scripts() {
    assert_eq!(written_in("剪贴板 history 2024", &[Script::Han]), 3);
    assert_eq!(written_in("abc 123 é", &[Script::Latin]), 4);
    assert_eq!(written_in("日本語かな", &[Script::Han, Script::Kana]), 5);
    assert_eq!(written_in("abc", &[]), 0);
    assert_eq!(written_in("", &[Script::Latin]), 0);
}

#[test]
fn letters_counts_letters_and_digits_across_lines() {
    let lines = vec![line("ab 12", 0.0, 10.0), line("剪贴!", 10.0, 20.0)];
    assert_eq!(letters(&lines), 6);
    assert_eq!(letters(&[]), 0);
    assert_eq!(letters(&[line("... !!", 0.0, 10.0)]), 0);
}

#[test]
fn the_middle_height_of_nothing_is_none() {
    assert_eq!(middle_height(&[]), None);
}

#[test]
fn the_middle_height_of_an_odd_count_is_the_middle_one() {
    let lines = vec![
        line("a", 0.0, 30.0),
        line("b", 0.0, 10.0),
        line("c", 0.0, 20.0),
    ];
    assert_eq!(middle_height(&lines), Some(20.0));
}

#[test]
fn the_middle_height_of_an_even_count_is_the_upper_middle() {
    let lines = vec![
        line("a", 0.0, 40.0),
        line("b", 0.0, 10.0),
        line("c", 0.0, 30.0),
        line("d", 0.0, 20.0),
    ];
    assert_eq!(middle_height(&lines), Some(30.0));
}

#[test]
fn lines_with_no_height_do_not_count_for_the_middle() {
    let lines = vec![line("a", 5.0, 5.0), line("b", 0.0, 10.0)];
    assert_eq!(middle_height(&lines), Some(10.0));
    assert_eq!(middle_height(&[line("a", 5.0, 5.0)]), None);
}

#[test]
fn a_line_apart_from_the_rest_is_inserted_by_its_top() {
    let base = vec![line("first", 0.0, 10.0), line("third", 50.0, 60.0)];
    let other = vec![line("second", 20.0, 30.0)];
    let out = merged(base, other, &[Script::Latin]);
    assert_eq!(texts(&out), ["first", "second", "third"]);
}

#[test]
fn a_line_apart_from_the_rest_goes_last_when_it_is_the_lowest() {
    let base = vec![line("first", 0.0, 10.0)];
    let out = merged(base, vec![line("last", 40.0, 50.0)], &[Script::Latin]);
    assert_eq!(texts(&out), ["first", "last"]);
}

#[test]
fn a_line_apart_from_the_rest_without_its_own_script_is_dropped() {
    let base = vec![line("first", 0.0, 10.0)];
    let out = merged(base, vec![line("世界", 40.0, 50.0)], &[Script::Latin]);
    assert_eq!(texts(&out), ["first"]);
}

#[test]
fn an_overlapping_line_with_more_of_its_script_replaces_the_base() {
    let base = vec![
        line("above", 0.0, 10.0),
        line("x 剪", 20.0, 30.0),
        line("below", 40.0, 50.0),
    ];
    let other = vec![line("剪贴板", 20.0, 30.0)];
    let out = merged(base, other, &[Script::Han]);
    assert_eq!(texts(&out), ["above", "剪贴板", "below"]);
}

#[test]
fn an_overlapping_line_with_a_single_character_of_its_script_is_dropped() {
    let base = vec![line("hello", 20.0, 30.0)];
    let out = merged(base, vec![line("剪", 20.0, 30.0)], &[Script::Han]);
    assert_eq!(texts(&out), ["hello"]);
}

#[test]
fn an_overlapping_line_with_no_more_than_the_base_is_dropped() {
    let base = vec![line("剪贴", 20.0, 30.0)];
    let out = merged(base, vec![line("剪贴", 20.0, 30.0)], &[Script::Han]);
    assert_eq!(texts(&out), ["剪贴"]);
    let base = vec![line("剪贴板", 20.0, 30.0)];
    let out = merged(base, vec![line("剪贴", 20.0, 30.0)], &[Script::Han]);
    assert_eq!(texts(&out), ["剪贴板"]);
}

#[test]
fn a_line_over_two_base_lines_replaces_both() {
    let base = vec![
        line("above", -30.0, -20.0),
        line("a", 0.0, 10.0),
        line("b", 10.0, 20.0),
        line("below", 40.0, 50.0),
    ];
    let other = vec![line("剪贴板历史", 0.0, 20.0)];
    let out = merged(base, other, &[Script::Han]);
    assert_eq!(texts(&out), ["above", "剪贴板历史", "below"]);
}

#[test]
fn a_latin_duplicate_from_a_cjk_engine_over_a_latin_line_is_dropped() {
    let base = vec![line("Historial del portapapeles", 0.0, 10.0)];
    let other = vec![line("Historial del portapapeles", 0.0, 10.0)];
    let out = merged(base.clone(), other, &[Script::Han]);
    assert_eq!(out, base);
}

#[test]
fn merging_a_cjk_pass_keeps_the_latin_line_and_adds_the_chinese_one() {
    let base = vec![line("Historial del portapapeles", 0.0, 10.0)];
    let other = vec![
        line("Historial del portapapeles", 0.0, 10.0),
        line("剪贴板历史记录", 20.0, 30.0),
    ];
    let out = merged(base, other, &[Script::Han]);
    assert_eq!(
        texts(&out),
        ["Historial del portapapeles", "剪贴板历史记录"]
    );
}

#[test]
fn merging_with_nothing_changes_nothing() {
    let base = vec![line("a", 0.0, 10.0)];
    assert_eq!(merged(base.clone(), Vec::new(), &[Script::Han]), base);
    assert_eq!(
        texts(&merged(
            Vec::new(),
            vec![line("剪贴", 0.0, 10.0)],
            &[Script::Han]
        )),
        ["剪贴"]
    );
}

#[test]
fn lines_that_only_touch_at_an_edge_do_not_overlap() {
    let base = vec![line("a", 0.0, 10.0)];
    let out = merged(base, vec![line("剪贴板", 10.0, 20.0)], &[Script::Han]);
    assert_eq!(texts(&out), ["a", "剪贴板"]);
}

#[test]
fn merged_lines_stay_ordered_by_top_for_any_insertion_order() {
    let tops = [70.0, 10.0, 50.0, 30.0, 90.0];
    let mut out: Vec<Line> = Vec::new();
    for top in tops {
        out = merged(out, vec![line("剪贴", top, top + 5.0)], &[Script::Han]);
    }
    let got: Vec<f32> = out.iter().map(|l| l.area.top).collect();
    let mut sorted = got.clone();
    sorted.sort_by(f32::total_cmp);
    assert_eq!(got.len(), tops.len(), "no debería perderse ninguna línea");
    assert_eq!(
        got, sorted,
        "las líneas deberían quedar ordenadas por arriba"
    );
}

#[test]
fn no_lines_give_no_text() {
    assert_eq!(text_of(&[]), None);
    assert_eq!(text_of(&[line("   ", 0.0, 10.0)]), None);
}

#[test]
fn text_of_joins_latin_lines_with_a_space_and_cjk_lines_without() {
    let latin = vec![line("one", 0.0, 10.0), line("two", 10.0, 20.0)];
    assert_eq!(text_of(&latin).as_deref(), Some("one two"));
    let cjk = vec![line("剪贴", 0.0, 10.0), line("板", 10.0, 20.0)];
    assert_eq!(text_of(&cjk).as_deref(), Some("剪贴板"));
}

#[test]
fn closed_up_keeps_latin_spacing_and_removes_spaces_inside_cjk() {
    assert_eq!(closed_up("剪 贴 板 历史"), "剪贴板历史");
    assert_eq!(closed_up("Hola  mundo"), "Hola mundo");
    assert_eq!(closed_up("CoPanda 剪 贴 板"), "CoPanda 剪贴板");
    assert_eq!(closed_up("مرحبا بالعالم"), "مرحبا بالعالم");
    assert_eq!(closed_up("   "), "");
}

fn area(left: f32, top: f32, right: f32, bottom: f32) -> Area {
    Area {
        left,
        top,
        right,
        bottom,
    }
}

#[test]
fn boxes_that_share_half_of_the_smaller_one_overlap() {
    let a = area(10.0, 0.0, 20.0, 10.0);
    assert!(shared(&a, &a), "a box overlaps itself");
    assert!(shared(&a, &area(14.0, 0.0, 24.0, 10.0)));
    assert!(
        !shared(&a, &area(16.0, 0.0, 26.0, 10.0)),
        "less than half of the smaller box is not an overlap"
    );
}

#[test]
fn boxes_apart_do_not_overlap_whichever_way_they_are_apart() {
    let a = area(0.0, 0.0, 10.0, 10.0);
    assert!(!shared(&a, &area(20.0, 0.0, 30.0, 10.0)), "side by side");
    assert!(!shared(&a, &area(20.0, 20.0, 30.0, 30.0)), "on a diagonal");
}

#[test]
fn a_line_beside_another_at_the_same_height_goes_after_it() {
    let base = vec![Line {
        text: "left".into(),
        area: area(0.0, 0.0, 10.0, 10.0),
    }];
    let beside = Line {
        text: "剪贴".into(),
        area: area(20.0, 0.0, 30.0, 10.0),
    };
    let out = merged(base, vec![beside], &[Script::Han]);
    assert_eq!(texts(&out), ["left", "剪贴"]);
}

#[test]
fn an_overlapping_line_with_as_much_of_its_script_keeps_the_base() {
    let base = vec![line("剪贴", 20.0, 30.0)];
    let out = merged(base, vec![line("粘贴", 20.0, 30.0)], &[Script::Han]);
    assert_eq!(texts(&out), ["剪贴"]);
}
