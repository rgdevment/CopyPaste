import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useId, useRef, useState } from "react";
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
  sameRule,
  type Taking,
  wouldTake,
} from "../core";
import { sized, t } from "../locales";
import { Band, wentWrong } from "./Bits";
import { chipName, Mark } from "./Filters";

type Change = (what: Partial<Kept>) => void;

type Edit = (rules: KeepRule[]) => KeepRule[];

type Question = { edit: Edit; taking: Taking; typed: string };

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
        <span className="keep-custom">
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
        </span>
      )}
    </span>
  );
}

function AppName({
  name,
  list,
  dropped,
  rename,
}: {
  name: string;
  list: string;
  dropped: number;
  rename: (name: string) => boolean;
}) {
  const [typed, setTyped] = useState(name);
  const asked = useRef<string | null>(null);
  // biome-ignore lint/correctness/useExhaustiveDependencies: a dropped question puts the name back
  useEffect(() => {
    setTyped(name);
    asked.current = null;
  }, [name, dropped]);
  const commit = () => {
    const trimmed = typed.trim();
    if (trimmed === asked.current) return;
    if (!trimmed || trimmed === name || !rename(trimmed)) {
      setTyped(name);
      asked.current = null;
      return;
    }
    asked.current = trimmed;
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
  const [pending, setPending] = useState<Question | null>(null);
  const [said, setSaid] = useState<string | null>(null);
  const [dropped, setDropped] = useState(0);
  const appsId = useId();
  const rules = kept.rules ?? [];
  const latest = useRef(rules);
  const waiting = useRef(0);
  const asking = useRef(false);
  const queue = useRef<Promise<unknown>>(Promise.resolve());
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

  const ask = (question: Question | null) => {
    if (asking.current) setDropped((times) => times + 1);
    asking.current = question !== null;
    setPending(question);
  };

  const apply = (edit: Edit) => {
    latest.current = edit(latest.current);
    change({ rules: latest.current });
    ask(null);
  };

  const inTurn = (work: () => Promise<void> | void) => {
    setSaid(null);
    if (waiting.current === 0) latest.current = rules;
    waiting.current += 1;
    queue.current = queue.current
      .then(work)
      .catch((why) => setSaid(wentWrong("failedRules", why)))
      .finally(() => {
        waiting.current -= 1;
      });
  };

  const propose = (edit: Edit, typed = "", granted = 0) =>
    inTurn(async () => {
      const taking = await wouldTake(edit(latest.current));
      if (taking.items > granted) ask({ edit, taking, typed });
      else apply(edit);
    });

  const cancel = ({ typed }: Question) => {
    ask(null);
    setAdding((now) => now || typed);
  };

  const apps = new Map<string, { items: number; bytes: number }>();
  for (const row of rows) {
    if (!row.app) continue;
    const had = apps.get(row.app) ?? { items: 0, bytes: 0 };
    apps.set(row.app, { items: had.items + row.items, bytes: had.bytes + row.bytes });
  }
  const recorded = [...apps.entries()].sort((one, other) => other[1].bytes - one[1].bytes);

  const replaceApp = (rule: KeepRule, by: KeepRule) =>
    propose((now) => {
      const found = now.find((one) => sameRule(one, rule));
      return found && !ruleTaken(now, by, found)
        ? now.map((one) => (one === found ? by : one))
        : now;
    });

  const taken = (name: string) => {
    ask(null);
    setSaid(t("rulesTaken", { name }));
    return false;
  };

  const renameApp = (rule: KeepRule, app: string) => {
    if (ruleTaken(rules, { ...rule, app }, rule)) return taken(app);
    replaceApp(rule, { ...rule, app });
    return true;
  };

  const addApp = () => {
    if (adding.trim() === "") return;
    if (!addingApp(rules, adding)) {
      taken(adding.trim());
      return;
    }
    propose((now) => addingApp(now, adding) ?? now, adding);
    setAdding("");
  };

  const listed = KINDS.filter(
    (kind) => !kindSkipped(kept, kind) || keepOfKind(kept, kind) !== "history",
  );

  return (
    <>
      <Band says={t("rulesBand")} />
      <p className="chips-why">{t("rulesWhy")}</p>
      {(pending || said) && (
        <div className="keep-said" role="alert">
          {pending && (
            <div className="keep-pending">
              <span>
                {t("rulesTakes", {
                  count: pending.taking.items,
                  size: sized(pending.taking.bytes),
                })}
              </span>
              <div className="keep-answers">
                <button
                  type="button"
                  className="grave"
                  onClick={() => propose(pending.edit, pending.typed, pending.taking.items)}
                >
                  {t("rulesApply")}
                </button>
                <button type="button" className="mild" onClick={() => cancel(pending)}>
                  {t("rulesCancel")}
                </button>
              </div>
            </div>
          )}
          {said && <div className="alarm">{said}</div>}
        </div>
      )}
      <div className="chips-group">
        <ul className="chips-rows" aria-label={t("rulesBand")}>
          {listed.map((kind) => {
            const holds = sum(rows.filter((row) => row.kind === kind));
            const name = chipName(kind);
            const skipped = kindSkipped(kept, kind);
            return (
              <li key={kind} className={skipped ? "chip-row keep-row off" : "chip-row keep-row"}>
                <Mark chip={kind} />
                <span className="chip-name">{name}</span>
                <span className="chip-count">
                  {skipped ? `${t("skipsOff")} · ${holding(holds)}` : holding(holds)}
                </span>
                <SpanPicker
                  keep={keepOfKind(kept, kind)}
                  kept={kept}
                  label={t("rulesKeepKind", { name })}
                  choose={(keep) =>
                    propose((now) => keepingKind({ ...kept, rules: now }, kind, keep))
                  }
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
            {appRules.map((rule) => (
              <li key={`${rule.app}-${rule.kind ?? ""}`} className="chip-row keep-row keep-rule">
                <AppName
                  name={rule.app ?? ""}
                  list={appsId}
                  dropped={dropped}
                  rename={(app) => renameApp(rule, app)}
                />
                <select
                  aria-label={t("rulesKindOf", { name: rule.app ?? "" })}
                  value={rule.kind ?? ""}
                  onChange={(event) =>
                    replaceApp(rule, { ...rule, kind: event.target.value || undefined })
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
                  choose={(keep) => replaceApp(rule, { ...rule, keep })}
                />
                <button
                  type="button"
                  className="grave quiet"
                  aria-label={t("rulesRemove", { name: rule.app ?? "" })}
                  onClick={() => propose((now) => now.filter((one) => !sameRule(one, rule)))}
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
            onKeyDown={(event) => {
              if (event.key === "Enter") addApp();
            }}
          />
          <button type="button" className="mild" disabled={adding.trim() === ""} onClick={addApp}>
            {t("rulesAdd")}
          </button>
        </div>
      </div>
    </>
  );
}
