import i18next from "i18next";
import { GROUPS, resolveLanguage, resources } from "./languages";
import { fallbacksOf, REFERENCE } from "./resolve";

type Groups = typeof import("../../locales/en/app/about.json") &
  typeof import("../../locales/en/app/appearance.json") &
  typeof import("../../locales/en/app/backup.json") &
  typeof import("../../locales/en/app/common.json") &
  typeof import("../../locales/en/app/general.json") &
  typeof import("../../locales/en/app/history.json") &
  typeof import("../../locales/en/app/keys.json") &
  typeof import("../../locales/en/app/panel-rows.json") &
  typeof import("../../locales/en/app/ready.json") &
  typeof import("../../locales/en/app/trouble.json") &
  typeof import("../../locales/en/app/welcome.json");

type Plural<K> = K extends `${infer Base}_${"zero" | "one" | "two" | "few" | "many" | "other"}`
  ? Base
  : K;

export type Said = Plural<keyof Groups>;
export type Variables = Record<string, string | number>;

const PLURAL_SUFFIX = /_(zero|one|two|few|many|other)$/;
const GROUP_OF = new Map<string, string>(
  Object.entries(resources[REFERENCE] ?? {}).flatMap(([group, table]) =>
    Object.keys(table).map((key) => [key.replace(PLURAL_SUFFIX, ""), group] as const),
  ),
);

void i18next.init({
  lng: REFERENCE,
  fallbackLng: fallbacksOf,
  load: "currentOnly",
  resources,
  ns: GROUPS,
  defaultNS: GROUPS[0],
  keySeparator: false,
  nsSeparator: false,
  initAsync: false,
  returnEmptyString: true,
  interpolation: { escapeValue: false },
});

export { languages } from "./languages";

export function t(key: Said, variables?: Variables) {
  return i18next.t(key, { ns: GROUP_OF.get(key), ...variables });
}

export function currentLanguage(): string {
  return i18next.language;
}

export function adopt(locale: string | null) {
  const language = resolveLanguage(locale ?? navigator.language);
  void i18next.changeLanguage(language);
  document.documentElement.lang = language;
}

export function resolved(locale: string | null | undefined) {
  return locale ? resolveLanguage(locale) : "";
}

export type Binding = { id: string; keys: string; said: string; does: string };

// the glyph a Mac shows for a row; the words and the Windows spelling live in the language files
const PANEL_ROWS = [
  { id: "paste", mac: "⏎" },
  { id: "plain", mac: "⇧⏎" },
  { id: "forms", mac: "⌥⏎  ·  ⌘⏎" },
  { id: "copy", mac: "⌘C" },
  { id: "move" },
  { id: "pages", mac: "fn↑  ·  fn↓" },
  { id: "ends", mac: "fn←  ·  fn→" },
  { id: "open-card" },
  { id: "paste-card" },
  { id: "cycle", mac: "⇥  ·  ⇧⇥" },
  { id: "layers" },
  { id: "tags" },
  { id: "drop-tag", mac: "⌫" },
  { id: "remove", mac: "⌘⌫" },
  { id: "clear", mac: "⌘⇧⌫" },
  { id: "pin", mac: "⌘P" },
  { id: "name", mac: "⌘E" },
  { id: "own-tags", mac: "⌘3" },
  { id: "open-out", mac: "⌘O" },
  { id: "unfold", mac: "→" },
  { id: "views", mac: "⌘1  ·  ⌘2" },
  { id: "kinds", mac: "⌘G  ·  ⌘T" },
  { id: "ways", mac: "⌘J" },
  { id: "settings", mac: "⌘," },
  { id: "dismiss" },
] as const satisfies readonly { id: string; mac?: string }[];

const ONE_CLICK_IDS = new Set(["open-card", "paste-card"]);

type Which = (typeof PANEL_ROWS)[number]["id"];

const camel = (id: string) => id.replace(/(^|-)(.)/g, (_, __, one: string) => one.toUpperCase());

export function items(count: number) {
  return t("item", { count });
}

const PANEL_TROUBLE: Record<string, Said> = {
  unstarted: "panelUnstarted",
  "history-replaced": "panelHistoryReplaced",
  "history-unopened": "panelHistoryUnopened",
  undrawn: "panelUndrawn",
  unwatched: "panelUnwatched",
  unemptied: "panelUnemptied",
  "clipboard-denied": "panelClipboardDenied",
  stopped: "panelStopped",
  unsteady: "panelUnsteady",
  unanswering: "panelUnanswering",
  unreachable: "panelUnreachable",
};

const STILL_KEEPING = new Set(["history-replaced", "unemptied"]);

export function panelTroubleSaid(key: string) {
  const known = Object.hasOwn(PANEL_TROUBLE, key) ? PANEL_TROUBLE[key] : "panelUnknown";
  return t(STILL_KEEPING.has(key) ? "panelNotice" : "panelTrouble", { problem: t(known) });
}

const GLYPHS: Record<string, Said> = {
  "⌘": "spokenCommand",
  "⌥": "spokenOption",
  "⇧": "spokenShift",
  "⌃": "spokenControl",
  "⏎": "spokenEnter",
  "⌫": "spokenBackspace",
  "⇥": "spokenTab",
  "↑": "spokenUpArrow",
  "↓": "spokenDownArrow",
  "←": "spokenLeftArrow",
  "→": "spokenRightArrow",
};

// a screen reader says nothing at all for a cell that holds only glyphs
export function spoken(keys: string): string {
  return [...keys]
    .map((one) => (GLYPHS[one] ? ` ${t(GLYPHS[one])} ` : one))
    .join("")
    .replace(/\s+/g, " ")
    .trim();
}

function spelling(id: string, mac: string | undefined, oneClick: boolean, onMac: boolean): string {
  if (onMac && mac) {
    return mac;
  }
  return t(`${oneClick ? "click" : "row"}${camel(id)}Keys` as Said);
}

export function panelKeys(mac: boolean, oneClick = false): Binding[] {
  return PANEL_ROWS.map((row) => {
    const alone = oneClick && ONE_CLICK_IDS.has(row.id);
    const keys = spelling(row.id, "mac" in row ? row.mac : undefined, alone, mac);
    return {
      id: row.id,
      keys,
      said: spoken(keys),
      does: t(`${alone ? "click" : "row"}${camel(row.id)}` as Said),
    };
  });
}

export function panelKey(id: Which, mac: boolean): string {
  const [row] = PANEL_ROWS.filter((one) => one.id === id);
  return spelling(id, "mac" in row ? row.mac : undefined, false, mac);
}

// prose needs one way to do it, not the two the table offers
export function oneKey(id: Which, mac: boolean): string {
  return panelKey(id, mac).split("·")[0].trim();
}

export function sized(bytes: number) {
  const gigabytes = bytes / 1024 ** 3;
  const [count, unit] = gigabytes >= 1 ? [gigabytes, "GB"] : [bytes / 1024 ** 2, "MB"];
  const said = count.toLocaleString(currentLanguage(), { maximumFractionDigits: 1 });
  return `${said} ${unit}`;
}

// what rounds to nothing says nothing, so no one reads «0 MB»
export function sizeSaid(bytes: number): string | null {
  return bytes * 20 >= 1024 ** 2 ? sized(bytes) : null;
}
