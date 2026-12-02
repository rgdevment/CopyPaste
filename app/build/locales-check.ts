import fs from "node:fs";
import path from "node:path";
import { fallbacksOf, REFERENCE } from "../src/resolve.ts";

export type Report = {
  errors: string[];
  warnings: string[];
  coverage: Record<string, number>;
};

type Files = Map<string, Record<string, string>>;

const PLURAL = /_(zero|one|two|few|many|other)$/;
const VARIABLE = /\{\{\s*(\w+)\s*(?:,[^}]*)?\}\}/g;
const LONE_BRACE = /(?<!\{)\{(?!\{)|(?<!\})\}(?!\})/;

const baseOf = (key: string) => key.replace(PLURAL, "");
const suffixOf = (key: string) => PLURAL.exec(key)?.[1];
const variablesOf = (text: string) => new Set([...text.matchAll(VARIABLE)].map((one) => one[1]));

function read(file: string, shown: string, errors: string[]): Record<string, unknown> | null {
  let parsed: unknown;
  try {
    parsed = JSON.parse(fs.readFileSync(file, "utf8"));
  } catch (error) {
    errors.push(`${shown}: not valid JSON (${(error as Error).message})`);
    return null;
  }
  if (typeof parsed !== "object" || parsed === null || Array.isArray(parsed)) {
    errors.push(`${shown}: must be one JSON object, like { "key": "text" }`);
    return null;
  }
  return parsed as Record<string, unknown>;
}

function jsonFiles(dir: string): string[] {
  return fs.existsSync(dir)
    ? fs
        .readdirSync(dir)
        .filter((one) => fs.statSync(path.join(dir, one)).isFile())
        .sort()
    : [];
}

function readLanguage(root: string, code: string, wanted: string[], errors: string[]): Files {
  const where = `${path.basename(root)}/${code}`;
  const metaFile = path.join(root, code, "meta.json");
  if (fs.existsSync(metaFile)) {
    const meta = read(metaFile, `${where}/meta.json`, errors);
    if (meta && (typeof meta.name !== "string" || meta.name.trim() === "")) {
      errors.push(`${where}/meta.json: "name" is missing; write the name of the language there`);
    }
  } else {
    errors.push(`${where}/meta.json: missing, and without it ${code} is not a language`);
  }

  const present = jsonFiles(path.join(root, code, "app"));
  for (const file of wanted.filter((one) => !present.includes(one))) {
    errors.push(`${where}/app/${file}: missing (en/ has it); copy it from en/`);
  }
  for (const file of present.filter((one) => !wanted.includes(one))) {
    errors.push(`${where}/app/${file}: not in en/, so it is never used; remove it`);
  }

  const files: Files = new Map();
  for (const file of present.filter((one) => wanted.includes(one))) {
    const shown = `${where}/app/${file}`;
    const table = read(path.join(root, code, "app", file), shown, errors);
    if (!table) {
      continue;
    }
    const flat: Record<string, string> = {};
    for (const [key, value] of Object.entries(table)) {
      if (typeof value !== "string") {
        errors.push(`${shown}: "${key}" must be text, not a number or a nested group`);
      } else if (LONE_BRACE.test(value)) {
        errors.push(`${shown}: "${key}" has a single { or }; variables are written {{name}}`);
      } else {
        flat[key] = value;
      }
    }
    files.set(file, flat);
  }
  return files;
}

function expectedFrom(english: Files): Map<string, Set<string>> {
  const expected = new Map<string, Set<string>>();
  for (const [file, table] of english) {
    for (const [key, text] of Object.entries(table)) {
      const id = `${file}\0${baseOf(key)}`;
      if (!expected.has(id) || suffixOf(key) !== "one") {
        expected.set(id, variablesOf(text));
      }
    }
  }
  return expected;
}

function checkKeys(
  code: string,
  shownRoot: string,
  files: Files,
  expected: Map<string, Set<string>>,
  errors: string[],
): Set<string> {
  const categories = new Set(new Intl.PluralRules(code).resolvedOptions().pluralCategories);
  const translated = new Set<string>();
  for (const [file, table] of files) {
    const shown = `${shownRoot}/${code}/app/${file}`;
    for (const [key, text] of Object.entries(table)) {
      const id = `${file}\0${baseOf(key)}`;
      const suffix = suffixOf(key);
      const need = expected.get(id);
      if (!need) {
        errors.push(`${shown}: "${key}" does not exist in en/, so it is never shown`);
        continue;
      }
      if (suffix && !categories.has(suffix as Intl.LDMLPluralRule)) {
        errors.push(`${shown}: "${key}" ends in _${suffix}, which ${code} does not use`);
        continue;
      }
      translated.add(id);
      const used = variablesOf(text);
      const optional = suffix && suffix !== "other" ? "count" : "";
      for (const name of need) {
        if (!used.has(name) && name !== optional) {
          errors.push(`${shown}: "${key}" lost {{${name}}}; keep it exactly as in en/`);
        }
      }
      for (const name of used) {
        if (!need.has(name)) {
          errors.push(`${shown}: "${key}" has {{${name}}}, which en/ does not have`);
        }
      }
    }
  }
  return translated;
}

export function checkLocales(root: string): Report {
  const report: Report = { errors: [], warnings: [], coverage: {} };
  const { errors, warnings } = report;
  const shownRoot = path.basename(root);
  if (!fs.existsSync(path.join(root, REFERENCE, "meta.json"))) {
    errors.push(`${shownRoot}/${REFERENCE}/meta.json: the reference language is missing`);
    return report;
  }

  const wanted = jsonFiles(path.join(root, REFERENCE, "app"));
  const folders = fs
    .readdirSync(root)
    .filter((one) => fs.statSync(path.join(root, one)).isDirectory())
    .sort();
  const tables = new Map(
    folders.map((code) => [code, readLanguage(root, code, wanted, errors)] as const),
  );
  const expected = expectedFrom(tables.get(REFERENCE) ?? new Map());

  for (const [code, files] of tables) {
    const translated = checkKeys(code, shownRoot, files, expected, errors);
    if (code === REFERENCE) {
      continue;
    }
    const inherited = new Set(translated);
    for (const parent of fallbacksOf(code).filter((one) => one !== REFERENCE)) {
      for (const [file, table] of tables.get(parent) ?? []) {
        for (const key of Object.keys(table)) {
          inherited.add(`${file}\0${baseOf(key)}`);
        }
      }
    }
    const covered = [...expected.keys()].filter((one) => inherited.has(one)).length;
    const percent = expected.size === 0 ? 100 : Math.floor((covered / expected.size) * 100);
    report.coverage[code] = percent;
    if (covered < expected.size) {
      warnings.push(
        `${shownRoot}/${code}: ${percent} % translated; ${expected.size - covered} of ${expected.size} keys fall back to the base language or English`,
      );
    }
  }
  return report;
}
