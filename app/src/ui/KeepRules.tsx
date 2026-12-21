import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useId, useState } from "react";
import {
  AT_MOST_HOURS,
  addingApp,
  type Held,
  held,
  hoursOf,
  KEEP_PRESETS,
  type KeepRule,
  type Kept,
  KINDS,
  keepingKind,
  keepOfKind,
  kindSkipped,
  ruleTaken,
  type Taking,
  wouldTake,
} from "../core";
import { sized, t } from "../locales";
import { Band, wentWrong } from "./Bits";
import { chipName, Mark } from "./Filters";

type Change = (what: Partial<Kept>) => void;

const UNITS = { hours: 1, days: 24, weeks: 168 } as const;
type Unit = keyof typeof UNITS;

export function spanSaid(keep: string, kept: Kept): string {
  if (keep === "history") {
    const days = kept["keeps-days"];
    return t("keepLike", { span: days > 0 ? t("keepsDays", { count: days }) : t("keepsForever") });
  }
  if (keep === "restart") return t("keepRestart");
  if (keep === "forever") return t("keepsForever");
  if (keep === "skip") return t("keepSkip");
  const hours = hoursOf(keep) ?? 0;
  if (hours % UNITS.weeks === 0) return t("keepWeeks", { count: hours / UNITS.weeks });
  if (hours % UNITS.days === 0) return t("keepsDays", { count: hours / UNITS.days });
  return t("keepHours", { count: hours });
}

function SpanPicker({
  keep,
  kept,
  skips,
  label,
  choose,
}: {
  keep: string;
  kept: Kept;
  skips?: boolean;
  label: string;
  choose: (keep: string) => void;
}) {
  const [custom, setCustom] = useState(false);
  const [amount, setAmount] = useState("2");
  const [unit, setUnit] = useState<Unit>("days");
  const choices: string[] = [...(skips ? ["skip"] : []), ...KEEP_PRESETS, "history"];
  if (!choices.includes(keep)) choices.splice(choices.length - 1, 0, keep);
  const set = () => {
    const count = Math.floor(Number(amount));
    if (count > 0) {
      choose(`${Math.min(count * UNITS[unit], AT_MOST_HOURS)}h`);
      setCustom(false);
    }
  };
  return (
    <span className="keep-picker">
      <select
        aria-label={label}
        value={custom ? "custom" : keep}
        onChange={(event) => {
          const value = event.target.value;
          if (value === "custom") {
            setCustom(true);
            return;
          }
          setCustom(false);
          choose(value);
        }}
      >
        {choices.map((one) => (
          <option key={one} value={one}>
            {spanSaid(one, kept)}
          </option>
        ))}
        <option value="custom">{t("keepCustom")}</option>
      </select>
      {custom && (
        <>
          <input
            type="number"
            min={1}
            className="keep-amount"
            aria-label={t("keepAmount")}
            value={amount}
            onChange={(event) => setAmount(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Enter") set();
            }}
          />
          <select
            aria-label={t("keepUnit")}
            value={unit}
            onChange={(event) => setUnit(event.target.value as Unit)}
          >
            {(Object.keys(UNITS) as Unit[]).map((one) => (
              <option key={one} value={one}>
                {t(
                  one === "hours"
                    ? "keepUnitHours"
                    : one === "days"
                      ? "keepUnitDays"
                      : "keepUnitWeeks",
                )}
              </option>
            ))}
          </select>
          <button type="button" className="mild" onClick={set}>
            {t("keepSet")}
          </button>
        </>
      )}
    </span>
  );
}

function AppName({
  name,
  list,
  rename,
}: {
  name: string;
  list: string;
  rename: (name: string) => boolean;
}) {
  const [typed, setTyped] = useState(name);
  useEffect(() => setTyped(name), [name]);
  const commit = () => {
    const trimmed = typed.trim();
    if (!trimmed || trimmed === name || !rename(trimmed)) setTyped(name);
  };
  return (
    <input
      className="keep-app"
      list={list}
      aria-label={t("rulesApp")}
      placeholder={t("rulesAppPlaceholder")}
      value={typed}
      onChange={(event) => setTyped(event.target.value)}
      onBlur={commit}
      onKeyDown={(event) => {
        if (event.key === "Enter") commit();
      }}
    />
  );
}

function holding(holds: { items: number; bytes: number }): string {
  if (holds.items === 0) return t("rulesNone");
  if (holds.bytes === 0) return t("rulesItems", { count: holds.items });
  return t("rulesHeld", { count: holds.items, size: sized(holds.bytes) });
}

function sum(rows: Held[]): { items: number; bytes: number } {
  return rows.reduce(
    (all, one) => ({ items: all.items + one.items, bytes: all.bytes + one.bytes }),
    {
      items: 0,
      bytes: 0,
    },
  );
}

export default function KeepRules({ kept, change }: { kept: Kept; change: Change }) {
  const [rows, setRows] = useState<Held[]>([]);
  const [adding, setAdding] = useState("");
  const [pending, setPending] = useState<{ next: KeepRule[]; taking: Taking } | null>(null);
  const [said, setSaid] = useState<string | null>(null);
  const appsId = useId();
  const rules = kept.rules ?? [];
  const appRules = rules.filter((rule) => rule.app);

  const weigh = useCallback(() => {
    held()
      .then(setRows)
      .catch(() => setRows([]));
  }, []);

  useEffect(() => {
    weigh();
    const heard = ["kept", "crossed", "emptied"].map((name) => listen(name, weigh));
    return () => {
      for (const one of heard) void one.then((drop) => drop());
    };
  }, [weigh]);

  const propose = (next: KeepRule[]) => {
    setSaid(null);
    wouldTake(next)
      .then((taking) => {
        if (taking.items > 0) {
          setPending({ next, taking });
          return;
        }
        setPending(null);
        change({ rules: next });
      })
      .catch((why) => setSaid(wentWrong("failedRules", why)));
  };

  const apps = new Map<string, { items: number; bytes: number }>();
  for (const row of rows) {
    if (!row.app) continue;
    const had = apps.get(row.app) ?? { items: 0, bytes: 0 };
    apps.set(row.app, { items: had.items + row.items, bytes: had.bytes + row.bytes });
  }
  const recorded = [...apps.entries()].sort((one, other) => other[1].bytes - one[1].bytes);

  const replaceApp = (at: number, rule: KeepRule) => {
    const next = [...rules];
    next[rules.indexOf(appRules[at])] = rule;
    propose(next);
  };

  const taken = (name: string) => {
    setPending(null);
    setSaid(t("rulesTaken", { name }));
    return false;
  };

  const renameApp = (at: number, app: string) => {
    const rule = appRules[at];
    if (ruleTaken(rules, { ...rule, app }, rule)) return taken(app);
    replaceApp(at, { ...rule, app });
    return true;
  };

  const addApp = () => {
    const next = addingApp(rules, adding);
    if (!next) {
      taken(adding.trim());
      return;
    }
    propose(next);
    setAdding("");
  };

  const listed = KINDS.filter(
    (kind) => !kindSkipped(kept, kind) || keepOfKind(kept, kind) !== "history",
  );

  return (
    <>
      <Band says={t("rulesBand")} />
      <p className="chips-why">{t("rulesWhy")}</p>
      {pending && (
        <div className="keep-pending" role="alert">
          <span>
            {t("rulesTakes", { count: pending.taking.items, size: sized(pending.taking.bytes) })}
          </span>
          <button
            type="button"
            className="grave"
            onClick={() => {
              change({ rules: pending.next });
              setPending(null);
            }}
          >
            {t("rulesApply")}
          </button>
          <button type="button" className="mild" onClick={() => setPending(null)}>
            {t("rulesCancel")}
          </button>
        </div>
      )}
      {said && <div className="alarm">{said}</div>}
      <div className="chips-group">
        <ul className="chips-rows" aria-label={t("rulesBand")}>
          {listed.map((kind) => {
            const holds = sum(rows.filter((row) => row.kind === kind));
            const name = chipName(kind);
            const skipped = kindSkipped(kept, kind);
            return (
              <li key={kind} className={skipped ? "chip-row off" : "chip-row"}>
                <Mark chip={kind} />
                <span className="chip-name">{name}</span>
                <span className="chip-count">
                  {skipped ? `${t("skipsOff")} · ${holding(holds)}` : holding(holds)}
                </span>
                <SpanPicker
                  keep={keepOfKind(kept, kind)}
                  kept={kept}
                  label={t("rulesKeepKind", { name })}
                  choose={(keep) => propose(keepingKind(kept, kind, keep))}
                />
              </li>
            );
          })}
        </ul>
      </div>

      <div className="chips-group">
        <div className="chips-head">
          <b>{t("rulesApps")}</b>
        </div>
        <p className="chips-why">{t("rulesAppsWhy")}</p>
        <datalist id={appsId}>
          {recorded.map(([app, holds]) => (
            <option key={app} value={app}>
              {holding(holds)}
            </option>
          ))}
        </datalist>
        {appRules.length > 0 && (
          <ul className="chips-rows" aria-label={t("rulesApps")}>
            {appRules.map((rule, at) => (
              <li key={`${rule.app}-${rule.kind ?? ""}`} className="chip-row keep-rule">
                <AppName name={rule.app ?? ""} list={appsId} rename={(app) => renameApp(at, app)} />
                <select
                  aria-label={t("rulesKindOf", { name: rule.app ?? "" })}
                  value={rule.kind ?? ""}
                  onChange={(event) =>
                    replaceApp(at, { ...rule, kind: event.target.value || undefined })
                  }
                >
                  <option value="" disabled={ruleTaken(rules, { ...rule, kind: undefined }, rule)}>
                    {t("rulesAnyKind")}
                  </option>
                  {KINDS.map((kind) => (
                    <option
                      key={kind}
                      value={kind}
                      disabled={ruleTaken(rules, { ...rule, kind }, rule)}
                    >
                      {chipName(kind)}
                    </option>
                  ))}
                </select>
                <SpanPicker
                  keep={rule.keep}
                  kept={kept}
                  skips
                  label={t("rulesKeepApp", { name: rule.app ?? "" })}
                  choose={(keep) => replaceApp(at, { ...rule, keep })}
                />
                <button
                  type="button"
                  className="grave quiet"
                  aria-label={t("rulesRemove", { name: rule.app ?? "" })}
                  onClick={() => propose(rules.filter((one) => one !== rule))}
                >
                  ×
                </button>
              </li>
            ))}
          </ul>
        )}
        <div className="keep-add">
          <input
            className="keep-app"
            list={appsId}
            aria-label={t("rulesApp")}
            placeholder={t("rulesAppPlaceholder")}
            value={adding}
            onChange={(event) => setAdding(event.target.value)}
          />
          <button type="button" className="mild" disabled={adding.trim() === ""} onClick={addApp}>
            {t("rulesAdd")}
          </button>
        </div>
      </div>
    </>
  );
}
