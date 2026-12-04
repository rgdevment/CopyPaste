import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { annotation, check, codeProblem, parents, parseJson, plain, summary, variables } from "./locales.mjs";

const good = path.join(path.dirname(fileURLToPath(import.meta.url)), "locales-fixtures", "good");

function sandbox(change) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "locales-"));
  fs.cpSync(good, dir, { recursive: true });
  const write = (file, text) => {
    fs.mkdirSync(path.dirname(path.join(dir, file)), { recursive: true });
    fs.writeFileSync(path.join(dir, file), text);
  };
  change({ write, remove: (file) => fs.rmSync(path.join(dir, file), { recursive: true }) });
  const result = check(dir, "locales");
  fs.rmSync(dir, { recursive: true, force: true });
  return result;
}

const errors = (result) => result.problems.filter((p) => p.level === "error");
const warnings = (result) => result.problems.filter((p) => p.level === "warning");

test("the sample languages are clean, and a regional {} inherits everything", () => {
  const result = check(good, "locales");
  assert.deepEqual(errors(result), []);
  const by = Object.fromEntries(result.languages.map((l) => [l.code, l.percent]));
  assert.deepEqual(by, { en: 100, es: 100, "es-CL": 100, zh: 60 });
});

test("missing texts are warnings, counted once per plural group", () => {
  const result = check(good, "locales");
  assert.equal(errors(result).length, 0);
  assert.equal(warnings(result).length, 2);
  assert.match(warnings(result)[0].message, /1 text is not translated yet.*tray\.quit/);
});

test("a missing file is an error that names the file", () => {
  const result = sandbox(({ remove }) => remove("es/shell/panel.json"));
  assert.equal(errors(result).length, 1);
  assert.equal(errors(result)[0].file, "locales/es/shell");
  assert.match(errors(result)[0].message, /shell\/panel\.json is missing/);
});

test("an extra file is an error", () => {
  const result = sandbox(({ write }) => write("es/app/other.json", "{}"));
  assert.match(errors(result)[0].message, /does not exist in en/);
  assert.equal(errors(result)[0].file, "locales/es/app/other.json");
});

test("anything else inside a language folder is an error, not silently ignored", () => {
  const result = sandbox(({ write }) => {
    write("es/notes.txt", "x");
    write("es/app/readme.md", "x");
    write("es/app/deep/more.json", "{}");
  });
  assert.deepEqual(errors(result).map((e) => e.file).sort(), ["locales/es/app/deep", "locales/es/app/readme.md", "locales/es/notes.txt"]);
});

test("a language folder without meta.json is an error", () => {
  const result = sandbox(({ remove }) => remove("es/meta.json"));
  assert.match(errors(result)[0].message, /no meta\.json/);
});

test("meta.json needs a name", () => {
  const empty = sandbox(({ write }) => write("es/meta.json", '{ "name": "  " }'));
  assert.match(errors(empty)[0].message, /needs a "name"/);
  const none = sandbox(({ write }) => write("es/meta.json", "{}"));
  assert.equal(errors(none).length, 1);
});

test("a key English does not have is an error with its line", () => {
  const result = sandbox(({ write }) => write("es/app/settings.json", '{\n  "title": "Ajustes",\n  "titel": "Ajustes"\n}'));
  const [error] = errors(result);
  assert.equal(error.line, 3);
  assert.match(error.message, /"titel" does not exist in English/);
});

test("a lost variable is an error and shows the English text", () => {
  const result = sandbox(({ write }) => write("es/app/settings.json", '{\n  "greeting": "Hola"\n}'));
  const [error] = errors(result);
  assert.equal(error.line, 2);
  assert.match(error.message, /lost \{\{name\}\}/);
  assert.match(error.message, /English: "Hello, \{\{name\}\}"/);
});

test("an invented or misspelled variable is an error", () => {
  const result = sandbox(({ write }) => write("es/app/settings.json", '{ "greeting": "Hola, {{nombre}}" }'));
  const messages = errors(result).map((e) => e.message);
  assert.equal(messages.length, 2);
  assert.ok(messages.some((m) => /lost \{\{name\}\}/.test(m)));
  assert.ok(messages.some((m) => /has \{\{nombre\}\}/.test(m)));
});

test("variables are checked in every plural form", () => {
  const result = sandbox(({ write }) => write("es/app/settings.json", '{\n  "days_one": "hace un día",\n  "days_other": "hace dias"\n}'));
  const lines = errors(result).map((e) => e.line);
  assert.deepEqual(lines, [2, 3]);
  assert.match(errors(result)[0].message, /"days_one" lost \{\{count\}\}/);
  assert.match(errors(result)[1].message, /"days_other" lost \{\{count\}\}/);
});

test("a plural form English lacks, like _few, is welcome, but still needs its variable", () => {
  const fine = sandbox(({ write }) => write("es/app/settings.json", '{ "days_few": "{{count}} dni" }'));
  assert.deepEqual(errors(fine), []);
  const lost = sandbox(({ write }) => write("es/app/settings.json", '{ "days_few": "dni" }'));
  assert.equal(errors(lost).length, 1);
});

test("a plural suffix on a key English does not have as plural is an error", () => {
  const result = sandbox(({ write }) => write("es/app/settings.json", '{ "title_few": "Ajustes" }'));
  assert.match(errors(result)[0].message, /"title_few" does not exist/);
});

test("a regional language falls back to its base for the percentage", () => {
  const result = sandbox(({ write }) => write("es-CL/app/settings.json", '{ "title": "Configuración" }'));
  assert.deepEqual(errors(result), []);
  assert.equal(result.languages.find((l) => l.code === "es-CL").percent, 100);
});

test("a language with no base falls back only to English", () => {
  const result = sandbox(({ remove }) => remove("es-CL"));
  assert.equal(result.languages.some((l) => l.code === "es-CL"), false);
  const orphan = sandbox(({ write }) => {
    write("pt-BR/meta.json", '{ "name": "Português (Brasil)" }');
    write("pt-BR/app/settings.json", "{}");
    write("pt-BR/shell/panel.json", "{}");
  });
  assert.equal(orphan.languages.find((l) => l.code === "pt-BR").percent, 0);
  assert.equal(warnings(orphan).length, 4);
});

test("invalid JSON is an error with the line where it went wrong", () => {
  const cases = [
    ['{\n  "a": "x"\n  "b": "y"\n}', 2, /comma is missing/],
    ['{\n  "a": "x",\n}', 2, /comma after the last item/],
    ["{\n  'a': 'x'\n}", 2, /double quotes/],
    ['{\n  "a": "x', 2, /quote is not closed/],
    ['{\n  "a" "x"\n}', 2, /colon/],
    ['{\n  "a": "x"\n', 3, /ends too soon/],
    ['{ "a": "x" } more', 1, /extra text/],
    ['{ "a": "line\nbreak" }', 1, /over the end of the line/],
    ['{ "a": "\\q" }', 1, /backslash/],
  ];
  for (const [text, line, message] of cases) {
    const result = sandbox(({ write }) => write("es/app/settings.json", text));
    const [error] = errors(result);
    assert.equal(error.line, line, text);
    assert.match(error.message, message, text);
    assert.match(error.message, /not valid JSON/);
  }
});

test("a value that is not text is an error", () => {
  const result = sandbox(({ write }) => write("es/app/settings.json", '{\n  "title": 3,\n  "tray": { "quit": ["a"] }\n}'));
  assert.deepEqual(errors(result).map((e) => e.line), [2, 3]);
});

test("a key written twice is an error", () => {
  const result = sandbox(({ write }) => write("es/app/settings.json", '{\n  "title": "A",\n  "title": "B"\n}'));
  assert.match(errors(result)[0].message, /appears twice/);
  assert.equal(errors(result)[0].line, 3);
});

test("a missing en/ folder is one clear error", () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "locales-"));
  const result = check(dir, "locales");
  fs.rmSync(dir, { recursive: true, force: true });
  assert.equal(errors(result).length, 1);
  assert.match(errors(result)[0].message, /no en\/ folder/);
});

test("parseJson accepts a BOM, unicode escapes and nesting", () => {
  const tree = parseJson('﻿{ "a": { "b": "\\u00e9\\n" } }');
  assert.equal(tree.entries[0].node.entries[0].node.value, "é\n");
});

test("variables reads names, spaces and format hints", () => {
  assert.deepEqual([...variables("{{a}} {{ b }} {{c, number}} {d}")], ["a", "b", "c"]);
});

test("parents walks from the region up to the language", () => {
  assert.deepEqual(parents("zh-Hant-TW"), ["zh-Hant", "zh"]);
  assert.deepEqual(parents("es"), []);
});

test("an annotation escapes what GitHub would otherwise cut", () => {
  const text = annotation({ level: "error", file: "locales/a,b:c/x.json", line: 4, message: "100%\nnext" });
  assert.equal(text, "::error file=locales/a%2Cb%3Ac/x.json,line=4::100%25%0Anext");
  assert.equal(annotation({ level: "warning", file: "f", message: "m" }), "::warning file=f::m");
});

test("the plain line carries the file and the line", () => {
  assert.match(plain({ level: "error", file: "f.json", line: 7, message: "m" }), /ERROR\s+f\.json:7\n\s+m/);
});

test("the summary lists every language with its percentage", () => {
  const text = summary(check(good, "locales"));
  assert.match(text, /\| 中文 \(`zh`\) \| 60% \| 3 of 5 \|/);
  assert.match(text, /No errors/);
});

test("codeProblem accepts real codes and explains the rest", () => {
  for (const code of ["fr", "pt-BR", "es-419", "zh-Hant", "zh-Hant-TW"]) assert.equal(codeProblem(code), null, code);
  assert.match(codeProblem("pt-br"), /not a language code/);
  assert.match(codeProblem("EN"), /not a language code/);
  assert.match(codeProblem("english"), /not a language code/);
  assert.match(codeProblem("iw"), /written as he today.*Use he/);
});

test("a misnamed language folder is an error on that folder", () => {
  const result = sandbox(({ write }) => {
    write("pt-br/meta.json", '{ "name": "Português" }');
    write("pt-br/app/settings.json", "{}");
    write("pt-br/shell/panel.json", "{}");
  });
  const own = errors(result).filter((e) => e.file === "locales/pt-br");
  assert.equal(own.length, 1);
  assert.match(own[0].message, /not a language code/);
  assert.match(own[0].message, /cannot pick a folder named like this/);
});

test("an obsolete folder name is an error that gives the current one", () => {
  const result = sandbox(({ write }) => {
    write("iw/meta.json", '{ "name": "Hebrew" }');
    write("iw/app/settings.json", "{}");
    write("iw/shell/panel.json", "{}");
  });
  assert.match(errors(result).find((e) => e.file === "locales/iw").message, /Use he as the folder name/);
});
