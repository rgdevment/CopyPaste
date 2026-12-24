use super::*;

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
    assert_eq!(span_of("keep", 1), None);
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
fn every_kind_has_an_order_the_panel_reads_back_as_that_kind() {
    for kind in Kind::ALL {
        let order = order_for(kind);
        assert!(order.len() < 64, "«{order}» does not fit in a line");
        let key = ordered(&order).expect("understood");
        assert_eq!(span_of(key, 1), Some(Span::Kind(kind)));
    }
}

#[test]
fn a_kind_nobody_knows_is_no_order_and_no_span() {
    for said in [
        "empty kind",
        "empty kind ",
        "empty kind mail",
        "empty kind IP",
        "empty ip",
    ] {
        assert_eq!(ordered(said), None, "«{said}» is not an order");
    }
    assert_eq!(span_of("ip", 1), None);
    assert_eq!(span_of("kind mail", 1), None);
}

#[test]
fn a_numbered_order_gives_back_the_order_and_its_number() {
    let mut orders: Vec<String> = [
        "empty",
        "empty hour",
        "empty week",
        "empty month",
        "empty empty",
    ]
    .map(str::to_owned)
    .into();
    orders.extend(Kind::ALL.map(order_for));
    for order in orders {
        let said = numbered(&order, u64::MAX);
        assert!(said.len() < 64, "«{said}» does not fit in a line");
        assert_eq!(without_number(&said), (order.as_str(), Some(u64::MAX)));
    }
}

#[test]
fn what_carries_no_readable_number_is_left_whole() {
    for said in [
        "",
        "empty",
        "empty hour",
        "empty #",
        "empty #x",
        "empty #-1",
        "empty #18446744073709551616",
        "empty#3",
    ] {
        assert_eq!(without_number(said), (said, None), "«{said}»");
    }
}

#[test]
fn an_answer_is_read_back_as_the_number_and_how_it_ended() {
    for number in [0, 12, u64::MAX] {
        for done in [true, false] {
            assert_eq!(answered(&answer(number, done)), Some((number, done)));
        }
    }
}

#[test]
fn what_the_panel_says_about_other_things_is_no_answer() {
    for said in [
        "emptied 3",
        "emptying-done",
        "trouble unemptied",
        "emptying-done #x",
    ] {
        assert_eq!(answered(said), None, "«{said}» is not an answer");
    }
}
