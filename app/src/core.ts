import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { adopt, currentLanguage, t } from "./locales";
import type { Colors } from "./tokens";

export const notices = (): Promise<string> => invoke<string>("notices");

export const licences = (): Promise<string> => invoke<string>("licences");

export type Look = "system" | "light" | "dark";

export type TextSize = "small" | "normal" | "large" | "larger";

export type Density = "compact" | "normal" | "comfortable" | "list";

export type PanelSize = "normal" | "large" | "tall";

export type PasteWith = "double-click" | "single-click";

export type BubbleColor = "note" | "panel" | "indigo" | "mint";

export type BubbleShape = "straight" | "rounded" | "pointed";

export type BubbleSize = "small" | "medium" | "large";

export type OpensAt = "newest" | "where-left";

export type ThumbQuality = "low" | "medium" | "high";

export const THUMB_QUALITIES: ThumbQuality[] = ["low", "medium", "high"];

export type Kept = {
  locale: string | null;
  theme: Look;
  shortcut: string;
  "plain-shortcut"?: string;
  "forms-shortcut"?: string;
  "hides-when-left": boolean;
  "paste-with"?: PasteWith;
  "opens-at"?: OpensAt;
  "keeps-days": number;
  keeps?: string | null;
  "images-quota-mb": number;
  "thumb-quality"?: ThumbQuality;
  "text-size"?: TextSize;
  density?: Density;
  font?: string | null;
  "code-font"?: string | null;
  accent?: string;
  "panel-size"?: PanelSize;
  "high-contrast"?: boolean;
  bubble?: boolean;
  "bubble-color"?: BubbleColor;
  "bubble-shape"?: BubbleShape;
  "bubble-size"?: BubbleSize;
  "updates-itself"?: boolean | null;
  "updates-itself-put-off"?: string | null;
  candidates?: boolean | null;
  "looks-for-updates"?: boolean | null;
  "update-source"?: string | null;
  "keeps-private-windows"?: boolean;
  "private-for"?: PrivateFor | null;
  "keeps-screenshots"?: boolean;
  "chips-order"?: ChipsOrder;
  chips?: string[];
  "hidden-chips"?: string[];
  "own-tags"?: string[];
  rules?: KeepRule[];
  "tag-rules"?: TagRule[];
  colors?: Colors | null;
};

export type KeepRule = { app?: string; kind?: string; keep: string };

export type TagHow = "contains" | "regex";

export const TAG_HOWS: TagHow[] = ["contains", "regex"];

export type TagRule = { tag: string; how: TagHow; text: string };

export type Matches = { items: number; of: number };

export const tagMatches = (how: TagHow, text: string): Promise<Matches> =>
  invoke<Matches>("tag_matches", { how, text });

export const tagKept = (rule: TagRule): Promise<number> => invoke<number>("tag_kept", { rule });

export const tagForgotten = (tag: string): Promise<void> => invoke<void>("tag_forgotten", { tag });

export type Held = { kind: string | null; app: string | null; items: number; bytes: number };

export type Holds = { items: number; bytes: number };

// extra counts only what goes because of the change, not what the current settings were about to remove
export type Taking = Holds & { extra: number };

export type Proposal =
  | { keeps: string }
  | { "images-quota-mb": number }
  | { "private-for": PrivateFor }
  | { rules: KeepRule[] }
  | { span: Span }
  | { kind: string };

export function held() {
  return invoke<Held[]>("held");
}

export function wouldErase(proposal: Proposal) {
  return invoke<Taking>("would_erase", { proposal });
}

export const KEEP_PRESETS = [
  "restart",
  "1h",
  "24h",
  "72h",
  "168h",
  "720h",
  "2160h",
  "forever",
] as const;

export const AT_MOST_HOURS = 24 * 365 * 10;

export function hoursOf(keep: string): number | null {
  const found = /^(\d+)h$/.exec(keep);
  return found ? Number(found[1]) : null;
}

export function keepOfAll(kept: Kept): string {
  const days = kept["keeps-days"];
  return kept.keeps ?? (days > 0 ? `${days * 24}h` : "forever");
}

// an older version reads only the days, so they never let go of anything sooner than the real time does
export function keepingAll(keep: string): Pick<Kept, "keeps" | "keeps-days"> {
  const hours = hoursOf(keep) ?? 0;
  const whole = keep !== "restart" && hours % 24 === 0;
  return { keeps: whole ? null : keep, "keeps-days": Math.ceil(hours / 24) };
}

export function keepOfKind(kept: Kept, kind: string): string {
  return (kept.rules ?? []).find((rule) => !rule.app && rule.kind === kind)?.keep ?? "history";
}

export function keepingKind(kept: Kept, kind: string, keep: string): KeepRule[] {
  const others = (kept.rules ?? []).filter((rule) => rule.app || rule.kind !== kind);
  return keep === "history" ? others : [...others, { kind, keep }];
}

function rulesOf(rules: KeepRule[], app: string): KeepRule[] {
  return rules.filter((rule) => rule.app && folded(rule.app.trim()) === folded(app.trim()));
}

export function sameRule(one: KeepRule, other: KeepRule): boolean {
  return one.app === other.app && (one.kind ?? "") === (other.kind ?? "");
}

export function ruleTaken(rules: KeepRule[], wanted: KeepRule, but: KeepRule): boolean {
  return rulesOf(rules, wanted.app ?? "").some(
    (rule) => rule !== but && (rule.kind ?? "") === (wanted.kind ?? ""),
  );
}

export function addingApp(rules: KeepRule[], app: string): KeepRule[] | null {
  const theirs = rulesOf(rules, app);
  const name = theirs[0]?.app ?? app.trim();
  const whole = theirs.find((rule) => !rule.kind);
  if (!whole) return [...rules, { app: name, keep: "history" }];
  const kind = KINDS.find((one) => !theirs.some((rule) => rule.kind === one));
  return kind ? [...rules, { app: name, kind, keep: whole.keep }] : null;
}

export type PrivateFor = "until-closed" | "twelve-hours" | "seven-days" | "like-history";

export const PRIVATE_SPANS: PrivateFor[] = [
  "until-closed",
  "twelve-hours",
  "seven-days",
  "like-history",
];

export function privateSpan(kept: Kept): PrivateFor {
  return kept["private-for"] ?? "twelve-hours";
}

export type Offered = { id: string; label: string; css: string };

export type Paint = {
  id: string;
  light: string;
  dark: string;
  lightSelected: string;
  darkSelected: string;
  lightStrong?: string;
  darkStrong?: string;
};

export type Choices = {
  text: Offered;
  texts: Offered[];
  code: Offered;
  codes: Offered[];
  plainSystem: boolean;
  accents: Paint[];
  surfaces?: Record<"light" | "dark", Ground>;
};

export type Ground = { background: string; text: string; card: string; border: string };

export const SIZES: TextSize[] = ["small", "normal", "large", "larger"];

export const DENSITIES: Density[] = ["compact", "normal", "comfortable", "list"];

export const PANEL_SIZES: PanelSize[] = ["normal", "large", "tall"];

export const BUBBLE_COLORS: { id: BubbleColor; light: string; dark: string }[] = [
  { id: "panel", light: "#242840", dark: "#242840" },
  { id: "note", light: "#FDE9B5", dark: "#FDE9B5" },
  { id: "indigo", light: "#E9E9FB", dark: "#E9E9FB" },
  { id: "mint", light: "#DDF5E8", dark: "#DDF5E8" },
];

export const BUBBLE_INKS: Record<BubbleColor, { body: string; hue: string; edge: string }> = {
  panel: { body: "#E6E7EB", hue: "#A5B4FC", edge: "#4A5085" },
  note: { body: "#3A2A06", hue: "#7A4E07", edge: "#F5D07A" },
  indigo: { body: "#1B1D25", hue: "#4F46E5", edge: "#B4B1EC" },
  mint: { body: "#12301F", hue: "#1D7A4A", edge: "#9FDDBC" },
};

export const BUBBLE_CORNERS: Record<BubbleShape, number> = {
  straight: 3,
  rounded: 14,
  pointed: 12,
};

export const BUBBLE_TEXTS: Record<BubbleSize, { font: number; width: number }> = {
  small: { font: 12, width: 300 },
  medium: { font: 13, width: 340 },
  large: { font: 15, width: 400 },
};

const BUBBLE_SHAPES: BubbleShape[] = ["straight", "rounded", "pointed"];

// on a Mac the bubble fills its window, so it has no room for the tail
export function bubbleShapes(): BubbleShape[] {
  return onMac() ? BUBBLE_SHAPES.filter((one) => one !== "pointed") : BUBBLE_SHAPES;
}

export function bubbleShapeOf(kept: Kept): BubbleShape {
  const shape = kept["bubble-shape"] ?? "pointed";
  return shape === "pointed" && onMac() ? "rounded" : shape;
}

export const BUBBLE_SIZES: BubbleSize[] = ["small", "medium", "large"];

export const ZOOM: Record<TextSize, number> = { small: 0.92, normal: 1, large: 1.08, larger: 1.16 };

export const SHUT_LINES: Record<Density, number> = {
  compact: 1,
  normal: 2,
  comfortable: 3,
  list: 1,
};

export const PLAIN_LOOK: Partial<Kept> = {
  "text-size": "normal",
  density: "normal",
  font: null,
  "code-font": null,
  accent: "indigo",
  "panel-size": "normal",
  "high-contrast": false,
  colors: {},
};

export function useChoices() {
  const [choices, setChoices] = useState<Choices | null>(null);
  useEffect(() => {
    const ask = () => {
      invoke<Choices>("looks")
        .then(setChoices)
        .catch(() => setChoices(null));
    };
    const shown = () => {
      if (document.visibilityState === "visible") ask();
    };
    ask();
    document.addEventListener("visibilitychange", shown);
    return () => document.removeEventListener("visibilitychange", shown);
  }, []);
  return choices;
}

export type Worn = { text: string | null; code: string | null };

export function wornFonts(kept: Kept, choices: Choices): Worn {
  const text = choices.texts.find((one) => one.id === kept.font);
  const code = choices.codes.find((one) => one.id === kept["code-font"]);
  return {
    text: text?.css ?? (choices.plainSystem ? null : choices.text.css),
    code: (code ?? choices.code).css,
  };
}

export function wearFonts(worn: Worn) {
  const style = document.documentElement.style;
  for (const [name, css] of [
    ["--worn-text", worn.text],
    ["--worn-code", worn.code],
  ] as const) {
    if (css) {
      style.setProperty(name, css);
    } else {
      style.removeProperty(name);
    }
  }
}

const REACHABLE = "button, select, input, textarea, a[href], [role='switch']";

export function reachable(root: ParentNode) {
  for (const one of root.querySelectorAll(REACHABLE)) {
    if (!one.hasAttribute("tabindex")) {
      one.setAttribute("tabindex", "0");
    }
  }
}

export function wear(look: Look) {
  const root = document.documentElement;
  if (look === "system") {
    root.removeAttribute("data-theme");
    return;
  }
  root.setAttribute("data-theme", look);
}

export function useKept() {
  const [kept, setKept] = useState<Kept | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const held = useRef<Kept | null>(null);
  const turn = useRef(0);
  const queue = useRef<Promise<unknown>>(Promise.resolve());
  const pending = useRef(0);

  const land = useCallback((one: Kept) => {
    held.current = one;
    setKept(one);
    wear(one.theme);
    adopt(one.locale);
    invoke("relabel", { locale: one.locale }).catch(() => {});
  }, []);

  const look = useCallback(() => {
    setTrouble(null);
    invoke<Kept>("settings")
      .then(land)
      .catch((why) => setTrouble(String(why)));
  }, [land]);

  useEffect(look, [look]);

  useEffect(() => {
    const heard = ["moved", "found"].map((name) => listen(name, look));
    return () => {
      for (const one of heard) void one.then((drop) => drop());
    };
  }, [look]);

  useEffect(() => {
    const heard = listen<Kept>("kept", (event) => {
      if (pending.current === 0) {
        land(event.payload);
      }
    });
    return () => {
      void heard.then((drop) => drop());
    };
  }, [land]);

  const change = useCallback(
    (what: Partial<Kept>) => {
      const was = held.current;
      if (!was) {
        return Promise.resolve();
      }
      const next = { ...was, ...what };
      held.current = next;
      setKept(next);
      if (what.theme) {
        wear(what.theme);
      }
      if ("locale" in what) {
        adopt(what.locale ?? null);
      }

      const mine = ++turn.current;
      pending.current += 1;
      queue.current = queue.current
        .then(() => invoke<Kept>("keep", { config: next }))
        .then((landed) => {
          if (mine === turn.current) {
            land(landed);
            setTrouble(null);
          }
        })
        .catch((why) => {
          look();
          setTrouble(String(why));
        })
        .finally(() => {
          pending.current -= 1;
        });
      return queue.current.then(() => undefined);
    },
    [land, look],
  );

  return { kept, trouble, change, look };
}

export function onMac() {
  return /Mac|iPhone|iPad/.test(navigator.userAgent);
}

export function wearSystem() {
  if (onMac()) document.documentElement.dataset.system = "mac";
}

const MAC_KEYS: Record<string, string> = { Ctrl: "⌃", Alt: "⌥", Shift: "⇧", Cmd: "⌘" };

const WINDOWS_KEYS: Record<string, string> = { Cmd: "Win" };

// Apple lists them Control, Option, Shift, Command, whatever order the combination was stored in
const MAC_ORDER = Object.values(MAC_KEYS);

export function caps(shortcut: string, mac: boolean): string[] {
  const keys = shortcut
    .split("+")
    .map((one) => one.trim())
    .filter((one) => one.length > 0)
    .map((one) => (mac ? (MAC_KEYS[one] ?? one) : (WINDOWS_KEYS[one] ?? one)));
  if (!mac) {
    return keys;
  }
  const held = MAC_ORDER.filter((one) => keys.includes(one));
  return [...held, ...keys.filter((one) => !MAC_ORDER.includes(one))];
}

export function asKeys(shortcut: string, mac: boolean): string {
  const keys = caps(shortcut, mac);
  if (!mac) {
    return keys.join(" + ");
  }
  // the glyphs sit against each other, but anything spelled out would weld into its neighbour
  return keys.reduce((said, one, at) => {
    const apart = at > 0 && (keys[at - 1].length > 1 || one.length > 1);
    return said + (apart ? " " : "") + one;
  }, "");
}

export type Lives = { path: string; usual: boolean; unreachable: string | null };

export function whereItLives() {
  return invoke<Lives>("where_it_lives");
}

export type Moved = {
  path: string;
  files: number;
  bytes: number;
  stayed: number;
  adopted: boolean;
};

export function moveData(to: string | null) {
  return invoke<Moved>("move_data", { to });
}

export function storageUsed() {
  return invoke<number>("storage_used");
}

export const A_MEGABYTE = 1024 * 1024;

export function nearLimit(usedBytes: number, quotaMb: number) {
  return quotaMb > 0 && usedBytes * 10 >= quotaMb * A_MEGABYTE * 7;
}

const ALIASES: Record<string, string> = {
  control: "ctrl",
  option: "alt",
  command: "cmd",
  super: "cmd",
  meta: "cmd",
};

const EITHER = ["cmdorctrl", "commandorcontrol", "cmdorcontrol", "commandorctrl"];

function canonical(key: string, mac: boolean): string {
  const bare = /^(key|digit)(.)$/.exec(key)?.[2] ?? key;
  if (EITHER.includes(bare)) {
    return mac ? "cmd" : "ctrl";
  }
  return ALIASES[bare] ?? bare;
}

function keysOf(shortcut: string, mac: boolean): string[] {
  return shortcut
    .split("+")
    .map((one) => one.trim().toLowerCase())
    .filter((one) => one.length > 0)
    .map((one) => canonical(one, mac))
    .sort((one, other) => one.localeCompare(other));
}

export function sameKeys(one: string, other: string, mac = onMac()): boolean {
  const mine = keysOf(one, mac);
  const theirs = keysOf(other, mac);
  return mine.length > 0 && mine.join("+") === theirs.join("+");
}

const SYSTEM = ["Ctrl+C", "Ctrl+X", "Ctrl+V", "Ctrl+Insert", "Shift+Insert", "Shift+Delete"];

const MAC_SYSTEM = ["Cmd+C", "Cmd+X", "Cmd+V"];

export function copiesOrPastes(one: string, mac: boolean): boolean {
  return [...SYSTEM, ...(mac ? MAC_SYSTEM : [])].some((reserved) => sameKeys(one, reserved, mac));
}

export function holdsWindowsKey(shortcut: string, mac = onMac()): boolean {
  return !mac && keysOf(shortcut, mac).includes("cmd");
}

export function combination(press: {
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
  code: string;
  getModifierState?: (key: "AltGraph") => boolean;
}): string | null {
  // where the combination types a character, Windows hands over AltGr with neither Ctrl nor Alt
  const altGr = !onMac() && press.getModifierState?.("AltGraph") === true;
  const ctrl = press.ctrlKey || altGr;
  const alt = press.altKey || altGr;
  const held: string[] = [];
  if (ctrl) held.push("Ctrl");
  if (alt) held.push("Alt");
  if (press.shiftKey) held.push("Shift");
  if (press.metaKey) held.push("Cmd");
  const code = press.code;
  let key: string | null = null;
  if (/^Key[A-Z]$/.test(code)) {
    key = code.slice(3);
  } else if (/^Digit[0-9]$/.test(code)) {
    key = code.slice(5);
  } else if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) {
    key = code;
  } else if (code === "Space") {
    key = "Space";
  }
  const steady = ctrl || alt || press.metaKey;
  const topRow = key !== null && /^F\d/.test(key) && press.shiftKey;
  if (key === null || !(steady || topRow)) {
    return null;
  }
  held.push(key);
  return held.join("+");
}

export function useTrouble() {
  const [said, setSaid] = useState<string | null>(null);

  useEffect(() => {
    const ask = () => {
      invoke<string | null>("trouble")
        .then(setSaid)
        .catch(() => setSaid(null));
    };
    ask();
    const again = setInterval(ask, 5_000);
    return () => clearInterval(again);
  }, []);

  return said;
}

export const SPANS = ["hour", "week", "month", "all"] as const;

export type Span = (typeof SPANS)[number];

export function empty(span: Span): Promise<void> {
  return invoke<void>("empty", { span });
}

export function emptyKind(kind: string): Promise<void> {
  return invoke<void>("empty_kind", { kind });
}

export type Keys = { wanted: string; bound: boolean; types?: string | null };

export type Role = "panel" | "plain" | "forms";

export function useKeys(shortcut: string, role: Role = "panel") {
  const [keys, setKeys] = useState<Keys | null>(null);
  const [spare, setSpare] = useState<string[]>([]);
  const live = useRef(true);

  const ask = useCallback(
    (taken: string) => {
      invoke<Keys>("keys", { role })
        .then((said) => {
          if (!live.current) {
            return;
          }
          setKeys(said);
          if (said.bound && !said.types) {
            setSpare([]);
            return;
          }
          invoke<string[]>("spare", { taken, role })
            .then((free) => live.current && setSpare(free))
            .catch(() => live.current && setSpare([]));
        })
        .catch(() => live.current && setKeys(null));
    },
    [role],
  );

  useEffect(() => {
    live.current = true;
    ask(shortcut);
    return () => {
      live.current = false;
    };
  }, [shortcut, ask]);

  return { keys, spare, recheck: ask };
}

export type Waking = { offered: boolean; wakes: boolean; theirs: boolean; managed: boolean };

export function useWaking() {
  const [waking, setWaking] = useState<Waking | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);

  useEffect(() => {
    invoke<Waking>("waking")
      .then(setWaking)
      .catch((why) => setTrouble(String(why)));
  }, []);

  const ask = useCallback((wanted: boolean) => {
    invoke<Waking>("wake", { wanted })
      .then((one) => {
        setWaking(one);
        setTrouble(null);
      })
      .catch((why) => setTrouble(String(why)));
  }, []);

  return { waking, trouble, ask };
}

export type Trust = {
  offered: boolean;
  pastes: boolean;
  secureInput: boolean;
  clipboard: "allowed" | "asks" | "denied";
};

export const PRIVACY_PANE =
  "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";

export type ScreenshotsAccess = "granted" | "denied" | "missing" | "unreadable" | "unoffered";

export type Screenshots = {
  offered: boolean;
  access: ScreenshotsAccess;
  folder: string | null;
};

export const FILES_PANE =
  "x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders";

export const lookAtScreenshots = (): Promise<Screenshots> => invoke<Screenshots>("screenshots");

export function useTrust() {
  const [trust, setTrust] = useState<Trust | null>(null);
  const [asked, setAsked] = useState(false);

  const look = useCallback(() => {
    invoke<Trust>("trust")
      .then(setTrust)
      .catch(() => setTrust(null));
  }, []);

  useEffect(look, [look]);

  useEffect(() => {
    const again = setInterval(look, 4_000);
    return () => clearInterval(again);
  }, [look]);

  const ask = useCallback(() => {
    setAsked(true);
    invoke<Trust>("ask_trust")
      .then(setTrust)
      .catch(() => {});
  }, []);

  return { trust, asked, ask };
}

export const RELEASES = "https://www.copanda.app/#download";
export const RELEASES_ES = "https://www.copanda.app/es/#download";

export function releases(language: string = currentLanguage()): string {
  return language.startsWith("es") ? RELEASES_ES : RELEASES;
}

export const CHANGELOG = "https://www.copanda.app/changelog/";
export const CHANGELOG_ES = "https://www.copanda.app/es/novedades/";

export function changelog(language: string = currentLanguage()): string {
  return language.startsWith("es") ? CHANGELOG_ES : CHANGELOG;
}

export const SOURCE_LONGEST = 256;

export function updateBase(said: string): string | null | undefined {
  const plain = said.trim();
  if (plain === "") return null;
  if (plain.length > SOURCE_LONGEST || /[?#]/.test(plain)) return undefined;
  let at: URL;
  try {
    at = new URL(plain);
  } catch {
    return undefined;
  }
  if (at.protocol !== "https:" || !at.hostname || at.username || at.password || at.port) {
    return undefined;
  }
  const base = at.href.endsWith("/") ? at.href : `${at.href}/`;
  return base.length > SOURCE_LONGEST ? undefined : base;
}

export type Route = "store" | "download";

export type Coming = "queued" | "paused" | "notYet";

export type Ready = { version: string; installs: boolean; coming?: Coming | null };

export type Looked = {
  route: Route;
  looked: boolean;
  ready: Ready | null;
  notSold?: boolean;
  replacesItself?: boolean;
};

export type Underway = { stage: "getting" | "installing"; far: number };

export function troubleSaid(why: unknown): string {
  switch (String(why)) {
    case "offline":
      return t("updateOffline");
    case "unreadable":
      return t("updateUnreadable");
    case "publishing":
      return t("updatePublishing");
    case "gone":
    case "nothing":
      return t("updateGone");
    case "busy":
      return t("updateBusy");
    case "stopped":
      return t("updateStopped");
    case "unanswered":
      return t("updateUnanswered");
    default:
      return t("updateFailed");
  }
}

export function useUpdate() {
  const [seen, setSeen] = useState<Looked | null>(null);
  const [busy, setBusy] = useState(false);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [step, setStep] = useState<Underway | null>(null);
  const [stranded, setStranded] = useState(false);
  const alive = useRef(true);
  const inFlight = useRef(false);

  useEffect(() => {
    const heard = listen<Underway>("updating", (event) => {
      if (alive.current) setStep(event.payload);
    });
    return () => {
      void heard.then((drop) => drop());
    };
  }, []);

  useEffect(() => {
    alive.current = true;
    return () => {
      alive.current = false;
    };
  }, []);

  const look = useCallback((nowPlease: boolean) => {
    if (inFlight.current) {
      return;
    }
    inFlight.current = true;
    setTrouble(null);
    setStranded(false);
    setBusy(true);
    invoke<Looked>("update_ready", { nowPlease })
      .then((one) => {
        if (alive.current) setSeen(one);
      })
      .catch((why) => {
        if (alive.current) setTrouble(troubleSaid(why));
      })
      .finally(() => {
        inFlight.current = false;
        if (alive.current) setBusy(false);
      });
  }, []);

  useEffect(() => look(false), [look]);

  const install = useCallback(() => {
    setTrouble(null);
    setStranded(false);
    setBusy(true);
    const store = seen?.route === "store";
    invoke<void>("update_install")
      .then(() => {
        if (!alive.current || !store) return;
        setBusy(false);
        setStep(null);
        look(true);
      })
      .catch((why) => {
        const said = String(why);
        if (!alive.current) return;
        const shown = troubleSaid(said);
        setTrouble(shown);
        setStranded(!store && shown === t("updateFailed"));
        setBusy(false);
        setStep(null);
        if (said === "gone" || said === "nothing") {
          setSeen((was) => (was ? { ...was, ready: null } : was));
        }
      });
  }, [look, seen?.route]);

  return { seen, busy, trouble, stranded, step, look, install };
}

const LOOKS_AGAIN = 60 * 60 * 1000;

export function useWaiting() {
  const [seen, setSeen] = useState<Looked | null>(null);
  useEffect(() => {
    const ask = () => {
      invoke<Looked>("update_ready", { nowPlease: false })
        .then(setSeen)
        .catch(() => setSeen(null));
    };
    ask();
    const again = setInterval(ask, LOOKS_AGAIN);
    window.addEventListener("focus", ask);
    return () => {
      clearInterval(again);
      window.removeEventListener("focus", ask);
    };
  }, []);
  return seen;
}

export function featureLine(version: string): string | null {
  const [major, minor] = version.split(".");
  const whole = /^\d+$/;
  return whole.test(major ?? "") && whole.test(minor ?? "")
    ? `${Number(major)}.${Number(minor)}`
    : null;
}

export function asksToUpdateItself(
  seen: Looked | null,
  kept: Kept | null,
  here: string | null,
): boolean {
  if (!kept || !here || (kept["updates-itself"] ?? null) !== null) return false;
  const ready = seen?.route === "download" && seen.ready?.installs ? seen.ready : null;
  const offered = ready ? featureLine(ready.version) : null;
  if (!offered) return false;
  return offered !== featureLine(here) && offered !== (kept["updates-itself-put-off"] ?? null);
}

export const placeOf = (file?: string, line?: number, column?: number): string => {
  const name = (file ?? "").split(/[\\/]/).pop()?.split(/[?#]/)[0];
  return `${name || "an unknown file"}:${line ?? 0}:${column ?? 0}`;
};

export const faultOf = (error: unknown): string =>
  error instanceof Error ? error.name || "Error" : typeof error;

export const listenForFaults = (
  tell: (what: string) => Promise<unknown> = (what) => invoke("note_fault", { what }),
): void => {
  const say = (what: string) => {
    tell(what).catch(() => {});
  };
  window.addEventListener("error", (event) => {
    say(`${faultOf(event.error)} at ${placeOf(event.filename, event.lineno, event.colno)}`);
  });
  window.addEventListener("unhandledrejection", (event) => {
    say(`a promise was turned down with ${faultOf(event.reason)}`);
  });
};

export type ChipsOrder = "by-use" | "by-hand";

export const CHIPS_ORDERS: ChipsOrder[] = ["by-use", "by-hand"];

export type Counted = { key: string; count: number };

export type ChipsSeen = { kinds: Counted[]; tags: Counted[]; unread?: string[] };

export type ChipRow = Counted & { hidden: boolean };

export type ChipRows = { kinds: ChipRow[]; tags: ChipRow[] };

export const chipsSeen = (): Promise<ChipsSeen> => invoke<ChipsSeen>("chips_seen");

export const tagNamed = (said: string): Promise<string> => invoke<string>("tag_named", { said });

export const ownChip = (key: string): boolean => key.startsWith("#");

export const chipOf = (tag: string): string => (ownChip(tag) ? tag : `#${tag}`);

const folded = (key: string) =>
  [...key.normalize("NFKD").replace(/\p{M}/gu, "")].map((one) => one.toLowerCase()).join("");

export function sameChip(one: string, other: string): boolean {
  if (ownChip(one) && ownChip(other)) return folded(one) === folded(other);
  return !ownChip(one) && !ownChip(other) && one === other;
}

const before = (one: string, other: string) => (one < other ? -1 : one > other ? 1 : 0);

function byUse(list: Counted[]): Counted[] {
  return [...list].sort((a, b) => b.count - a.count || before(folded(a.key), folded(b.key)));
}

function byHand(list: Counted[], order: string[]): Counted[] {
  const at = (key: string) => {
    const found = order.findIndex((one) => sameChip(one, key));
    return found < 0 ? Number.MAX_SAFE_INTEGER : found;
  };
  return [...list].sort((a, b) => at(a.key) - at(b.key));
}

export function chipRows(seen: ChipsSeen, kept: Kept): ChipRows {
  const order = kept.chips ?? [];
  const hidden = kept["hidden-chips"] ?? [];
  const tags = [...seen.tags];
  for (const key of (kept["own-tags"] ?? []).map(chipOf)) {
    if (!tags.some((one) => sameChip(one.key, key))) tags.push({ key, count: 0 });
  }
  const laid = (list: Counted[]) => {
    const used = byUse(list);
    return (kept["chips-order"] === "by-hand" ? byHand(used, order) : used).map((one) => ({
      ...one,
      hidden: hidden.some((key) => sameChip(key, one.key)),
    }));
  };
  return { kinds: laid(seen.kinds), tags: laid(tags) };
}

export function chipStrip(rows: ChipRows): ChipRows {
  const shown = (one: ChipRow) => !one.hidden && one.count > 0;
  return { kinds: rows.kinds.filter(shown), tags: rows.tags.filter(shown) };
}

export function chipsMoved(rows: ChipRows, own: boolean, from: number, to: number): string[] {
  const group = [...(own ? rows.tags : rows.kinds)];
  const [one] = group.splice(from, 1);
  if (one) group.splice(Math.max(0, Math.min(to, group.length)), 0, one);
  const kinds = own ? rows.kinds : group;
  const tags = own ? group : rows.tags;
  return [...kinds, ...tags].map((chip) => chip.key);
}

export function chipsHidden(kept: Kept, key: string): string[] {
  const hidden = kept["hidden-chips"] ?? [];
  return hidden.some((one) => sameChip(one, key))
    ? hidden.filter((one) => !sameChip(one, key))
    : [...hidden, key];
}

export function chipsForgotten(kept: Kept, key: string): Partial<Kept> {
  const without = (list: string[] | undefined) => (list ?? []).filter((one) => !sameChip(one, key));
  return {
    chips: without(kept.chips),
    "hidden-chips": without(kept["hidden-chips"]),
    "own-tags": (kept["own-tags"] ?? []).filter((one) => !sameChip(chipOf(one), key)),
    "tag-rules": tagUnruled(kept, key),
  };
}

export function tagRuleOf(kept: Kept, key: string): TagRule | undefined {
  return (kept["tag-rules"] ?? []).find((one) => sameChip(chipOf(one.tag), key));
}

export function tagUnruled(kept: Kept, key: string): TagRule[] {
  return (kept["tag-rules"] ?? []).filter((one) => !sameChip(chipOf(one.tag), key));
}

export function tagRuled(kept: Kept, rule: TagRule): TagRule[] {
  return [...tagUnruled(kept, chipOf(rule.tag)), rule];
}

export function chipsReset(): Partial<Kept> {
  return { "chips-order": "by-use", "hidden-chips": [], chips: [] };
}

export const KINDS = [
  "text",
  "code",
  "json",
  "link",
  "email",
  "phone",
  "color",
  "ip",
  "uuid",
  "image",
  "file",
  "folder",
  "audio",
  "video",
  "token",
] as const;
