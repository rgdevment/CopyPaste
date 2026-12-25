use super::*;

struct Pair {
    public: String,
    secret: minisign::SecretKey,
    key: minisign::PublicKey,
}

fn a_pair() -> Pair {
    let pair = minisign::KeyPair::generate_unencrypted_keypair(minisign::KeyAlgorithm::SlhDsa)
        .expect("a key pair");
    Pair {
        public: pair.pk.to_base64(),
        secret: pair.sk,
        key: pair.pk,
    }
}

fn signed(pair: &Pair, said: &[u8], comment: &str) -> Vec<u8> {
    minisign::sign(Some(&pair.key), &pair.secret, said, Some(comment), None)
        .expect("signs")
        .to_string()
        .into_bytes()
}

const GOOD: &str = "file:release-manifest.json copanda feed 3.5.0";
const NAME: &str = "release-manifest.json";

fn many(count: usize) -> Vec<String> {
    (0..count)
        .map(|one| format!("https://mirror{one}.example.org/x/"))
        .collect()
}

#[test]
fn a_file_signed_by_the_key_for_its_own_name_and_app_is_believed() {
    let pair = a_pair();
    let said = b"{\"version\":\"3.5.0\"}";
    let signature = signed(&pair, said, GOOD);
    assert!(signed_as(said, &signature, &[&pair.public], NAME));
}

#[test]
fn the_spare_key_vouches_as_well_as_the_primary() {
    let primary = a_pair();
    let spare = a_pair();
    let said = b"{}";
    let signature = signed(&spare, said, GOOD);
    assert!(signed_as(
        said,
        &signature,
        &[&primary.public, &spare.public],
        NAME
    ));
}

#[test]
fn a_file_signed_by_another_key_is_not_believed() {
    let ours = a_pair();
    let theirs = a_pair();
    let said = b"{}";
    let signature = signed(&theirs, said, GOOD);
    assert!(!signed_as(said, &signature, &[&ours.public], NAME));
}

#[test]
fn a_signature_made_for_another_file_does_not_do_for_this_one() {
    let pair = a_pair();
    let said = b"{}";
    let signature = signed(&pair, said, "file:latest.json copanda feed 3.5.0");
    assert!(!signed_as(said, &signature, &[&pair.public], NAME));
}

#[test]
fn a_file_named_like_this_one_only_in_part_is_not_this_one() {
    let pair = a_pair();
    let said = b"{}";
    let signature = signed(&pair, said, "file:release-manifest.json.old copanda feed");
    assert!(!signed_as(said, &signature, &[&pair.public], NAME));
}

#[test]
fn a_signature_made_for_another_app_is_not_believed() {
    let pair = a_pair();
    let said = b"{}";
    let signature = signed(&pair, said, "file:latest.json tisty feed 1.0");
    assert!(!signed_as(said, &signature, &[&pair.public], "latest.json"));
}

#[test]
fn the_app_name_must_be_a_word_of_its_own() {
    let pair = a_pair();
    let said = b"{}";
    let signature = signed(&pair, said, "file:latest.json notcopanda feed 1.0");
    assert!(!signed_as(said, &signature, &[&pair.public], "latest.json"));
}

#[test]
fn a_file_changed_after_it_was_signed_is_not_believed() {
    let pair = a_pair();
    let signature = signed(&pair, b"{\"version\":\"3.5.0\"}", GOOD);
    assert!(!signed_as(
        b"{\"version\":\"9.9.9\"}",
        &signature,
        &[&pair.public],
        NAME
    ));
}

#[test]
fn a_signature_that_is_not_text_or_not_a_signature_is_not_believed() {
    let pair = a_pair();
    let keys = [pair.public.as_str()];
    assert!(!signed_as(b"{}", &[0xff, 0xfe, 0x00, 0x80], &keys, NAME));
    assert!(!signed_as(b"{}", b"not a signature at all", &keys, NAME));
    assert!(!signed_as(b"{}", b"", &keys, NAME));
}

#[test]
fn without_keys_nothing_is_believed() {
    let pair = a_pair();
    let said = b"{}";
    let signature = signed(&pair, said, GOOD);
    assert!(!signed_as(said, &signature, &[], NAME));
    assert!(!signed_as(said, &signature, &["not a key", ""], NAME));
}

#[test]
fn a_key_that_is_not_one_is_skipped_and_the_others_still_count() {
    let pair = a_pair();
    let said = b"{}";
    let signature = signed(&pair, said, GOOD);
    assert!(signed_as(
        said,
        &signature,
        &["garbage", &pair.public],
        NAME
    ));
}

#[test]
fn the_keys_carried_are_trimmed_and_the_empty_ones_dropped() {
    assert_eq!(
        carried(Some("  RWAA  "), Some("RWBB")),
        vec!["RWAA", "RWBB"]
    );
    assert_eq!(carried(Some("   "), Some("")), Vec::<&str>::new());
    assert_eq!(carried(None, Some("RWBB")), vec!["RWBB"]);
    assert_eq!(carried(Some("RWAA"), None), vec!["RWAA"]);
    assert!(carried(None, None).is_empty());
}

#[test]
fn a_base_gets_its_trailing_slash_and_only_https_is_kept() {
    assert_eq!(
        base("https://mirror.example.org/copanda").as_deref(),
        Some("https://mirror.example.org/copanda/")
    );
    assert_eq!(
        base("  https://mirror.example.org/copanda/  ").as_deref(),
        Some("https://mirror.example.org/copanda/")
    );
    assert_eq!(
        base("https://mirror.example.org").as_deref(),
        Some("https://mirror.example.org/")
    );
}

#[test]
fn a_base_with_anything_but_a_plain_https_address_is_refused() {
    let longest = format!("https://example.org/{}", "a".repeat(LONGEST));
    let just_fits = format!("https://example.org/{}", "a".repeat(LONGEST - 21));
    for bad in [
        "",
        "   ",
        "http://mirror.example.org/",
        "ftp://mirror.example.org/",
        "https://user@mirror.example.org/",
        "https://user:secret@mirror.example.org/",
        "https://mirror.example.org:8443/",
        "https://mirror.example.org/?a=1",
        "https://mirror.example.org/#top",
        "mirror.example.org/copanda",
        "not a url",
        "https://",
        longest.as_str(),
    ] {
        assert_eq!(base(bad), None, "{bad}");
    }
    assert!(base(&just_fits).is_some());
}

#[test]
fn the_announced_bases_drop_the_invalid_and_the_repeated() {
    let said = vec![
        "http://plain.example.org/".to_owned(),
        "https://a.example.org/x".to_owned(),
        "https://a.example.org/x/".to_owned(),
        "junk".to_owned(),
        "https://b.example.org/".to_owned(),
    ];
    assert_eq!(
        announced(&said),
        vec!["https://a.example.org/x/", "https://b.example.org/"]
    );
}

#[test]
fn no_more_than_the_few_announced_bases_are_kept() {
    let kept = announced(&many(10));
    assert_eq!(kept.len(), ANNOUNCED_AT_MOST);
    assert_eq!(kept, many(ANNOUNCED_AT_MOST));
}

#[test]
fn an_invalid_base_does_not_use_up_the_room_for_announced_ones() {
    let mut said = vec!["http://nope.example.org/".to_owned(); 6];
    said.extend(many(ANNOUNCED_AT_MOST));
    assert_eq!(announced(&said).len(), ANNOUNCED_AT_MOST);
}

#[test]
fn the_sources_go_from_the_users_own_to_ours_to_the_announced() {
    let theirs = vec!["https://other.example.org/".to_owned()];
    let all = sources(Some("https://mine.example.org/a"), &theirs, true);
    let mut want = vec!["https://mine.example.org/a/".to_owned()];
    want.extend(OURS.iter().map(|one| (*one).to_owned()));
    want.push("https://other.example.org/".to_owned());
    assert_eq!(all, want);
}

#[test]
fn a_source_that_repeats_is_asked_once() {
    let theirs = vec![OURS[1].to_owned(), "https://other.example.org/".to_owned()];
    let all = sources(Some(OURS[0]), &theirs, true);
    assert_eq!(all.len(), OURS.len() + 1);
    assert_eq!(all[0], OURS[0]);
    assert_eq!(all.iter().filter(|one| *one == OURS[1]).count(), 1);
}

#[test]
fn a_build_that_verifies_nothing_follows_only_our_own_sources() {
    let theirs = vec!["https://other.example.org/".to_owned()];
    let all = sources(Some("https://mine.example.org/"), &theirs, false);
    assert_eq!(all, OURS.map(str::to_owned).to_vec());
}

#[test]
fn an_own_source_that_is_not_a_base_is_ignored() {
    assert_eq!(
        sources(Some("http://mine.example.org/"), &[], true),
        OURS.map(str::to_owned).to_vec()
    );
    assert_eq!(sources(None, &[], true), OURS.map(str::to_owned).to_vec());
}

#[test]
fn only_the_one_shape_of_date_is_a_date() {
    assert_eq!(dated("2026-12-17T08:30:00Z"), Some("2026-12-17T08:30:00Z"));
    for bad in [
        "",
        "2026-12-17",
        "2026-12-17T08:30:00",
        "2026-12-17 08:30:00Z",
        "2026-12-17T08:30:00+00:00",
        "2026-12-17T08:30:00.000Z",
        "2026-12-17t08:30:00z",
        "20261217T083000Z",
        "2026-1-17T08:30:00Z",
        "2026-12-17T08:3a:00Z",
        " 2026-12-17T08:30:00Z",
    ] {
        assert_eq!(dated(bad), None, "{bad}");
    }
}

#[test]
fn nothing_is_stale_without_a_floor_and_the_undated_pass_only_then() {
    assert!(fresh_enough(None, None));
    assert!(fresh_enough(Some("garbage"), None));
    assert!(fresh_enough(Some("2026-12-17T08:30:00Z"), None));
    assert!(fresh_enough(None, Some("garbage")));
    assert!(!fresh_enough(None, Some("2026-12-17T08:30:00Z")));
    assert!(!fresh_enough(Some("garbage"), Some("2026-12-17T08:30:00Z")));
}

#[test]
fn an_older_date_is_refused_and_the_same_or_a_newer_one_is_taken() {
    let floor = Some("2026-12-17T08:30:00Z");
    assert!(!fresh_enough(Some("2026-12-17T08:29:59Z"), floor));
    assert!(fresh_enough(Some("2026-12-17T08:30:00Z"), floor));
    assert!(fresh_enough(Some("2026-12-17T08:30:01Z"), floor));
    assert!(fresh_enough(Some("2027-01-01T00:00:00Z"), floor));
}

fn was(published: Option<&str>, feeds: &[&str]) -> Heard {
    Heard {
        published: published.map(str::to_owned),
        feeds: feeds.iter().map(|one| (*one).to_owned()).collect(),
    }
}

#[test]
fn a_newer_manifest_moves_the_date_and_the_feeds_forward() {
    let now = heard(
        br#"{"published":"2026-12-18T00:00:00Z","feeds":["https://a.example.org/b"]}"#,
        &was(Some("2026-12-17T00:00:00Z"), &["https://old.example.org/"]),
    );
    assert_eq!(
        now,
        Some(was(
            Some("2026-12-18T00:00:00Z"),
            &["https://a.example.org/b/"]
        ))
    );
}

#[test]
fn an_empty_list_of_feeds_clears_them() {
    let now = heard(
        br#"{"published":"2026-12-18T00:00:00Z","feeds":[]}"#,
        &was(Some("2026-12-17T00:00:00Z"), &["https://old.example.org/"]),
    )
    .expect("heard");
    assert!(now.feeds.is_empty());
}

#[test]
fn a_manifest_that_says_nothing_of_feeds_keeps_the_ones_known() {
    let now = heard(
        br#"{"published":"2026-12-18T00:00:00Z"}"#,
        &was(Some("2026-12-17T00:00:00Z"), &["https://old.example.org/"]),
    )
    .expect("heard");
    assert_eq!(now.feeds, vec!["https://old.example.org/"]);
}

#[test]
fn a_manifest_without_a_date_keeps_the_date_known_only_when_there_is_none_to_beat() {
    let first = heard(
        br#"{"feeds":["https://a.example.org/"]}"#,
        &Heard::default(),
    )
    .expect("heard");
    assert_eq!(first.published, None);
    assert_eq!(first.feeds, vec!["https://a.example.org/"]);
    assert_eq!(
        heard(br#"{"feeds":[]}"#, &was(Some("2026-12-17T00:00:00Z"), &[])),
        None
    );
}

#[test]
fn an_older_manifest_is_refused_and_the_same_date_is_taken() {
    let known = was(Some("2026-12-17T00:00:00Z"), &["https://old.example.org/"]);
    assert_eq!(
        heard(
            br#"{"published":"2026-12-16T23:59:59Z","feeds":[]}"#,
            &known
        ),
        None
    );
    assert!(heard(br#"{"published":"2026-12-17T00:00:00Z"}"#, &known).is_some());
}

#[test]
fn a_manifest_with_a_date_of_another_shape_counts_as_undated() {
    let known = was(Some("2026-12-17T00:00:00Z"), &[]);
    assert_eq!(heard(br#"{"published":"yesterday"}"#, &known), None);
    let now = heard(br#"{"published":"yesterday"}"#, &Heard::default()).expect("heard");
    assert_eq!(now.published, None);
}

#[test]
fn what_is_not_json_is_not_heard() {
    assert_eq!(heard(b"not json", &Heard::default()), None);
    assert_eq!(heard(b"", &Heard::default()), None);
    assert_eq!(heard(&[0xff, 0xfe], &Heard::default()), None);
    assert_eq!(heard(b"[1,2]", &Heard::default()), None);
}

#[test]
fn the_feeds_a_manifest_announces_are_cleaned_like_any_others() {
    let now = heard(
        br#"{"feeds":["http://plain.example.org/","https://a.example.org/","https://a.example.org/"]}"#,
        &Heard::default(),
    )
    .expect("heard");
    assert_eq!(now.feeds, vec!["https://a.example.org/"]);
}

#[test]
fn a_stored_file_loses_a_bad_date_and_invalid_feeds_on_reading() {
    let held = read_heard(
        r#"{"published":"yesterday","feeds":["http://plain.example.org/","https://a.example.org/x"]}"#,
    );
    assert_eq!(held.published, None);
    assert_eq!(held.feeds, vec!["https://a.example.org/x/"]);
}

#[test]
fn a_stored_file_keeps_a_good_date_and_is_capped_on_reading() {
    let many = serde_json::to_string(&Heard {
        published: Some("2026-12-17T00:00:00Z".to_owned()),
        feeds: many(9),
    })
    .expect("json");
    let held = read_heard(&many);
    assert_eq!(held.published.as_deref(), Some("2026-12-17T00:00:00Z"));
    assert_eq!(held.feeds.len(), ANNOUNCED_AT_MOST);
}

#[test]
fn a_stored_file_that_does_not_read_is_nothing_heard() {
    assert_eq!(read_heard("not json"), Heard::default());
    assert_eq!(read_heard(""), Heard::default());
    assert_eq!(read_heard("{}"), Heard::default());
}

#[test]
fn a_manifest_offers_the_version_it_names_and_no_other() {
    assert!(offers(br#"{"version":"3.5.0"}"#, "3.5.0"));
    assert!(!offers(br#"{"version":"3.5.1"}"#, "3.5.0"));
    assert!(!offers(br#"{"version":350}"#, "350"));
    assert!(!offers(br#"{"other":"3.5.0"}"#, "3.5.0"));
    assert!(!offers(b"not json", "3.5.0"));
    assert!(!offers(b"", "3.5.0"));
}

#[test]
fn what_was_read_is_settled_into_what_the_updater_expects() {
    assert_eq!(
        settled(Read::Said(br#"{"version":"3.5.0"}"#.to_vec())).expect("settled"),
        Some(serde_json::json!({"version": "3.5.0"}))
    );
    assert!(matches!(settled(Read::Other), Ok(None)));
    assert!(matches!(
        settled(Read::Unbelieved),
        Err(tauri_plugin_updater::Error::ReleaseNotFound)
    ));
    assert!(matches!(
        settled(Read::Unanswered),
        Err(tauri_plugin_updater::Error::Network(_))
    ));
}

#[test]
fn a_believed_file_that_is_not_json_does_not_settle() {
    assert!(settled(Read::Said(b"not json".to_vec())).is_err());
}

#[test]
fn the_better_answer_wins_and_the_first_of_two_equal_ones_stays() {
    assert_eq!(Read::Unanswered.over(Read::Unbelieved), Read::Unbelieved);
    assert_eq!(Read::Unbelieved.over(Read::Other), Read::Other);
    assert_eq!(Read::Other.over(Read::Said(vec![1])), Read::Said(vec![1]));
    assert_eq!(Read::Said(vec![1]).over(Read::Other), Read::Said(vec![1]));
    assert_eq!(Read::Other.over(Read::Unanswered), Read::Other);
    assert_eq!(
        Read::Said(vec![1]).over(Read::Said(vec![2])),
        Read::Said(vec![1])
    );
}

#[test]
fn the_feed_files_are_asked_for_by_name() {
    assert_eq!(MANIFEST, "release-manifest.json");
    assert_eq!(LATEST, "latest.json");
    assert_eq!(CANDIDATE, "candidate.json");
    for one in OURS {
        assert!(one.starts_with("https://") && one.ends_with('/'), "{one}");
        assert_eq!(base(one).as_deref(), Some(one));
    }
}

#[test]
fn the_branch_is_read_under_the_name_the_account_has_now() {
    let branch = "https://raw.githubusercontent.com/rgment-dev/CopyPaste/manifest/";
    assert_eq!(OURS[2], branch);
    let conf: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).expect("json");
    assert_eq!(
        conf["plugins"]["updater"]["endpoints"],
        serde_json::json!([format!("{branch}{LATEST}")])
    );
}

#[test]
fn an_ed25519_signature_is_not_believed_by_slh_dsa_keys() {
    let ours = a_pair();
    let old = minisign::KeyPair::generate_unencrypted_keypair(minisign::KeyAlgorithm::Ed25519)
        .expect("a key pair");
    let said = b"{}";
    let signature = minisign::sign(Some(&old.pk), &old.sk, &said[..], Some(GOOD), None)
        .expect("signs")
        .to_string();
    assert!(!signed_as(
        said,
        signature.as_bytes(),
        &[&ours.public],
        NAME
    ));
    assert!(signed_as(
        said,
        signature.as_bytes(),
        &[&old.pk.to_base64()],
        NAME
    ));
}

#[test]
fn an_slh_dsa_signature_is_far_past_what_an_ed25519_one_weighs_and_still_fits() {
    let pair = a_pair();
    let signature = signed(&pair, b"{}", GOOD);
    assert!(signature.len() > 7_856, "{}", signature.len());
    assert!(signature.len() < ROOM);
    assert!(
        pair.public.starts_with("U0") && pair.public.len() == 56,
        "{}",
        pair.public
    );
}

struct Served {
    base: String,
    asked: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

fn served(files: Vec<(String, Vec<u8>)>) -> Served {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
    let base = format!("http://{}/", listener.local_addr().expect("an address"));
    let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let heard = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut line = String::new();
            let mut reader = BufReader::new(&stream);
            if reader.read_line(&mut line).is_err() {
                continue;
            }
            loop {
                let mut header = String::new();
                if reader.read_line(&mut header).map_or(true, |read| read <= 2) {
                    break;
                }
            }
            let path = line.split_whitespace().nth(1).unwrap_or("/");
            let path = path
                .split('?')
                .next()
                .unwrap_or(path)
                .trim_start_matches('/');
            heard.lock().expect("a lock").push(path.to_owned());
            let body = files
                .iter()
                .find(|(name, _)| name == path)
                .map(|(_, body)| body);
            let mut out = &stream;
            let _ = match body {
                Some(body) => out
                    .write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        )
                        .as_bytes(),
                    )
                    .and_then(|()| out.write_all(body)),
                None => out.write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                ),
            };
        }
    });
    Served { base, asked }
}

fn feed_of(pair: &Pair, name: &str, said: &[u8], comment: &str) -> Vec<(String, Vec<u8>)> {
    vec![
        (name.to_owned(), said.to_vec()),
        (format!("{name}{SIGNATURE}"), signed(pair, said, comment)),
    ]
}

fn read_here(sources: &[String], keys: &[&str], wanted: &(dyn Fn(&[u8]) -> bool + Sync)) -> Read {
    tauri::async_runtime::block_on(gathered(
        sources,
        NAME,
        keys,
        wanted,
        Duration::from_secs(20),
    ))
    .0
}

const MANIFEST_SAID: &[u8] =
    br#"{"schema":1,"latest":"3.5.0","published":"2026-12-17T20:00:00Z","feeds":[]}"#;

#[test]
fn a_local_feed_signed_with_slh_dsa_is_read_down_the_chain() {
    let pair = a_pair();
    let good = served(feed_of(&pair, NAME, MANIFEST_SAID, GOOD));
    let read = read_here(std::slice::from_ref(&good.base), &[&pair.public], &|_| true);
    assert_eq!(read, Read::Said(MANIFEST_SAID.to_vec()));
    let asked = good.asked.lock().expect("a lock").clone();
    assert_eq!(asked, vec![NAME.to_owned(), format!("{NAME}{SIGNATURE}")]);
}

#[test]
fn a_source_that_answers_404_is_passed_over_for_the_next_one() {
    let pair = a_pair();
    let empty = served(Vec::new());
    let good = served(feed_of(&pair, NAME, MANIFEST_SAID, GOOD));
    let read = read_here(&[empty.base, good.base], &[&pair.public], &|_| true);
    assert_eq!(read, Read::Said(MANIFEST_SAID.to_vec()));
}

#[test]
fn a_tampered_file_is_set_aside_and_the_next_source_is_believed() {
    let pair = a_pair();
    let mut bent = feed_of(&pair, NAME, MANIFEST_SAID, GOOD);
    bent[0].1 = br#"{"schema":1,"latest":"9.9.9","published":"2026-12-17T20:00:00Z"}"#.to_vec();
    let bent = served(bent);
    let good = served(feed_of(&pair, NAME, MANIFEST_SAID, GOOD));
    let alone = read_here(std::slice::from_ref(&bent.base), &[&pair.public], &|_| true);
    assert_eq!(alone, Read::Unbelieved);
    let asked = bent.asked.lock().expect("a lock").len();
    assert_eq!(asked, 4, "asked again past the cache before giving up");
    let read = read_here(&[bent.base, good.base], &[&pair.public], &|_| true);
    assert_eq!(read, Read::Said(MANIFEST_SAID.to_vec()));
}

#[test]
fn a_manifest_older_than_the_one_kept_is_passed_over() {
    let pair = a_pair();
    let good = served(feed_of(&pair, NAME, MANIFEST_SAID, GOOD));
    let floor = Heard {
        published: Some("2026-12-18T00:00:00Z".to_owned()),
        feeds: Vec::new(),
    };
    let wanted = |said: &[u8]| heard(said, &floor).is_some();
    assert_eq!(
        read_here(&[good.base], &[&pair.public], &wanted),
        Read::Other
    );
}

#[test]
fn a_feed_signed_by_a_key_the_app_does_not_carry_is_not_believed() {
    let ours = a_pair();
    let theirs = a_pair();
    let good = served(feed_of(&theirs, NAME, MANIFEST_SAID, GOOD));
    assert_eq!(
        read_here(&[good.base], &[&ours.public], &|_| true),
        Read::Unbelieved
    );
}

#[test]
fn nobody_listening_is_no_answer() {
    let gone = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
        format!("http://{}/", listener.local_addr().expect("an address"))
    };
    let pair = a_pair();
    assert_eq!(
        read_here(&[gone], &[&pair.public], &|_| true),
        Read::Unanswered
    );
}
