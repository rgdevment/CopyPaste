import type { Choices, Kept } from "./core";

export const TOKENS = ["accent", "background", "text", "card", "border", "highlight"] as const;

export type Token = (typeof TOKENS)[number];

export type Tokens = Partial<Record<Token, string>>;

export type Colors = { light?: Tokens; dark?: Tokens };

export type Mode = "light" | "dark";

export const MODES: Mode[] = ["light", "dark"];

export const READABLE = 4.5;

export type Painted = Record<Token, string> & {
  tile: string;
  muted: string;
  placeholder: string;
  lightGround: boolean;
};

const HUES = {
  light: { text: "#4F46E5", code: "#0369A1" },
  dark: { text: "#A5B4FC", code: "#7DD3FC" },
};

export function readsLight(color: string): boolean {
  return contrast(color, "#000000") >= contrast(color, "#FFFFFF");
}

export function huesOn(worn: Painted): { text: string; code: string } {
  return HUES[worn.lightGround ? "light" : "dark"];
}

const PLAIN_ACCENT = {
  light: "#4F46E5",
  dark: "#A5B4FC",
  lightSelected: "#E9E9FB",
  darkSelected: "#282C46",
};

const PLAIN_GROUND = {
  light: { background: "#F7F8FB", text: "#3A3D4A", card: "#FFFFFF", border: "#DCDEE8" },
  dark: { background: "#1A1D2B", text: "#D6D7DA", card: "#1E2132", border: "#262A3C" },
};

const DERIVED = {
  light: { selected: 0.08 },
  dark: { selected: 0.1 },
};

const PLAIN_QUIET = {
  light: { tile: "#EEF0F6", muted: "#6B6D7A", placeholder: "#8A8C99" },
  dark: { tile: "#262A40", muted: "#8E90A0", placeholder: "#6D6F7B" },
};

export function rgbOf(said: string | undefined | null): number | null {
  const digits = said?.trim().replace(/^#/, "") ?? "";
  if (!said?.trim().startsWith("#") || !/^[0-9a-f]+$/i.test(digits)) return null;
  if (digits.length === 6) return Number.parseInt(digits, 16);
  if (digits.length === 3) {
    return Number.parseInt([...digits].map((one) => one + one).join(""), 16);
  }
  return null;
}

export function hexOf(rgb: number): string {
  return `#${(rgb & 0xffffff).toString(16).toUpperCase().padStart(6, "0")}`;
}

export function mix(one: string, other: string, weight: number): string {
  const [a, b] = [rgbOf(one) ?? 0, rgbOf(other) ?? 0];
  const at = (shift: number) =>
    Math.round(((a >> shift) & 0xff) * weight + ((b >> shift) & 0xff) * (1 - weight)) << shift;
  return hexOf(at(16) | at(8) | at(0));
}

function channel(value: number): number {
  const one = (value & 0xff) / 255;
  return one <= 0.03928 ? one / 12.92 : ((one + 0.055) / 1.055) ** 2.4;
}

function luminance(rgb: number): number {
  return 0.2126 * channel(rgb >> 16) + 0.7152 * channel(rgb >> 8) + 0.0722 * channel(rgb);
}

export function contrast(one: string, other: string): number {
  const [a, b] = [luminance(rgbOf(one) ?? 0), luminance(rgbOf(other) ?? 0)];
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

export function ownOf(kept: Kept, mode: Mode): Tokens {
  const said = kept.colors?.[mode] ?? {};
  const own: Tokens = {};
  for (const token of TOKENS) {
    const rgb = rgbOf(said[token]);
    if (rgb !== null) own[token] = hexOf(rgb);
  }
  return own;
}

export function owns(kept: Kept): boolean {
  return MODES.some((mode) => Object.keys(ownOf(kept, mode)).length > 0);
}

export function plainOf(kept: Kept, choices: Choices | null, mode: Mode): Record<Token, string> {
  const paint =
    choices?.accents.find((one) => one.id === (kept.accent ?? "indigo")) ??
    choices?.accents[0] ??
    PLAIN_ACCENT;
  const ground = choices?.surfaces?.[mode] ?? PLAIN_GROUND[mode];
  return {
    accent: mode === "light" ? paint.light : paint.dark,
    highlight: mode === "light" ? paint.lightSelected : paint.darkSelected,
    background: ground.background,
    text: ground.text,
    card: ground.card,
    border: ground.border,
  };
}

export function wornOf(kept: Kept, choices: Choices | null, mode: Mode): Painted {
  const plain = plainOf(kept, choices, mode);
  const own = kept["high-contrast"] ? {} : ownOf(kept, mode);
  const background = own.background ?? plain.background;
  const accent = own.accent ?? plain.accent;
  const text = own.text ?? plain.text;
  const card = own.card ?? plain.card;
  const quiet = PLAIN_QUIET[mode];
  return {
    accent,
    background,
    text,
    card,
    border: own.border ?? plain.border,
    highlight:
      own.highlight ??
      (own.accent ? mix(own.accent, background, DERIVED[mode].selected) : plain.highlight),
    tile: own.card ? mix(own.card, text, 0.94) : quiet.tile,
    muted: own.text ? mix(own.text, background, 0.68) : quiet.muted,
    placeholder: own.text ? mix(own.text, background, 0.52) : quiet.placeholder,
    lightGround: own.card ? readsLight(own.card) : mode === "light",
  };
}

export type Unreadable = {
  mode: Mode;
  ink: "text" | "accent";
  on: "background" | "card" | "highlight";
  ratio: number;
};

const PAIRS: { ink: Unreadable["ink"]; on: Unreadable["on"] }[] = [
  { ink: "text", on: "background" },
  { ink: "text", on: "card" },
  { ink: "text", on: "highlight" },
  { ink: "accent", on: "card" },
  { ink: "accent", on: "highlight" },
];

export function unreadable(kept: Kept, choices: Choices | null): Unreadable[] {
  if (kept["high-contrast"]) return [];
  return MODES.flatMap((mode) => {
    const own = ownOf(kept, mode);
    if (Object.keys(own).length === 0) return [];
    const worn = wornOf(kept, choices, mode);
    return PAIRS.map(({ ink, on }) => ({
      mode,
      ink,
      on,
      ratio: contrast(worn[ink], worn[on]),
    })).filter((one) => one.ratio < READABLE);
  });
}

export function withToken(kept: Kept, mode: Mode, token: Token, said: string | null): Colors {
  const own = { ...ownOf(kept, mode) };
  const rgb = rgbOf(said);
  if (rgb === null) {
    delete own[token];
  } else {
    own[token] = hexOf(rgb);
  }
  return { light: ownOf(kept, "light"), dark: ownOf(kept, "dark"), [mode]: own };
}

export function withoutAccent(kept: Kept): Colors {
  const { accent: _light, ...light } = ownOf(kept, "light");
  const { accent: _dark, ...dark } = ownOf(kept, "dark");
  return { light, dark };
}
