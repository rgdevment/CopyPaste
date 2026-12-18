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

export default function Tokens({
  kept,
  choices,
  change,
}: {
  kept: Kept;
  choices: Choices | null;
  change: (what: Partial<Kept>) => Promise<void>;
}) {
  const look = kept.theme;
  const [mode, setMode] = useState<Mode>(() => shownMode(look));
  useEffect(() => {
    setMode(shownMode(look));
  }, [look]);
  const own = ownOf(kept, mode);
  const plain = plainOf(kept, choices, mode);
  const strong = kept["high-contrast"] ?? false;
  const warnings = unreadable(kept, choices);
  const put = (colors: Colors) => void change({ colors });

  return (
    <div className="tokens">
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
            key={`${mode}-${token}-${own[token] ?? plain[token]}`}
            token={token}
            mode={mode}
            value={own[token] ?? plain[token]}
            mine={own[token] !== undefined}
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
          <button type="button" className="mild" onClick={() => put({})}>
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
  pick,
}: {
  token: Token;
  mode: Mode;
  value: string;
  mine: boolean;
  pick: (said: string | null) => void;
}) {
  const field = useRef<HTMLInputElement>(null);
  const latest = useRef(pick);
  latest.current = pick;
  useEffect(() => {
    const input = field.current;
    if (!input) return;
    const chosen = () => latest.current(input.value);
    input.addEventListener("change", chosen);
    return () => input.removeEventListener("change", chosen);
  }, []);
  const says = t(TOKEN_SAYS[token]);
  return (
    <div className={mine ? "token mine" : "token"}>
      <input
        ref={field}
        type="color"
        defaultValue={value.toLowerCase()}
        aria-label={`${says} · ${t(MODE_SAYS[mode])}`}
        style={{ "--paint": value } as CSSProperties}
      />
      <span>{says}</span>
      {mine && (
        <button
          type="button"
          className="token-clear"
          aria-label={t("tokenClear", { token: says })}
          onClick={() => pick(null)}
        >
          ×
        </button>
      )}
    </div>
  );
}
