use super::*;
use crate::tongues::{en, es, zh, zh_hant};

#[test]
fn every_text_of_the_sheet_says_something_in_both_tongues() {
    for english in [es(), en()] {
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
    assert_ne!(title(es()), title(en()));
    assert_ne!(warning(es()), warning(en()));
    assert_ne!(asks(es()), asks(en()));
    assert_ne!(failed(es()), failed(en()));
}

#[test]
fn the_title_is_the_question_and_the_warning_says_it_cannot_be_undone() {
    assert_eq!(title(es()), "¿BORRAR EL HISTORIAL?");
    assert_eq!(title(en()), "CLEAR THE HISTORY?");
    assert_eq!(warning(es()), "no se puede deshacer");
    assert_eq!(warning(en()), "it cannot be undone");
}

#[test]
fn the_footer_ask_and_the_complaint_name_the_history() {
    assert_eq!(asks(es()), "borrar el historial");
    assert_eq!(asks(en()), "clear the history");
    assert_eq!(failed(es()), "no se pudo vaciar el historial");
    assert_eq!(failed(en()), "the history could not be emptied");
}

#[test]
fn the_keys_of_the_two_answers_are_not_the_same() {
    assert_eq!(KEEP, "keep");
    assert_eq!(EMPTY, "empty");
    assert_ne!(KEEP, EMPTY);
}

fn loose() -> Loose {
    Loose {
        hour: 2,
        week: 5,
        month: 9,
        all: 12,
        pinned: 3,
    }
}

#[test]
fn cancel_is_the_first_row_so_enter_or_one_never_empties() {
    for english in [es(), en(), zh(), zh_hant()] {
        let sheet = rows(english, &loose());
        assert_eq!(sheet.len(), 5);
        assert_eq!(sheet[0].key.as_str(), KEEP);
        assert_ne!(sheet[0].key.as_str(), EMPTY);
    }
}

#[test]
fn the_rows_go_cancel_then_hour_week_month_then_everything() {
    let keys: Vec<String> = rows(en(), &loose())
        .iter()
        .map(|row| row.key.to_string())
        .collect();
    assert_eq!(keys, [KEEP, HOUR, WEEK, MONTH, EMPTY]);
}

#[test]
fn each_period_row_previews_how_many_it_reaches() {
    for english in [es(), en(), zh(), zh_hant()] {
        let sheet = rows(english, &loose());
        assert_eq!(sheet[1].preview.as_str(), reaching(english, 2));
        assert_eq!(sheet[2].preview.as_str(), reaching(english, 5));
        assert_eq!(sheet[3].preview.as_str(), reaching(english, 9));
    }
}

#[test]
fn everything_is_the_last_row_and_carries_what_it_will_reach() {
    for english in [es(), en(), zh(), zh_hant()] {
        let sheet = rows(english, &loose());
        assert_eq!(sheet[4].key.as_str(), EMPTY);
        assert_eq!(sheet[4].preview.as_str(), reach(english, 12, 3));
    }
}

#[test]
fn cancel_has_no_preview() {
    for english in [es(), en()] {
        assert!(rows(english, &loose())[0].preview.is_empty());
    }
}

#[test]
fn the_row_labels_follow_the_tongue() {
    let es = rows(es(), &loose());
    let en = rows(en(), &loose());
    let labels = |sheet: &[crate::FormRow]| {
        sheet
            .iter()
            .map(|row| row.label.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        labels(&es),
        [
            "Cancelar",
            "La última hora",
            "La última semana",
            "El último mes",
            "Todo"
        ]
    );
    assert_eq!(
        labels(&en),
        [
            "Cancel",
            "Last hour",
            "Last week",
            "Last month",
            "Everything"
        ]
    );
}

#[test]
fn reaching_tells_apart_none_one_and_many() {
    assert_eq!(reaching(en(), 0), "nothing to delete");
    assert_eq!(reaching(en(), 1), "deletes 1");
    assert_eq!(reaching(en(), 6), "deletes 6");
    assert_eq!(reaching(es(), 0), "nada que borrar");
    assert_eq!(reaching(es(), 6), "borra 6");
}

#[test]
fn cleared_says_how_many_went() {
    assert_eq!(cleared(en(), 0), "there was nothing to delete in that time");
    assert_eq!(cleared(en(), 1), "1 item deleted");
    assert_eq!(cleared(en(), 4), "4 items deleted");
    assert_eq!(cleared(es(), 0), "no había nada que borrar en ese tiempo");
    assert_eq!(cleared(es(), 1), "se borró 1 elemento");
    assert_eq!(cleared(es(), 4), "se borraron 4 elementos");
    assert_eq!(cleared(zh(), 0), "这段时间内没有可删除的内容");
    assert_eq!(cleared(zh(), 4), "已删除 4 条记录");
    assert_eq!(cleared(zh_hant(), 4), "已刪除 4 條紀錄");
}

#[test]
fn the_periods_become_cutoffs_counted_back_from_now() {
    let now = 10_000_000_000;
    assert_eq!(span_of(HOUR, now), Some(Span::Since(now - 3_600_000)));
    assert_eq!(span_of(WEEK, now), Some(Span::Since(now - 604_800_000)));
    assert_eq!(span_of(MONTH, now), Some(Span::Since(now - 2_592_000_000)));
    assert_eq!(span_of(EMPTY, now), Some(Span::All));
}

#[test]
fn keep_and_unknown_keys_are_no_span() {
    assert_eq!(span_of(KEEP, 1), None);
    assert_eq!(span_of("year", 1), None);
    assert_eq!(span_of("", 1), None);
    assert_eq!(span_of("HOUR", 1), None);
}

#[test]
fn orders_accept_the_five_forms() {
    assert_eq!(ordered("empty"), Some(EMPTY));
    assert_eq!(ordered("empty hour"), Some(HOUR));
    assert_eq!(ordered("empty week"), Some(WEEK));
    assert_eq!(ordered("empty month"), Some(MONTH));
    assert_eq!(ordered("empty empty"), Some(EMPTY));
}

#[test]
fn orders_refuse_everything_else() {
    for said in [
        "empty year",
        "emptyhour",
        "empty  hour",
        "emptied",
        "empty ",
        "empty hour ",
        " empty",
        "Empty",
        "hour",
        "",
        "keep",
    ] {
        assert_eq!(ordered(said), None, "«{said}» is not an order");
    }
}

#[test]
fn reach_in_spanish_tells_apart_none_one_and_many_pinned() {
    assert_eq!(reach(es(), 7, 0), "borra 7; no hay anclados");
    assert_eq!(reach(es(), 7, 1), "borra 7 y conserva 1 anclado");
    assert_eq!(reach(es(), 7, 4), "borra 7 y conserva 4 anclados");
}

#[test]
fn reach_in_english_tells_apart_none_and_some_pinned() {
    assert_eq!(reach(en(), 7, 0), "deletes 7; nothing is pinned");
    assert_eq!(reach(en(), 7, 1), "deletes 7 and keeps 1 pinned");
    assert_eq!(reach(en(), 7, 4), "deletes 7 and keeps 4 pinned");
}

#[test]
fn reach_with_nothing_loose_still_says_zero() {
    assert!(reach(es(), 0, 2).contains("borra 0"));
    assert!(reach(en(), 0, 2).contains("deletes 0"));
}

#[test]
fn reach_differs_between_the_tongues_for_every_pinned_count() {
    for pinned in [0, 1, 2] {
        assert_ne!(reach(es(), 5, pinned), reach(en(), 5, pinned));
    }
}

#[test]
fn done_in_spanish_tells_apart_none_one_and_many_pinned() {
    assert_eq!(done(es(), 0), "historial vacío");
    assert_eq!(done(es(), 1), "historial vacío · se queda 1 anclado");
    assert_eq!(done(es(), 5), "historial vacío · se quedan 5 anclados");
}

#[test]
fn done_in_english_tells_apart_none_one_and_many_pinned() {
    assert_eq!(done(en(), 0), "history emptied");
    assert_eq!(done(en(), 1), "history emptied · 1 pinned item stays");
    assert_eq!(done(en(), 5), "history emptied · 5 pinned items stay");
}

#[test]
fn done_differs_between_the_tongues_for_every_pinned_count() {
    for pinned in [0, 1, 2] {
        assert_ne!(done(es(), pinned), done(en(), pinned));
    }
}

#[test]
fn the_pinned_count_appears_in_the_text_when_there_are_several() {
    assert!(reach(es(), 3, 25).contains("25"));
    assert!(reach(en(), 3, 25).contains("25"));
    assert!(done(es(), 25).contains("25"));
    assert!(done(en(), 25).contains("25"));
}

#[test]
fn the_sheet_speaks_chinese_with_words_of_its_own() {
    let zh = zh();
    let en = en();
    assert_ne!(title(zh), title(en));
    assert_ne!(warning(zh), warning(en));
    assert_ne!(asks(zh), asks(en));
    assert_ne!(failed(zh), failed(en));
    assert_eq!(reach(zh, 7, 0), "删除 7 条记录，没有固定内容");
    assert_eq!(reach(zh, 7, 2), "删除 7 条记录，保留 2 条固定内容");
    assert_eq!(done(zh, 0), "历史记录已清空");
    assert_eq!(done(zh, 3), "历史记录已清空 · 保留 3 条固定内容");
    let asked = rows(
        zh,
        &Loose {
            hour: 1,
            week: 2,
            month: 3,
            all: 7,
            pinned: 2,
        },
    );
    assert_eq!(asked[0].label.as_str(), "取消");
    assert_eq!(asked[4].preview.as_str(), reach(zh, 7, 2));
    assert_eq!(asked[1].preview.as_str(), reaching(zh, 1));
}

#[test]
fn the_sheet_speaks_traditional_chinese_with_words_of_its_own() {
    let zh = zh_hant();
    let en = en();
    assert_ne!(title(zh), title(en));
    assert_ne!(warning(zh), warning(en));
    assert_ne!(asks(zh), asks(en));
    assert_ne!(failed(zh), failed(en));
    assert_eq!(reach(zh, 7, 0), "刪除 7 條紀錄，沒有固定內容");
    assert_eq!(reach(zh, 7, 2), "刪除 7 條紀錄，保留 2 條固定內容");
    assert_eq!(done(zh, 0), "歷史紀錄已清空");
    assert_eq!(done(zh, 3), "歷史紀錄已清空 · 保留 3 條固定內容");
    let asked = rows(
        zh,
        &Loose {
            hour: 1,
            week: 2,
            month: 3,
            all: 7,
            pinned: 2,
        },
    );
    assert_eq!(asked[0].label.as_str(), "取消");
    assert_eq!(asked[4].preview.as_str(), reach(zh, 7, 2));
    assert_eq!(asked[1].preview.as_str(), reaching(zh, 1));
}

fn periods() -> [(&'static str, i64); 4] {
    [(HOUR, 2), (WEEK, 5), (MONTH, 9), (EMPTY, 12)]
}

#[test]
fn reaches_reports_the_count_of_each_period_and_nothing_for_other_keys() {
    let loose = loose();
    for (key, count) in periods() {
        assert_eq!(reaches(&loose, key), Some(count), "{key}");
    }
    assert_eq!(reaches(&loose, KEEP), None);
    assert_eq!(reaches(&loose, "year"), None);
    assert_eq!(reaches(&loose, ""), None);
}

#[test]
fn the_confirm_sheet_has_cancel_first_then_only_the_chosen_period() {
    for (english, delete) in [
        (en(), "Delete"),
        (es(), "Borrar"),
        (zh(), "删除"),
        (zh_hant(), "刪除"),
    ] {
        for (key, count) in periods() {
            let sheet = sure_rows(english, &loose(), key);
            assert_eq!(sheet.len(), 2, "{key}");
            assert_eq!(sheet[0].key.as_str(), KEEP);
            assert_eq!(
                sheet[0].label.as_str(),
                rows(english, &loose())[0].label.as_str()
            );
            assert!(sheet[0].preview.is_empty());
            assert_eq!(sheet[1].key.as_str(), key);
            assert_eq!(sheet[1].label.as_str(), delete);
            let period = rows(english, &loose())
                .into_iter()
                .find(|row| row.key.as_str() == key)
                .expect("the period row");
            assert!(sheet[1].preview.contains(period.label.as_str()), "{key}");
            assert!(sheet[1].preview.contains(&count.to_string()), "{key}");
        }
    }
}

#[test]
fn the_confirm_sheet_labels_are_cancel_and_delete_in_the_two_main_tongues() {
    let en_sheet = sure_rows(en(), &loose(), HOUR);
    assert_eq!(en_sheet[0].label.as_str(), "Cancel");
    assert_eq!(en_sheet[1].label.as_str(), "Delete");
    let es_sheet = sure_rows(es(), &loose(), HOUR);
    assert_eq!(es_sheet[0].label.as_str(), "Cancelar");
    assert_eq!(es_sheet[1].label.as_str(), "Borrar");
}

#[test]
fn the_confirm_sheet_for_keep_or_an_unknown_key_only_offers_cancel() {
    for key in [KEEP, "year", "", "HOUR"] {
        let sheet = sure_rows(en(), &loose(), key);
        assert_eq!(sheet.len(), 1, "{key}");
        assert_eq!(sheet[0].key.as_str(), KEEP);
    }
}

#[test]
fn the_sure_title_asks_and_differs_between_the_tongues() {
    assert_eq!(sure_title(en()), "SURE?");
    assert_eq!(sure_title(es()), "¿SEGURO?");
    let all = [en(), es(), zh(), zh_hant()];
    for (at, one) in all.iter().enumerate() {
        assert!(!sure_title(*one).is_empty());
        assert_ne!(sure_title(*one), title(*one));
        for other in &all[at + 1..] {
            assert_ne!(sure_title(*one), sure_title(*other));
        }
    }
}

#[test]
fn sure_of_asks_only_when_the_period_reaches_something() {
    for key in [HOUR, WEEK, MONTH, EMPTY] {
        match sure_of(en(), &loose(), key) {
            Sure::Ask(rows) => assert_eq!(rows[1].key.as_str(), key),
            _ => panic!("{key} should ask"),
        }
    }
    assert!(matches!(sure_of(en(), &loose(), KEEP), Sure::Skip));
    assert!(matches!(sure_of(en(), &loose(), "never"), Sure::Skip));
}

#[test]
fn sure_of_says_so_when_nothing_is_reached() {
    let none = Loose {
        hour: 0,
        week: 0,
        month: 0,
        all: 0,
        pinned: 3,
    };
    for english in [es(), en()] {
        match sure_of(english, &none, HOUR) {
            Sure::Say(said) => assert_eq!(said, cleared(english, 0)),
            _ => panic!("an empty hour should only say so"),
        }
        match sure_of(english, &none, EMPTY) {
            Sure::Say(said) => assert_eq!(said, done(english, 3)),
            _ => panic!("an empty history should only say so"),
        }
    }
}
