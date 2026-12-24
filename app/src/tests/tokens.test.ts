import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type { Choices, Kept } from "../core";
import {
  contrast,
  hexOf,
  MODES,
  mix,
  ownOf,
  READABLE,
  readsLight,
  rgbOf,
  type Sheet,
  unreadable,
  withToken,
  wornOf,
} from "../tokens";

const KEPT: Kept = {
  locale: "es",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 0,
};

const CHOICES = {
  accents: [
    {
      id: "indigo",
      light: "#4F46E5",
      dark: "#A5B4FC",
      lightSelected: "#E5EBFF",
      darkSelected: "#2C3364",
    },
    {
      id: "teal",
      light: "#0F766E",
      dark: "#5EEAD4",
      lightSelected: "#D1F4EF",
      darkSelected: "#1C4740",
    },
  ],
} as unknown as Choices;

describe("reading and writing a colour", () => {
  it("reads six or three digits in any case and trimmed, and refuses the rest", () => {
    expect(rgbOf("#FF8800")).toBe(0xff8800);
    expect(rgbOf("#ff8800")).toBe(0xff8800);
    expect(rgbOf("#f80")).toBe(0xff8800);
    expect(rgbOf("  #0a84ff ")).toBe(0x0a84ff);
    for (const bad of ["FF8800", "#FF8800FF", "#GG8800", "#12", "#", "", "  ", null, undefined]) {
      expect(rgbOf(bad)).toBeNull();
    }
  });

  it("writes six uppercase digits, padded", () => {
    expect(hexOf(0xff8800)).toBe("#FF8800");
    expect(hexOf(0x00000a)).toBe("#00000A");
    expect(hexOf(0)).toBe("#000000");
  });

  it("mixes at the ends and in the middle, clamped like the panel does", () => {
    expect(mix("#102030", "#A0B0C0", 1)).toBe("#102030");
    expect(mix("#102030", "#A0B0C0", 0)).toBe("#A0B0C0");
    expect(mix("#000000", "#FFFFFF", 0.5)).toBe("#808080");
  });

  it("measures the contrast from one to twenty-one, the same both ways", () => {
    expect(contrast("#000000", "#FFFFFF")).toBeCloseTo(21, 9);
    expect(contrast("#336699", "#336699")).toBeCloseTo(1, 9);
    expect(contrast("#4F46E5", "#F7F8FB")).toBeCloseTo(contrast("#F7F8FB", "#4F46E5"), 12);
  });
});

describe("the colours kept", () => {
  it("keeps only the valid ones of a mode, in uppercase", () => {
    const kept: Kept = {
      ...KEPT,
      colors: {
        light: { accent: "nope", text: "#f80", card: "#102030" },
        dark: { border: "#abc" },
      },
    };
    expect(ownOf(kept, "light")).toEqual({ text: "#FF8800", card: "#102030" });
    expect(ownOf(kept, "dark")).toEqual({ border: "#AABBCC" });
    expect(ownOf({ ...KEPT, colors: null }, "light")).toEqual({});
    expect(ownOf(KEPT, "dark")).toEqual({});
  });

  it("wears the preset when nothing is own, with the accent chosen", () => {
    const worn = wornOf({ ...KEPT, accent: "teal" }, CHOICES, "dark");
    expect(worn.accent).toBe("#5EEAD4");
    expect(worn.highlight).toBe("#1C4740");
    expect(worn.background).toBe("#131622");
    expect(worn.card).toBe("#1F2437");
  });

  it("ignores the own colours under high contrast", () => {
    const kept: Kept = {
      ...KEPT,
      "high-contrast": true,
      colors: { dark: { accent: "#FF8800", background: "#000000" } },
    };
    const worn = wornOf(kept, CHOICES, "dark");
    expect(worn.accent).toBe("#A5B4FC");
    expect(worn.background).toBe("#131622");
  });

  it("derives the highlight from an own accent unless an own highlight is chosen", () => {
    const accent: Kept = {
      ...KEPT,
      colors: { light: { accent: "#FF8800", background: "#FFFFFF" } },
    };
    expect(wornOf(accent, CHOICES, "light").highlight).toBe(mix("#FF8800", "#FFFFFF", 0.12));
    const both: Kept = { ...KEPT, colors: { light: { accent: "#FF8800", highlight: "#123456" } } };
    expect(wornOf(both, CHOICES, "light").highlight).toBe("#123456");
  });

  it("stays in step with the panel for an own orange accent on dark", () => {
    const kept: Kept = { ...KEPT, colors: { dark: { accent: "#FF8800" } } };
    const worn = wornOf(kept, CHOICES, "dark");
    expect(worn.accent).toBe("#FF8800");
    expect(worn.highlight).toBe("#43342E");
    expect(wornOf(kept, CHOICES, "light").accent).toBe("#4F46E5");
  });
});

describe("what reads badly", () => {
  it("says nothing on the defaults of any accent offered", () => {
    for (const accent of ["indigo", "teal"]) {
      expect(unreadable({ ...KEPT, accent }, CHOICES)).toEqual([]);
    }
    expect(unreadable(KEPT, null)).toEqual([]);
  });

  it("warns of a white text on a white card in light, and only for light", () => {
    const kept: Kept = { ...KEPT, colors: { light: { text: "#FFFFFF" } } };
    const said = unreadable(kept, CHOICES);
    const card = said.find((one) => one.ink === "text" && one.on === "card");
    expect(card).toBeDefined();
    expect(card?.mode).toBe("light");
    expect(card?.ratio).toBeCloseTo(1, 9);
    expect(said.every((one) => one.mode === "light" && one.ratio < READABLE)).toBe(true);
  });

  it.each([
    ["own text and highlight", { text: "#123456", highlight: "#123456" }, ["text on highlight"]],
    [
      "own accent and highlight",
      { accent: "#0F766E", highlight: "#0F766E" },
      ["accent on highlight"],
    ],
    ["own accent on the card", { accent: "#FFFF00" }, ["accent on card"]],
  ])("warns of %s", (_, light, pairs) => {
    const said = unreadable({ ...KEPT, colors: { light } }, CHOICES);
    expect(said.map((one) => `${one.ink} on ${one.on}`)).toEqual(pairs);
    expect(said.every((one) => one.mode === "light" && one.ratio < READABLE)).toBe(true);
  });

  it.each([
    ["a dark highlight", { highlight: "#2C2E3A" }],
    ["a dark card", { card: "#2C2E3A" }],
    ["a dark background", { background: "#2C2E3A" }],
  ])("says nothing when the panel makes the colour readable itself on %s", (_, light) => {
    expect(unreadable({ ...KEPT, colors: { light } }, CHOICES)).toEqual([]);
  });

  it("says nothing under high contrast", () => {
    const kept: Kept = { ...KEPT, "high-contrast": true, colors: { light: { text: "#FFFFFF" } } };
    expect(unreadable(kept, CHOICES)).toEqual([]);
  });
});

describe("changing one token", () => {
  const kept: Kept = {
    ...KEPT,
    colors: { light: { accent: "#112233" }, dark: { text: "#EEEEEE" } },
  };

  it("sets it in uppercase and keeps the other mode", () => {
    expect(withToken(kept, "light", "card", "#abcdef")).toEqual({
      light: { accent: "#112233", card: "#ABCDEF" },
      dark: { text: "#EEEEEE" },
    });
  });

  it("clears it with null or a colour that is not one", () => {
    expect(withToken(kept, "light", "accent", null)).toEqual({
      light: {},
      dark: { text: "#EEEEEE" },
    });
    expect(withToken(kept, "dark", "text", "rojo").dark).toEqual({});
  });
});

describe("the colours of the kinds", () => {
  it("follow how light the own cards are, not the mode", () => {
    const kept: Kept = {
      ...KEPT,
      colors: { dark: { card: "#FFFFFF" }, light: { card: "#14161C" } },
    };
    const dark = wornOf(kept, CHOICES as Choices, "dark");
    const light = wornOf(kept, CHOICES as Choices, "light");
    expect([dark.hueText, dark.hueCode]).toEqual(["#4F46E5", "#0369A1"]);
    expect([light.hueText, light.hueCode]).toEqual(["#A5B4FC", "#7DD3FC"]);
    const strong = wornOf({ ...kept, "high-contrast": true }, CHOICES as Choices, "dark");
    expect(strong.hueText).toBe("#A5B4FC");
  });

  it("a chosen card takes the colour the panel gives it in high contrast, and only there", () => {
    const choices = {
      ...CHOICES,
      accents: CHOICES.accents.map((one) => ({
        ...one,
        lightStrong: "#E9E9FB",
        darkStrong: "#282C46",
      })),
    } as Choices;
    const lit = (contrast: boolean, from: Choices) =>
      (["light", "dark"] as const).map(
        (mode) => wornOf({ ...KEPT, "high-contrast": contrast }, from, mode).highlight,
      );
    expect(lit(true, choices)).toEqual(["#E9E9FB", "#282C46"]);
    expect(lit(false, choices)).toEqual(["#E5EBFF", "#2C3364"]);
    expect(lit(true, CHOICES as Choices)).toEqual(["#E5EBFF", "#2C3364"]);
  });

  it("reads a colour as light when dark text reads better on it", () => {
    expect(readsLight("#FFFFFF")).toBe(true);
    expect(readsLight("#1E2132")).toBe(false);
  });
});

type Seen = {
  accent: string;
  mode: "light" | "dark";
  own: Record<string, string>;
  worn: Record<string, string>;
  sheet: Sheet;
  litSheet: Sheet;
  onCard: Record<string, string>;
  onLit: Record<string, string>;
};

describe("the text on a card of your own", () => {
  it("reads on the card and on the tile under a code block", () => {
    const steps = [0, 51, 102, 119, 128, 153, 204, 255];
    const hex = (one: number) => one.toString(16).padStart(2, "0");
    const low = MODES.flatMap((mode) =>
      steps.flatMap((red) =>
        steps.flatMap((green) =>
          steps.map((blue) => {
            const card = `#${hex(red)}${hex(green)}${hex(blue)}`;
            const said = wornOf({ ...KEPT, colors: { [mode]: { card } } }, CHOICES, mode);
            return [
              mode,
              card,
              Math.min(contrast(said.text, said.card), contrast(said.text, said.tile)),
            ] as const;
          }),
        ),
      ),
    ).filter(([, , ratio]) => ratio < READABLE);
    expect(low).toEqual([]);
  });

  it("stays as chosen when the text is yours too", () => {
    const light = { card: "#405060", text: "#8A8A8A" };
    expect(wornOf({ ...KEPT, colors: { light } }, CHOICES, "light").text).toBe("#8A8A8A");
  });
});

describe("the same colours as the panel", () => {
  const seen: Seen[] = JSON.parse(readFileSync("../fixtures/own-colors.json", "utf8"));
  const preset = (id: string, mode: string) =>
    seen.find(
      (one) => one.accent === id && one.mode === mode && Object.keys(one.own).length === 0,
    ) as Seen;
  const choices = {
    accents: [...new Set(seen.map((one) => one.accent))].map((id) => ({
      id,
      light: preset(id, "light").worn.accent,
      dark: preset(id, "dark").worn.accent,
      lightSelected: preset(id, "light").worn.selected,
      darkSelected: preset(id, "dark").worn.selected,
    })),
  } as unknown as Choices;

  it.each(
    seen.map((one) => [`${one.accent} ${one.mode} ${JSON.stringify(one.own)}`, one] as const),
  )("%s", (_, one) => {
    const said = wornOf(
      { ...KEPT, accent: one.accent, colors: { [one.mode]: one.own } } as Kept,
      choices,
      one.mode,
    );
    expect({
      accent: said.accent,
      panel: said.background,
      title: said.title,
      card: said.card,
      tile: said.tile,
      panelBorder: said.border,
      fieldBorder: said.fieldBorder,
      placeholder: said.placeholder,
      selected: said.highlight,
      under: said.under,
      focusedEdge: said.focusedEdge,
    }).toEqual(one.worn);
    expect(said.sheet).toEqual(one.sheet);
    expect(said.litSheet).toEqual(one.litSheet);
    const { text, muted, hueText, hueCode, cardAccent, lit } = said;
    expect({ text, muted, accent: cardAccent, hueText, hueCode }).toEqual(one.onCard);
    expect(lit).toEqual(one.onLit);
  });

  it("wears the colours of the sheet when nothing is own", () => {
    const sheet = readFileSync("src/index.css", "utf8");
    const blocks = { light: ":root {", dark: ':root[data-theme="dark"] {' };
    for (const mode of ["light", "dark"] as const) {
      const from = sheet.indexOf(blocks[mode]);
      const block = sheet.slice(from, sheet.indexOf("}", from));
      const said = (name: string) =>
        new RegExp(`\\s${name}:\\s*(#[0-9a-f]{6});`).exec(block)?.[1].toUpperCase();
      const worn = wornOf(KEPT, null, mode);
      expect({
        accent: said("--accent"),
        background: said("--panel"),
        title: said("--title"),
        text: said("--ink"),
        card: said("--card"),
        tile: said("--tile"),
        border: said("--hair"),
        fieldBorder: said("--edge"),
        muted: said("--muted"),
        placeholder: said("--placeholder"),
        highlight: said("--selected"),
      }).toEqual({
        accent: worn.accent,
        background: worn.background,
        title: worn.title,
        text: worn.text,
        card: worn.card,
        tile: worn.tile,
        border: worn.border,
        fieldBorder: worn.fieldBorder,
        muted: worn.muted,
        placeholder: worn.placeholder,
        highlight: worn.highlight,
      });
      const sheetSaid = (card: string, low: string, rim: string) => ({
        top: said(`--${card}-top`),
        low: said(low),
        rim: ["top", "mid", "low"].map((at) => said(`--${rim}-${at}`)),
      });
      expect(sheetSaid("card", "--card-low", "rim")).toEqual(worn.sheet);
      expect(sheetSaid("lit", "--selected", "lit-rim")).toEqual(worn.litSheet);
      expect(said("--under")).toBe(worn.under);
    }
  });
});
