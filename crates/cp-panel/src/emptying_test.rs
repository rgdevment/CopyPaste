use super::*;

#[test]
fn every_text_of_the_sheet_says_something_in_both_tongues() {
    for english in [false, true] {
        for said in [
            title(english),
            warning(english),
            asks(english),
            failed(english),
        ] {
            assert!(!said.is_empty());
        }
    }
}

#[test]
fn each_text_of_the_sheet_differs_between_the_tongues() {
    assert_ne!(title(false), title(true));
    assert_ne!(warning(false), warning(true));
    assert_ne!(asks(false), asks(true));
    assert_ne!(failed(false), failed(true));
}

#[test]
fn the_title_is_the_question_and_the_warning_says_it_cannot_be_undone() {
    assert_eq!(title(false), "¿VACIAR EL HISTORIAL?");
    assert_eq!(title(true), "EMPTY THE HISTORY?");
    assert_eq!(warning(false), "no se puede deshacer");
    assert_eq!(warning(true), "it cannot be undone");
}

#[test]
fn the_footer_ask_and_the_complaint_name_the_history() {
    assert_eq!(asks(false), "vaciar el historial");
    assert_eq!(asks(true), "empty the history");
    assert_eq!(failed(false), "no se pudo vaciar el historial");
    assert_eq!(failed(true), "the history could not be emptied");
}

#[test]
fn the_keys_of_the_two_answers_are_not_the_same() {
    assert_eq!(KEEP, "keep");
    assert_eq!(EMPTY, "empty");
    assert_ne!(KEEP, EMPTY);
}

#[test]
fn cancel_is_the_first_row_so_enter_or_one_never_empties() {
    for english in [false, true] {
        let sheet = rows(english, 12, 3);
        assert_eq!(sheet.len(), 2);
        assert_eq!(sheet[0].key.as_str(), KEEP);
        assert_ne!(sheet[0].key.as_str(), EMPTY);
    }
}

#[test]
fn empty_is_the_second_row_and_carries_what_it_will_reach() {
    for english in [false, true] {
        let sheet = rows(english, 12, 3);
        assert_eq!(sheet[1].key.as_str(), EMPTY);
        assert_eq!(sheet[1].preview.as_str(), reach(english, 12, 3));
    }
}

#[test]
fn cancel_has_no_preview() {
    for english in [false, true] {
        assert!(rows(english, 12, 3)[0].preview.is_empty());
    }
}

#[test]
fn the_row_labels_follow_the_tongue() {
    let es = rows(false, 1, 0);
    let en = rows(true, 1, 0);
    assert_eq!(es[0].label.as_str(), "Cancelar");
    assert_eq!(es[1].label.as_str(), "Vaciar");
    assert_eq!(en[0].label.as_str(), "Cancel");
    assert_eq!(en[1].label.as_str(), "Empty");
}

#[test]
fn reach_in_spanish_tells_apart_none_one_and_many_pinned() {
    assert_eq!(reach(false, 7, 0), "borra 7; no hay anclados");
    assert_eq!(reach(false, 7, 1), "borra 7 y conserva 1 anclado");
    assert_eq!(reach(false, 7, 4), "borra 7 y conserva 4 anclados");
}

#[test]
fn reach_in_english_tells_apart_none_and_some_pinned() {
    assert_eq!(reach(true, 7, 0), "deletes 7; nothing is pinned");
    assert_eq!(reach(true, 7, 1), "deletes 7 and keeps 1 pinned");
    assert_eq!(reach(true, 7, 4), "deletes 7 and keeps 4 pinned");
}

#[test]
fn reach_with_nothing_loose_still_says_zero() {
    assert!(reach(false, 0, 2).contains("borra 0"));
    assert!(reach(true, 0, 2).contains("deletes 0"));
}

#[test]
fn reach_differs_between_the_tongues_for_every_pinned_count() {
    for pinned in [0, 1, 2] {
        assert_ne!(reach(false, 5, pinned), reach(true, 5, pinned));
    }
}

#[test]
fn done_in_spanish_tells_apart_none_one_and_many_pinned() {
    assert_eq!(done(false, 0), "historial vacío");
    assert_eq!(done(false, 1), "historial vacío · se queda 1 anclado");
    assert_eq!(done(false, 5), "historial vacío · se quedan 5 anclados");
}

#[test]
fn done_in_english_tells_apart_none_one_and_many_pinned() {
    assert_eq!(done(true, 0), "history emptied");
    assert_eq!(done(true, 1), "history emptied · 1 pinned item stays");
    assert_eq!(done(true, 5), "history emptied · 5 pinned items stay");
}

#[test]
fn done_differs_between_the_tongues_for_every_pinned_count() {
    for pinned in [0, 1, 2] {
        assert_ne!(done(false, pinned), done(true, pinned));
    }
}

#[test]
fn the_pinned_count_appears_in_the_text_when_there_are_several() {
    assert!(reach(false, 3, 25).contains("25"));
    assert!(reach(true, 3, 25).contains("25"));
    assert!(done(false, 25).contains("25"));
    assert!(done(true, 25).contains("25"));
}

#[test]
fn the_sheet_speaks_chinese_with_words_of_its_own() {
    let zh = Language::Chinese;
    let en = Language::English;
    assert_ne!(title(zh), title(en));
    assert_ne!(warning(zh), warning(en));
    assert_ne!(asks(zh), asks(en));
    assert_ne!(failed(zh), failed(en));
    assert_eq!(reach(zh, 7, 0), "删除 7 条记录，没有固定内容");
    assert_eq!(reach(zh, 7, 2), "删除 7 条记录，保留 2 条固定内容");
    assert_eq!(done(zh, 0), "历史记录已清空");
    assert_eq!(done(zh, 3), "历史记录已清空 · 保留 3 条固定内容");
    let asked = rows(zh, 7, 2);
    assert_eq!(asked[0].label.as_str(), "取消");
    assert_eq!(asked[1].label.as_str(), "清空");
    assert_eq!(asked[1].preview.as_str(), reach(zh, 7, 2));
}

#[test]
fn the_sheet_speaks_traditional_chinese_with_words_of_its_own() {
    let zh = Language::TraditionalChinese;
    let en = Language::English;
    assert_ne!(title(zh), title(en));
    assert_ne!(warning(zh), warning(en));
    assert_ne!(asks(zh), asks(en));
    assert_ne!(failed(zh), failed(en));
    assert_eq!(reach(zh, 7, 0), "刪除 7 條紀錄，沒有固定內容");
    assert_eq!(reach(zh, 7, 2), "刪除 7 條紀錄，保留 2 條固定內容");
    assert_eq!(done(zh, 0), "歷史紀錄已清空");
    assert_eq!(done(zh, 3), "歷史紀錄已清空 · 保留 3 條固定內容");
    let asked = rows(zh, 7, 2);
    assert_eq!(asked[0].label.as_str(), "取消");
    assert_eq!(asked[1].label.as_str(), "清空");
    assert_eq!(asked[1].preview.as_str(), reach(zh, 7, 2));
}
