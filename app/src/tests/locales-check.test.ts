import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, describe, expect, it } from "vitest";

type Report = { errors: string[]; warnings: string[]; coverage: Record<string, number> };

// the build folder belongs to the node project, so it is loaded by a path the app project cannot follow
const checker = "../../build/locales-check.ts";
const { checkLocales } = (await import(checker)) as { checkLocales: (root: string) => Report };

const roots: string[] = [];

type Language = { meta?: unknown; files?: Record<string, unknown> };

function build(languages: Record<string, Language>): string {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "locales-"));
  roots.push(root);
  for (const [code, { meta, files }] of Object.entries(languages)) {
    fs.mkdirSync(path.join(root, code, "app"), { recursive: true });
    if (meta !== undefined) {
      fs.writeFileSync(path.join(root, code, "meta.json"), JSON.stringify(meta));
    }
    for (const [name, content] of Object.entries(files ?? {})) {
      fs.writeFileSync(
        path.join(root, code, "app", name),
        typeof content === "string" ? content : JSON.stringify(content),
      );
    }
  }
  return root;
}

const english = (): Language => ({
  meta: { name: "English" },
  files: {
    "common.json": {
      hello: "Hello",
      greet: "Hi {{name}}",
      item_one: "1 item",
      item_other: "{{count}} items",
    },
    "extra.json": { more: "More" },
  },
});

const spanish = (): Language => ({
  meta: { name: "Español" },
  files: {
    "common.json": {
      hello: "Hola",
      greet: "Hola {{name}}",
      item_one: "1 elemento",
      item_other: "{{count}} elementos",
    },
    "extra.json": { more: "Más" },
  },
});

const withCommon = (base: Language, common: Record<string, unknown>): Language => ({
  ...base,
  files: { ...base.files, "common.json": common },
});

afterEach(() => {
  for (const root of roots.splice(0)) {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

describe("the real locales folder", () => {
  const real = checkLocales(path.resolve(__dirname, "../../../locales"));

  it("has no errors: same files, same keys and same variables as English", () => {
    expect(real.errors).toEqual([]);
  });

  it("reports the coverage of every language but English", () => {
    expect(Object.keys(real.coverage).sort()).toEqual(["es", "zh-Hans", "zh-Hant"]);
    for (const percent of Object.values(real.coverage)) {
      expect(percent).toBeGreaterThan(0);
      expect(percent).toBeLessThanOrEqual(100);
    }
  });
});

describe("a valid set", () => {
  it("passes with no errors, no warnings and full coverage", () => {
    const report = checkLocales(build({ en: english(), es: spanish() }));
    expect(report).toEqual({ errors: [], warnings: [], coverage: { es: 100 } });
  });

  it("lets a language use the plural forms it has, not the ones English has", () => {
    const chinese = withCommon(
      { ...spanish(), meta: { name: "中文" } },
      { hello: "你好", greet: "你好 {{name}}", item_other: "{{count}} 条" },
    );
    const report = checkLocales(build({ en: english(), zh: chinese }));
    expect(report.errors).toEqual([]);
    expect(report.coverage.zh).toBe(100);
  });

  it("accepts a regional folder of empty files and gives it the coverage of its base", () => {
    const regional: Language = {
      meta: { name: "Español (Chile)" },
      files: { "common.json": {}, "extra.json": {} },
    };
    const report = checkLocales(build({ en: english(), es: spanish(), "es-CL": regional }));
    expect(report.errors).toEqual([]);
    expect(report.coverage["es-CL"]).toBe(100);
  });
});

describe("what the validator refuses", () => {
  const withSpanish = (change: (one: Language) => Language | undefined) => {
    const one = spanish();
    return checkLocales(build({ en: english(), es: change(one) ?? one }));
  };

  it("a file English has and the language lacks", () => {
    const report = withSpanish((one) => {
      delete one.files?.["extra.json"];
      return undefined;
    });
    expect(report.errors).toEqual([expect.stringContaining("es/app/extra.json: missing")]);
  });

  it("a file English does not have", () => {
    const report = withSpanish((one) => {
      one.files = { ...one.files, "stray.json": { a: "b" } };
      return undefined;
    });
    expect(report.errors).toEqual([expect.stringContaining("es/app/stray.json: not in en/")]);
  });

  it("a file that is not valid JSON", () => {
    const report = withSpanish((one) => {
      one.files = { ...one.files, "extra.json": "{ not json" };
      return undefined;
    });
    expect(report.errors).toEqual([expect.stringContaining("es/app/extra.json: not valid JSON")]);
  });

  it("a key English does not have", () => {
    const report = withSpanish((one) =>
      withCommon(one, { ...(one.files?.["common.json"] as object), ghost: "Fantasma" }),
    );
    expect(report.errors).toEqual([expect.stringContaining('"ghost" does not exist in en/')]);
  });

  it("a variable the translation lost", () => {
    const report = withSpanish((one) =>
      withCommon(one, { ...(one.files?.["common.json"] as object), greet: "Hola" }),
    );
    expect(report.errors).toEqual([expect.stringContaining("lost {{name}}")]);
  });

  it("a variable English does not have", () => {
    const report = withSpanish((one) =>
      withCommon(one, { ...(one.files?.["common.json"] as object), hello: "Hola {{who}}" }),
    );
    expect(report.errors).toEqual([expect.stringContaining("has {{who}}, which en/ does not")]);
  });

  it("a variable written with single braces", () => {
    const report = withSpanish((one) =>
      withCommon(one, { ...(one.files?.["common.json"] as object), greet: "Hola {name}" }),
    );
    expect(report.errors.some((one) => one.includes("single { or }"))).toBe(true);
  });

  it("a meta.json without a name", () => {
    const report = withSpanish((one) => ({ ...one, meta: {} }));
    expect(report.errors).toEqual([expect.stringContaining('"name" is missing')]);
  });

  it("a language without meta.json", () => {
    const report = withSpanish((one) => ({ ...one, meta: undefined }));
    expect(report.errors).toEqual([expect.stringContaining("es/meta.json: missing")]);
  });

  it("a plural form the language does not use", () => {
    const chinese = withCommon(
      { meta: { name: "中文" }, files: { "extra.json": { more: "更多" } } },
      { hello: "你好", greet: "你好 {{name}}", item_one: "1 条", item_other: "{{count}} 条" },
    );
    const report = checkLocales(build({ en: english(), zh: chinese }));
    expect(report.errors).toEqual([expect.stringContaining("ends in _one, which zh does not use")]);
  });

  it("a missing English", () => {
    const report = checkLocales(build({ es: spanish() }));
    expect(report.errors).toEqual([expect.stringContaining("reference language is missing")]);
  });
});

describe("what the validator only warns about", () => {
  it("keys left untranslated, with the percentage", () => {
    const one = spanish();
    const report = checkLocales(build({ en: english(), es: withCommon(one, { hello: "Hola" }) }));
    expect(report.errors).toEqual([]);
    expect(report.coverage.es).toBe(50);
    expect(report.warnings).toEqual([expect.stringContaining("es: 50 % translated")]);
  });
});
