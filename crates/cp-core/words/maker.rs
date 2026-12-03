use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

#[allow(clippy::duplicate_mod)]
#[path = "fold.rs"]
mod fold;
pub use fold::folded;

pub const REFERENCE: &str = "en";
pub const SEARCH: &str = "search";
pub const NUMBERS: &str = "numbers";
pub const GROUP_SIZE: &str = "groupSize";
pub const DECIMALS_BELOW: &str = "decimalsBelow";
pub const FORMS: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];
const OTHER: usize = 5;
const ZERO: usize = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub file: PathBuf,
    pub said: String,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.file.display(), self.said)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Made {
    pub code: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    Plain,
    Counted,
}

#[derive(Debug, Clone)]
struct Base {
    group: String,
    name: String,
    shape: Shape,
    vars: Vec<String>,
}

type Said = BTreeMap<String, BTreeMap<String, String>>;

struct Tongue {
    code: String,
    name: String,
    said: Said,
}

struct Problems(Vec<Problem>);

impl Problems {
    fn add(&mut self, file: &Path, said: impl Into<String>) {
        self.0.push(Problem {
            file: file.to_path_buf(),
            said: said.into(),
        });
    }
}

pub fn generate(dir: &Path) -> Result<Made, Vec<Problem>> {
    let mut problems = Problems(Vec::new());
    let codes = folders_in(dir, &mut problems);
    if !codes.iter().any(|code| code == REFERENCE) {
        problems.add(
            dir,
            format!("there is no {REFERENCE} folder to measure the others by"),
        );
        return Err(problems.0);
    }
    let groups = groups_in(&dir.join(REFERENCE).join("shell"), &mut problems);
    let tongues: Vec<Tongue> = codes
        .iter()
        .map(|code| tongue_of(dir, code, &groups, &mut problems))
        .collect();
    let reference = tongues
        .iter()
        .find(|one| one.code == REFERENCE)
        .map(|one| bases_of(dir, &one.said, &mut problems))
        .unwrap_or_default();
    for tongue in &tongues {
        check(dir, tongue, &reference, &mut problems);
    }
    let search = search_of(dir, &tongues, &mut problems);
    if !problems.0.is_empty() {
        return Err(problems.0);
    }
    let warnings = warnings_of(&tongues, &reference);
    Ok(Made {
        code: emitted(&tongues, &reference, &search),
        warnings,
    })
}

fn folders_in(dir: &Path, problems: &mut Problems) -> Vec<String> {
    let Ok(reading) = std::fs::read_dir(dir) else {
        problems.add(dir, "the locales folder cannot be read");
        return Vec::new();
    };
    let mut codes: Vec<String> = reading
        .filter_map(Result::ok)
        .filter(|one| one.path().join("meta.json").is_file())
        .filter_map(|one| one.file_name().to_str().map(str::to_owned))
        .collect();
    codes.sort();
    if codes.len() > usize::from(u8::MAX) {
        problems.add(dir, "there are more languages than a byte can count");
    }
    codes
}

fn groups_in(shell: &Path, problems: &mut Problems) -> Vec<String> {
    let mut groups = files_in(shell);
    groups.retain(|group| {
        let fit = named_well(group);
        if !fit {
            problems.add(
                &shell.join(format!("{group}.json")),
                "a group is named in lowercase letters and digits",
            );
        }
        fit
    });
    if groups.is_empty() {
        problems.add(shell, "the reference language has nothing to say");
    }
    groups
}

fn files_in(shell: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(shell)
        .map(|reading| {
            reading
                .filter_map(Result::ok)
                .filter(|one| one.path().is_file())
                .filter_map(|one| one.file_name().to_str().map(str::to_owned))
                .map(|name| name.strip_suffix(".json").unwrap_or(&name).to_owned())
                .collect()
        })
        .unwrap_or_default();
    found.sort();
    found
}

fn named_well(group: &str) -> bool {
    let mut letters = group.chars();
    letters.next().is_some_and(|one| one.is_ascii_lowercase())
        && letters.all(|one| one.is_ascii_lowercase() || one.is_ascii_digit())
}

fn tongue_of(dir: &Path, code: &str, groups: &[String], problems: &mut Problems) -> Tongue {
    let folder = dir.join(code);
    let name = name_of(&folder.join("meta.json"), problems);
    let shell = folder.join("shell");
    let present = files_in(&shell);
    for group in groups {
        if !present.contains(group) {
            problems.add(&shell.join(format!("{group}.json")), "this file is missing");
        }
    }
    let mut said = Said::new();
    for one in present {
        let file = shell.join(format!("{one}.json"));
        if !groups.contains(&one) || !file.is_file() {
            problems.add(&file, format!("{REFERENCE} has no such file"));
            continue;
        }
        said.insert(one, pairs_of(&file, problems));
    }
    Tongue {
        code: code.to_owned(),
        name,
        said,
    }
}

fn parsed(
    file: &Path,
    problems: &mut Problems,
) -> Option<serde_json::Map<String, serde_json::Value>> {
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(why) => {
            problems.add(file, format!("cannot be read: {why}"));
            return None;
        }
    };
    match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(serde_json::Value::Object(map)) => Some(map),
        Ok(_) => {
            problems.add(file, "the file holds no object");
            None
        }
        Err(why) => {
            problems.add(
                file,
                format!(
                    "invalid JSON at line {}, column {}: {why}",
                    why.line(),
                    why.column()
                ),
            );
            None
        }
    }
}

fn name_of(file: &Path, problems: &mut Problems) -> String {
    let name = parsed(file, problems)
        .and_then(|map| {
            map.get("name")
                .and_then(|one| one.as_str())
                .map(str::to_owned)
        })
        .unwrap_or_default();
    if name.trim().is_empty() {
        problems.add(file, "meta.name is missing or empty");
    }
    name
}

fn pairs_of(file: &Path, problems: &mut Problems) -> BTreeMap<String, String> {
    let mut pairs = BTreeMap::new();
    for (key, value) in parsed(file, problems).unwrap_or_default() {
        match value {
            serde_json::Value::String(said) => {
                pairs.insert(key, said);
            }
            serde_json::Value::Object(_) => {
                problems.add(file, format!("«{key}» nests an object; keys are flat"));
            }
            _ => problems.add(file, format!("«{key}» is not a string")),
        }
    }
    pairs
}

fn split(key: &str) -> (&str, Option<usize>) {
    if let Some((base, form)) = key.rsplit_once('_')
        && let Some(at) = FORMS.iter().position(|one| *one == form)
    {
        return (base, Some(at));
    }
    (key, None)
}

fn key_well(base: &str) -> bool {
    let mut letters = base.chars();
    letters.next().is_some_and(|one| one.is_ascii_lowercase())
        && letters.all(|one| one.is_ascii_alphanumeric())
}

pub fn vars_of(said: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = said;
    while let Some(open) = rest.find("{{") {
        let after = &rest[open + 2..];
        let Some(close) = after.find("}}") else {
            break;
        };
        let name = after[..close].to_owned();
        if !found.contains(&name) {
            found.push(name);
        }
        rest = &after[close + 2..];
    }
    found
}

fn bases_of(dir: &Path, said: &Said, problems: &mut Problems) -> Vec<Base> {
    let mut bases: Vec<Base> = Vec::new();
    for (group, pairs) in said {
        let file = dir
            .join(REFERENCE)
            .join("shell")
            .join(format!("{group}.json"));
        let mut forms: BTreeMap<&str, Vec<Option<usize>>> = BTreeMap::new();
        for key in pairs.keys() {
            let (base, form) = split(key);
            if !key_well(base) {
                problems.add(&file, format!("«{key}» is not a camelCase key"));
                continue;
            }
            forms.entry(base).or_default().push(form);
        }
        for (name, seen) in forms {
            let plain = seen.contains(&None);
            let counted = seen.iter().any(Option::is_some);
            if plain && counted {
                problems.add(&file, format!("«{name}» is both plain and counted"));
                continue;
            }
            if counted && !seen.contains(&Some(OTHER)) {
                problems.add(&file, format!("«{name}» has no _other form"));
            }
            let mut vars = Vec::new();
            for (key, value) in pairs {
                if split(key).0 == name {
                    for var in vars_of(value) {
                        if !vars.contains(&var) {
                            vars.push(var);
                        }
                    }
                }
            }
            bases.push(Base {
                group: group.clone(),
                name: name.to_owned(),
                shape: if counted {
                    Shape::Counted
                } else {
                    Shape::Plain
                },
                vars,
            });
        }
    }
    bases
}

fn base_for<'a>(
    reference: &'a [Base],
    group: &str,
    key: &str,
) -> Option<(&'a Base, Option<usize>)> {
    let (name, form) = split(key);
    let shape = if form.is_some() {
        Shape::Counted
    } else {
        Shape::Plain
    };
    reference
        .iter()
        .find(|one| one.group == group && one.name == name && one.shape == shape)
        .map(|one| (one, form))
}

fn check(dir: &Path, tongue: &Tongue, reference: &[Base], problems: &mut Problems) {
    for (group, pairs) in &tongue.said {
        let file = dir
            .join(&tongue.code)
            .join("shell")
            .join(format!("{group}.json"));
        for (key, value) in pairs {
            let Some((base, form)) = base_for(reference, group, key) else {
                problems.add(&file, format!("«{key}» is not a key in {REFERENCE}"));
                continue;
            };
            let here = vars_of(value);
            for var in &here {
                if !base.vars.contains(var) {
                    problems.add(
                        &file,
                        format!("«{key}» has a variable {REFERENCE} lacks: {{{{{var}}}}}"),
                    );
                }
            }
            for var in &base.vars {
                let spared = form == Some(ZERO) && var == "count";
                if !spared && !here.contains(var) {
                    problems.add(
                        &file,
                        format!("«{key}» is missing the variable {{{{{var}}}}}"),
                    );
                }
            }
            if group == NUMBERS
                && key == GROUP_SIZE
                && value.trim().parse::<u64>().ok().is_none_or(|size| size < 2)
            {
                problems.add(
                    &file,
                    format!("«{GROUP_SIZE}» is a whole number of at least 2"),
                );
            }
            if group == NUMBERS
                && key == DECIMALS_BELOW
                && value
                    .trim()
                    .parse::<i64>()
                    .ok()
                    .is_none_or(|below| below < 1)
            {
                problems.add(
                    &file,
                    format!("«{DECIMALS_BELOW}» is a whole number of at least 1"),
                );
            }
        }
    }
}

fn search_of(dir: &Path, tongues: &[Tongue], problems: &mut Problems) -> BTreeMap<String, String> {
    let mut found: BTreeMap<String, String> = BTreeMap::new();
    for tongue in tongues {
        let Some(pairs) = tongue.said.get(SEARCH) else {
            continue;
        };
        let file = dir
            .join(&tongue.code)
            .join("shell")
            .join(format!("{SEARCH}.json"));
        for (kind, words) in pairs {
            for word in words.split(',').map(folded).filter(|one| !one.is_empty()) {
                match found.get(&word) {
                    Some(other) if other != kind => problems.add(
                        &file,
                        format!("«{word}» points to both «{other}» and «{kind}»"),
                    ),
                    _ => {
                        found.insert(word, kind.clone());
                    }
                }
            }
        }
    }
    found
}

fn parent_of(code: &str) -> Option<&str> {
    code.rsplit_once('-').map(|(parent, _)| parent)
}

fn chain_of(code: &str, codes: &[&str]) -> Vec<usize> {
    let mut chain = Vec::new();
    let mut at = Some(code);
    while let Some(one) = at {
        if let Some(index) = codes.iter().position(|other| *other == one) {
            chain.push(index);
        }
        at = parent_of(one);
    }
    if let Some(reference) = codes.iter().position(|one| *one == REFERENCE)
        && !chain.contains(&reference)
    {
        chain.push(reference);
    }
    chain
}

fn spoken(tongue: &Tongue, base: &Base) -> bool {
    tongue.said.get(&base.group).is_some_and(|pairs| {
        pairs.keys().any(|key| {
            split(key).0 == base.name && (split(key).1.is_some()) == (base.shape == Shape::Counted)
        })
    })
}

fn warnings_of(tongues: &[Tongue], reference: &[Base]) -> Vec<String> {
    let codes: Vec<&str> = tongues.iter().map(|one| one.code.as_str()).collect();
    let wanted: Vec<&Base> = reference.iter().filter(|one| one.group != SEARCH).collect();
    let mut warnings = Vec::new();
    for tongue in tongues {
        let leans = chain_of(&tongue.code, &codes).len() > 2;
        if tongue.code == REFERENCE || leans || wanted.is_empty() {
            continue;
        }
        let missing = wanted.iter().filter(|base| !spoken(tongue, base)).count();
        if missing > 0 {
            let done = (wanted.len() - missing) * 100 / wanted.len();
            warnings.push(format!(
                "{}: {done}% translated ({missing} missing)",
                tongue.code
            ));
        }
    }
    warnings
}

pub fn constant_of(key: &str) -> String {
    let mut out = String::new();
    for one in key.chars() {
        if one.is_ascii_uppercase() && !out.is_empty() {
            out.push('_');
        }
        out.push(one.to_ascii_uppercase());
    }
    out
}

fn emitted(tongues: &[Tongue], reference: &[Base], search: &BTreeMap<String, String>) -> String {
    let codes: Vec<&str> = tongues.iter().map(|one| one.code.as_str()).collect();
    let plain: Vec<&Base> = reference
        .iter()
        .filter(|one| one.shape == Shape::Plain && one.group != SEARCH)
        .collect();
    let counted: Vec<&Base> = reference
        .iter()
        .filter(|one| one.shape == Shape::Counted && one.group != SEARCH)
        .collect();
    let mut out = String::new();
    let n = tongues.len();
    let reference_at = codes.iter().position(|one| *one == REFERENCE).unwrap_or(0);
    let _ = writeln!(out, "pub(crate) const LANGUAGES: usize = {n};");
    let _ = writeln!(out, "pub(crate) const REFERENCE: u8 = {reference_at};");
    let _ = writeln!(out, "pub(crate) const CODES: [&str; {n}] = {codes:?};");
    let names: Vec<&str> = tongues.iter().map(|one| one.name.as_str()).collect();
    let _ = writeln!(out, "pub(crate) const NAMES: [&str; {n}] = {names:?};");
    let every: Vec<String> = (0..n).map(|at| format!("super::Language({at})")).collect();
    let _ = writeln!(
        out,
        "pub(crate) const ALL: [super::Language; {n}] = [{}];",
        every.join(", ")
    );
    let chains: Vec<String> = codes
        .iter()
        .map(|code| format!("&{:?}", chain_of(code, &codes)))
        .collect();
    let _ = writeln!(
        out,
        "pub(crate) const CHAINS: [&[u8]; {n}] = [{}];",
        chains.join(", ")
    );
    let _ = writeln!(
        out,
        "pub(crate) const TEXTS: [[&str; {}]; {n}] = [",
        plain.len()
    );
    for code in &codes {
        let chain = chain_of(code, &codes);
        let row: Vec<String> = plain
            .iter()
            .map(|base| {
                let found = chain
                    .iter()
                    .find_map(|at| {
                        tongues[*at]
                            .said
                            .get(&base.group)
                            .and_then(|pairs| pairs.get(&base.name))
                    })
                    .map_or("", String::as_str);
                format!("{found:?}")
            })
            .collect();
        let _ = writeln!(out, "    [{}],", row.join(", "));
    }
    let _ = writeln!(out, "];");
    let _ = writeln!(
        out,
        "pub(crate) const COUNTS: [[[Option<&str>; 6]; {}]; {n}] = [",
        counted.len()
    );
    for tongue in tongues {
        let row: Vec<String> = counted
            .iter()
            .map(|base| {
                let forms: Vec<String> = FORMS
                    .iter()
                    .map(|form| {
                        tongue
                            .said
                            .get(&base.group)
                            .and_then(|pairs| pairs.get(&format!("{}_{form}", base.name)))
                            .map_or_else(|| "None".to_owned(), |said| format!("Some({said:?})"))
                    })
                    .collect();
                format!("[{}]", forms.join(", "))
            })
            .collect();
        let _ = writeln!(out, "    [{}],", row.join(", "));
    }
    let _ = writeln!(out, "];");
    let pairs: Vec<String> = search
        .iter()
        .map(|(word, kind)| format!("({word:?}, {kind:?})"))
        .collect();
    let _ = writeln!(
        out,
        "pub(crate) const SEARCH: [(&str, &str); {}] = [{}];",
        pairs.len(),
        pairs.join(", ")
    );
    let _ = writeln!(out, "pub mod words {{");
    let mut groups: Vec<&str> = reference
        .iter()
        .map(|one| one.group.as_str())
        .filter(|one| *one != SEARCH)
        .collect();
    groups.dedup();
    for group in groups {
        let _ = writeln!(out, "    pub mod {group} {{");
        for (at, base) in plain
            .iter()
            .enumerate()
            .filter(|(_, one)| one.group == group)
        {
            let _ = writeln!(
                out,
                "        pub const {}: crate::language::Text = crate::language::Text({at});",
                constant_of(&base.name)
            );
        }
        for (at, base) in counted
            .iter()
            .enumerate()
            .filter(|(_, one)| one.group == group)
        {
            let _ = writeln!(
                out,
                "        pub const {}: crate::language::Count = crate::language::Count({at});",
                constant_of(&base.name)
            );
        }
        let _ = writeln!(out, "    }}");
    }
    let _ = writeln!(out, "}}");
    out
}

#[cfg(test)]
#[path = "maker_test.rs"]
mod tests;
