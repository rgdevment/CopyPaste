import { describe, expect, it } from "vitest";
import type { Choices, Kept } from "../core";
import {
  contrast,
  hexOf,
  huesOn,
  mix,
  ownOf,
  READABLE,
  readsLight,
  rgbOf,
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
      lightSelected: "#E9E9FB",
      darkSelected: "#282C46",
    },
    {
      id: "teal",
      light: "#0F766E",
      dark: "#5EEAD4",
      lightSelected: "#DFF3F0",
      darkSelected: "#1E3639",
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
    expect(worn.highlight).toBe("#1E3639");
    expect(worn.background).toBe("#1A1D2B");
    expect(worn.card).toBe("#1E2132");
  });

  it("ignores the own colours under high contrast", () => {
    const kept: Kept = {
      ...KEPT,
      "high-contrast": true,
      colors: { dark: { accent: "#FF8800", background: "#000000" } },
    };
    const worn = wornOf(kept, CHOICES, "dark");
    expect(worn.accent).toBe("#A5B4FC");
    expect(worn.background).toBe("#1A1D2B");
  });

  it("derives the highlight from an own accent unless an own highlight is chosen", () => {
    const accent: Kept = {
      ...KEPT,
      colors: { light: { accent: "#FF8800", background: "#FFFFFF" } },
    };
    expect(wornOf(accent, CHOICES, "light").highlight).toBe(mix("#FF8800", "#FFFFFF", 0.08));
    const both: Kept = { ...KEPT, colors: { light: { accent: "#FF8800", highlight: "#123456" } } };
    expect(wornOf(both, CHOICES, "light").highlight).toBe("#123456");
  });

  it("stays in step with the panel for an own orange accent on dark", () => {
    const kept: Kept = { ...KEPT, colors: { dark: { accent: "#FF8800" } } };
    const worn = wornOf(kept, CHOICES, "dark");
    expect(worn.accent).toBe("#FF8800");
    expect(worn.highlight).toBe("#312827");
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
    expect(dark.lightGround).toBe(true);
    expect(huesOn(dark)).toEqual({ text: "#4F46E5", code: "#0369A1" });
    expect(light.lightGround).toBe(false);
    expect(huesOn(light)).toEqual({ text: "#A5B4FC", code: "#7DD3FC" });
    expect(wornOf({ ...kept, "high-contrast": true }, CHOICES as Choices, "dark").lightGround).toBe(
      false,
    );
    expect(wornOf(KEPT, CHOICES as Choices, "light").lightGround).toBe(true);
  });

  it("reads a colour as light when dark text reads better on it", () => {
    expect(readsLight("#FFFFFF")).toBe(true);
    expect(readsLight("#1E2132")).toBe(false);
  });
});
