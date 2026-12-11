use crate::Result;
use crate::inside::Vocabulary;
use crate::store::{Clauses, Filter};
use cp_core::search::{Term, has_units, holds, segmented, terms_of};
use cp_core::stem::Language;
use cp_core::typo::{distance, tolerance};
use rusqlite::functions::FunctionFlags;
use rusqlite::{Connection, Row, params, params_from_iter};

pub(crate) const EVERYWHERE: &str = "items.search_text || ' ' || items.search_label || ' ' \
                                     || items.search_app || ' ' || items.search_ocr";

const WORDLESS: &str =
    "(items.search_label = '' AND (items.kind IS 'image' OR items.search_text = ''))";

const GUESSES: usize = 8;

pub(crate) fn teach(db: &Connection) -> Result<()> {
    db.create_scalar_function(
        "cp_holds",
        2,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| {
            let text = ctx.get::<String>(0)?;
            let terms = ctx.get::<String>(1)?;
            Ok(holds(&text, &decode(&terms)))
        },
    )?;
    db.execute_batch(
        "CREATE VIRTUAL TABLE IF NOT EXISTS temp.items_words
             USING fts5vocab(main, items_fts, col);",
    )?;
    Ok(())
}

const WORDS: &str = "{search_text search_label search_app search_ocr}";
pub(crate) const WORD_COLUMNS: &str = "('search_text', 'search_label', 'search_app', 'search_ocr')";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Reach {
    Exact,
    Prefix,
    Near,
    Everything,
}

fn quoted(word: &str) -> String {
    format!("\"{}\"", word.replace('"', "\"\""))
}

fn stems_column(language: Language) -> &'static str {
    match language {
        Language::English => "search_stems_en",
        Language::Spanish => "search_stems_es",
    }
}

fn expression(terms: &[Term], reach: Reach, columns: bool) -> Option<String> {
    let groups: Vec<String> = terms
        .iter()
        .map(|term| {
            let indexed = segmented(&term.text);
            let mut words = vec![quoted(&indexed)];
            if !term.whole && reach != Reach::Exact {
                words.push(quoted(&indexed) + "*");
            }
            if matches!(reach, Reach::Near | Reach::Everything) {
                words.extend(term.alike.iter().map(|word| quoted(word)));
            }
            if reach == Reach::Everything {
                words.extend(term.inside.iter().map(|word| quoted(word)));
            }
            let words = if words.len() == 1 {
                words.remove(0)
            } else {
                format!("({})", words.join(" OR "))
            };
            if !columns {
                return words;
            }
            let mut ways = vec![format!("{WORDS} : {words}")];
            if matches!(reach, Reach::Near | Reach::Everything) && !term.whole {
                for language in Language::ALL {
                    let stems: Vec<String> = term.stems_in(language).map(quoted).collect();
                    if !stems.is_empty() {
                        ways.push(format!(
                            "{} : ({})",
                            stems_column(language),
                            stems.join(" OR ")
                        ));
                    }
                }
            }
            if ways.len() == 1 {
                ways.remove(0)
            } else {
                format!("({})", ways.join(" OR "))
            }
        })
        .collect();
    (!groups.is_empty()).then(|| groups.join(" AND "))
}

pub(crate) fn fts_expression(terms: &[Term]) -> Option<String> {
    expression(terms, Reach::Everything, true)
}

pub(crate) fn near_expression(term: &Term) -> Option<String> {
    expression(std::slice::from_ref(term), Reach::Near, true)
}

pub(crate) fn label_expression(terms: &[Term]) -> Option<String> {
    expression(terms, Reach::Everything, false)
}

pub(crate) fn encode(terms: &[Term]) -> String {
    terms
        .iter()
        .map(|term| {
            let mark = if term.whole { "w" } else { "o" };
            [mark, term.text.as_str()]
                .into_iter()
                .chain(term.alike.iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn decode(text: &str) -> Vec<Term> {
    text.lines()
        .filter_map(|line| {
            let mut words = line.split(' ');
            let whole = words.next()? == "w";
            let text = words.next()?.to_owned();
            Some(Term {
                text,
                whole,
                alike: words.map(str::to_owned).collect(),
                stems: Vec::new(),
                inside: Vec::new(),
                inside_wide: false,
            })
        })
        .collect()
}

pub(crate) struct Rank {
    pub(crate) sql: String,
    pub(crate) bound: Vec<String>,
}

const TIERS: i64 = 4;

pub(crate) fn rank_of(terms: &[Term]) -> Option<Rank> {
    let exact = expression(terms, Reach::Exact, true)?;
    let within = |tier: i64| {
        format!(
            "WHEN items.id IN (SELECT rowid FROM items_fts WHERE items_fts MATCH ?) THEN {tier}"
        )
    };
    let wider = terms
        .iter()
        .any(|term| !term.alike.is_empty() || !term.stems.is_empty());
    let inside = terms.iter().any(Term::goes_inside);
    let mut bound = vec![exact];
    let mut tiers = vec![within(0)];
    if wider || inside {
        bound.push(expression(terms, Reach::Prefix, true)?);
        tiers.push(within(1));
    }
    if wider && inside {
        bound.push(expression(terms, Reach::Near, true)?);
        tiers.push(within(2));
    }
    let last = if inside {
        3
    } else if wider {
        2
    } else {
        1
    };
    Some(Rank {
        sql: format!(
            "({WORDLESS}) * {TIERS} + CASE {} ELSE {last} END",
            tiers.join(" ")
        ),
        bound,
    })
}

pub(crate) fn terms_for(
    db: &Connection,
    vocabulary: &Vocabulary,
    filter: &Filter,
) -> Result<Option<Vec<Term>>> {
    let mut typed = filter.query.as_deref().map(terms_of).unwrap_or_default();
    vocabulary.fill(db, &mut typed)?;
    if typed
        .iter()
        .all(|term| term.inside_wide || tolerant(term) == 0)
    {
        return Ok(Some(typed));
    }
    let Some(clauses) = Clauses::of(filter, &typed, false, true) else {
        return Ok(Some(typed));
    };
    let sql = format!("SELECT EXISTS (SELECT 1 {})", clauses.source());
    let found: bool = db.query_row(&sql, params_from_iter(clauses.bound.iter()), |row| {
        row.get(0)
    })?;
    if found {
        return Ok(Some(typed));
    }
    guessed(db, typed)
}

fn tolerant(term: &Term) -> usize {
    if has_units(&term.text) {
        0
    } else {
        tolerance(&term.text)
    }
}

fn starts(term: &Term) -> Vec<char> {
    let reach = tolerant(term);
    if reach == 0 {
        return Vec::new();
    }
    let mut firsts: Vec<char> = term.text.chars().take(reach + 1).collect();
    firsts.sort_unstable();
    firsts.dedup();
    firsts
}

fn after(first: char) -> Option<char> {
    (first as u32 + 1..=char::MAX as u32).find_map(char::from_u32)
}

fn guessed(db: &Connection, mut terms: Vec<Term>) -> Result<Option<Vec<Term>>> {
    let shortest = terms
        .iter()
        .filter(|term| tolerant(term) > 0)
        .map(|term| term.text.chars().count() - tolerant(term))
        .min()
        .unwrap_or(0);
    let firsts: Vec<Vec<char>> = terms.iter().map(starts).collect();
    let mut wanted: Vec<char> = firsts.concat();
    wanted.sort_unstable();
    wanted.dedup();
    let mut near: Vec<Vec<(usize, i64, String)>> = vec![Vec::new(); terms.len()];
    let mut bounded = db.prepare_cached(&format!(
        "SELECT term, SUM(doc) FROM temp.items_words
         WHERE term >= ?1 AND term < ?2 AND length(term) >= ?3 AND col IN {WORD_COLUMNS}
         GROUP BY term"
    ))?;
    let mut open = db.prepare_cached(&format!(
        "SELECT term, SUM(doc) FROM temp.items_words
             WHERE term >= ?1 AND length(term) >= ?2 AND col IN {WORD_COLUMNS}
             GROUP BY term"
    ))?;
    for first in wanted {
        let from = first.to_string();
        let read = |row: &Row<'_>| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?));
        let rows: Vec<(String, i64)> = match after(first) {
            Some(next) => bounded
                .query_map(params![from, next.to_string(), shortest as i64], read)?
                .collect::<rusqlite::Result<_>>()?,
            None => open
                .query_map(params![from, shortest as i64], read)?
                .collect::<rusqlite::Result<_>>()?,
        };
        for (word, docs) in rows {
            for ((term, allowed), found) in terms.iter().zip(&firsts).zip(near.iter_mut()) {
                if !allowed.contains(&first) {
                    continue;
                }
                if let Some(off) = distance(&term.text, &word, !term.whole)
                    && off > 0
                {
                    found.push((off, -docs, word.clone()));
                }
            }
        }
    }
    for (term, mut found) in terms.iter_mut().zip(near) {
        found.sort();
        term.alike = found
            .into_iter()
            .take(GUESSES)
            .map(|(_, _, word)| word)
            .collect();
    }
    let guessed = terms.iter().any(|term| !term.alike.is_empty());
    Ok(guessed.then_some(terms))
}

#[cfg(test)]
#[path = "seek_test.rs"]
mod tests;
