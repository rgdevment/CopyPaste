import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useId, useRef, useState } from "react";
import {
  AT_MOST_HOURS,
  addingApp,
  emptyKind,
  type Held,
  type Holds,
  held,
  hoursOf,
  KEEP_PRESETS,
  type KeepRule,
  type Kept,
  KINDS,
  keepingKind,
  keepOfAll,
  keepOfKind,
  onMac,
  ruleTaken,
  sameRule,
  wouldErase,
} from "../core";
import { items, sizeSaid, t } from "../locales";
import { asProse, besideRow, Card, focusLost, wentWrong } from "./Bits";
import { hot, useErasing } from "./Erasing";
import { chipName, Mark } from "./Filters";
import { Bin, Cross } from "./Icons";

const UNITS = { hours: 1, days: 24, weeks: 168 } as const;
type Unit = keyof typeof UNITS;

export function spanSaid(keep: string, kept: Kept): string {
  if (keep === "history") {
    const all = keepOfAll(kept);
    return all === "restart" ? t("keepLikeRestart") : t("keepLike", { span: spanSaid(all, kept) });
  }
  if (keep === "restart") return t("keepRestart");
  if (keep === "forever") return t("keepsForever");
  if (keep === "skip") return t("keepSkip");
  const hours = hoursOf(keep) ?? 0;
  if (hours % UNITS.weeks === 0) return t("keepWeeks", { count: hours / UNITS.weeks });
  if (hours % UNITS.days === 0) return t("keepsDays", { count: hours / UNITS.days });
  return t("keepHours", { count: hours });
}

export function SpanPicker({
  keep,
  kept,
  skips,
  whole,
  label,
  choose,
  "aria-describedby": described,
}: {
  keep: string;
  kept: Kept;
  skips?: boolean;
  whole?: boolean;
  label: string;
  choose: (keep: string) => void;
  "aria-describedby"?: string;
}) {
  const [custom, setCustom] = useState(false);
  const [amount, setAmount] = useState("2");
  const [unit, setUnit] = useState<Unit>("days");
  const span = useRef<HTMLSelectElement>(null);
  const choices: string[] = [
    ...(skips ? ["skip"] : []),
    ...KEEP_PRESETS,
    ...(whole ? [] : ["history"]),
  ];
  if (!choices.includes(keep)) choices.splice(choices.length - 1, 0, keep);
  const set = () => {
    const count = Math.floor(Number(amount));
    if (count > 0) {
      span.current?.focus();
      choose(`${Math.min(count * UNITS[unit], AT_MOST_HOURS)}h`);
      setCustom(false);
    }
  };
  return (
    <span className="keep-picker">
      <select
        ref={span}
        className={keep === "history" && !custom ? "keep-span like" : "keep-span"}
        aria-label={label}
        aria-describedby={described}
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
            className="field keep-amount"
            aria-label={t("keepAmount")}
            value={amount}
            onChange={(event) => setAmount(event.target.value)}
            onKeyDown={(event) => {
              if (event.key !== "Enter") return;
              event.preventDefault();
              set();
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
      className="field keep-app"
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

function holding(holds: Holds): string {
  return holds.items === 0 ? t("rulesNone") : heldSaid(holds);
}

export function heldSaid(holds: Holds): string {
  return [items(holds.items), sizeSaid(holds.bytes)].filter(Boolean).join(" · ");
}

export function sum(rows: Held[]): Holds {
  return rows.reduce(
    (all, one) => ({ items: all.items + one.items, bytes: all.bytes + one.bytes }),
    { items: 0, bytes: 0 },
  );
}

export function useHeld(): Held[] {
  const [rows, setRows] = useState<Held[]>([]);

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

  return rows;
}

const rulesTake = (next: Partial<Kept>) => wouldErase({ rules: next.rules ?? [] });

function explained(why: string, rules: KeepRule[]): string {
  const restarts = !onMac() && rules.some((rule) => rule.keep === "restart");
  return asProse([why, ...(restarts ? [t("keepRestartWhy")] : [])]);
}

export function KindRules({ kept, rows }: { kept: Kept; rows: Held[] }) {
  const room = useErasing();
  const kindRules = (kept.rules ?? []).filter((rule) => !rule.app);

  const wipe = (kind: string, name: string) =>
    room.erase({
      origin: `kind:${kind}`,
      from: "button",
      says: ({ items: count, bytes }) => {
        const size = sizeSaid(bytes);
        return size
          ? t("rulesTakesKind", { count, name, size })
          : t("rulesTakesKindBare", { count, name });
      },
      does: t("emptyNow"),
      nothing: t("emptyNothing"),
      count: () => wouldErase({ kind }),
      apply: () => {
        void emptyKind(kind).catch((why) => room.tell(wentWrong("failedEmpty", why)));
      },
    });

  return (
    <Card says={t("rulesBand")} note={explained(t("rulesWhy"), kindRules)}>
      <table className="kinds">
        <thead>
          <tr>
            <th scope="col">{t("rulesKind")}</th>
            <th scope="col" className="now">
              {t("rulesNow")}
            </th>
            <th scope="col" className="end">
              {t("keeps")}
            </th>
            <th scope="col" className="end">
              {t("emptyNow")}
            </th>
          </tr>
        </thead>
        <tbody>
          {KINDS.map((kind) => {
            const origin = `kind:${kind}`;
            const name = chipName(kind);
            const holds = sum(rows.filter((row) => row.kind === kind));
            return (
              <tr key={kind} className={hot(room, origin).trim() || undefined}>
                <th scope="row">
                  <span className="kind">
                    <Mark chip={kind} />
                    {name}
                  </span>
                  <span className="slim">{holding(holds)}</span>
                </th>
                <td className="now">{holding(holds)}</td>
                <td className="end">
                  <SpanPicker
                    keep={room.proposed<string>(origin) ?? keepOfKind(kept, kind)}
                    kept={kept}
                    label={t("rulesKeepKind", { name })}
                    choose={(keep) =>
                      room.change({
                        origin,
                        from: "list",
                        shows: keep,
                        edit: (now) => ({ rules: keepingKind(now, kind, keep) }),
                        count: rulesTake,
                      })
                    }
                  />
                </td>
                <td className="end">
                  <button
                    type="button"
                    className="chip-tool bin"
                    aria-label={t("rulesWipe", { name })}
                    title={t("rulesWipe", { name })}
                    disabled={holds.items === 0}
                    onClick={() => wipe(kind, name)}
                  >
                    <Bin />
                  </button>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </Card>
  );
}

const appRow = (rule: KeepRule) => `app:${rule.app}:${rule.kind ?? ""}`;

export function AppRules({ kept, rows }: { kept: Kept; rows: Held[] }) {
  const room = useErasing();
  const [adding, setAdding] = useState("");
  const appsId = useId();
  const rules = kept.rules ?? [];
  const appRules = rules.filter((rule) => rule.app);
  const removing = useRef<{ button: HTMLElement; next: HTMLElement | null } | null>(null);

  // a refused question leaves the row, so the focus moves only once the row is gone
  useEffect(() => {
    if (!removing.current || removing.current.button.isConnected) return;
    if (focusLost()) removing.current.next?.focus();
    removing.current = null;
  });

  const apps = new Map<string, Holds>();
  for (const row of rows) {
    if (!row.app) continue;
    const had = apps.get(row.app) ?? { items: 0, bytes: 0 };
    apps.set(row.app, { items: had.items + row.items, bytes: had.bytes + row.bytes });
  }
  const recorded = [...apps.entries()].sort((one, other) => other[1].bytes - one[1].bytes);

  const replaceApp = (rule: KeepRule, by: KeepRule, from: "button" | "list") =>
    room.change({
      origin: appRow(rule),
      from,
      shows: by,
      edit: (now) => {
        const listed = now.rules ?? [];
        const found = listed.find((one) => sameRule(one, rule));
        const fits = found && !ruleTaken(listed, by, found);
        return { rules: fits ? listed.map((one) => (one === found ? by : one)) : listed };
      },
      count: rulesTake,
    });

  const renameApp = (rule: KeepRule, app: string) => {
    if (ruleTaken(rules, { ...rule, app }, rule)) {
      room.tell(t("rulesTaken", { name: app }));
      return false;
    }
    replaceApp(rule, { ...rule, app }, "list");
    return true;
  };

  const addApp = () => {
    if (adding.trim() === "") return;
    if (!addingApp(rules, adding)) {
      room.tell(t("rulesTaken", { name: adding.trim() }));
      return;
    }
    room.change({
      origin: "app-add",
      from: "button",
      edit: (now) => ({ rules: addingApp(now.rules ?? [], adding) ?? now.rules }),
      count: rulesTake,
      dropped: () => setAdding((typed) => typed || adding),
    });
    setAdding("");
  };

  return (
    <Card says={t("rulesApps")} note={explained(t("rulesAppsWhy"), appRules)}>
      {appRules.length > 0 && (
        <ul className="rows" aria-label={t("rulesApps")}>
          {appRules.map((rule) => {
            const origin = appRow(rule);
            const shown = room.proposed<KeepRule>(origin) ?? rule;
            const name = rule.app ?? "";
            return (
              <li key={origin} className={`line keep-rule${hot(room, origin)}`}>
                <AppName
                  name={name}
                  list={appsId}
                  dropped={room.dropped}
                  rename={(app) => renameApp(rule, app)}
                />
                <select
                  className="keep-kind"
                  aria-label={t("rulesKindOf", { name })}
                  value={shown.kind ?? ""}
                  onChange={(event) =>
                    replaceApp(rule, { ...rule, kind: event.target.value || undefined }, "list")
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
                  keep={shown.keep}
                  kept={kept}
                  skips
                  label={t("rulesKeepApp", { name })}
                  choose={(keep) => replaceApp(rule, { ...rule, keep }, "list")}
                />
                <button
                  type="button"
                  className="chip-tool"
                  aria-label={t("rulesRemove", { name })}
                  onClick={(event) => {
                    const button = event.currentTarget;
                    const leaving = { button, next: besideRow(button) };
                    removing.current = leaving;
                    room.change({
                      origin,
                      from: "button",
                      edit: (now) => ({
                        rules: (now.rules ?? []).filter((one) => !sameRule(one, rule)),
                      }),
                      count: rulesTake,
                      dropped: () => {
                        if (removing.current === leaving) removing.current = null;
                      },
                    });
                  }}
                >
                  <Cross />
                </button>
              </li>
            );
          })}
        </ul>
      )}
      <div className={`line keep-add${hot(room, "app-add")}`}>
        <input
          className="field keep-app"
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
        <datalist id={appsId}>
          {recorded.map(([app, holds]) => (
            <option key={app} value={app}>
              {holding(holds)}
            </option>
          ))}
        </datalist>
      </div>
    </Card>
  );
}
