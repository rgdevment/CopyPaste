import type { Choices, Kept } from "./core";

export const TOKENS = ["accent", "background", "text", "card", "border", "highlight"] as const;

export type Token = (typeof TOKENS)[number];

export type Tokens = Partial<Record<Token, string>>;

export type Colors = { light?: Tokens; dark?: Tokens };

export type Mode = "light" | "dark";

export const MODES: Mode[] = ["light", "dark"];

export const READABLE = 4.5;

type Inks = { text: string; muted: string; hueText: string; hueCode: string };

export type Painted = Inks & {
  accent: string;
  background: string;
  title: string;
  card: string;
  tile: string;
  border: string;
  fieldBorder: string;
  placeholder: string;
  highlight: string;
  cardAccent: string;
  lit: Inks & { accent: string };
};

const HUES = {
  light: { text: "#4F46E5", code: "#0369A1" },
  dark: { text: "#A5B4FC", code: "#7DD3FC" },
};

export function readsLight(color: string): boolean {
  return contrast(color, BLACK) >= contrast(color, WHITE);
}

const BLACK = "#000000";
const WHITE = "#FFFFFF";

const PLAIN_ACCENT = {
  light: "#4F46E5",
  dark: "#A5B4FC",
  lightSelected: "#E9E9FB",
  darkSelected: "#30365A",
};

const PLAIN_GROUND = {
  light: { background: "#F1F2F8", text: "#2C2E3A", card: "#FFFFFF", border: "#D3D6E3" },
  dark: { background: "#171925", text: "#E3E4E8", card: "#222638", border: "#353A52" },
};

const PLAIN_QUIET = {
  light: {
    footer: "#E9EBF3",
    hover: "#EEF0F6",
    fieldBorder: "#C9CCDB",
    tile: "#EEF0F6",
    muted: "#5A5C69",
    placeholder: "#6B6D7A",
  },
  dark: {
    footer: "#1C1F2D",
    hover: "#2A2F45",
    fieldBorder: "#3A4058",
    tile: "#2C3047",
    muted: "#A9ABBA",
    placeholder: "#9A9CAC",
  },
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

// The panel mixes in f32, and one bit of difference moves a colour
export function mix(one: string, other: string, weight: number): string {
  const [a, b] = [rgbOf(one) ?? 0, rgbOf(other) ?? 0];
  const near = Math.fround(weight);
  const far = Math.fround(1 - near);
  const at = (shift: number) => {
    const sum =
      Math.fround(((a >> shift) & 0xff) * near) + Math.fround(((b >> shift) & 0xff) * far);
    return Math.round(Math.fround(sum)) << shift;
  };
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

function pole(grounds: string[]): string {
  const least = (ink: string) => Math.min(...grounds.map((ground) => contrast(ink, ground)));
  return least(BLACK) > least(WHITE) ? BLACK : WHITE;
}

const STEP = Math.fround(0.05);

export function legible(ink: string, grounds: string[]): string {
  const reads = (one: string) => grounds.every((ground) => contrast(one, ground) >= READABLE);
  const end = pole(grounds);
  let weight = 1;
  let said = ink;
  while (!reads(said) && weight > 0) {
    weight = Math.fround(weight - STEP);
    said = mix(ink, end, Math.max(weight, 0));
  }
  return said;
}

function beside(ground: string, ink: string, weight: number): string {
  const near = mix(ground, ink, weight);
  const end = pole([ground]);
  if (contrast(end, near) >= READABLE) return near;
  return mix(ground, end === BLACK ? WHITE : BLACK, weight);
}

function inksOn(grounds: string[], text: string, muted: string): Inks {
  const hues = HUES[readsLight(grounds[0]) ? "light" : "dark"];
  return {
    text,
    muted: legible(muted, grounds),
    hueText: legible(hues.text, grounds),
    hueCode: legible(hues.code, grounds),
  };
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

// Same steps and proportions as `palette` in crates/cp-config/src/palette.rs
export function wornOf(kept: Kept, choices: Choices | null, mode: Mode): Painted {
  const plain = plainOf(kept, choices, mode);
  const quiet = PLAIN_QUIET[mode];
  const own = kept["high-contrast"] ? {} : ownOf(kept, mode);
  const accent = own.accent ?? plain.accent;
  const background = own.background ?? plain.background;
  const card = own.card ?? plain.card;
  const onCard = own.text ?? legible(plain.text, [card]);

  const near = own.card && beside(card, onCard, 0.93);
  const tile = near ?? quiet.tile;
  const hover = near ?? quiet.hover;
  const text = own.text ?? legible(onCard, [card, tile, hover]);
  const tinted = own.card || own.accent;
  const highlight =
    own.highlight ?? (tinted ? mix(accent, card, readsLight(card) ? 0.12 : 0.16) : plain.highlight);

  const onPanel = legible(own.text ?? plain.text, [background]);
  const footer = own.background ? beside(background, onPanel, 0.95) : quiet.footer;
  const border = own.background ? mix(background, onPanel, 0.8) : plain.border;
  const fieldBorder = own.card || own.background ? mix(card, text, 0.78) : quiet.fieldBorder;

  const softer = own.text || own.card;
  const muted = softer ? mix(text, card, 0.75) : quiet.muted;
  const placeholder = softer ? mix(text, card, 0.65) : quiet.placeholder;

  const cardAccent = own.accent ?? legible(accent, [card, tile, hover]);
  const keepsText = own.highlight && own.text;
  const keepsAccent = own.highlight && own.accent;
  return {
    ...inksOn([card, tile, hover], text, muted),
    accent,
    background,
    title: legible(onPanel, [background, footer]),
    card,
    tile,
    border: own.border ?? border,
    fieldBorder: own.border ?? fieldBorder,
    placeholder: legible(placeholder, [card, tile]),
    highlight,
    cardAccent,
    lit: {
      ...inksOn([highlight], keepsText || legible(text, [highlight]), muted),
      accent: keepsAccent || legible(accent, [highlight]),
    },
  };
}

export type Unreadable = {
  mode: Mode;
  ink: "text" | "accent";
  on: "card" | "highlight";
  ratio: number;
};

export function unreadable(kept: Kept, choices: Choices | null): Unreadable[] {
  if (kept["high-contrast"]) return [];
  return MODES.flatMap((mode) => {
    if (Object.keys(ownOf(kept, mode)).length === 0) return [];
    const worn = wornOf(kept, choices, mode);
    const pairs: [Unreadable["ink"], Unreadable["on"], string][] = [
      ["text", "card", worn.text],
      ["text", "highlight", worn.lit.text],
      ["accent", "card", worn.cardAccent],
      ["accent", "highlight", worn.lit.accent],
    ];
    return pairs
      .map(([ink, on, said]) => ({ mode, ink, on, ratio: contrast(said, worn[on]) }))
      .filter((one) => one.ratio < READABLE);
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
