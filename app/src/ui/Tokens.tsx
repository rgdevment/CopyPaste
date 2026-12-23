import { type CSSProperties, useEffect, useRef, useState } from "react";
import type { Choices, Kept, Look } from "../core";
import { t } from "../locales";
import {
  type Colors,
  MODES,
  type Mode,
  ownOf,
  owns,
  plainOf,
  TOKENS,
  type Token,
  type Unreadable,
  unreadable,
  withToken,
} from "../tokens";
import { Segments } from "./Bits";

export const TOKEN_SAYS = {
  accent: "tokenAccent",
  background: "tokenBackground",
  text: "tokenText",
  card: "tokenCard",
  border: "tokenBorder",
  highlight: "tokenHighlight",
} as const;

const MODE_SAYS = { light: "lookLight", dark: "lookDark" } as const;

function shownMode(look: Look): Mode {
  if (look === "light" || look === "dark") return look;
  const dark =
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-color-scheme: dark)").matches;
  return dark ? "dark" : "light";
}

export function unreadableSaid(one: Unreadable): string {
  return t("tokenUnreadable", {
    ink: t(TOKEN_SAYS[one.ink]),
    on: t(TOKEN_SAYS[one.on]),
    mode: t(MODE_SAYS[one.mode]),
    ratio: one.ratio.toFixed(1),
  });
}

function useShownMode(look: Look): [Mode, (mode: Mode) => void] {
  const [mode, setMode] = useState<Mode>(() => shownMode(look));
  useEffect(() => {
    setMode(shownMode(look));
    if (look !== "system" || typeof window.matchMedia !== "function") return;
    const asked = window.matchMedia("(prefers-color-scheme: dark)");
    const turned = (event: { matches: boolean }) => setMode(event.matches ? "dark" : "light");
    if (typeof asked.addEventListener === "function") {
      asked.addEventListener("change", turned);
      return () => asked.removeEventListener("change", turned);
    }
    asked.addListener(turned);
    return () => asked.removeListener(turned);
  }, [look]);
  return [mode, setMode];
}

export default function Tokens({
  kept,
  choices,
  change,
  "aria-describedby": described,
}: {
  kept: Kept;
  choices: Choices | null;
  change: (what: Partial<Kept>) => Promise<void>;
  "aria-describedby"?: string;
}) {
  const [mode, setMode] = useShownMode(kept.theme);
  const own = ownOf(kept, mode);
  const plain = plainOf(kept, choices, mode);
  const strong = kept["high-contrast"] ?? false;
  const warnings = unreadable(kept, choices);
  const grid = useRef<HTMLDivElement>(null);
  const put = (colors: Colors) => void change({ colors });

  return (
    <div className="tokens" ref={grid}>
      <Segments
        name="tokens-mode"
        says={t("colorsFor")}
        all={MODES}
        chosen={mode}
        label={(one) => t(MODE_SAYS[one])}
        pick={setMode}
      />
      <div className="token-grid">
        {TOKENS.map((token) => (
          <Pick
            key={`${mode}-${token}`}
            token={token}
            mode={mode}
            value={own[token] ?? plain[token]}
            mine={own[token] !== undefined}
            described={described}
            pick={(said) => put(withToken(kept, mode, token, said))}
          />
        ))}
      </div>
      {strong && <p className="token-note">{t("colorsContrastWins")}</p>}
      {warnings.length > 0 && (
        <ul className="token-warn" role="status">
          {warnings.map((one) => (
            <li key={`${one.mode}-${one.ink}-${one.on}`}>{unreadableSaid(one)}</li>
          ))}
        </ul>
      )}
      {owns(kept) && (
        <div className="token-reset">
          <button
            type="button"
            className="mild"
            onClick={() => {
              grid.current?.querySelector<HTMLElement>("input:checked")?.focus();
              put({});
            }}
          >
            {t("colorsReset")}
          </button>
        </div>
      )}
    </div>
  );
}

function Pick({
  token,
  mode,
  value,
  mine,
  described,
  pick,
}: {
  token: Token;
  mode: Mode;
  value: string;
  mine: boolean;
  described?: string;
  pick: (said: string | null) => void;
}) {
  const field = useRef<HTMLInputElement>(null);
  const latest = useRef(pick);
  latest.current = pick;
  const shown = useRef(value);
  shown.current = value;
  const drafting = useRef(false);
  useEffect(() => {
    const input = field.current;
    if (!input) return;
    const drafted = () => {
      drafting.current = true;
    };
    const chosen = () => {
      drafting.current = false;
      latest.current(input.value);
    };
    const left = () => {
      if (!drafting.current) input.value = shown.current.toLowerCase();
    };
    input.addEventListener("input", drafted);
    input.addEventListener("change", chosen);
    input.addEventListener("blur", left);
    return () => {
      input.removeEventListener("input", drafted);
      input.removeEventListener("change", chosen);
      input.removeEventListener("blur", left);
    };
  }, []);
  // a colour saved elsewhere shows here, but never under one being chosen in the dialog
  useEffect(() => {
    const input = field.current;
    if (!input || drafting.current || document.activeElement === input) return;
    input.value = value.toLowerCase();
  }, [value]);
  const cleared = useRef(false);
  // after the value above: a focused field would keep the colour that was just cleared
  useEffect(() => {
    if (mine || !cleared.current) return;
    cleared.current = false;
    field.current?.focus();
  }, [mine]);
  const says = t(TOKEN_SAYS[token]);
  return (
    <div className={mine ? "token mine" : "token"}>
      <input
        ref={field}
        type="color"
        defaultValue={value.toLowerCase()}
        aria-label={`${says} · ${t(MODE_SAYS[mode])}`}
        aria-describedby={described}
        style={{ "--paint": value } as CSSProperties}
      />
      <span>{says}</span>
      {mine && (
        <button
          type="button"
          className="token-clear"
          aria-label={t("tokenClear", { token: says })}
          onClick={() => {
            cleared.current = true;
            pick(null);
          }}
        >
          ×
        </button>
      )}
    </div>
  );
}
