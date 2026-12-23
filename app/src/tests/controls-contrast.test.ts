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

  it("draws their edge clearly on every surface", () => {
    against("--control-edge", ["--panel", "--rail", "--card", "--field"], 3);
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
