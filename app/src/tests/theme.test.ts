import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";
import { wearSystem } from "../core";

const sheet = readFileSync("src/index.css", "utf8");

describe("the three themes", () => {
  it("light is the base, so with no choice it does not fall to dark", () => {
    const root = sheet.slice(sheet.indexOf(":root {"), sheet.indexOf("}"));
    expect(root).toContain("--panel: #eeeff4");
    expect(root).toContain("color-scheme: light");
  });

  it("the system one follows the system", () => {
    expect(sheet).toContain("@media (prefers-color-scheme: dark)");
    expect(sheet).toContain(':root:not([data-theme="light"])');
  });

  it("choosing one wins over what the system says, both ways", () => {
    expect(sheet).toContain(':root[data-theme="dark"]');
    const guarded = sheet.indexOf(':root:not([data-theme="light"])');
    expect(guarded).toBeGreaterThan(-1);
  });
});

describe("the colours of the preview", () => {
  const read = [...new Set([...sheet.matchAll(/var\(--m-([a-z-]+)/g)].map((one) => one[1]))];

  it.each([
    ["light", "the base", "\n.preview {"],
    ["dark", "the system", ':root:not([data-theme="light"]) .preview {'],
    ["dark", "the chosen", ':root[data-theme="dark"] .preview {'],
  ])("takes every one it reads from the %s paint in %s block", (mode, _, opens) => {
    const from = sheet.indexOf(opens);
    expect(from).toBeGreaterThan(-1);
    const block = sheet.slice(from, sheet.indexOf("}", from));
    expect(read.length).toBeGreaterThan(0);
    expect(read.filter((name) => !block.includes(`--m-${name}: var(--${mode}-${name});`))).toEqual(
      [],
    );
  });
});

describe("the measures of each system", () => {
  const root = document.documentElement;

  afterEach(() => {
    vi.restoreAllMocks();
    delete root.dataset.system;
  });

  it.each([
    ["Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15", "mac"],
    ["Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36", undefined],
  ])("%s", (agent, system) => {
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agent);
    wearSystem();
    expect(root.dataset.system).toBe(system);
  });

  it("a Mac has its own sizes in the sheet and the same corners", () => {
    const from = sheet.indexOf(':root[data-system="mac"] {');
    expect(from).toBeGreaterThan(-1);
    const block = sheet.slice(from, sheet.indexOf("}", from));
    expect(block).toContain("--fs-body: 13px");
    expect(block).not.toContain("--r-");
  });
});

describe("the preview in high contrast", () => {
  it("does not take the margins of the main button, which is strong too", () => {
    expect(sheet).toContain(".shell button.strong {");
    expect(sheet).not.toMatch(/\.shell \.strong\b/);
  });
});
