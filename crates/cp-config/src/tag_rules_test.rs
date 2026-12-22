use super::*;
use crate::Config;

fn rule(tag: &str, how: Mode, text: &str) -> TagRule {
    TagRule {
        tag: tag.to_owned(),
        how,
        text: text.to_owned(),
    }
}

fn read(said: &str) -> Config {
    let dir = tempfile::tempdir().expect("a folder");
    let path = crate::at(dir.path());
    std::fs::write(&path, said).expect("written");
    crate::read(&path).expect("read")
}

#[test]
fn a_rule_keeps_a_clean_tag_and_a_trimmed_text() {
    let config = Config {
        tag_rules: vec![rule("  #mi proyecto ", Mode::Contains, "  factura \n")],
        ..Config::default()
    }
    .sane();
    assert_eq!(
        config.tag_rules,
        vec![rule("mi-proyecto", Mode::Contains, "factura")]
    );
    assert_eq!(config.own_tags, ["mi-proyecto"]);
}

#[test]
fn the_last_rule_of_a_tag_wins_whatever_its_case_or_accents() {
    let rules = tidied(vec![
        rule("Árbol", Mode::Contains, "one"),
        rule("casa", Mode::Contains, "two"),
        rule("#ARBOL", Mode::Regex, "three"),
    ]);
    assert_eq!(
        rules,
        vec![
            rule("casa", Mode::Contains, "two"),
            rule("ARBOL", Mode::Regex, "three"),
        ]
    );
}

#[test]
fn a_rule_without_a_name_or_a_text_is_dropped() {
    let rules = tidied(vec![
        rule("#", Mode::Contains, "one"),
        rule("casa", Mode::Contains, "   "),
    ]);
    assert!(rules.is_empty());
}

#[test]
fn a_tag_already_among_the_own_ones_is_not_listed_twice() {
    let config = Config {
        own_tags: vec!["Árbol".to_owned()],
        tag_rules: vec![rule("arbol", Mode::Contains, "x")],
        ..Config::default()
    }
    .sane();
    assert_eq!(config.own_tags, ["Árbol"]);
}

#[test]
fn renaming_the_own_tag_by_hand_brings_back_the_one_of_the_rule() {
    let config = read(
        "own-tags = [\"Invoices\"]\n[[tag-rules]]\ntag = \"Facturas\"\nhow = \"contains\"\ntext = \"FAC\"\n",
    );
    assert_eq!(config.own_tags, ["Invoices", "Facturas"]);
    assert_eq!(
        config.tag_rules,
        vec![rule("Facturas", Mode::Contains, "FAC")]
    );
}

#[test]
fn the_rules_cross_the_settings_file_and_back() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = crate::at(dir.path());
    let config = Config {
        tag_rules: vec![
            rule("casa", Mode::Contains, "casa"),
            rule("facturas", Mode::Regex, r"FAC-\d{4,}"),
        ],
        ..Config::default()
    };
    crate::write(&path, &config).expect("written");
    let said = std::fs::read_to_string(&path).expect("read");
    assert!(said.contains("[[tag-rules]]"), "{said}");
    assert!(said.contains("how = \"regex\""), "{said}");
    assert_eq!(
        crate::read(&path).expect("read").tag_rules,
        config.tag_rules
    );
}

#[test]
fn a_settings_file_from_before_the_tag_rules_reads_with_none() {
    assert!(read("theme = \"dark\"").tag_rules.is_empty());
}

#[test]
fn a_rule_that_cannot_be_read_is_written_back_as_it_was() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = crate::at(dir.path());
    std::fs::write(
        &path,
        "[[tag-rules]]\ntag = \"facturas\"\nhow = \"regex\"\ntext = \"FAC-(\"\n",
    )
    .expect("written");
    let mut config = crate::read(&path).expect("read");
    config.hides_when_left = false;
    crate::write(&path, &config).expect("written");
    let back = crate::read(&path).expect("read");
    assert_eq!(back.tag_rules, vec![rule("facturas", Mode::Regex, "FAC-(")]);
    assert_eq!(back.tag_rules[0].read().err(), Some(Unread::Broken));
}

#[test]
fn a_rule_of_an_unknown_mode_survives_another_setting_being_saved() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = crate::at(dir.path());
    std::fs::write(
        &path,
        "[[tag-rules]]\ntag = \"casa\"\nhow = \"regexp\"\ntext = \"ca.a\"\n",
    )
    .expect("written");
    let mut config = crate::read(&path).expect("read");
    assert_eq!(config.tag_rules[0].read().err(), Some(Unread::NoSuchMode));
    config.hides_when_left = false;
    crate::write(&path, &config).expect("written");
    let said = std::fs::read_to_string(&path).expect("read");
    assert!(said.contains("how = \"regexp\""), "{said}");
    let back = crate::read(&path).expect("read");
    assert_eq!(
        back.tag_rules,
        vec![rule("casa", Mode::Unknown("regexp".to_owned()), "ca.a")]
    );
}

#[test]
fn an_entry_that_makes_no_sense_is_skipped_and_the_rest_is_kept() {
    let config = read(concat!(
        "theme = \"dark\"\n",
        "[[tag-rules]]\ntag = \"sin-texto\"\nhow = \"contains\"\n",
        "[[tag-rules]]\nhow = \"contains\"\ntext = \"sin etiqueta\"\n",
        "[[tag-rules]]\ntag = \"numero\"\nhow = 3\ntext = \"x\"\n",
        "[[tag-rules]]\ntag = \"casa\"\nhow = \"contains\"\ntext = \"casa\"\n",
    ));
    assert_eq!(config.theme, crate::Theme::Dark);
    assert_eq!(config.tag_rules, vec![rule("casa", Mode::Contains, "casa")]);
}

#[test]
fn tag_rules_that_are_not_a_list_cost_no_other_setting() {
    for said in ["tag-rules = 3", "tag-rules = \"casa\""] {
        let config = read(&format!("theme = \"dark\"\n{said}\n"));
        assert_eq!(config.theme, crate::Theme::Dark, "{said}");
        assert!(config.tag_rules.is_empty(), "{said}");
    }
}
