use super::*;

fn contains(said: &str) -> Matcher {
    Matcher::read(How::Contains, said).expect("read")
}

fn regex(said: &str) -> Matcher {
    Matcher::read(How::Regex, said).expect("read")
}

fn refused(how: How, said: &str) -> Unread {
    match Matcher::read(how, said) {
        Ok(_) => panic!("{said:?} was read"),
        Err(why) => why,
    }
}

#[test]
fn contains_ignores_case_and_accents_both_ways() {
    assert!(contains("factura").matches("La FACTURA de hoy"));
    assert!(contains("FACTURA").matches("la factúra"));
    assert!(contains("árbol").matches("ARBOL"));
    assert!(!contains("factura").matches("fact ura"));
}

#[test]
fn a_regex_tells_case_and_accents_apart() {
    assert!(regex("Factura").matches("una Factura"));
    assert!(!regex("Factura").matches("una factura"));
    assert!(!regex("factura").matches("una factúra"));
    assert!(regex("(?i)factura").matches("FACTURA"));
    assert!(regex(r"FAC-\d{4,}").matches("ver FAC-12345"));
}

#[test]
fn what_is_looked_for_is_trimmed() {
    assert!(contains("  casa  ").matches("casa"));
    assert!(regex("  ^casa$  ").matches("casa"));
}

#[test]
fn nothing_to_look_for_is_empty() {
    for said in ["", "   ", "\n\t"] {
        assert_eq!(refused(How::Contains, said), Unread::Empty, "{said:?}");
        assert_eq!(refused(How::Regex, said), Unread::Empty, "{said:?}");
    }
    assert_eq!(refused(How::Contains, "\u{301}\u{308}"), Unread::Empty);
}

#[test]
fn an_expression_left_open_is_broken() {
    assert_eq!(refused(How::Regex, "FAC-("), Unread::Broken);
    assert_eq!(refused(How::Regex, "[a-"), Unread::Broken);
    assert!(contains("FAC-(").matches("fac-(1)"));
}

#[test]
fn looking_ahead_or_behind_is_said_as_such() {
    for said in ["(?=a)", "(?!a)", "(?<=a)", "(?<!a)"] {
        assert_eq!(refused(How::Regex, said), Unread::LooksAround, "{said}");
    }
}

#[test]
fn referring_back_to_a_group_is_said_as_such() {
    assert_eq!(refused(How::Regex, r"(a)\1"), Unread::RefersBack);
}

#[test]
fn a_text_past_the_room_is_too_big_and_one_that_fills_it_is_not() {
    let full = "ñ".repeat(TEXT_ROOM);
    assert!(contains(&full).matches(&full));
    let past = "ñ".repeat(TEXT_ROOM + 1);
    assert_eq!(refused(How::Contains, &past), Unread::TooBig);
    assert_eq!(refused(How::Regex, &past), Unread::TooBig);
}

#[test]
fn an_expression_that_compiles_too_large_or_nests_too_deep_is_too_big() {
    assert!(regex(r"\w{50}").matches(&"a".repeat(50)));
    assert_eq!(refused(How::Regex, r"\w{1000}"), Unread::TooBig);
    let nested = format!("{}a{}", "(".repeat(300), ")".repeat(300));
    assert_eq!(refused(How::Regex, &nested), Unread::TooBig);
}

#[test]
fn nothing_matches_an_item_without_text() {
    assert!(!regex("a*").matches(""));
    assert!(!regex("^$").matches(""));
    assert!(!contains("a").matches(""));
    assert!(regex("a*").matches("b"));
}

#[test]
fn every_reason_has_its_own_key() {
    let keys = [
        Unread::Empty,
        Unread::Broken,
        Unread::LooksAround,
        Unread::RefersBack,
        Unread::TooBig,
        Unread::NoSuchMode,
    ]
    .map(Unread::key);
    assert_eq!(
        keys,
        [
            "empty",
            "broken",
            "looks-around",
            "refers-back",
            "too-big",
            "no-such-mode"
        ]
    );
}
