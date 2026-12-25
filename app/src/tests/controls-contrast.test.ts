import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const sheet = readFileSync("src/index.css", "utf8").replaceAll("\r\n", "\n");

const themeAt = (opening: string) => {
  const from = sheet.indexOf(opening);
  expect(from, opening).toBeGreaterThan(-1);
  const block = sheet.slice(from, sheet.indexOf("}", from));
  return (name: string) => {
    const said = new RegExp(`\\s${name}:\\s*([^;]+);`).exec(block);
    expect(said, `${name} in ${opening}`).not.toBeNull();
    return (said as RegExpExecArray)[1];
  };
};

const rules = [...sheet.replace(/\/\*[\s\S]*?\*\//g, "").matchAll(/([^{}]+)\{([^{}]*)\}/g)].map(
  ([, chosen, body]) => ({ chosen: chosen.trim().split(/\s*,\s*/), body }),
);

const wearing = (said: string) =>
  rules
    .filter(({ body }) => body.includes(said))
    .flatMap(({ chosen }) => chosen)
    .sort();

const light = (hex: string) => {
  expect(hex).toMatch(/^#[0-9a-f]{6}$/i);
  const [red, green, blue] = [1, 3, 5].map((at) => {
    const part = Number.parseInt(hex.slice(at, at + 2), 16) / 255;
    return part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
};

const contrast = (one: string, other: string) => {
  const [high, low] = [light(one), light(other)].sort((a, b) => b - a);
  return (high + 0.05) / (low + 0.05);
};

const THEMES = [
  ["light", ":root {"],
  ["dark from the system", ':root:not([data-theme="light"]) {'],
  ["dark chosen", ':root[data-theme="dark"] {'],
];

describe.each(THEMES)("the controls in %s", (_, opening) => {
  const against = (ink: string, grounds: string[], least: number) => {
    const worn = themeAt(opening);
    for (const ground of grounds) {
      expect(contrast(worn(ink), worn(ground)), `${ink} on ${ground}`).toBeGreaterThanOrEqual(
        least,
      );
    }
  };

  it("draws clearly the line under a field and the edge of switches, color squares and scrollbars", () => {
    against("--control-edge", ["--panel", "--rail", "--card", "--field"], 3);
  });

  it("fills the main button clearly on every surface, and writes legibly on it", () => {
    against("--accent", ["--panel", "--rail", "--card"], 3);
    against("--on-accent", ["--accent"], 4.5);
  });

  it("writes legibly on a card", () => {
    against("--ink", ["--card"], 4.5);
    against("--muted", ["--card"], 4.5);
  });

  it("shows a switch that is on", () => {
    against("--accent", ["--card"], 3);
    against("--on-accent", ["--accent"], 3);
  });
});

describe("the clear edge", () => {
  it("is worn by these alone, so nothing here holds dropdowns, segments or plain buttons to it", () => {
    expect(wearing("var(--control-edge)")).toEqual([
      ".field",
      ".font-drop input",
      ".font-options",
      ".knob",
      ".notices",
      ".pane",
      ".rail",
      ".secret input",
      ".token input",
      ".welcome-news-scroll",
    ]);
  });
});

describe("the main button", () => {
  it("is told apart by its fill, for it has no edge", () => {
    const drawn = rules.filter(({ chosen }) => chosen.includes(".strong"));
    expect(drawn).toHaveLength(1);
    expect(drawn[0].body).toMatch(/\sborder: 0;/);
    expect(drawn[0].body).toMatch(/\sbackground: var\(--accent\);/);
  });

  it("gets an edge when the system takes the fill away", () => {
    const forced = sheet.indexOf("@media (forced-colors: active) {");
    const edge = sheet.indexOf("button.strong {\n    border: 1px solid ButtonText;", forced);
    expect(forced).toBeGreaterThan(-1);
    expect(edge).toBeGreaterThan(forced);
    expect(sheet.slice(forced, edge)).not.toMatch(/^\}/m);
  });
});

describe("the controls in both dark themes", () => {
  it("have the same edge", () => {
    expect(themeAt(':root[data-theme="dark"] {')("--control-edge")).toBe(
      themeAt(':root:not([data-theme="light"]) {')("--control-edge"),
    );
  });
});

describe("the scrollbars", () => {
  it("are never drawn with the faint edge", () => {
    const said = sheet.match(/scrollbar-color:[^;]+;/g) ?? [];
    expect(said.length).toBeGreaterThan(0);
    expect(said.filter((one) => one.includes("var(--edge)"))).toEqual([]);
  });
});
