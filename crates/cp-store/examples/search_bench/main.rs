mod corpus;
mod engines;
mod queries;
mod segment;

use corpus::{Corpus, words_of};
use cp_core::search::{EXCERPT_CHARS, Term, excerpt};
use cp_store::{Clock, Store, parse};
use engines::{
    Found, Index, Plan, Tok, Tools, dual_search, fuzzy_search, trigram_search, words_search,
};
use queries::{Class, QUERIES};
use segment::{Stemming, Stems, Unsure, has_cjk};
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const PAGE: usize = 50;
const BASE_TIME: i64 = 1_780_000_000_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Order {
    Recency,
    Tiered,
    Bm25,
}

impl Order {
    fn name(self) -> &'static str {
        match self {
            Order::Recency => "recency",
            Order::Tiered => "tier + recency",
            Order::Bm25 => "bm25",
        }
    }
}

enum Engine {
    Store,
    Words(usize, Plan),
    Trigram(usize),
    Dual(usize, usize, usize, Plan),
    Fuzzy,
}

struct Variant {
    name: &'static str,
    engine: Engine,
}

struct Ctx {
    corpus: Corpus,
    store: Store,
    indexes: Vec<Index>,
    tools: Tools,
    clock: Clock,
}

struct Outcome {
    ranked: Vec<usize>,
    lit: HashSet<usize>,
    terms: Vec<Term>,
}

fn text_part(query: &str, clock: &Clock) -> Option<String> {
    parse(query, clock).query
}

fn tier(terms: &[Term], folded: &str) -> u8 {
    let words = words_of(folded);
    terms
        .iter()
        .map(|term| {
            let t = term.text.as_str();
            if has_cjk(t) || !t.chars().all(char::is_alphanumeric) {
                return if folded.contains(t) { 0 } else { 3 };
            }
            if words.contains(&t) {
                0
            } else if words.iter().any(|w| w.starts_with(t)) {
                1
            } else if folded.contains(t) {
                2
            } else {
                3
            }
        })
        .max()
        .unwrap_or(0)
}

fn ordered(ctx: &Ctx, found: &Found, order: Order) -> Vec<usize> {
    let mut hits = found.hits.clone();
    match order {
        Order::Recency => hits.sort_by_key(|hit| std::cmp::Reverse(hit.0)),
        Order::Bm25 => hits.sort_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))),
        Order::Tiered => {
            let typed: Vec<Term> = found
                .terms
                .iter()
                .map(|t| Term {
                    alike: Vec::new(),
                    ..t.clone()
                })
                .collect();
            let mut keyed: Vec<(u8, usize)> = hits
                .iter()
                .map(|(id, _)| (tier(&typed, &ctx.corpus.docs[*id].folded), *id))
                .collect();
            keyed.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
            return keyed.into_iter().map(|(_, id)| id).collect();
        }
    }
    hits.into_iter().map(|(id, _)| id).collect()
}

fn search(ctx: &Ctx, variant: &Variant, query: &str, order: Order, limit: usize) -> Outcome {
    if let Engine::Store = variant.engine {
        let filter = parse(query, &ctx.clock);
        let page = ctx.store.list(&filter, limit, None).expect("listed");
        let ranked: Vec<usize> = page.rows.iter().map(|row| row.id as usize - 1).collect();
        let lit = page
            .rows
            .iter()
            .filter(|row| row.snippet.is_some())
            .map(|row| row.id as usize - 1)
            .collect();
        return Outcome {
            ranked,
            lit,
            terms: Vec::new(),
        };
    }
    let Some(text) = text_part(query, &ctx.clock) else {
        return Outcome {
            ranked: Vec::new(),
            lit: HashSet::new(),
            terms: Vec::new(),
        };
    };
    let found = match &variant.engine {
        Engine::Store => unreachable!(),
        Engine::Words(at, plan) => {
            words_search(&ctx.indexes[*at], &ctx.tools, *plan, &text).expect("searched")
        }
        Engine::Trigram(at) => trigram_search(&ctx.indexes[*at], &text).expect("searched"),
        Engine::Dual(words, grams, shortest, plan) => dual_search(
            &ctx.indexes[*words],
            &ctx.indexes[*grams],
            &ctx.tools,
            &text,
            *shortest,
            *plan,
        )
        .expect("searched"),
        Engine::Fuzzy => fuzzy_search(&ctx.corpus, &text),
    };
    let mut ranked = ordered(ctx, &found, order);
    ranked.truncate(limit);
    Outcome {
        ranked,
        lit: HashSet::new(),
        terms: found.terms,
    }
}

fn lit_in(ctx: &Ctx, outcome: &Outcome, id: usize) -> bool {
    if outcome.terms.is_empty() {
        return outcome.lit.contains(&id);
    }
    excerpt(&ctx.corpus.docs[id].text, &outcome.terms, EXCERPT_CHARS).is_some()
}

#[derive(Default, Clone)]
struct Tally {
    queries: usize,
    tp: usize,
    fp: usize,
    fn_: usize,
    recall_sum: f64,
    rr_sum: f64,
    ndcg_sum: f64,
    failed: usize,
    unlit: usize,
}

impl Tally {
    fn add(&mut self, other: &Tally) {
        self.queries += other.queries;
        self.tp += other.tp;
        self.fp += other.fp;
        self.fn_ += other.fn_;
        self.recall_sum += other.recall_sum;
        self.rr_sum += other.rr_sum;
        self.ndcg_sum += other.ndcg_sum;
        self.failed += other.failed;
        self.unlit += other.unlit;
    }

    fn recall(&self) -> f64 {
        self.recall_sum / self.queries.max(1) as f64
    }

    fn precision(&self) -> f64 {
        if self.tp + self.fp == 0 {
            0.0
        } else {
            self.tp as f64 / (self.tp + self.fp) as f64
        }
    }

    fn mrr(&self) -> f64 {
        self.rr_sum / self.queries.max(1) as f64
    }

    fn ndcg(&self) -> f64 {
        self.ndcg_sum / self.queries.max(1) as f64
    }
}

fn judge(ctx: &Ctx, qi: usize, outcome: &Outcome) -> Tally {
    let relevant: HashSet<usize> = ctx.corpus.relevant[qi].iter().copied().collect();
    let returned: HashSet<usize> = outcome.ranked.iter().copied().collect();
    let tp = returned.intersection(&relevant).count();
    let first = outcome
        .ranked
        .iter()
        .position(|id| relevant.contains(id))
        .map_or(0.0, |at| 1.0 / (at + 1) as f64);
    let dcg: f64 = outcome
        .ranked
        .iter()
        .take(10)
        .enumerate()
        .filter(|(_, id)| relevant.contains(id))
        .map(|(at, _)| 1.0 / ((at + 2) as f64).log2())
        .sum();
    let ideal: f64 = (0..relevant.len().min(10))
        .map(|at| 1.0 / ((at + 2) as f64).log2())
        .sum();
    let unlit = relevant
        .iter()
        .filter(|id| returned.contains(id) && !lit_in(ctx, outcome, **id))
        .count();
    Tally {
        queries: 1,
        tp,
        fp: returned.len() - tp,
        fn_: relevant.len() - tp,
        recall_sum: tp as f64 / relevant.len().max(1) as f64,
        rr_sum: first,
        ndcg_sum: if ideal > 0.0 { dcg / ideal } else { 0.0 },
        failed: usize::from(tp == 0),
        unlit,
    }
}

fn keystrokes(query: &str) -> Vec<String> {
    let chars: Vec<char> = query.chars().collect();
    (1..=chars.len())
        .map(|n| chars[..n].iter().collect::<String>())
        .filter(|prefix| !prefix.ends_with(' '))
        .collect()
}

fn percentile(sorted: &[Duration], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let at = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[at].as_secs_f64() * 1000.0
}

struct Timing {
    p50: f64,
    p95: f64,
    max: f64,
}

fn time_keystrokes(ctx: &Ctx, variant: &Variant, order: Order) -> Timing {
    let mut all = Vec::new();
    for query in QUERIES {
        for prefix in keystrokes(query.text) {
            let started = Instant::now();
            let outcome = search(ctx, variant, &prefix, order, PAGE);
            std::hint::black_box(outcome.ranked.len());
            all.push(started.elapsed());
        }
    }
    all.sort();
    Timing {
        p50: percentile(&all, 0.5),
        p95: percentile(&all, 0.95),
        max: percentile(&all, 1.0),
    }
}

fn evaluate(ctx: &Ctx, variant: &Variant, order: Order) -> (BTreeMap<Class, Tally>, Vec<Tally>) {
    let mut by_class: BTreeMap<Class, Tally> = BTreeMap::new();
    let mut each = Vec::new();
    for (qi, query) in QUERIES.iter().enumerate() {
        let outcome = search(ctx, variant, query.text, order, 1_000_000);
        let tally = judge(ctx, qi, &outcome);
        by_class.entry(query.class).or_default().add(&tally);
        each.push(tally);
    }
    (by_class, each)
}

fn arg(name: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == name)
        .and_then(|at| args.get(at + 1).cloned())
}

fn mb(bytes: u64) -> f64 {
    bytes as f64 / 1_048_576.0
}

fn main() {
    let items: usize = arg("--items")
        .and_then(|v| v.parse().ok())
        .unwrap_or(40_000);
    let seed: u64 = arg("--seed").and_then(|v| v.parse().ok()).unwrap_or(324);
    let dir = arg("--dir")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("cp-search-bench"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("store")).expect("a folder");

    let wrong = corpus::check_labels();
    assert!(wrong.is_empty(), "labels disagree with rel: {wrong:#?}");

    let started = Instant::now();
    let cjk_heavy = std::env::args().any(|a| a == "--cjk-heavy");
    let corpus = corpus::build(items, seed, cjk_heavy);
    let planted = corpus.docs.iter().filter(|d| d.planted).count();
    let bytes: usize = corpus.docs.iter().map(|d| d.text.len()).sum();
    eprintln!(
        "corpus: {items} items, {planted} planted, {} background rejected, {:.1} MB of text, {:.1?}",
        corpus.rejected,
        bytes as f64 / 1_048_576.0,
        started.elapsed()
    );

    let jieba_started = Instant::now();
    let jieba = jieba_rs::Jieba::new();
    let jieba_load = jieba_started.elapsed();
    let tools = Tools {
        jieba,
        stems: Stems::new(),
    };

    let store = Store::open(&dir.join("store").join("history.db")).expect("opened");
    store.without_autocheckpoint().expect("wal");
    let store_started = Instant::now();
    for (n, doc) in corpus.docs.iter().enumerate() {
        let id = store
            .insert_text(
                &format!("bench-{n:06}"),
                &doc.text,
                BASE_TIME + n as i64 * 60_000,
            )
            .expect("inserted");
        assert_eq!(id as usize, n + 1, "store ids follow the corpus");
    }
    let store_build = store_started.elapsed();
    store.checkpoint().expect("checkpoint");
    let store_bytes: i64 = {
        let look = rusqlite::Connection::open(dir.join("store").join("history.db")).expect("read");
        look.query_row(
            "SELECT COALESCE(SUM(pgsize), 0) FROM dbstat WHERE name LIKE 'items_fts%'",
            [],
            |row| row.get(0),
        )
        .expect("dbstat")
    };
    let version: String = rusqlite::Connection::open_in_memory()
        .expect("memory")
        .query_row("SELECT sqlite_version()", [], |row| row.get(0))
        .expect("version");

    let off = Stemming::Off;
    let specs: [(&'static str, Tok, Stemming); 9] = [
        ("u61", Tok::U61, off),
        ("cjk-uni", Tok::CjkUni, off),
        ("cjk-uni-stock", Tok::CjkUniStock, off),
        ("cjk-uni-stem", Tok::CjkUni, Stemming::Both),
        (
            "stem-told-neither",
            Tok::CjkUni,
            Stemming::Detect(Unsure::Neither),
        ),
        (
            "stem-told-both",
            Tok::CjkUni,
            Stemming::Detect(Unsure::Both),
        ),
        ("cjk-bi", Tok::CjkBi, off),
        ("jieba", Tok::Jieba, off),
        ("trigram", Tok::Trigram, off),
    ];
    let mut indexes = Vec::new();
    for (name, tok, stems) in specs {
        let index = Index::build(&dir, name, tok, stems, &corpus, &tools).expect("index");
        eprintln!(
            "index {name}: {:.2} MB in {:.1?}",
            mb(index.bytes),
            index.build
        );
        indexes.push(index);
    }
    let variants = variants(&indexes);
    let ctx = Ctx {
        corpus,
        store,
        indexes,
        tools,
        clock: Clock {
            now: BASE_TIME + items as i64 * 60_000,
            day_start: BASE_TIME,
        },
    };

    println!("# CoPanda search benchmark\n");
    println!(
        "SQLite {version} · {items} items ({planted} planted, seed {seed}{}) · {} queries, {} keystrokes · jieba dictionary load {:.0} ms\n",
        if cjk_heavy { ", 80% CJK" } else { "" },
        QUERIES.len(),
        QUERIES
            .iter()
            .map(|q| keystrokes(q.text).len())
            .sum::<usize>(),
        jieba_load.as_secs_f64() * 1000.0
    );

    let replica = &variants[1];
    let mut same = 0;
    for query in QUERIES {
        let a: HashSet<usize> = search(&ctx, &variants[0], query.text, Order::Recency, 1_000_000)
            .ranked
            .into_iter()
            .collect();
        let b: HashSet<usize> = search(&ctx, replica, query.text, Order::Recency, 1_000_000)
            .ranked
            .into_iter()
            .collect();
        if a == b {
            same += 1;
        } else {
            eprintln!(
                "replica differs on «{}»: store {} vs replica {}",
                query.text,
                a.len(),
                b.len()
            );
        }
    }
    println!(
        "Replica agrees with the real Store on {same}/{} queries.\n",
        QUERIES.len()
    );

    println!("## Index\n");
    println!("| index | FTS bytes | MB | build µs/item | vocabulary terms |");
    println!("| :-- | --: | --: | --: | --: |");
    println!(
        "| current Store (4 columns, insert incl. row) | {store_bytes} | {:.2} | {:.1} | |",
        mb(store_bytes as u64),
        store_build.as_secs_f64() * 1e6 / items as f64
    );
    for index in &ctx.indexes {
        let terms: i64 = index
            .db
            .query_row("SELECT COUNT(*) FROM temp.vocab", [], |row| row.get(0))
            .expect("vocabulary");
        println!(
            "| {} | {} | {:.2} | {:.1} | {terms} |",
            index.name,
            index.bytes,
            mb(index.bytes),
            index.build.as_secs_f64() * 1e6 / items as f64
        );
    }

    for index in &ctx.indexes {
        if index.name == "cjk-uni-stem" {
            let vocabulary = index.vocabulary();
            println!(
                "\nIn-memory Latin vocabulary (terms of 5+ chars) of {}: {} terms, {:.2} MB, loaded in {:.1} ms",
                index.name,
                vocabulary.starts.len(),
                vocabulary.bytes() as f64 / 1_048_576.0,
                vocabulary.load.as_secs_f64() * 1000.0
            );
            for query in QUERIES.iter().filter(|q| q.class == Class::MidWord) {
                println!(
                    "- `{}`: {} vocabulary terms hold it mid-word",
                    query.text,
                    index.infix_count(query.text)
                );
            }
        }
    }

    let mut overall: Vec<(String, Tally, Timing)> = Vec::new();
    let mut classes: Vec<(String, BTreeMap<Class, Tally>)> = Vec::new();
    let mut per_query: Vec<(String, Vec<Tally>)> = Vec::new();
    for variant in &variants {
        let (by_class, each) = evaluate(&ctx, variant, Order::Recency);
        let mut total = Tally::default();
        for tally in by_class.values() {
            total.add(tally);
        }
        let timing = time_keystrokes(&ctx, variant, Order::Recency);
        eprintln!("done {}", variant.name);
        overall.push((variant.name.to_owned(), total, timing));
        classes.push((variant.name.to_owned(), by_class));
        per_query.push((variant.name.to_owned(), each));
    }

    println!("\n## Overall (order: recency, as the app lists today)\n");
    println!(
        "| variant | recall | precision | FP | queries with 0 hits | MRR | nDCG@10 | hits without highlight | keystroke p50 ms | p95 ms | max ms |"
    );
    println!("| :-- | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: |");
    for (name, t, time) in &overall {
        println!(
            "| {name} | {:.3} | {:.3} | {} | {} | {:.3} | {:.3} | {} | {:.2} | {:.2} | {:.2} |",
            t.recall(),
            t.precision(),
            t.fp,
            t.failed,
            t.mrr(),
            t.ndcg(),
            t.unlit,
            time.p50,
            time.p95,
            time.max
        );
    }

    print_classes(&classes);
    print_ranking(&ctx, &variants);
    print_per_query(&ctx, &per_query);
    print_inside(&ctx);

    eprintln!("finished");
}

fn variants(indexes: &[Index]) -> Vec<Variant> {
    let at = |name: &str| {
        indexes
            .iter()
            .position(|i| i.name == name)
            .expect("an index")
    };
    let typo = Plan {
        typo: true,
        ..Plan::default()
    };
    let infix = Plan {
        infix: 3,
        typo: true,
        ..Plan::default()
    };
    let stem = Plan {
        stems: true,
        typo: true,
        ..Plan::default()
    };
    let infix4 = Plan {
        infix: 4,
        stems: true,
        typo: true,
        ..Plan::default()
    };
    let every = Plan {
        infix: 3,
        stems: true,
        typo: true,
        ..Plan::default()
    };
    vec![
        Variant {
            name: "A. current (real Store)",
            engine: Engine::Store,
        },
        Variant {
            name: "B. unicode61 replica",
            engine: Engine::Words(at("u61"), typo),
        },
        Variant {
            name: "C. trigram (+LIKE <3)",
            engine: Engine::Trigram(at("trigram")),
        },
        Variant {
            name: "D. CJK unigrams",
            engine: Engine::Words(at("cjk-uni"), typo),
        },
        Variant {
            name: "O. CJK unigrams, stock tokenizer",
            engine: Engine::Words(at("cjk-uni-stock"), typo),
        },
        Variant {
            name: "N. CJK unigrams, no typo fallback",
            engine: Engine::Words(at("cjk-uni"), Plan::default()),
        },
        Variant {
            name: "E. CJK bigrams+unigrams",
            engine: Engine::Words(at("cjk-bi"), typo),
        },
        Variant {
            name: "F. jieba (zh dictionary)",
            engine: Engine::Words(at("jieba"), typo),
        },
        Variant {
            name: "G. vocab infix",
            engine: Engine::Words(at("u61"), infix),
        },
        Variant {
            name: "H. CJK uni + vocab infix",
            engine: Engine::Words(at("cjk-uni"), infix),
        },
        Variant {
            name: "I. CJK uni + Snowball en/es",
            engine: Engine::Words(at("cjk-uni-stem"), stem),
        },
        Variant {
            name: "P. Snowball in the told language, unsure: neither",
            engine: Engine::Words(at("stem-told-neither"), stem),
        },
        Variant {
            name: "Q. Snowball in the told language, unsure: both",
            engine: Engine::Words(at("stem-told-both"), stem),
        },
        Variant {
            name: "J. CJK uni + infix + Snowball",
            engine: Engine::Words(at("cjk-uni-stem"), every),
        },
        Variant {
            name: "K. CJK uni + infix≥4 + Snowball",
            engine: Engine::Words(at("cjk-uni-stem"), infix4),
        },
        Variant {
            name: "L. dual CJK uni + trigram",
            engine: Engine::Dual(at("cjk-uni"), at("trigram"), 3, typo),
        },
        Variant {
            name: "R. CJK uni + in-memory infix≥4 + Snowball",
            engine: Engine::Words(
                at("cjk-uni-stem"),
                Plan {
                    memory: true,
                    ..infix4
                },
            ),
        },
        Variant {
            name: "S. dual CJK uni + Snowball + trigram≥4",
            engine: Engine::Dual(at("cjk-uni-stem"), at("trigram"), 4, stem),
        },
        Variant {
            name: "M. fuzzy nucleo (full scan)",
            engine: Engine::Fuzzy,
        },
    ]
}

fn print_classes(classes: &[(String, BTreeMap<Class, Tally>)]) {
    println!("\n## Recall by class\n");
    let mut header = String::from("| class |");
    let mut rule = String::from("| :-- |");
    for (name, _) in classes {
        header.push_str(&format!(" {} |", &name[..1]));
        rule.push_str(" --: |");
    }
    println!("{header}\n{rule}");
    for class in Class::ALL {
        let mut row = format!("| {} |", class.name());
        for (_, by_class) in classes {
            let t = by_class.get(&class).cloned().unwrap_or_default();
            row.push_str(&format!(" {:.2} |", t.recall()));
        }
        println!("{row}");
    }

    println!("\n## False positives by class\n");
    println!("{header}\n{rule}");
    for class in Class::ALL {
        let mut row = format!("| {} |", class.name());
        for (_, by_class) in classes {
            let t = by_class.get(&class).cloned().unwrap_or_default();
            row.push_str(&format!(" {} |", t.fp));
        }
        println!("{row}");
    }

    println!("\n## Hits without a highlight, by class\n");
    println!("{header}\n{rule}");
    for class in Class::ALL {
        let mut row = format!("| {} |", class.name());
        for (_, by_class) in classes {
            let t = by_class.get(&class).cloned().unwrap_or_default();
            row.push_str(&format!(" {}/{} |", t.unlit, t.tp));
        }
        println!("{row}");
    }
}

fn print_ranking(ctx: &Ctx, variants: &[Variant]) {
    println!("\n## Ranking: same matches, different order\n");
    println!("| variant | order | MRR | nDCG@10 | keystroke p95 ms |");
    println!("| :-- | :-- | --: | --: | --: |");
    for at in [3usize, 14, 15, 16, 17] {
        let variant = &variants[at];
        for order in [Order::Recency, Order::Tiered, Order::Bm25] {
            if matches!(variant.engine, Engine::Dual(..)) && order == Order::Bm25 {
                continue;
            }
            let (by_class, _) = evaluate(ctx, variant, order);
            let mut total = Tally::default();
            for tally in by_class.values() {
                total.add(tally);
            }
            let time = time_keystrokes(ctx, variant, order);
            println!(
                "| {} | {} | {:.3} | {:.3} | {:.2} |",
                variant.name,
                order.name(),
                total.mrr(),
                total.ndcg(),
                time.p95
            );
        }
    }
}

fn print_per_query(ctx: &Ctx, per_query: &[(String, Vec<Tally>)]) {
    println!("\n## Per query (recall / FP)\n");
    let mut header = String::from("| query | class | relevant |");
    let mut rule = String::from("| :-- | :-- | --: |");
    for (name, _) in per_query {
        header.push_str(&format!(" {} |", &name[..1]));
        rule.push_str(" --: |");
    }
    println!("{header}\n{rule}");
    for (qi, query) in QUERIES.iter().enumerate() {
        let mut row = format!(
            "| `{}` | {} | {} |",
            query.text,
            query.class.name(),
            ctx.corpus.relevant[qi].len()
        );
        for (_, each) in per_query {
            let t = &each[qi];
            row.push_str(&format!(" {:.2}/{} |", t.recall(), t.fp));
        }
        println!("{row}");
    }
}

fn print_inside(ctx: &Ctx) {
    let timed = |query: &str| {
        let filter = parse(query, &ctx.clock);
        let started = Instant::now();
        let page = ctx.store.list(&filter, PAGE, None).expect("listed");
        (started.elapsed().as_secs_f64() * 1000.0, page.rows.len())
    };
    let count = |query: &str| {
        ctx.store
            .count_matching(&parse(query, &ctx.clock))
            .expect("counted")
    };
    println!(
        "
## Fragment inside a word, real Store
"
    );
    println!("| query | matches | stale vocabulary ms | warm ms |");
    println!("| :-- | --: | --: | --: |");
    for (n, query) in ["config", "paste", "tion", "ment", "ation", "board"]
        .iter()
        .enumerate()
    {
        let mut stale = Vec::new();
        let mut warm = Vec::new();
        for round in 0..5 {
            ctx.store
                .insert_text(
                    &format!("inside-{n}-{round}"),
                    "a fresh copy arrives",
                    BASE_TIME - 1_000 - (n * 10 + round) as i64,
                )
                .expect("inserted");
            stale.push(timed(query).0);
            warm.push(timed(query).0);
        }
        stale.sort_by(f64::total_cmp);
        warm.sort_by(f64::total_cmp);
        println!(
            "| `{query}` | {} | {:.1} | {:.2} |",
            count(query),
            stale[2],
            warm[2]
        );
    }
    println!(
        "
## A fragment inside many distinct words, real Store
"
    );
    println!(
        "Each step adds items that hold a new word with `qtion` inside, so the fragment fans out to that many words. Times per keystroke, median of 5, warm vocabulary.
"
    );
    println!("| distinct words | matches | list ms | count ms | facets ms | all three ms |");
    println!("| :-- | --: | --: | --: | --: | --: |");
    let mut planted = 0usize;
    for wanted in [128usize, 256, 257, 1_000, 3_000, 10_000] {
        while planted < wanted {
            ctx.store
                .insert_text(
                    &format!("wide-{planted}"),
                    &format!("note x{planted}qtionz{planted} kept"),
                    BASE_TIME - 100_000 - planted as i64,
                )
                .expect("inserted");
            planted += 1;
        }
        let filter = parse("qtion", &ctx.clock);
        let _ = ctx.store.list(&filter, PAGE, None).expect("warmed");
        let mut runs: Vec<[f64; 3]> = (0..5)
            .map(|_| {
                let started = Instant::now();
                ctx.store.list(&filter, PAGE, None).expect("listed");
                let listed = started.elapsed().as_secs_f64() * 1000.0;
                let started = Instant::now();
                ctx.store.count_matching(&filter).expect("counted");
                let counted = started.elapsed().as_secs_f64() * 1000.0;
                let started = Instant::now();
                ctx.store.facets(&filter).expect("faceted");
                [listed, counted, started.elapsed().as_secs_f64() * 1000.0]
            })
            .collect();
        runs.sort_by(|a, b| a.iter().sum::<f64>().total_cmp(&b.iter().sum::<f64>()));
        let [listed, counted, faceted] = runs[2];
        println!(
            "| {wanted} | {} | {listed:.1} | {counted:.1} | {faceted:.1} | {:.1} |",
            ctx.store.count_matching(&filter).expect("counted"),
            listed + counted + faceted
        );
    }
}
