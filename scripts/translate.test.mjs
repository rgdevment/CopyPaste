import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { refusal, report, scaffold, watch } from "./translate.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const good = path.join(here, "locales-fixtures", "good");
const script = path.join(here, "translate.mjs");

function withDir(body) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "translate-"));
  fs.cpSync(good, dir, { recursive: true });
  try {
    return body(dir);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

async function withDirAsync(body) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "translate-"));
  fs.cpSync(good, dir, { recursive: true });
  try {
    return await body(dir);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

const files = (dir) => fs.readdirSync(dir, { recursive: true }).map((f) => f.replace(/\\/g, "/")).sort();
const read = (dir, file) => fs.readFileSync(path.join(dir, file), "utf8");

test("refusal asks for a code when there is none", () => {
  assert.match(refusal(undefined), /Say which language/);
  assert.match(refusal(""), /Say which language/);
});

test("refusal rejects en because it is the reference", () => {
  assert.match(refusal("en"), /reference/);
});

test("refusal rejects a wrongly written code", () => {
  assert.match(refusal("pt-br"), /not a language code/);
});

test("refusal points an obsolete code to its current spelling", () => {
  const message = refusal("iw");
  assert.match(message, /he/);
  assert.match(message, /Use he as the folder name/);
});

test("refusal accepts real codes", () => {
  for (const code of ["fr", "pt-BR", "es-419", "zh-Hant"]) assert.equal(refusal(code), null, code);
});

test("scaffold copies every English file and adds an empty meta.json", () => {
  withDir((dir) => {
    const result = scaffold(dir, "fr");
    assert.equal(result.created, true);
    assert.equal(result.target, path.join(dir, "fr"));
    const of = (code, group) => files(path.join(dir, code, group));
    assert.deepEqual(of("fr", "app"), of("en", "app"));
    assert.deepEqual(of("fr", "shell"), of("en", "shell"));
    for (const file of ["app/settings.json", "shell/panel.json"]) assert.equal(read(dir, `fr/${file}`), read(dir, `en/${file}`));
    assert.deepEqual(files(path.join(dir, "fr")).filter((f) => !f.includes("/")).sort(), ["app", "meta.json", "shell"]);
    assert.deepEqual(JSON.parse(read(dir, "fr/meta.json")), { name: "" });
  });
});

test("scaffold on an existing folder changes nothing", () => {
  withDir((dir) => {
    scaffold(dir, "fr");
    fs.writeFileSync(path.join(dir, "fr/app/settings.json"), '{ "title": "Réglages" }');
    fs.rmSync(path.join(dir, "fr/shell/panel.json"));
    const before = files(path.join(dir, "fr"));
    const result = scaffold(dir, "fr");
    assert.equal(result.created, false);
    assert.deepEqual(files(path.join(dir, "fr")), before);
    assert.equal(read(dir, "fr/app/settings.json"), '{ "title": "Réglages" }');
    assert.equal(fs.existsSync(path.join(dir, "fr/shell/panel.json")), false);
  });
});

test("report right after scaffold shows only the missing name", () => {
  withDir((dir) => {
    scaffold(dir, "fr");
    const result = report(dir, "fr");
    assert.equal(result.errors, 1);
    assert.match(result.text, /needs a "name"/);
    assert.match(result.text, /1 error to fix\./);
    assert.match(result.text, /locales\/fr/);
  });
});

test("report has no errors once the language has a name", () => {
  withDir((dir) => {
    scaffold(dir, "fr");
    fs.writeFileSync(path.join(dir, "fr/meta.json"), '{ "name": "Français" }');
    const result = report(dir, "fr");
    assert.equal(result.errors, 0);
    assert.match(result.text, /No errors\./);
    assert.match(result.text, /fr: \d+ of \d+ texts/);
  });
});

test("report names the file and the line of a broken variable", () => {
  withDir((dir) => {
    scaffold(dir, "fr");
    fs.writeFileSync(path.join(dir, "fr/meta.json"), '{ "name": "Français" }');
    fs.writeFileSync(path.join(dir, "fr/app/settings.json"), read(dir, "fr/app/settings.json").replace("{{name}}", "{{nom}}"));
    const result = report(dir, "fr");
    assert.ok(result.errors >= 1);
    assert.match(result.text, /locales\/fr\/app\/settings\.json:3/);
    assert.match(result.text, /\{\{name\}\}/);
  });
});

test("report ignores problems of a language that only shares a prefix", () => {
  withDir((dir) => {
    fs.writeFileSync(path.join(dir, "es-CL/app/settings.json"), '{ "greeting": "Hola" }');
    const sibling = report(dir, "es-CL");
    assert.ok(sibling.errors > 0);
    const result = report(dir, "es");
    assert.equal(result.errors, 0);
    assert.doesNotMatch(result.text, /es-CL/);
  });
});

test("watch says once at the start, again after a save, and stops when asked", async () => {
  await withDirAsync(async (dir) => {
    scaffold(dir, "fr");
    const calls = [];
    let notify = () => {};
    const stop = watch(dir, "fr", (text) => {
      calls.push(text);
      notify();
    }, 20);
    try {
      assert.equal(calls.length, 1);
      assert.match(calls[0], /1 error to fix\./);
      const next = new Promise((resolve, reject) => {
        notify = () => (calls.length > 1 ? resolve() : undefined);
        setTimeout(() => reject(new Error("watch did not say again after a save")), 5000).unref();
      });
      await new Promise((resolve) => setTimeout(resolve, 200));
      fs.writeFileSync(path.join(dir, "fr/meta.json"), '{ "name": "Français" }');
      await next;
      assert.match(calls.at(-1), /No errors\./);
    } finally {
      stop();
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
    const seen = calls.length;
    fs.writeFileSync(path.join(dir, "fr/meta.json"), '{ "name": "Français 2" }');
    await new Promise((resolve) => setTimeout(resolve, 300));
    assert.equal(calls.length, seen);
  });
});

const run = (dir, ...args) =>
  spawnSync(process.execPath, [script, ...args, "--dir", dir, "--once"], { encoding: "utf8" });

test("the command makes the folder, then fails until the name is written", () => {
  withDir((dir) => {
    const first = run(dir, "fr");
    assert.equal(first.status, 1);
    assert.match(first.stdout, /Made locales\/fr\//);
    assert.match(first.stdout, /needs a "name"/);
    assert.ok(fs.existsSync(path.join(dir, "fr/meta.json")));
    fs.writeFileSync(path.join(dir, "fr/meta.json"), '{ "name": "Français" }');
    const second = run(dir, "fr");
    assert.equal(second.status, 0);
    assert.match(second.stdout, /already here/);
    assert.match(second.stdout, /No errors\./);
  });
});

test("the command says it is already here on a second run", () => {
  withDir((dir) => {
    run(dir, "fr");
    const again = run(dir, "fr");
    assert.match(again.stdout, /already here/);
    assert.equal(again.status, 1);
  });
});

test("the command refuses a bad code and creates nothing", () => {
  withDir((dir) => {
    const before = files(dir);
    for (const code of ["pt-br", "en", "iw"]) {
      const result = run(dir, code);
      assert.equal(result.status, 1, code);
      assert.ok(result.stderr.length > 0, code);
    }
    assert.deepEqual(files(dir), before);
  });
});

test("scaffold without English to copy refuses and leaves no folder behind", () => {
  withDir((dir) => {
    fs.rmSync(path.join(dir, "en/shell"), { recursive: true });
    assert.throws(() => scaffold(dir, "fr"), /nothing to copy/);
    assert.equal(fs.existsSync(path.join(dir, "fr")), false);
  });
});
