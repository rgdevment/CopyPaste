use super::{
    EXCERPT_CHARS, Segment, Term, excerpt, fold, fold_mapped, has_units, holds, holds_inside,
    indexed_words, reaches_inside, searchable, segmented, terms_of,
};
use crate::stem::Language;

fn plain(text: &str) -> Segment {
    Segment {
        text: text.into(),
        matched: false,
    }
}

fn hit(text: &str) -> Segment {
    Segment {
        text: text.into(),
        matched: true,
    }
}

fn terms(words: &[&str]) -> Vec<Term> {
    words
        .iter()
        .map(|word| Term {
            text: (*word).to_owned(),
            ..Term::default()
        })
        .collect()
}

fn texts(query: &str) -> Vec<String> {
    terms_of(query).into_iter().map(|term| term.text).collect()
}

fn whole(word: &str) -> Term {
    Term {
        text: word.into(),
        whole: true,
        ..Term::default()
    }
}

#[test]
fn every_word_is_a_prefix_even_when_followed_by_a_space() {
    let wholes = |query| {
        terms_of(query)
            .into_iter()
            .map(|term| term.whole)
            .collect::<Vec<_>>()
    };
    assert_eq!(wholes("jira"), vec![false]);
    assert_eq!(wholes("jira "), vec![false]);
    assert_eq!(wholes("jira abr"), vec![false, false]);
    assert_eq!(wholes("jira !!"), vec![false]);
}

#[test]
fn a_whole_word_skips_links_paths_mail_and_longer_words() {
    let jira = [whole("jira")];
    assert!(!holds("https://jira.empresa.com/browse/AB-1", &jira));
    assert!(!holds("C:\\tools\\jira\\notes.txt", &jira));
    assert!(!holds("jira@empresa.com", &jira));
    assert!(!holds("las jiras del equipo", &jira));
    assert!(holds("abre el ticket en Jira mañana", &jira));
    assert!(holds("lo vimos en jira.", &jira));
    assert!(holds("(Jira) y ¿jira?", &jira));
    assert!(holds("jira", &jira));
}

#[test]
fn a_word_being_typed_still_finds_links_and_prefixes() {
    assert!(holds("https://jira.empresa.com", &terms(&["jir"])));
    assert!(holds("las jiras", &terms(&["jira"])));
}

#[test]
fn every_term_must_hold() {
    let both = [
        whole("jira"),
        Term {
            text: "abr".into(),
            ..Term::default()
        },
    ];
    assert!(holds("abrir jira hoy", &both));
    assert!(!holds("abrir jira.com", &both));
    assert!(!holds("jira hoy", &both));
}

#[test]
fn a_whole_word_marks_only_the_standalone_one() {
    let found = excerpt("ve jira.com o jira, da igual", &[whole("jira")], 100).expect("a hit");
    assert_eq!(
        found.segments,
        vec![plain("ve jira.com o "), hit("jira"), plain(", da igual")]
    );
}

#[test]
fn each_folded_char_remembers_where_it_came_from() {
    let folded = fold_mapped("Straße");
    assert_eq!(folded.chars.iter().collect::<String>(), "strasse");
    assert_eq!(
        folded.origin,
        vec![0, 1, 2, 3, 4, 4, 6],
        "the ß expands into two and takes two bytes: the origin is the byte"
    );
    let folded = fold_mapped("café");
    assert_eq!(folded.origin, vec![0, 1, 2, 3]);
    let folded = fold_mapped("ñu");
    assert_eq!(folded.origin, vec![0, 2]);
}

#[test]
fn the_excerpt_shows_the_text_as_copied_with_the_match_marked() {
    let found =
        excerpt("el café de la esquina", &terms(&["cafe"]), EXCERPT_CHARS).expect("matches");
    assert_eq!(
        found.segments,
        vec![plain("el "), hit("café"), plain(" de la esquina")],
        "searching drops the accent, but showing it keeps it"
    );
}

#[test]
fn a_prefix_marks_only_what_was_typed() {
    let found = excerpt("la esquina", &terms(&["esq"]), 100).expect("matches");
    assert_eq!(
        found.segments,
        vec![plain("la "), hit("esq"), plain("uina")]
    );
}

#[test]
fn three_letters_inside_another_word_are_not_a_match() {
    assert!(
        excerpt("encafetado", &terms(&["caf"]), 100).is_none(),
        "the index would not find it either: a fragment needs four letters"
    );
}

#[test]
fn four_letters_inside_another_word_mark_only_the_fragment() {
    let found = excerpt("encafetado", &terms(&["cafe"]), 100).expect("matches");
    assert_eq!(
        found.segments,
        vec![plain("en"), hit("cafe"), plain("tado")]
    );
}

#[test]
fn a_term_with_punctuation_matches_the_same_phrase_the_index_does() {
    let found =
        excerpt("Pedido AB-4417 entrega 12 marzo", &terms(&["ab-4417"]), 100).expect("matches");
    assert_eq!(
        found.segments,
        vec![plain("Pedido "), hit("AB-4417"), plain(" entrega 12 marzo")]
    );
}

#[test]
fn an_expanded_letter_is_marked_whole() {
    let found = excerpt("Straße Hauptbahnhof", &terms(&["strasse"]), 100).expect("matches");
    assert_eq!(found.segments, vec![hit("Straße"), plain(" Hauptbahnhof")]);
}

#[test]
fn overlapping_terms_become_one_mark() {
    let found = excerpt("un café", &terms(&["caf", "cafe"]), 100).expect("matches");
    assert_eq!(found.segments, vec![plain("un "), hit("café")]);
}

#[test]
fn every_term_that_matches_is_marked() {
    let found = excerpt("rojo verde azul", &terms(&["rojo", "azul"]), 100).expect("matches");
    assert_eq!(
        found.segments,
        vec![hit("rojo"), plain(" verde "), hit("azul")]
    );
}

#[test]
fn a_long_text_is_cut_around_the_first_match() {
    let text = format!("{}aguja{}", "paja ".repeat(100), " heno".repeat(100));
    let found = excerpt(&text, &terms(&["aguja"]), 60).expect("matches");
    let shown = found.plain();
    assert!(shown.starts_with('…') && shown.ends_with('…'), "{shown}");
    assert_eq!(
        shown.chars().count(),
        62,
        "sixty plus one ellipsis on each side"
    );
    assert!(
        found
            .segments
            .iter()
            .any(|one| one.matched && one.text == "aguja")
    );
    let before = shown.find("aguja").expect("is there");
    assert!(
        before < shown.len() / 2,
        "the match falls in the first third, not at the end of the window"
    );
}

#[test]
fn exactly_a_third_of_the_window_comes_before_the_match() {
    let found = excerpt("abcdefghij aguja", &terms(&["aguja"]), 9).expect("matches");
    assert_eq!(
        found.plain(),
        "…ij aguja",
        "three characters ahead, not one more"
    );
    let found = excerpt("ñññññ aguja", &terms(&["aguja"]), 9).expect("matches");
    assert_eq!(
        found.plain(),
        "…ññ aguja",
        "and the cut falls on a character boundary even though the one before it takes two bytes"
    );
}

#[test]
fn a_combining_mark_travels_with_the_word_it_marks() {
    let found = excerpt("cafe\u{301} rico", &terms(&["cafe"]), 100).expect("matches");
    assert_eq!(found.segments, vec![hit("cafe\u{301}"), plain(" rico")]);
}

#[test]
fn the_window_never_cuts_a_mark_or_a_skin_tone_from_its_base() {
    let text = format!("{} aguja x", "e\u{301}".repeat(30));
    let found = excerpt(&text, &terms(&["aguja"]), 9).expect("matches");
    let shown = found.plain();
    assert!(!shown.starts_with("…\u{301}"), "{shown:?}");
    let text = format!("{}aguja", "👍🏽".repeat(30));
    let found = excerpt(&text, &terms(&["aguja"]), 9).expect("matches");
    let shown = found.plain();
    assert!(!shown.starts_with("…🏽"), "{shown:?}");
}

#[test]
fn a_match_at_the_very_end_only_needs_the_leading_ellipsis() {
    let text = format!("{}fin", "x ".repeat(200));
    let found = excerpt(&text, &terms(&["fin"]), 40).expect("matches");
    let shown = found.plain();
    assert!(shown.starts_with('…'));
    assert!(shown.ends_with("fin"), "{shown}");
}

#[test]
fn a_match_at_the_start_only_needs_the_trailing_ellipsis() {
    let text = format!("inicio{}", " x".repeat(200));
    let found = excerpt(&text, &terms(&["inicio"]), 40).expect("matches");
    let shown = found.plain();
    assert!(shown.starts_with("inicio"), "{shown}");
    assert!(shown.ends_with('…'));
}

#[test]
fn a_short_text_comes_back_whole() {
    let found = excerpt("nota corta", &terms(&["nota"]), EXCERPT_CHARS).expect("matches");
    assert_eq!(found.plain(), "nota corta");
}

#[test]
fn a_second_match_past_the_window_does_not_stretch_it() {
    let text = format!("aguja {}aguja", "paja ".repeat(100));
    let found = excerpt(&text, &terms(&["aguja"]), 30).expect("matches");
    assert_eq!(found.segments.iter().filter(|one| one.matched).count(), 1);
    assert!(found.plain().chars().count() <= 31);
}

#[test]
fn nothing_to_look_for_is_nothing_found() {
    assert!(excerpt("algo", &[], 100).is_none());
    assert!(excerpt("", &terms(&["algo"]), 100).is_none());
    assert!(excerpt("otra cosa", &terms(&["algo"]), 100).is_none());
    assert!(excerpt("otra cosa", &terms(&["!!!"]), 100).is_none());
}

#[test]
fn the_terms_are_the_words_the_index_would_look_for() {
    assert_eq!(texts("Café  AB-4417 ... !!"), vec!["cafe", "ab-4417"]);
    assert!(terms_of("   ").is_empty());
    assert!(terms_of("!!! ...").is_empty());
}

#[test]
fn every_ligature_in_the_table_is_expanded() {
    for (given, expected) in [
        ("ß", "ss"),
        ("æ", "ae"),
        ("Æ", "ae"),
        ("œ", "oe"),
        ("Œ", "oe"),
        ("ø", "o"),
        ("Ø", "o"),
        ("ł", "l"),
        ("Ł", "l"),
        ("đ", "d"),
        ("Đ", "d"),
        ("þ", "th"),
        ("Þ", "th"),
    ] {
        assert_eq!(fold(given), expected, "«{given}» did not expand correctly");
    }
}

#[test]
fn combining_marks_disappear_whatever_the_script() {
    assert_eq!(fold("ñ"), "n");
    assert_eq!(fold("ç"), "c");
    assert_eq!(fold("ü"), "u");
    assert_eq!(fold("å"), "a");
    assert_eq!(fold("ĉ"), "c");
    assert_eq!(fold("ṩ"), "s");
}

#[test]
fn what_has_nothing_to_fold_comes_out_as_it_went_in() {
    assert_eq!(fold(""), "");
    assert_eq!(fold("plain ascii"), "plain ascii");
    assert_eq!(fold("日本語"), "日本語");
    assert_eq!(fold("123 !?"), "123 !?");
}

#[test]
fn folding_twice_changes_nothing() {
    for text in ["Straße", "encyclopædia", "Łódź", "café", "ÞÓRR"] {
        let once = fold(text);
        assert_eq!(fold(&once), once, "«{text}» was not stable");
    }
}

#[test]
fn folds_both_sides_of_the_index() {
    assert_eq!(fold("Straße"), "strasse");
    assert_eq!(fold("encyclopædia"), "encyclopaedia");
    assert_eq!(fold("Łódź"), "lodz");
    assert_eq!(fold("el café"), "el cafe");
}

#[test]
fn the_capital_eszett_does_not_fold_like_its_lowercase_twin() {
    assert_eq!(fold("ß"), "ss");
    assert_ne!(
        fold("ẞ"),
        "ss",
        "U+1E9E, the capital ß used in all-caps German text, only lowercases to ß \
         instead of expanding to ss, so STRASSE written with it would not be found \
         by searching straße"
    );
    assert_eq!(fold("ẞ"), "ß");
}

#[test]
fn the_turkish_dotted_capital_i_folds_like_a_plain_i_but_the_dotless_one_does_not() {
    assert_eq!(
        fold("İ"),
        "i",
        "the dot above decomposes away as a combining mark, leaving a plain i"
    );
    assert_eq!(fold("İ"), fold("I"));
    assert_ne!(
        fold("ı"),
        "i",
        "the dotless lowercase i has no decomposition and is a different letter, so it is \
         never folded onto an ascii i"
    );
}

#[test]
fn nfc_and_nfd_spellings_of_the_same_letter_fold_the_same() {
    let nfc = "caf\u{00e9}";
    let nfd = "cafe\u{0301}";
    assert_ne!(nfc.as_bytes(), nfd.as_bytes(), "different bytes going in");
    assert_eq!(fold(nfc), fold(nfd), "the same folded result coming out");
}

#[test]
fn terms_of_an_empty_or_symbol_only_query_is_empty() {
    assert!(terms_of("").is_empty());
    assert!(terms_of("   ").is_empty());
    assert!(terms_of("!?#").is_empty());
}

#[test]
fn a_leading_dash_stays_glued_to_its_word() {
    assert_eq!(texts("gato -perro"), vec!["gato", "-perro"]);
}

#[test]
fn quotes_are_not_a_token_boundary() {
    assert_eq!(texts("\"hola mundo\""), vec!["\"hola", "mundo\""]);
}

#[test]
fn a_term_longer_than_the_text_finds_nothing_and_does_not_panic() {
    assert_eq!(excerpt("ab", &terms(&["abcdef"]), 100), None);
}

#[test]
fn a_width_of_zero_still_shows_something() {
    let found = excerpt("a match in here", &terms(&["match"]), 0).expect("a hit");
    assert!(found.segments.iter().any(|one| one.matched));
}

#[test]
fn a_guessed_spelling_is_marked_and_found_like_the_typed_one() {
    let guessed = [Term {
        text: "cormanillo".into(),
        whole: true,
        alike: vec!["cormanilo".into()],
        ..Term::default()
    }];
    assert!(holds("si es desde Porter sera cormanilo", &guessed));
    let found = excerpt("sera cormanilo.", &guessed, 100).expect("a hit");
    assert_eq!(
        found.segments,
        vec![plain("sera "), hit("cormanilo"), plain(".")]
    );
}

#[test]
fn segmenting_twice_gives_what_segmenting_once_gave() {
    for text in [
        "这是加粗文本",
        "api接口 data",
        "テ\u{3099}ータ",
        "회의는 길었다",
        "plain words",
        "",
    ] {
        let once = segmented(&fold(text));
        assert_eq!(segmented(&once), once, "{text}");
    }
}

#[test]
fn every_unit_gets_a_space_around_it_and_the_ends_get_none() {
    assert_eq!(segmented("这是加粗"), "这 是 加 粗");
    assert_eq!(segmented("粗"), "粗");
    assert_eq!(segmented("粗体 x"), "粗 体 x");
    assert_eq!(segmented("x 粗体"), "x 粗 体");
}

#[test]
fn latin_stuck_to_cjk_is_split_from_it() {
    assert_eq!(segmented("api接口"), "api 接 口");
    assert_eq!(segmented("接口api"), "接 口 api");
}

#[test]
fn a_voiced_mark_from_the_fold_is_recomposed_with_its_kana() {
    let found = searchable("データ");
    assert!(found.contains('デ'), "{found:?}");
    assert!(!found.contains('テ'), "{found:?}");
    assert!(!found.contains('\u{3099}'), "{found:?}");
    assert_eq!(found, "デ ー タ");
}

#[test]
fn a_decomposed_voiced_mark_stays_with_its_kana_in_one_unit() {
    assert_eq!(segmented("テ\u{3099}ータ"), "デ ー タ");
    assert_eq!(segmented("ハ\u{309A}"), "パ");
}

#[test]
fn a_hangul_syllable_is_one_unit_kept_as_its_jamo() {
    assert_eq!(
        searchable("회의는"),
        "\u{1112}\u{116C} \u{110B}\u{1174} \u{1102}\u{1173}\u{11AB}"
    );
    assert_eq!(segmented("휜"), "\u{1112}\u{1171}\u{11AB}");
    assert_eq!(segmented(&searchable("회의는")), searchable("회의는"));
}

#[test]
fn a_hangul_syllable_still_being_typed_marks_the_one_it_grows_into() {
    let found = excerpt("한국어 자료", &terms_of("하"), 100).expect("matches");
    let marked: Vec<&str> = found
        .segments
        .iter()
        .filter(|one| one.matched)
        .map(|one| one.text.as_str())
        .collect();
    assert_eq!(marked, vec!["한"]);
}

#[test]
fn text_without_cjk_is_left_exactly_as_it_was() {
    for text in ["hello world", r"ab-4417 c:\a\b", "  two  spaces ", "café"] {
        assert_eq!(segmented(text), text);
        assert!(!has_units(text));
    }
    assert!(has_units("api接口"));
}

#[test]
fn a_unit_in_the_middle_of_a_phrase_is_marked_alone() {
    let found = excerpt("这是加粗文本，这是斜体文本", &terms(&["粗"]), 100).expect("matches");
    assert_eq!(
        found.segments,
        vec![plain("这是加"), hit("粗"), plain("文本，这是斜体文本")]
    );
}

#[test]
fn two_units_in_a_row_are_marked_as_one_fragment() {
    let found = excerpt("这是加粗文本，这是斜体文本", &terms(&["斜体"]), 100).expect("matches");
    assert_eq!(
        found.segments,
        vec![plain("这是加粗文本，这是"), hit("斜体"), plain("文本")]
    );
}

#[test]
fn a_hangul_syllable_is_marked_inside_the_word_that_holds_it() {
    let found = excerpt("회의는 길었다", &terms_of("의"), 100).expect("matches");
    assert_eq!(
        found.segments,
        vec![plain("회"), hit("의"), plain("는 길었다")]
    );
}

#[test]
fn a_kana_without_the_voiced_mark_does_not_mark_the_one_with_it() {
    assert!(excerpt("デスト", &terms_of("テ"), 100).is_none());
    let found = excerpt("テスト", &terms_of("テ"), 100).expect("matches");
    assert_eq!(found.segments, vec![hit("テ"), plain("スト")]);
}

#[test]
fn a_latin_word_before_cjk_is_still_marked_as_a_prefix() {
    let found = excerpt("api接口 cafe", &terms(&["ap", "caf"]), 100).expect("matches");
    assert_eq!(
        found.segments,
        vec![hit("ap"), plain("i接口 "), hit("caf"), plain("e")]
    );
}

fn marked(text: &str, query: &str) -> Vec<String> {
    excerpt(text, &terms_of(query), 100)
        .expect("a hit")
        .segments
        .into_iter()
        .filter(|one| one.matched)
        .map(|one| one.text)
        .collect()
}

#[test]
fn a_query_word_carries_its_stems_in_both_languages_keeping_the_accents() {
    let terms = terms_of("enviaré");
    let spanish: Vec<&str> = terms[0].stems_in(Language::Spanish).collect();
    assert_eq!(spanish, ["envi", "enviar"]);
    assert_eq!(terms[0].text, "enviare");
    assert!(terms[0].stems_in(Language::English).next().is_some());
}

#[test]
fn a_query_word_too_short_or_not_made_of_letters_carries_no_stems() {
    for query in ["ab", "abc1", "粗", "1234", "it's"] {
        assert!(terms_of(query)[0].stems.is_empty(), "{query}");
    }
}

#[test]
fn a_token_that_splits_into_several_words_carries_no_stems() {
    let terms = terms_of("copying,pasting");
    assert!(terms.iter().all(|term| term.stems.is_empty()));
}

#[test]
fn only_in_keeps_the_stems_of_the_languages_given() {
    let term = &terms_of("copying")[0];
    let english = term.only_in(&[Language::English]);
    assert!(english.stems_in(Language::Spanish).next().is_none());
    assert_eq!(english.text, term.text);
    assert!(term.only_in(&[]).stems.is_empty());
}

#[test]
fn a_word_with_the_same_stem_as_the_query_is_marked() {
    assert_eq!(marked("I copied it yesterday", "copying"), ["copied"]);
}

#[test]
fn spanish_words_with_the_stem_of_the_query_are_marked_with_their_accents() {
    assert_eq!(
        marked("te envío el archivo, luego nos enviamos más", "enviaré"),
        ["envío", "enviamos"]
    );
}

#[test]
fn a_decomposed_word_is_marked_whole_by_its_stem() {
    let text = "los nin\u{303}os juegan";
    assert_eq!(marked(text, "niñas"), ["nin\u{303}os"]);
}

#[test]
fn a_word_matching_only_by_stem_is_not_marked_once_that_language_is_dropped() {
    let term = terms_of("copying").remove(0);
    let english_only = term.only_in(&[Language::English]);
    assert!(excerpt("I copied it", &[english_only], 100).is_some());
    let spanish_only = term.only_in(&[Language::Spanish]);
    assert!(excerpt("I copied it", &[spanish_only], 100).is_none());
    assert!(excerpt("I copied it", &[term.only_in(&[])], 100).is_none());
}

#[test]
fn a_whole_word_marks_no_stem_neighbours() {
    let mut term = terms_of("copying").remove(0);
    term.whole = true;
    assert!(excerpt("I copied it", &[term], 100).is_none());
}

#[test]
fn several_occurrences_inside_one_word_are_all_marked() {
    assert_eq!(
        marked("xpastezpasteypaste", "paste"),
        ["paste", "paste", "paste"]
    );
}

#[test]
fn an_overlapping_repeat_inside_a_word_is_marked_once_without_overlap() {
    assert_eq!(marked("baaaaa", "aaaa"), ["aaaa"]);
}

#[test]
fn a_fragment_at_the_start_of_a_word_is_still_a_prefix_match() {
    assert_eq!(marked("pasted note", "past"), ["pasted"]);
    assert!(holds("pasted note", &terms_of("past")));
}

#[test]
fn a_whole_term_never_matches_inside_a_word() {
    assert!(excerpt("copypaste", &[whole("paste")], 100).is_none());
    assert!(!holds("copypaste", &[whole("paste")]));
}

#[test]
fn a_chinese_fragment_does_not_reach_inside_and_a_mixed_word_holds_none() {
    assert!(!reaches_inside(&terms_of("世界文字")[0]));
    assert!(!holds_inside("copy粘贴paste"));
    assert!(holds_inside("copypaste"));
    assert!(holds_inside("paste"));
    assert!(!holds_inside("past"));
}

#[test]
fn only_four_or_more_plain_characters_reach_inside() {
    assert!(reaches_inside(&terms_of("paste")[0]));
    assert!(reaches_inside(&terms_of("past")[0]));
    assert!(!reaches_inside(&terms_of("pas")[0]));
    assert!(!reaches_inside(&whole("paste")));
}

#[test]
fn indexed_words_split_on_punctuation_like_the_index_does() {
    let words: Vec<&str> = indexed_words("it's co-py,paste_x 42").collect();
    assert_eq!(words, ["it", "s", "co", "py", "paste", "x", "42"]);
}

#[test]
fn indexed_words_split_at_combining_marks_and_keep_private_use_inside_a_word() {
    let words: Vec<&str> = indexed_words("nin\u{303}os a\u{E000}b ...").collect();
    assert_eq!(words, ["nin", "os", "a\u{E000}b"]);
}

#[test]
fn a_word_with_a_combining_mark_neither_reaches_nor_holds_inside() {
    assert!(!holds_inside("nin\u{303}osabc"));
    let marked = Term {
        text: "nin\u{303}os".into(),
        ..Term::default()
    };
    assert!(!reaches_inside(&marked));
}

#[test]
fn a_term_goes_inside_with_fragments_or_when_it_is_wide() {
    let with = |inside: &[&str], inside_wide: bool| Term {
        text: "paste".into(),
        inside: inside.iter().map(|one| (*one).to_owned()).collect(),
        inside_wide,
        ..Term::default()
    };
    assert!(!with(&[], false).goes_inside());
    assert!(with(&["paste"], false).goes_inside());
    assert!(with(&[], true).goes_inside());
    assert!(with(&["paste"], true).goes_inside());
}

#[test]
fn a_word_with_punctuation_inside_holds_no_fragments() {
    assert!(!holds_inside("copy-paste"));
    assert!(!holds_inside("copy.paste"));
}

#[test]
fn a_three_letter_word_is_marked_by_its_stem() {
    assert_eq!(marked("a run", "runs"), ["run"]);
}

#[test]
fn a_single_letter_that_opens_the_stem_is_passed_over() {
    assert_eq!(marked("a r runs", "runs"), ["runs"]);
}
