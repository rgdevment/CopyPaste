use super::*;
use crate::tongues::{en, es, zh, zh_hant};
use slint::fontique_012::fontique::{CollectionOptions, QueryFamily, QueryStatus, SourceCache};

fn system() -> Collection {
    Collection::new(CollectionOptions {
        shared: false,
        system_fonts: true,
    })
}

fn found_here(collection: &mut Collection, reading: Reading) -> Vec<FamilyId> {
    families_for(reading)
        .iter()
        .filter_map(|name| collection.family_id(name))
        .collect()
}

fn covers(collection: &mut Collection, family: FamilyId, character: char) -> bool {
    let mut cache = SourceCache::default();
    let mut query = collection.query(&mut cache);
    query.set_families([QueryFamily::Id(family)]);
    let mut covered = false;
    query.matches_with(|font| {
        covered = font
            .charmap()
            .and_then(|map| map.map(character))
            .is_some_and(|glyph| glyph != 0);
        QueryStatus::Stop
    });
    covered
}

fn drawn_by(collection: &mut Collection, chain: &[FamilyId], character: char) -> Option<FamilyId> {
    chain
        .iter()
        .copied()
        .find(|family| covers(collection, *family, character))
}

#[test]
fn a_locale_names_the_reading_of_its_ideographs() {
    assert_eq!(reading_of("ja-JP"), Some(Reading::Japanese));
    assert_eq!(reading_of("ja"), Some(Reading::Japanese));
    assert_eq!(reading_of("ko-KR"), Some(Reading::Korean));
    assert_eq!(reading_of("zh-CN"), Some(Reading::Simplified));
    assert_eq!(reading_of("zh-Hans-SG"), Some(Reading::Simplified));
    assert_eq!(reading_of("zh"), Some(Reading::Simplified));
    assert_eq!(reading_of("zh-TW"), Some(Reading::Traditional));
    assert_eq!(reading_of("zh_HK"), Some(Reading::Traditional));
    assert_eq!(reading_of("ZH-mo"), Some(Reading::Traditional));
    assert_eq!(reading_of("zh-Hant"), Some(Reading::Traditional));
    assert_eq!(reading_of("zh-Hans-HK"), Some(Reading::Simplified));
    assert_eq!(reading_of("zh-Hant-CN"), Some(Reading::Traditional));
    assert_eq!(reading_of("yue-Hant-HK"), Some(Reading::Traditional));
    assert_eq!(reading_of("yue"), Some(Reading::Traditional));
    assert_eq!(reading_of("yue-Hans-CN"), Some(Reading::Simplified));
    assert_eq!(reading_of("es-ES"), None);
    assert_eq!(reading_of("en"), None);
    assert_eq!(reading_of("jam"), None);
    assert_eq!(reading_of(""), None);
}

#[test]
fn the_first_locale_that_reads_ideographs_leads() {
    assert_eq!(
        first_reading(["es-CL", "ja-JP", "zh-CN"]),
        Reading::Japanese
    );
    assert_eq!(first_reading(["ko-KR"]), Reading::Korean);
    assert_eq!(first_reading(["en-US", "zh-TW"]), Reading::Traditional);
    assert_eq!(first_reading(["es-ES", "en-US"]), Reading::Simplified);
    assert_eq!(first_reading([]), Reading::Simplified);
}

#[test]
fn every_reading_follows_the_one_that_leads() {
    assert_eq!(
        readings_from(Reading::Japanese).collect::<Vec<_>>(),
        [
            Reading::Japanese,
            Reading::Simplified,
            Reading::Traditional,
            Reading::Korean
        ]
    );
    assert_eq!(
        readings_from(Reading::Simplified).collect::<Vec<_>>(),
        READINGS
    );
}

#[test]
fn the_chain_starts_with_the_leading_families_and_keeps_the_system_choice() {
    let mut collection = system();
    let system_choice: Vec<FamilyId> = collection
        .fallback_families(FallbackKey::new(HAN, None))
        .collect();
    for reading in READINGS {
        let leading = found_here(&mut collection, reading);
        let chain = chain(&mut collection, reading);
        assert_eq!(chain[..leading.len()], leading[..]);
        assert!(system_choice.iter().all(|family| chain.contains(family)));
        let unique: std::collections::HashSet<_> = chain.iter().collect();
        assert_eq!(unique.len(), chain.len());
    }
}

#[test]
fn a_chinese_sentence_is_drawn_whole_by_one_simplified_font() {
    let mut collection = system();
    let Some(&simplified) = found_here(&mut collection, Reading::Simplified).first() else {
        return;
    };
    let chain = chain(&mut collection, Reading::Simplified);
    for character in "你好世界这是一段测试文本我们一起去公园散步吧链筛刚贴".chars()
    {
        assert_eq!(
            drawn_by(&mut collection, &chain, character),
            Some(simplified),
            "{character}"
        );
    }
}

#[test]
fn a_japanese_reader_keeps_a_japanese_font_and_still_gets_simplified_characters() {
    let mut collection = system();
    let Some(&japanese) = found_here(&mut collection, Reading::Japanese).first() else {
        return;
    };
    let chain = chain(&mut collection, Reading::Japanese);
    assert_eq!(drawn_by(&mut collection, &chain, '日'), Some(japanese));
    if found_here(&mut collection, Reading::Simplified).is_empty() {
        return;
    }
    for character in "这测试链筛刚们贴".chars() {
        assert!(
            drawn_by(&mut collection, &chain, character).is_some(),
            "{character}"
        );
    }
}

#[test]
fn a_chosen_chinese_script_sets_the_reading_whatever_the_system_speaks() {
    for locales in [vec!["en-US"], vec!["ja-JP"], vec!["ko-KR", "zh-TW"], vec![]] {
        assert_eq!(
            reading_for(zh(), locales.iter().copied()),
            Reading::Simplified,
            "{locales:?}"
        );
        assert_eq!(
            reading_for(zh_hant(), locales.iter().copied()),
            Reading::Traditional,
            "{locales:?}"
        );
    }
}

#[test]
fn spanish_and_english_readers_keep_the_reading_their_system_leads_with() {
    for language in [es(), en()] {
        assert_eq!(reading_for(language, ["ja-JP"]), Reading::Japanese);
        assert_eq!(reading_for(language, ["ko-KR"]), Reading::Korean);
        assert_eq!(
            reading_for(language, ["en-US", "zh-TW"]),
            Reading::Traditional
        );
        assert_eq!(reading_for(language, []), Reading::Simplified);
    }
}

#[cfg(not(target_os = "macos"))]
#[test]
fn steering_remembers_the_reading_that_leads() {
    let language = crate::say::current();
    steer(language);
    let locales = sys_locale::get_locales().collect::<Vec<_>>();
    let first = reading_for(language, locales.iter().map(String::as_str));
    assert_eq!(STEERED.load(Ordering::Relaxed), first as u8);
}
