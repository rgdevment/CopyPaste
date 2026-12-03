use super::*;

fn tree(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a folder");
    for (path, said) in files {
        let at = dir.path().join(path);
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("folders");
        std::fs::write(at, said).expect("written");
    }
    dir
}

const EN_META: (&str, &str) = ("en/meta.json", r#"{"name": "English"}"#);
const ES_META: (&str, &str) = ("es/meta.json", r#"{"name": "Español"}"#);
const EN_SAYS: (&str, &str) = (
    "en/shell/panel.json",
    r#"{"hello": "Hello {{who}}", "items_zero": "nothing", "items_one": "{{count}} item", "items_other": "{{count}} items"}"#,
);

fn problems_of(files: &[(&str, &str)]) -> Vec<String> {
    let dir = tree(files);
    match generate(dir.path()) {
        Ok(_) => Vec::new(),
        Err(problems) => problems.iter().map(|one| one.said.clone()).collect(),
    }
}

fn says(problems: &[String], part: &str) -> bool {
    problems.iter().any(|one| one.contains(part))
}

#[test]
fn the_locales_of_the_repository_make_words_without_a_problem() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales");
    let made = generate(&dir).expect("the shipped locales are sound");
    assert!(made.code.contains("pub mod words"));
    assert!(made.warnings.is_empty(), "{:?}", made.warnings);
}

#[test]
fn a_complete_language_makes_its_tables() {
    let dir = tree(&[
        EN_META,
        EN_SAYS,
        ES_META,
        (
            "es/shell/panel.json",
            r#"{"hello": "Hola {{who}}", "items_one": "{{count}} elemento", "items_other": "{{count}} elementos"}"#,
        ),
    ]);
    let made = generate(dir.path()).expect("sound");
    assert!(made.code.contains("pub const HELLO: crate::language::Text"));
    assert!(
        made.code
            .contains("pub const ITEMS: crate::language::Count")
    );
    assert!(made.code.contains("\"Hola {{who}}\""));
    assert!(made.warnings.is_empty(), "{:?}", made.warnings);
}

#[test]
fn a_language_without_english_to_measure_it_by_fails() {
    assert!(says(&problems_of(&[ES_META]), "no en folder"));
}

#[test]
fn a_file_english_has_and_this_one_lacks_fails() {
    let problems = problems_of(&[EN_META, EN_SAYS, ES_META, ("es/shell/other.json", "{}")]);
    assert!(says(&problems, "this file is missing"), "{problems:?}");
    assert!(says(&problems, "en has no such file"), "{problems:?}");
}

#[test]
fn invalid_json_says_where() {
    let problems = problems_of(&[
        EN_META,
        EN_SAYS,
        ES_META,
        ("es/shell/panel.json", "{\n  \"hello\": \n}"),
    ]);
    assert!(
        says(&problems, "invalid JSON at line 3, column 1"),
        "{problems:?}"
    );
}

#[test]
fn a_key_english_does_not_have_fails() {
    let problems = problems_of(&[
        EN_META,
        EN_SAYS,
        ES_META,
        ("es/shell/panel.json", r#"{"bye": "Adiós"}"#),
    ]);
    assert!(says(&problems, "«bye» is not a key in en"), "{problems:?}");
    let problems = problems_of(&[
        EN_META,
        EN_SAYS,
        ES_META,
        ("es/shell/panel.json", r#"{"hello_one": "Hola {{who}}"}"#),
    ]);
    assert!(
        says(&problems, "«hello_one» is not a key in en"),
        "{problems:?}"
    );
}

#[test]
fn a_variable_missing_or_extra_fails() {
    let problems = problems_of(&[
        EN_META,
        EN_SAYS,
        ES_META,
        ("es/shell/panel.json", r#"{"hello": "Hola"}"#),
    ]);
    assert!(
        says(&problems, "missing the variable {{who}}"),
        "{problems:?}"
    );
    let problems = problems_of(&[
        EN_META,
        EN_SAYS,
        ES_META,
        (
            "es/shell/panel.json",
            r#"{"hello": "Hola {{who}} {{when}}"}"#,
        ),
    ]);
    assert!(
        says(&problems, "a variable en lacks: {{when}}"),
        "{problems:?}"
    );
    let problems = problems_of(&[
        EN_META,
        EN_SAYS,
        ES_META,
        ("es/shell/panel.json", r#"{"items_one": "un elemento"}"#),
    ]);
    assert!(
        says(&problems, "«items_one» is missing the variable {{count}}"),
        "{problems:?}"
    );
}

#[test]
fn the_zero_form_may_leave_the_count_out() {
    let problems = problems_of(&[
        EN_META,
        EN_SAYS,
        ES_META,
        ("es/shell/panel.json", r#"{"items_zero": "nada"}"#),
    ]);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn a_language_without_a_name_fails() {
    let problems = problems_of(&[
        EN_META,
        EN_SAYS,
        ("es/meta.json", r#"{"name": " "}"#),
        ("es/shell/panel.json", "{}"),
    ]);
    assert!(
        says(&problems, "meta.name is missing or empty"),
        "{problems:?}"
    );
}

#[test]
fn a_folder_without_meta_is_not_a_language() {
    let problems = problems_of(&[EN_META, EN_SAYS, ("drafts/shell/panel.json", "{")]);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn a_nested_object_or_a_number_fails() {
    let problems = problems_of(&[
        EN_META,
        EN_SAYS,
        ES_META,
        (
            "es/shell/panel.json",
            r#"{"hello": {"x": "y"}, "items_other": 3}"#,
        ),
    ]);
    assert!(says(&problems, "«hello» nests an object"), "{problems:?}");
    assert!(
        says(&problems, "«items_other» is not a string"),
        "{problems:?}"
    );
}

#[test]
fn english_has_to_be_whole_and_well_named() {
    let problems = problems_of(&[
        EN_META,
        (
            "en/shell/panel.json",
            r#"{"items_one": "{{count}} item", "a": "x", "a_other": "y", "Bad": "z"}"#,
        ),
    ]);
    assert!(
        says(&problems, "«items» has no _other form"),
        "{problems:?}"
    );
    assert!(
        says(&problems, "«a» is both plain and counted"),
        "{problems:?}"
    );
    assert!(
        says(&problems, "«Bad» is not a camelCase key"),
        "{problems:?}"
    );
    let problems = problems_of(&[EN_META, ("en/shell/Panel.json", r#"{"a": "x"}"#)]);
    assert!(
        says(&problems, "lowercase letters and digits"),
        "{problems:?}"
    );
}

#[test]
fn a_search_word_for_two_kinds_fails() {
    let problems = problems_of(&[
        EN_META,
        (
            "en/shell/search.json",
            r#"{"image": "image", "video": "video"}"#,
        ),
        ES_META,
        (
            "es/shell/search.json",
            r#"{"image": "Imagen", "video": "imágen"}"#,
        ),
    ]);
    assert!(
        says(&problems, "«imagen» points to both «image» and «video»"),
        "{problems:?}"
    );
}

#[test]
fn a_group_size_that_is_not_a_number_of_two_or_more_fails() {
    for size in ["1", "mil", "-4"] {
        let problems = problems_of(&[
            EN_META,
            (
                "en/shell/numbers.json",
                &format!(r#"{{"groupSize": "{size}"}}"#),
            ),
        ]);
        assert!(
            says(&problems, "whole number of at least 2"),
            "{size}: {problems:?}"
        );
    }
}

#[test]
fn a_decimals_limit_that_is_not_a_number_of_one_or_more_fails() {
    for limit in ["0", "diez", "-1"] {
        let problems = problems_of(&[
            EN_META,
            (
                "en/shell/numbers.json",
                &format!(r#"{{"decimalsBelow": "{limit}"}}"#),
            ),
        ]);
        assert!(
            says(&problems, "whole number of at least 1"),
            "{limit}: {problems:?}"
        );
    }
}

#[test]
fn a_missing_key_only_warns_with_how_much_is_translated() {
    let dir = tree(&[
        EN_META,
        EN_SAYS,
        ES_META,
        ("es/shell/panel.json", r#"{"hello": "Hola {{who}}"}"#),
    ]);
    let made = generate(dir.path()).expect("a gap is not a failure");
    assert_eq!(made.warnings, ["es: 50% translated (1 missing)"]);
    assert!(made.code.contains("\"Hola {{who}}\""));
}

#[test]
fn a_regional_variant_may_say_nothing_and_leans_on_its_base() {
    let dir = tree(&[
        EN_META,
        EN_SAYS,
        ES_META,
        (
            "es/shell/panel.json",
            r#"{"hello": "Hola {{who}}", "items_other": "{{count}} elementos"}"#,
        ),
        ("es-CL/meta.json", r#"{"name": "Español (Chile)"}"#),
        ("es-CL/shell/panel.json", "{}"),
    ]);
    let made = generate(dir.path()).expect("sound");
    assert!(made.warnings.is_empty(), "{:?}", made.warnings);
    assert!(
        made.code
            .contains("pub(crate) const CHAINS: [&[u8]; 3] = [&[0], &[1, 0], &[2, 1, 0]];"),
        "{}",
        made.code
    );
}

#[test]
fn a_chain_never_borrows_from_a_sibling() {
    let codes = ["en", "zh-Hans", "zh-Hant"];
    assert_eq!(chain_of("zh-Hant", &codes), [2, 0]);
    assert_eq!(chain_of("en", &codes), [0]);
}

#[test]
fn names_turn_into_constants_and_variables_are_found() {
    assert_eq!(constant_of("groupSize"), "GROUP_SIZE");
    assert_eq!(constant_of("month12"), "MONTH12");
    assert_eq!(vars_of("{{a}} y {{b}} y {{a}} {{c"), ["a", "b"]);
    assert_eq!(folded(" Código "), "codigo");
}

#[test]
fn a_problem_names_its_file() {
    let problem = Problem {
        file: PathBuf::from("es/shell/panel.json"),
        said: "x".to_owned(),
    };
    assert_eq!(problem.to_string(), "es/shell/panel.json: x");
}

fn row_of(code: &str, at: usize) -> String {
    let (_, texts) = code.split_once("pub(crate) const TEXTS").expect("texts");
    let rows: Vec<&str> = texts
        .lines()
        .skip(1)
        .take_while(|line| line.starts_with("    ["))
        .collect();
    rows[at].trim().to_owned()
}

#[test]
fn a_missing_key_falls_to_the_base_then_to_english_and_never_to_a_sibling() {
    let dir = tree(&[
        EN_META,
        ("en/shell/panel.json", r#"{"a": "A", "b": "B"}"#),
        ES_META,
        ("es/shell/panel.json", r#"{"a": "Aes"}"#),
        ("es-CL/meta.json", r#"{"name": "Chile"}"#),
        ("es-CL/shell/panel.json", "{}"),
        ("zh-Hans/meta.json", r#"{"name": "Hans"}"#),
        (
            "zh-Hans/shell/panel.json",
            r#"{"a": "Ahans", "b": "Bhans"}"#,
        ),
        ("zh-Hant/meta.json", r#"{"name": "Hant"}"#),
        ("zh-Hant/shell/panel.json", r#"{"a": "Ahant"}"#),
    ]);
    let made = generate(dir.path()).expect("sound");
    assert_eq!(row_of(&made.code, 0), r#"["A", "B"],"#);
    assert_eq!(row_of(&made.code, 1), r#"["Aes", "B"],"#);
    assert_eq!(row_of(&made.code, 2), r#"["Aes", "B"],"#, "es-CL");
    assert_eq!(row_of(&made.code, 3), r#"["Ahans", "Bhans"],"#);
    assert_eq!(row_of(&made.code, 4), r#"["Ahant", "B"],"#, "zh-Hant");
}

#[test]
fn the_shipped_languages_have_the_files_keys_and_variables_of_english() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales");
    let read = |code: &str, file: &str| -> BTreeMap<String, String> {
        let text = std::fs::read_to_string(dir.join(code).join("shell").join(file)).expect("file");
        serde_json::from_str(&text).expect("flat strings")
    };
    let base = |key: &str| split(key).0.to_owned();
    let vars_by_base = |pairs: &BTreeMap<String, String>| {
        let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (key, said) in pairs {
            if split(key).1 == Some(ZERO) {
                continue;
            }
            let mut vars = vars_of(said);
            vars.sort();
            found.entry(base(key)).or_default().extend(vars);
        }
        for vars in found.values_mut() {
            vars.sort();
            vars.dedup();
        }
        found
    };
    let files = |code: &str| files_in(&dir.join(code).join("shell"));
    let reference = files(REFERENCE);
    for code in ["es", "zh-Hans", "zh-Hant"] {
        assert_eq!(files(code), reference, "{code}");
        for file in &reference {
            let file = format!("{file}.json");
            let (en, here) = (read(REFERENCE, &file), read(code, &file));
            for key in here.keys() {
                let known = en.keys().any(|one| {
                    split(one).0 == split(key).0 && split(one).1.is_some() == split(key).1.is_some()
                });
                assert!(known, "{code}/{file}: {key}");
            }
            let wanted = vars_by_base(&en);
            for (name, vars) in vars_by_base(&here) {
                assert_eq!(Some(&vars), wanted.get(&name), "{code}/{file}: {name}");
            }
        }
    }
}
