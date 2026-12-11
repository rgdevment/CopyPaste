use super::*;

fn tags(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn supported() -> Vec<String> {
    tags(&[
        "en-US", "fr-FR", "it-IT", "de-DE", "es-ES", "pt-BR", "zh-Hans", "zh-Hant", "yue-Hans",
        "yue-Hant", "ko-KR", "ja-JP", "ru-RU", "uk-UA",
    ])
}

#[test]
fn an_exact_tag_matches_ignoring_case() {
    assert_eq!(matched("es-ES", &supported()).as_deref(), Some("es-ES"));
    assert_eq!(matched("ES-es", &supported()).as_deref(), Some("es-ES"));
}

#[test]
fn a_regional_tag_matches_the_language_that_is_supported() {
    assert_eq!(matched("es-CL", &supported()).as_deref(), Some("es-ES"));
    assert_eq!(matched("en-GB", &supported()).as_deref(), Some("en-US"));
    assert_eq!(matched("pt-PT", &supported()).as_deref(), Some("pt-BR"));
}

#[test]
fn chinese_matches_by_script_or_by_region() {
    assert_eq!(
        matched("zh-Hans-CN", &supported()).as_deref(),
        Some("zh-Hans")
    );
    assert_eq!(matched("zh-TW", &supported()).as_deref(), Some("zh-Hant"));
    assert_eq!(
        matched("zh-Hant-HK", &supported()).as_deref(),
        Some("zh-Hant")
    );
    assert_eq!(matched("zh-CN", &supported()).as_deref(), Some("zh-Hans"));
}

#[test]
fn an_unsupported_language_matches_nothing() {
    assert_eq!(matched("sw-KE", &supported()), None);
    assert_eq!(matched("", &supported()), None);
    assert_eq!(matched("es-ES", &[]), None);
}

#[test]
fn with_nothing_supported_one_pass_reads_with_no_languages() {
    let plan = passes(&tags(&["es-CL", "en-US"]), &[]);
    assert_eq!(plan.len(), 1);
    assert!(plan[0].languages.is_empty());
    assert_eq!(plan[0].own, NOT_CJK);
}

#[test]
fn a_spanish_user_reads_latin_first_and_then_chinese() {
    let plan = passes(&tags(&["es-CL"]), &supported());
    assert_eq!(plan.len(), 2, "debería haber una pasada latina y una china");
    assert_eq!(plan[0].languages, tags(&["es-ES"]));
    assert_eq!(plan[0].own, NOT_CJK);
    assert_eq!(plan[1].languages, tags(&["zh-Hans", "zh-Hant", "en-US"]));
    assert_eq!(plan[1].own, &[Script::Han]);
}

#[test]
fn a_chinese_user_gets_the_chinese_pass_first_and_only_once() {
    let plan = passes(&tags(&["zh-Hans-CN", "es-CL"]), &supported());
    assert_eq!(plan.len(), 2);
    assert_eq!(plan[0].languages, tags(&["zh-Hans", "en-US"]));
    assert_eq!(plan[0].own, &[Script::Han]);
    assert_eq!(plan[1].languages, tags(&["es-ES"]));
    let chinese = plan.iter().filter(|p| p.own == [Script::Han]).count();
    assert_eq!(chinese, 1, "no debería repetirse la pasada china");
}

#[test]
fn a_japanese_user_gets_its_own_pass_with_english_beside_it() {
    let plan = passes(&tags(&["ja-JP", "es-CL"]), &supported());
    assert_eq!(plan[0].languages, tags(&["ja-JP", "en-US"]));
    assert_eq!(plan[0].own, &[Script::Han, Script::Kana]);
    assert!(
        plan.iter().any(|p| p.own == [Script::Han]),
        "la pasada china debería seguir presente"
    );
}

#[test]
fn a_korean_user_gets_hangul_in_its_own_pass() {
    let plan = passes(&tags(&["ko-KR"]), &supported());
    assert_eq!(plan[0].languages, tags(&["ko-KR", "en-US"]));
    assert_eq!(plan[0].own, &[Script::Hangul, Script::Han]);
}

#[test]
fn english_is_not_repeated_when_it_is_already_preferred_beside_cjk() {
    let plan = passes(&tags(&["ja-JP", "en-US"]), &supported());
    let japanese = plan.iter().find(|p| p.own.contains(&Script::Kana)).unwrap();
    assert_eq!(japanese.languages, tags(&["ja-JP", "en-US"]));
}

#[test]
fn an_unsupported_preference_still_reads_chinese_and_never_nothing() {
    let plan = passes(&tags(&["sw-KE"]), &supported());
    assert_eq!(plan.len(), 1);
    assert_eq!(plan[0].languages, tags(&["zh-Hans", "zh-Hant", "en-US"]));
    assert_eq!(plan[0].own, &[Script::Han]);
}

#[test]
fn no_preference_still_reads_chinese() {
    let plan = passes(&[], &supported());
    assert!(!plan.is_empty());
    assert!(plan[0].languages.contains(&"zh-Hans".to_string()));
}

#[test]
fn without_chinese_or_english_support_a_pass_with_no_languages_is_the_fallback() {
    let plan = passes(&tags(&["sw-KE"]), &tags(&["fr-FR"]));
    assert_eq!(plan.len(), 1);
    assert!(plan[0].languages.is_empty());
    assert_eq!(plan[0].own, NOT_CJK);
}

#[test]
fn vision_reads_latin_and_chinese_on_the_same_image() {
    let png = include_bytes!("../fixtures/mixto-zh.png");
    let text = searchable_text(png).expect("Vision debería leer la imagen");
    assert!(
        text.contains("portapapeles"),
        "faltó el texto latino: {text}"
    );
    assert!(text.contains("剪贴板"), "faltó el texto chino: {text}");
}

#[test]
fn the_patience_for_a_reading_is_between_one_and_thirty_seconds() {
    assert!(
        PATIENCE >= std::time::Duration::from_secs(1),
        "demasiado corta"
    );
    assert!(
        PATIENCE <= std::time::Duration::from_secs(30),
        "demasiado larga"
    );
}
