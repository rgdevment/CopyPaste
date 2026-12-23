import { useRef, useState } from "react";
import {
  asKeys,
  combination,
  copiesOrPastes,
  holdsWindowsKey,
  type Kept,
  onMac,
  type Role,
  sameKeys,
  useKeys,
} from "../core";
import { panelKeys, t } from "../locales";
import { Card, Line } from "./Bits";

const FIELD: Record<Role, "shortcut" | "plain-shortcut" | "forms-shortcut"> = {
  panel: "shortcut",
  plain: "plain-shortcut",
  forms: "forms-shortcut",
};

export default function Keys({
  kept,
  change,
}: {
  kept: Kept;
  change: (what: Partial<Kept>) => Promise<void>;
}) {
  const mac = onMac();

  const rows = panelKeys(mac, (kept["paste-with"] ?? "single-click") === "single-click");
  const half = Math.ceil(rows.length / 2);

  return (
    <>
      <h1>{t("railKeys")}</h1>

      <Card says={t("bandAnywhere")}>
        <Shortcut which="panel" says={t("keys")} why={t("keysWhy")} kept={kept} change={change} />

        <Line says={t("keysAsCopied")}>
          <span className="keys">{asKeys(mac ? "Cmd+V" : "Ctrl+V", mac)}</span>
        </Line>

        <Shortcut
          which="plain"
          says={t("keysPlain")}
          why={t("keysPlainWhy")}
          kept={kept}
          change={change}
        />

        <Shortcut
          which="forms"
          says={t("keysForms")}
          why={t("keysFormsWhy")}
          kept={kept}
          change={change}
        />
      </Card>

      <Card says={t("keysTable")}>
        <div className="two bindings-two">
          {[rows.slice(0, half), rows.slice(half)].map((some) => (
            <table key={some[0].id} className="bindings">
              <tbody>
                {some.map((one) => (
                  <tr key={one.id}>
                    <th scope="row" aria-label={one.said}>
                      {one.keys}
                    </th>
                    <td>{one.does}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          ))}
        </div>
      </Card>
    </>
  );
}

function takenBy(role: Role, windowsKey: boolean) {
  if (windowsKey) {
    return "keysTakenWindows";
  }
  return role === "panel" ? "keysTaken" : "keysTakenPaste";
}

function refusalOf(system: boolean, repeated: boolean): "keysSystem" | "keysTwice" | null {
  if (system) {
    return "keysSystem";
  }
  return repeated ? "keysTwice" : null;
}

function Shortcut({
  which: role,
  says,
  why,
  kept,
  change,
}: {
  which: Role;
  says: string;
  why: string;
  kept: Kept;
  change: (what: Partial<Kept>) => Promise<void>;
}) {
  const field = FIELD[role];
  const said = kept[field] ?? "";
  const { keys, spare, recheck } = useKeys(said, role);
  const [asking, setAsking] = useState(false);
  const [refused, setRefused] = useState<"keysTwice" | "keysSystem" | null>(null);
  const main = useRef<HTMLButtonElement>(null);
  const mac = onMac();
  const off = said === "";
  const taken = !asking && !off && keys !== null && !keys.bound;
  const types = asking || off || taken ? null : (keys?.types ?? null);
  const take = (one: string) => {
    const others = (Object.keys(FIELD) as Role[]).filter((other) => other !== role);
    const repeated = others.some((other) => sameKeys(one, kept[FIELD[other]] ?? ""));
    const system = copiesOrPastes(one, mac);
    const why = refusalOf(system, repeated);
    setRefused(why);
    if (why === null) {
      void change({ [field]: one }).finally(() => recheck(one));
    }
  };
  const pick = (one: string) => {
    main.current?.focus();
    take(one);
  };
  const named = (does: string) => t("keysNamed", { does, name: says });
  const does = asking ? t("keysStop") : off ? t("keysSet") : t("keysChange");
  const told = asking
    ? t("keysAsk")
    : refused
      ? t(refused)
      : taken
        ? t(takenBy(role, holdsWindowsKey(said, mac)))
        : types
          ? t("keysTypes", { character: types })
          : why;

  return (
    <Line
      says={says}
      why={told}
      more={
        (taken || types) && spare.length > 0 ? (
          <div className="spare">
            <span>{t("keysFree")}</span>
            {spare.map((one) => (
              <button key={one} type="button" className="keys spare-one" onClick={() => pick(one)}>
                {asKeys(one, mac)}
              </button>
            ))}
          </div>
        ) : null
      }
    >
      <span className={taken ? "keys taken" : off ? "keys off" : "keys"}>
        {off ? t("keysOff") : asKeys(said, mac)}
      </span>
      <button
        ref={main}
        type="button"
        className="mild"
        aria-label={named(does)}
        onClick={() => {
          setRefused(null);
          setAsking(!asking);
        }}
        onKeyDown={(press) => {
          if (!asking) {
            return;
          }
          press.preventDefault();
          if (press.code === "Escape") {
            setAsking(false);
            return;
          }
          const pressed = combination(press);
          if (pressed !== null) {
            setAsking(false);
            take(pressed);
          }
        }}
      >
        {does}
      </button>
      {role !== "panel" && !off && !asking ? (
        <button
          type="button"
          className="mild"
          aria-label={named(t("keysClear"))}
          onClick={() => pick("")}
        >
          {t("keysClear")}
        </button>
      ) : null}
    </Line>
  );
}
