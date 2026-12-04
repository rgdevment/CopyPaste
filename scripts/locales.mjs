import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

const PLURAL = ["zero", "one", "two", "few", "many", "other"];
const GROUPS = ["app", "shell"];

class ReadError extends Error {
  constructor(message, line) {
    super(message);
    this.line = line;
  }
}

const describe = (char) => (char === "\n" ? "the end of the line" : `"${char}"`);

export function parseJson(source) {
  const text = source.charCodeAt(0) === 0xfeff ? source.slice(1) : source;
  let pos = 0;
  let line = 1;
  let lastLine = 1;

  const skip = () => {
    while (pos < text.length) {
      const c = text[pos];
      if (c === "\n") line++;
      else if (c !== " " && c !== "\t" && c !== "\r") break;
      pos++;
    }
  };
  const ended = () => new ReadError("The file ends too soon: a closing } or ] or quote is missing.", line);

  const readString = () => {
    const start = line;
    pos++;
    let out = "";
    while (pos < text.length) {
      const c = text[pos];
      if (c === '"') {
        pos++;
        return out;
      }
      if (c === "\n" || c === "\r") {
        throw new ReadError("Text goes over the end of the line. Close the quote, or write \\n for a line break.", start);
      }
      if (c === "\\") {
        const next = text[pos + 1];
        if (next === "u") {
          const hex = text.slice(pos + 2, pos + 6);
          if (!/^[0-9a-fA-F]{4}$/.test(hex)) throw new ReadError("A \\u escape needs four letters or digits after it.", line);
          out += String.fromCharCode(parseInt(hex, 16));
          pos += 6;
          continue;
        }
        const map = { '"': '"', "\\": "\\", "/": "/", b: "\b", f: "\f", n: "\n", r: "\r", t: "\t" };
        if (!(next in map)) {
          throw new ReadError(`A backslash must be followed by one of " \\ / b f n r t u, not ${describe(next ?? "\n")}. To show a backslash, write two.`, line);
        }
        out += map[next];
        pos += 2;
        continue;
      }
      if (c < " ") throw new ReadError("A control character is hiding inside the text. Delete it and type the text again.", line);
      out += c;
      pos++;
    }
    throw new ReadError("A quote is not closed: the text starts here and never ends.", start);
  };

  const readValue = () => {
    skip();
    if (pos >= text.length) throw ended();
    const c = text[pos];
    const at = line;
    if (c === "{") return readObject();
    if (c === '"') {
      const value = readString();
      lastLine = line;
      return { type: "string", line: at, value };
    }
    if (c === "[") {
      pos++;
      skipArray();
      return { type: "other", line: at, kind: "a list" };
    }
    const word = /^(?:true|false|null|-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)/.exec(text.slice(pos, pos + 40));
    if (word) {
      pos += word[0].length;
      lastLine = line;
      const kind = word[0] === "true" || word[0] === "false" ? "true/false" : word[0] === "null" ? "null" : "a number";
      return { type: "other", line: at, kind };
    }
    if (c === "'") throw new ReadError("Text must use double quotes (\"), not single quotes (').", line);
    throw new ReadError(`Unexpected ${describe(c)}. Text must be inside double quotes (").`, line);
  };

  const skipArray = () => {
    skip();
    if (text[pos] === "]") {
      pos++;
      lastLine = line;
      return;
    }
    for (;;) {
      readValue();
      skip();
      if (text[pos] === ",") {
        pos++;
        continue;
      }
      if (text[pos] === "]") {
        pos++;
        lastLine = line;
        return;
      }
      throw pos >= text.length ? ended() : new ReadError("A comma is missing after the previous item.", lastLine);
    }
  };

  const readObject = () => {
    const at = line;
    pos++;
    const entries = [];
    skip();
    if (text[pos] === "}") {
      pos++;
      lastLine = line;
      return { type: "object", line: at, entries };
    }
    for (;;) {
      skip();
      if (pos >= text.length) throw ended();
      if (text[pos] === "}") throw new ReadError("There is a comma after the last item. Delete that comma.", lastLine);
      if (text[pos] !== '"') throw new ReadError(`Expected a key in double quotes here, found ${describe(text[pos])}.`, line);
      const keyLine = line;
      const key = readString();
      skip();
      if (text[pos] !== ":") throw pos >= text.length ? ended() : new ReadError(`A colon (:) is missing after "${key}".`, line);
      pos++;
      const node = readValue();
      entries.push({ key, line: keyLine, node });
      skip();
      if (text[pos] === ",") {
        pos++;
        continue;
      }
      if (text[pos] === "}") {
        pos++;
        lastLine = line;
        return { type: "object", line: at, entries };
      }
      throw pos >= text.length ? ended() : new ReadError("A comma is missing after the previous line.", lastLine);
    }
  };

  const root = readValue();
  skip();
  if (pos < text.length) throw new ReadError("There is extra text after the end of the file's content.", line);
  return root;
}

export function flatten(node, report, prefix = "", out = new Map()) {
  const seen = new Set();
  for (const { key, line, node: child } of node.entries) {
    const full = prefix ? `${prefix}.${key}` : key;
    if (seen.has(key)) report(line, `The key "${full}" appears twice. Keep one.`);
    seen.add(key);
    if (child.type === "object") flatten(child, report, full, out);
    else if (child.type === "string") out.set(full, { line, value: child.value });
    else report(line, `The value of "${full}" must be text in double quotes, not ${child.kind}.`);
  }
  return out;
}

export const variables = (text) => new Set([...text.matchAll(/\{\{\s*([\w.]+)\s*(?:,[^}]*)?\}\}/g)].map((m) => m[1]));

const list = (set) => [...set].map((v) => `{{${v}}}`).join(", ");
const preview = (text) => (text.length > 60 ? `${text.slice(0, 57)}...` : text);

const plural = (key) => {
  const m = /^(.*)_(zero|one|two|few|many|other)$/.exec(key);
  return m ? { base: m[1], form: m[2] } : null;
};

export const parents = (code) => {
  const parts = code.split("-");
  const out = [];
  while (parts.length > 1) {
    parts.pop();
    out.push(parts.join("-"));
  }
  return out;
};

export function codeProblem(code) {
  if (!/^[a-z]{2,3}(?:-[A-Z][a-z]{3})?(?:-(?:[A-Z]{2}|\d{3}))?$/.test(code)) {
    return `"${code}" is not a language code. Write the language in two or three lowercase letters, then a region in capitals if your words differ by country: fr, pt-BR, es-419, zh-Hant.`;
  }
  let locale;
  try {
    locale = new Intl.Locale(code);
  } catch {
    return `"${code}" is not a language code that exists.`;
  }
  const spelled = [locale.language, locale.script, locale.region].filter(Boolean).join("-");
  if (spelled !== code) return `"${code}" is written as ${spelled} today. Use ${spelled} as the folder name.`;
  return null;
}

const isJsonFile = (dir, f) => f.endsWith(".json") && fs.statSync(path.join(dir, f)).isFile();

const listJson = (dir) => (fs.existsSync(dir) ? fs.readdirSync(dir).filter((f) => isJsonFile(dir, f)).sort() : []);

function flagStrays(dir, base, add) {
  const place = (name) => path.join(dir, name);
  for (const name of fs.readdirSync(dir)) {
    const known = name === "meta.json" || (GROUPS.includes(name) && fs.statSync(place(name)).isDirectory());
    if (!known) add("error", `${base}/${name}`, undefined, "Nothing reads this. A language holds only meta.json and the app/ and shell/ folders. Delete it.");
  }
  for (const group of GROUPS.filter((g) => fs.existsSync(place(g)) && fs.statSync(place(g)).isDirectory())) {
    for (const name of fs.readdirSync(place(group)).filter((f) => !isJsonFile(place(group), f))) {
      add("error", `${base}/${group}/${name}`, undefined, "Nothing reads this: only .json files go in this folder, and no sub-folders. Delete it or move it out.");
    }
  }
}

function load(file, display, problems) {
  const error = (line, message) => problems.push({ level: "error", file: display, line, message });
  let text;
  try {
    text = fs.readFileSync(file, "utf8");
  } catch (e) {
    error(undefined, `This file cannot be read: ${e.message}`);
    return null;
  }
  let tree;
  try {
    tree = parseJson(text);
  } catch (e) {
    if (!(e instanceof ReadError)) throw e;
    error(e.line, `This file is not valid JSON. ${e.message}`);
    return null;
  }
  if (tree.type !== "object") {
    error(1, "The file must hold one { ... } with keys inside.");
    return null;
  }
  return { flat: flatten(tree, error) };
}

const unitsOf = (flat) => {
  const set = new Set();
  for (const key of flat.keys()) {
    const p = plural(key);
    set.add(p && flat.has(`${p.base}_other`) ? `${p.base}_*` : key);
  }
  return set;
};

function checkKeys(code, display, flat, en, add) {
  for (const [key, { line, value }] of flat) {
    const p = plural(key);
    const isPluralForm = p && en.has(`${p.base}_other`);
    if (!en.has(key) && !isPluralForm) {
      add("error", display, line, `The key "${key}" does not exist in English. A translation cannot rename or add keys: delete this line, or ask for the key to be added to en/ first.`);
      continue;
    }
    const english = en.get(key) ?? en.get(`${p.base}_other`);
    const mine = variables(value);
    const need = variables(english.value);
    let allowed = need;
    if (isPluralForm) {
      allowed = new Set();
      for (const f of PLURAL) for (const v of variables(en.get(`${p.base}_${f}`)?.value ?? "")) allowed.add(v);
    }
    const lost = [...need].filter((v) => !mine.has(v));
    const invented = [...mine].filter((v) => !allowed.has(v));
    const english60 = `English: "${preview(english.value)}"`;
    if (lost.length) add("error", display, line, `"${key}" lost ${list(lost)}. Keep it exactly as written, braces included, inside the translated text. ${english60}`);
    if (invented.length) add("error", display, line, `"${key}" has ${list(invented)}, which the English text does not have. Variables cannot be changed or invented; check the spelling. ${english60}`);
  }
}

export function check(dir, shown = dir.replace(/\\/g, "/")) {
  const problems = [];
  const add = (level, file, line, message) => problems.push({ level, file, line, message });
  const languages = [];

  if (!fs.existsSync(path.join(dir, "en"))) {
    add("error", shown, undefined, "There is no en/ folder. English is the reference every other language is compared with.");
    return { problems, languages };
  }
  const codes = fs
    .readdirSync(dir)
    .filter((c) => fs.statSync(path.join(dir, c)).isDirectory())
    .sort((a, b) => (a === "en" ? -1 : b === "en" ? 1 : a.localeCompare(b)));

  const reference = new Map();
  const fileLists = {};
  for (const group of GROUPS) {
    fileLists[group] = listJson(path.join(dir, "en", group));
    for (const name of fileLists[group]) {
      const loaded = load(path.join(dir, "en", group, name), `${shown}/en/${group}/${name}`, problems);
      reference.set(`${group}/${name}`, loaded ? loaded.flat : new Map());
    }
  }
  let total = 0;
  for (const flat of reference.values()) total += unitsOf(flat).size;

  const own = new Map();
  const names = new Map();
  for (const code of codes) {
    const base = `${shown}/${code}`;
    const misnamed = codeProblem(code);
    if (misnamed) add("error", base, undefined, `${misnamed} The app cannot pick a folder named like this.`);
    const metaFile = path.join(dir, code, "meta.json");
    if (!fs.existsSync(metaFile)) {
      add("error", base, undefined, "This folder has no meta.json, so the language does not exist yet. Copy en/meta.json and change the name.");
    } else {
      const meta = load(metaFile, `${base}/meta.json`, problems);
      const name = meta?.flat.get("name");
      if (meta && (!name || !name.value.trim())) {
        add("error", `${base}/meta.json`, name?.line ?? 1, 'meta.json needs a "name": the language written in its own words, as people will see it in the selector.');
      }
      if (name?.value.trim()) names.set(code, name.value);
    }
    flagStrays(path.join(dir, code), base, add);
    const files = new Map();
    own.set(code, files);
    if (code === "en") continue;
    for (const group of GROUPS) {
      const have = listJson(path.join(dir, code, group));
      for (const name of fileLists[group]) {
        if (!have.includes(name)) {
          add("error", `${base}/${group}`, undefined, `The file ${group}/${name} is missing. Every language needs the same files as en/. Copy it from locales/en/${group}/${name}.`);
        }
      }
      for (const name of have) {
        const display = `${base}/${group}/${name}`;
        const loaded = load(path.join(dir, code, group, name), display, problems);
        if (!fileLists[group].includes(name)) {
          add("error", display, undefined, "This file does not exist in en/, so nothing uses it. Delete it, or add it to en/ first.");
          continue;
        }
        if (loaded) files.set(`${group}/${name}`, { flat: loaded.flat, display });
      }
    }
  }

  for (const code of codes) {
    if (code === "en") continue;
    for (const [id, { flat, display }] of own.get(code)) checkKeys(code, display, flat, reference.get(id), add);
  }

  for (const code of codes) {
    let done = total;
    if (code !== "en") {
      done = 0;
      const chain = [code, ...parents(code)].filter((c) => own.has(c) && c !== "en");
      for (const [id, en] of reference) {
        const missing = [];
        for (const unit of unitsOf(en)) {
          const keys = unit.endsWith("_*") ? PLURAL.map((f) => `${unit.slice(0, -2)}_${f}`) : [unit];
          const found = chain.some((c) => keys.some((k) => own.get(c).get(id)?.flat.has(k)));
          if (found) done++;
          else missing.push(unit.replace(/_\*$/, ""));
        }
        const mine = own.get(code).get(id);
        if (missing.length && mine) {
          const some = missing.slice(0, 5).join(", ") + (missing.length > 5 ? `, and ${missing.length - 5} more` : "");
          add("warning", mine.display, 1, `${missing.length} ${missing.length === 1 ? "text is" : "texts are"} not translated yet and will show in English: ${some}.`);
        }
      }
    }
    languages.push({ code, name: names.get(code) ?? code, done, total, percent: total ? Math.floor((done * 100) / total) : 100 });
  }
  return { problems, languages };
}

const escapeData = (s) => s.replace(/%/g, "%25").replace(/\r/g, "%0D").replace(/\n/g, "%0A");
const escapeProperty = (s) => escapeData(s).replace(/:/g, "%3A").replace(/,/g, "%2C");

export function annotation({ level, file, line, message }) {
  const where = [`file=${escapeProperty(file)}`];
  if (line) where.push(`line=${line}`);
  return `::${level} ${where.join(",")}::${escapeData(message)}`;
}

export function plain({ level, file, line, message }) {
  return `${level === "error" ? "ERROR  " : "warning"} ${file}${line ? `:${line}` : ""}\n         ${message}`;
}

export function summary({ problems, languages }) {
  const errors = problems.filter((p) => p.level === "error").length;
  const rows = languages.map((l) => `| ${l.name} (\`${l.code}\`) | ${l.percent}% | ${l.done} of ${l.total} |`);
  return [
    "### Translation progress",
    "",
    errors
      ? `**${errors} ${errors === 1 ? "error needs" : "errors need"} fixing before this can be merged.**`
      : "No errors. Texts not translated yet show in English until someone translates them.",
    "",
    "| Language | Translated | Texts |",
    "| :-- | --: | --: |",
    ...rows,
    "",
  ].join("\n");
}

function main(argv) {
  const dirIndex = argv.indexOf("--dir");
  const dir = (dirIndex >= 0 && argv[dirIndex + 1]) || "locales";
  const github = argv.includes("--github") || process.env.GITHUB_ACTIONS === "true";
  const result = check(dir, path.relative(process.cwd(), dir).replace(/\\/g, "/") || dir);
  for (const p of result.problems) console.log(github ? annotation(p) : plain(p));
  console.log("");
  for (const l of result.languages) console.log(`${l.code.padEnd(10)} ${String(l.percent).padStart(3)}%  ${l.done}/${l.total}  ${l.name}`);
  if (process.env.GITHUB_STEP_SUMMARY) fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${summary(result)}\n`);
  const errors = result.problems.filter((p) => p.level === "error").length;
  console.log(errors ? `\n${errors} ${errors === 1 ? "error" : "errors"} to fix.` : "\nNo errors.");
  return errors ? 1 : 0;
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) process.exitCode = main(process.argv.slice(2));
