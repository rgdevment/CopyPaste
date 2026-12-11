use crate::corpus::Corpus;
use crate::segment::{Stemming, Stems, Unsure, bigrams, has_cjk, segmented, told, units};
use cp_core::search::{Term, fold, terms_of};
use cp_core::typo::{distance, tolerance};
use jieba_rs::Jieba;
use rusqlite::{Connection, params, params_from_iter};
use std::cell::OnceCell;
use std::collections::HashSet;
use std::path::Path;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tok {
    U61,
    CjkUni,
    CjkUniStock,
    CjkBi,
    Jieba,
    Trigram,
}

pub struct Index {
    pub name: &'static str,
    pub tok: Tok,
    pub stems: Stemming,
    pub db: Connection,
    pub bytes: u64,
    pub build: Duration,
    pub memory: OnceCell<Vocabulary>,
}

pub struct Vocabulary {
    pub text: String,
    pub starts: Vec<usize>,
    pub docs: Vec<i64>,
    pub load: Duration,
}

impl Vocabulary {
    pub fn bytes(&self) -> usize {
        self.text.len() + self.starts.len() * 8 + self.docs.len() * 8
    }
}

pub struct Tools {
    pub jieba: Jieba,
    pub stems: Stems,
}

const GUESSES: usize = 8;
const INFIX_LIMIT: i64 = 64;

impl Index {
    pub fn build(
        dir: &Path,
        name: &'static str,
        tok: Tok,
        stems: Stemming,
        corpus: &Corpus,
        tools: &Tools,
    ) -> rusqlite::Result<Index> {
        let path = dir.join(format!("{name}.db"));
        let _ = std::fs::remove_file(&path);
        let db = Connection::open(&path)?;
        db.execute_batch(
            "PRAGMA journal_mode = OFF; PRAGMA synchronous = OFF;
             CREATE TABLE items (id INTEGER PRIMARY KEY, text TEXT NOT NULL);",
        )?;
        let tokenizer = match tok {
            Tok::U61 | Tok::CjkUniStock => "unicode61 remove_diacritics 2",
            Tok::CjkUni | Tok::CjkBi | Tok::Jieba => {
                "unicode61 remove_diacritics 2 categories ''L* N* Co M*''"
            }
            Tok::Trigram => "trigram",
        };
        let columns = match (tok, stems) {
            (Tok::CjkBi, _) => "text, uni",
            (_, Stemming::Both) => "text, stems",
            (_, Stemming::Detect(..)) => "text, en, es",
            _ => "text",
        };
        db.execute_batch(&format!(
            "CREATE VIRTUAL TABLE fts USING fts5({columns}, content = '', contentless_delete = 1,
                 tokenize = '{tokenizer}');
             CREATE VIRTUAL TABLE temp.vocab USING fts5vocab(main, fts, row);"
        ))?;
        {
            let tx = db.unchecked_transaction()?;
            let mut put = tx.prepare("INSERT INTO items (id, text) VALUES (?1, ?2)")?;
            for (n, doc) in corpus.docs.iter().enumerate() {
                put.execute(params![n as i64 + 1, doc.folded])?;
            }
            drop(put);
            tx.commit()?;
        }
        let started = Instant::now();
        {
            let tx = db.unchecked_transaction()?;
            let two_columns = stems == Stemming::Both || tok == Tok::CjkBi;
            let sql = if matches!(stems, Stemming::Detect(..)) {
                format!("INSERT INTO fts (rowid, {columns}) VALUES (?1, ?2, ?3, ?4)")
            } else if two_columns {
                format!("INSERT INTO fts (rowid, {columns}) VALUES (?1, ?2, ?3)")
            } else {
                format!("INSERT INTO fts (rowid, {columns}) VALUES (?1, ?2)")
            };
            let mut put = tx.prepare(&sql)?;
            for (n, doc) in corpus.docs.iter().enumerate() {
                let id = n as i64 + 1;
                let (text, second) = match tok {
                    Tok::U61 | Tok::Trigram => (doc.folded.clone(), None),
                    Tok::CjkUni | Tok::CjkUniStock => (units(&doc.folded), None),
                    Tok::Jieba => (segmented(&tools.jieba, &doc.folded), None),
                    Tok::CjkBi => {
                        let (text, single) = bigrams(&doc.folded);
                        (text, Some(single))
                    }
                };
                if let Stemming::Detect(unsure) = stems {
                    let said = told(&doc.text);
                    let (en, es) = match (said, unsure) {
                        (Some(english), _) => (english, !english),
                        (None, Unsure::Both) => (true, true),
                        (None, Unsure::Neither) => (false, false),
                    };
                    let of = |english: bool, wanted: bool| {
                        if wanted {
                            tools.stems.of_text_in(&doc.text, english)
                        } else {
                            String::new()
                        }
                    };
                    put.execute(params![id, text, of(true, en), of(false, es)])?;
                    continue;
                }
                let second = second
                    .or_else(|| (stems == Stemming::Both).then(|| tools.stems.of_text(&doc.text)));
                match second {
                    Some(second) => put.execute(params![id, text, second])?,
                    None => put.execute(params![id, text])?,
                };
            }
            drop(put);
            tx.commit()?;
        }
        let build = started.elapsed();
        db.execute_batch("INSERT INTO fts(fts) VALUES ('optimize'); VACUUM;")?;
        let bytes: i64 = db.query_row(
            "SELECT COALESCE(SUM(pgsize), 0) FROM dbstat WHERE name LIKE 'fts%'",
            [],
            |row| row.get(0),
        )?;
        Ok(Index {
            name,
            tok,
            stems,
            db,
            bytes: bytes as u64,
            build,
            memory: OnceCell::new(),
        })
    }

    fn transform(&self, tools: &Tools, folded: &str) -> String {
        match self.tok {
            Tok::U61 | Tok::Trigram => folded.to_owned(),
            Tok::CjkUni | Tok::CjkUniStock => units(folded),
            Tok::CjkBi => bigrams(folded).0,
            Tok::Jieba => segmented(&tools.jieba, folded),
        }
    }

    fn infix(&self, term: &str) -> rusqlite::Result<Vec<String>> {
        let mut stmt = self.db.prepare_cached(
            "SELECT term FROM temp.vocab WHERE instr(term, ?1) > 1 ORDER BY doc DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![term, INFIX_LIMIT], |row| row.get(0))?;
        rows.collect()
    }

    pub fn vocabulary(&self) -> &Vocabulary {
        self.memory.get_or_init(|| {
            let started = Instant::now();
            let mut stmt = self
                .db
                .prepare("SELECT term, doc FROM temp.vocab WHERE length(term) >= 5")
                .expect("vocab");
            let mut text = String::new();
            let mut starts = Vec::new();
            let mut docs = Vec::new();
            let rows = stmt
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
                })
                .expect("rows");
            for row in rows {
                let (term, doc) = row.expect("row");
                if !is_latin_word(&term) {
                    continue;
                }
                starts.push(text.len());
                text.push_str(&term);
                text.push('\n');
                docs.push(doc);
            }
            Vocabulary {
                text,
                starts,
                docs,
                load: started.elapsed(),
            }
        })
    }

    pub fn infix_in_memory(&self, term: &str, cap: usize) -> Vec<String> {
        let vocabulary = self.vocabulary();
        let finder = memchr::memmem::Finder::new(term.as_bytes());
        let mut found: Vec<(i64, usize)> = Vec::new();
        let mut last = usize::MAX;
        for at in finder.find_iter(vocabulary.text.as_bytes()) {
            let n = vocabulary.starts.partition_point(|&s| s <= at) - 1;
            if vocabulary.starts[n] == at || n == last {
                continue;
            }
            last = n;
            found.push((-vocabulary.docs[n], n));
        }
        found.sort_unstable();
        found
            .into_iter()
            .take(cap)
            .map(|(_, n)| {
                let from = vocabulary.starts[n];
                let to = vocabulary.text[from..]
                    .find('\n')
                    .map_or(vocabulary.text.len(), |e| from + e);
                vocabulary.text[from..to].to_owned()
            })
            .collect()
    }

    pub fn infix_count(&self, term: &str) -> usize {
        self.infix_in_memory(term, usize::MAX).len()
    }

    fn guesses(&self, terms: &[Term]) -> rusqlite::Result<Vec<Vec<String>>> {
        let shortest = terms
            .iter()
            .filter(|t| tolerance(&t.text) > 0)
            .map(|t| t.text.chars().count() - tolerance(&t.text))
            .min()
            .unwrap_or(0);
        let mut near: Vec<Vec<(usize, i64, String)>> = vec![Vec::new(); terms.len()];
        let mut stmt = self
            .db
            .prepare_cached("SELECT term, doc FROM temp.vocab WHERE length(term) >= ?")?;
        let rows = stmt.query_map([shortest as i64], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        for row in rows {
            let (word, docs) = row?;
            for (term, found) in terms.iter().zip(near.iter_mut()) {
                if let Some(off) = distance(&term.text, &word, true)
                    && off > 0
                {
                    found.push((off, -docs, word.clone()));
                }
            }
        }
        Ok(near
            .into_iter()
            .map(|mut found| {
                found.sort();
                found.into_iter().take(GUESSES).map(|(_, _, w)| w).collect()
            })
            .collect())
    }

    fn run(&self, expression: &str) -> rusqlite::Result<Vec<(usize, f64)>> {
        let mut stmt = self
            .db
            .prepare_cached("SELECT rowid, bm25(fts) FROM fts WHERE fts MATCH ?1")?;
        let rows = stmt.query_map([expression], |row| {
            Ok((row.get::<_, i64>(0)? as usize - 1, row.get::<_, f64>(1)?))
        })?;
        rows.collect()
    }
}

fn quoted(word: &str) -> String {
    format!("\"{}\"", word.replace('"', "\"\""))
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Plan {
    pub infix: usize,
    pub memory: bool,
    pub stems: bool,
    pub typo: bool,
}

pub struct Found {
    pub hits: Vec<(usize, f64)>,
    pub terms: Vec<Term>,
}

fn is_latin_word(text: &str) -> bool {
    text.chars().all(char::is_alphanumeric) && !has_cjk(text)
}

fn group(index: &Index, tools: &Tools, plan: Plan, term: &Term, raw: &str) -> String {
    let base = index.transform(tools, &term.text);
    let column = if index.stems != Stemming::Off || index.tok == Tok::CjkBi {
        "text : "
    } else {
        ""
    };
    let single_unit = has_cjk(&term.text) && units(&term.text).split_whitespace().count() == 1;
    let mut ways = if index.tok == Tok::CjkBi && single_unit {
        vec![format!("uni : {}", quoted(base.trim()))]
    } else {
        vec![
            format!("{column}{}", quoted(&base)),
            format!("{column}{}*", quoted(&base)),
        ]
    };
    ways.extend(term.alike.iter().map(|w| format!("{column}{}", quoted(w))));
    if plan.stems && index.stems != Stemming::Off && is_latin_word(&term.text) {
        let typed: Vec<String> = raw
            .to_lowercase()
            .split_whitespace()
            .filter(|w| fold(w) == term.text)
            .map(str::to_owned)
            .collect();
        let mut forms: Vec<&str> = typed.iter().map(String::as_str).collect();
        forms.push(&term.text);
        if matches!(index.stems, Stemming::Detect(..)) {
            for (english, column) in [(true, "en"), (false, "es")] {
                let stems = tools.stems.of_forms_in(&forms, english);
                if !stems.is_empty() {
                    let any: Vec<String> = stems.iter().map(|s| quoted(s)).collect();
                    ways.push(format!("{column} : ({})", any.join(" OR ")));
                }
            }
            return format!("({})", ways.join(" OR "));
        }
        let stems = tools.stems.of_forms(&forms);
        if !stems.is_empty() {
            let any: Vec<String> = stems.iter().map(|s| quoted(s)).collect();
            ways.push(format!("stems : ({})", any.join(" OR ")));
        }
    }
    format!("({})", ways.join(" OR "))
}

pub fn words_search(
    index: &Index,
    tools: &Tools,
    plan: Plan,
    query: &str,
) -> rusqlite::Result<Found> {
    let mut terms = terms_of(query);
    if terms.is_empty() {
        return Ok(Found {
            hits: Vec::new(),
            terms,
        });
    }
    if plan.infix > 0 {
        for term in &mut terms {
            if is_latin_word(&term.text) && term.text.chars().count() >= plan.infix {
                term.alike = if plan.memory {
                    index.infix_in_memory(&term.text, INFIX_LIMIT as usize)
                } else {
                    index.infix(&term.text)?
                };
            }
        }
    }
    let expression = |terms: &[Term]| {
        terms
            .iter()
            .map(|t| group(index, tools, plan, t, query))
            .collect::<Vec<_>>()
            .join(" AND ")
    };
    let mut hits = index.run(&expression(&terms))?;
    if hits.is_empty() && plan.typo && terms.iter().any(|t| tolerance(&t.text) > 0) {
        let guesses = index.guesses(&terms)?;
        if guesses.iter().any(|g| !g.is_empty()) {
            for (term, guessed) in terms.iter_mut().zip(guesses) {
                term.alike.extend(guessed);
            }
            hits = index.run(&expression(&terms))?;
        }
    }
    Ok(Found { hits, terms })
}

fn like_pattern(term: &str) -> String {
    let mut out = String::from("%");
    for c in term.chars() {
        if matches!(c, '%' | '_' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('%');
    out
}

pub fn trigram_sets(index: &Index, term: &Term) -> rusqlite::Result<Vec<(usize, f64)>> {
    if term.text.chars().count() >= 3 {
        index.run(&quoted(&term.text))
    } else {
        let mut stmt = index
            .db
            .prepare_cached("SELECT id FROM items WHERE text LIKE ?1 ESCAPE '\\'")?;
        let rows = stmt.query_map([like_pattern(&term.text)], |row| {
            Ok((row.get::<_, i64>(0)? as usize - 1, 0.0))
        })?;
        rows.collect()
    }
}

pub fn trigram_search(index: &Index, query: &str) -> rusqlite::Result<Found> {
    let terms = terms_of(query);
    let long: Vec<String> = terms
        .iter()
        .filter(|t| t.text.chars().count() >= 3)
        .map(|t| quoted(&t.text))
        .collect();
    let short: Vec<String> = terms
        .iter()
        .filter(|t| t.text.chars().count() < 3)
        .map(|t| like_pattern(&t.text))
        .collect();
    let likes = vec!["items.text LIKE ? ESCAPE '\\'"; short.len()];
    let hits = if long.is_empty() {
        if short.is_empty() {
            Vec::new()
        } else {
            let sql = format!("SELECT id, 0.0 FROM items WHERE {}", likes.join(" AND "));
            let mut stmt = index.db.prepare_cached(&sql)?;
            let rows = stmt.query_map(params_from_iter(short.iter()), |row| {
                Ok((row.get::<_, i64>(0)? as usize - 1, row.get::<_, f64>(1)?))
            })?;
            rows.collect::<rusqlite::Result<Vec<_>>>()?
        }
    } else {
        let mut sql = String::from(
            "SELECT fts.rowid, bm25(fts) FROM fts JOIN items ON items.id = fts.rowid WHERE fts MATCH ?",
        );
        for like in &likes {
            sql.push_str(" AND ");
            sql.push_str(like);
        }
        let mut bound = vec![long.join(" AND ")];
        bound.extend(short);
        let mut stmt = index.db.prepare_cached(&sql)?;
        let rows = stmt.query_map(params_from_iter(bound.iter()), |row| {
            Ok((row.get::<_, i64>(0)? as usize - 1, row.get::<_, f64>(1)?))
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    Ok(Found { hits, terms })
}

pub fn dual_search(
    words: &Index,
    grams: &Index,
    tools: &Tools,
    query: &str,
    shortest: usize,
    plan: Plan,
) -> rusqlite::Result<Found> {
    let mut terms = terms_of(query);
    let mut found: Option<HashSet<usize>> = None;
    for term in &terms {
        let mut set: HashSet<usize> = words
            .run(&group(words, tools, plan, term, query))?
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        if !has_cjk(&term.text) && term.text.chars().count() >= shortest {
            set.extend(trigram_sets(grams, term)?.into_iter().map(|(id, _)| id));
        }
        found = Some(match found {
            Some(had) => had.intersection(&set).copied().collect(),
            None => set,
        });
    }
    let mut hits: Vec<(usize, f64)> = found
        .unwrap_or_default()
        .into_iter()
        .map(|id| (id, 0.0))
        .collect();
    if hits.is_empty() && terms.iter().any(|t| tolerance(&t.text) > 0) {
        let typed = words_search(words, tools, plan, query)?;
        hits = typed.hits;
        terms = typed.terms;
    }
    Ok(Found { hits, terms })
}

pub fn fuzzy_search(corpus: &Corpus, query: &str) -> Found {
    use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
    use nucleo_matcher::{Config, Matcher, Utf32Str};
    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);
    let mut buf = Vec::new();
    let hits = corpus
        .docs
        .iter()
        .enumerate()
        .filter_map(|(n, doc)| {
            pattern
                .score(Utf32Str::new(&doc.text, &mut buf), &mut matcher)
                .map(|score| (n, -f64::from(score)))
        })
        .collect();
    Found {
        hits,
        terms: terms_of(query),
    }
}
