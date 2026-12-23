import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState } from "react";
import { goesSoon, type Kept, keepOfAll } from "../core";
import { items, t } from "../locales";
import { asProse, Card, Line, wentWrong, whileBusy } from "./Bits";
import DataFolder from "./DataFolder";
import { hot, useErasing } from "./Erasing";
import { spanSaid } from "./KeepRules";

type Former = {
  path: string;
  bytes: number;
  items: number;
  pictures: number;
  picturesGone: number;
  pinned: number;
  labelled: number;
  withStyles: number;
  beyondKeep: number;
  came: number | null;
  cameStill: number;
  cameAt: number | null;
  unreadable: string | null;
};

type Underway = { done: number; total: number };

type Crossed = {
  added: number;
  already: number;
  refused: number;
  withoutTheirPicture: number;
  swept: number;
  crowded: number;
};
type Saved = { path: string; items: number; missing: number; bytes: number };
type Brought = { added: number; already: number; refused: number; fromElsewhere: boolean };

const EXTENSION = "cpbackup";
const SHORTEST = 12;

function refused(key: "failedOut" | "failedIn", why: unknown) {
  switch (String(why)) {
    case "wrong-password":
      return t("inWrong");
    case "damaged":
      return t("inDamaged");
    case "too-much-work":
      return t("inTooMuchWork");
    case "short-password":
      return t("outShort", { least: SHORTEST });
    default:
      return wentWrong(key, why);
  }
}

function weighed(bytes: number) {
  const mb = bytes / (1024 * 1024);
  return mb >= 1 ? `${mb.toFixed(1)} MB` : `${Math.round(bytes / 1024)} KB`;
}

function onDay(at: number | null) {
  if (at === null) {
    return "";
  }
  return new Date(at).toLocaleDateString(document.documentElement.lang || undefined, {
    year: "numeric",
    month: "long",
    day: "numeric",
  });
}

function named() {
  const day = new Date().toISOString().slice(0, 10);
  return `CoPanda-${day}.${EXTENSION}`;
}

function tooShort(password: string) {
  return [...password].length < SHORTEST;
}

function Lock({
  on,
  first,
  again,
  asleep,
  turn,
  setFirst,
  setAgain,
}: {
  on: boolean;
  first: string;
  again: string;
  asleep: boolean;
  turn: (on: boolean) => void;
  setFirst: (said: string) => void;
  setAgain: (said: string) => void;
}) {
  return (
    <div className="line">
      <label className="lock">
        <input
          type="checkbox"
          checked={on}
          disabled={asleep}
          onChange={(event) => turn(event.target.checked)}
        />
        <span>
          <b>{t("outLock")}</b>
          <span>{t(on ? "outLockWhy" : "outPlain")}</span>
        </span>
      </label>
      {on && (
        <div className="secret">
          <input
            type="password"
            autoComplete="new-password"
            aria-label={t("outPassword")}
            placeholder={t("outPassword")}
            value={first}
            disabled={asleep}
            onChange={(event) => setFirst(event.target.value)}
          />
          <input
            type="password"
            autoComplete="new-password"
            aria-label={t("outPasswordAgain")}
            placeholder={t("outPasswordAgain")}
            value={again}
            disabled={asleep}
            onChange={(event) => setAgain(event.target.value)}
          />
          {first.length > 0 && tooShort(first) ? (
            <p className="aside">{t("outShort", { least: SHORTEST })}</p>
          ) : again.length > 0 && first !== again ? (
            <p className="aside">{t("outApart")}</p>
          ) : null}
          <div className="alarm">{t("outForever")}</div>
        </div>
      )}
    </div>
  );
}

function Unlock({
  said,
  busy,
  asleep,
  say,
  open,
  cancel,
}: {
  said: string;
  busy: boolean;
  asleep: boolean;
  say: (said: string) => void;
  open: () => void;
  cancel: () => void;
}) {
  const field = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (!asleep) {
      field.current?.focus();
    }
  }, [asleep]);
  return (
    <form
      className="secret"
      onSubmit={(event) => {
        event.preventDefault();
        if (!asleep) open();
      }}
    >
      <input
        type="password"
        ref={field}
        autoComplete="current-password"
        aria-label={t("inPassword")}
        placeholder={t("inPassword")}
        value={said}
        readOnly={asleep}
        onChange={(event) => say(event.target.value)}
      />
      <div className="secret-does">
        <button
          type="submit"
          className="strong"
          disabled={said.length === 0}
          aria-disabled={asleep || undefined}
        >
          {busy ? t("busy") : t("inOpen")}
        </button>
        <button type="button" className="mild" {...whileBusy(asleep, cancel)}>
          {t("inCancel")}
        </button>
      </div>
    </form>
  );
}

export default function Backup({ kept }: { kept: Kept | null }) {
  const room = useErasing();
  const [former, setFormer] = useState<Former | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [busy, setBusy] = useState<"out" | "in" | "former" | null>(null);
  const [said, setSaid] = useState<string | null>(null);
  const [came, setCame] = useState<string | null>(null);
  const [crossed, setCrossed] = useState<string | null>(null);
  const [crossing, setCrossing] = useState<Underway | null>(null);
  const [locking, setLocking] = useState(false);
  const [first, setFirst] = useState("");
  const [again, setAgain] = useState("");
  const [locked, setLocked] = useState<string | null>(null);
  const [key, setKey] = useState("");
  const chooses = useRef<HTMLButtonElement>(null);

  const ready = !locking || (!tooShort(first) && first === again);

  useEffect(() => {
    invoke<Former | null>("former", { at: Date.now() })
      .then(setFormer)
      .catch((why) => setTrouble(wentWrong("failedLook", why)));
  }, []);

  useEffect(() => {
    const going = listen<Underway>("crossing", (event) => {
      setBusy("former");
      setCrossing(event.payload);
    });
    const gone = listen("crossed", () => {
      setCrossing(null);
      setBusy(null);
      invoke<Former | null>("former", { at: Date.now() })
        .then(setFormer)
        .catch(() => {});
    });
    return () => {
      going.then((off) => off()).catch(() => {});
      gone.then((off) => off()).catch(() => {});
    };
  }, []);

  const { asked, cancel } = room;
  useEffect(() => {
    if (busy !== null && asked === "former") cancel();
  }, [busy, asked, cancel]);

  const out = async () => {
    if (!ready) {
      return;
    }
    setSaid(null);
    setBusy("out");
    const where = await save({
      defaultPath: named(),
      filters: [{ name: "CoPanda", extensions: [EXTENSION] }],
    }).catch(() => null);
    if (!where) {
      setBusy(null);
      return;
    }
    try {
      const kept = await invoke<Saved>("save_backup", {
        path: where,
        at: Date.now(),
        password: locking ? first : null,
      });
      const lost = kept.missing > 0 ? ` · ${t("outMissing", { items: items(kept.missing) })}` : "";
      setSaid(`${t(locking ? "outLockedDone" : "outDone", { items: items(kept.items) })}${lost}`);
      setFirst("");
      setAgain("");
      setLocking(false);
    } catch (why) {
      setSaid(refused("failedOut", why));
    } finally {
      setBusy(null);
    }
  };

  const told = (brought: Brought) => {
    const notes = [
      brought.already > 0 ? t("inAlready", { items: items(brought.already) }) : null,
      brought.refused > 0 ? t("inRefused", { items: items(brought.refused) }) : null,
      brought.fromElsewhere ? t("inElsewhere") : null,
    ].filter(Boolean);
    const tail = notes.length > 0 ? ` · ${notes.join(" · ")}` : "";
    setCame(
      brought.added === 0 && notes.length === 0
        ? t("inNothing")
        : `${brought.added === 0 ? t("inNothing") : t("inDone", { items: items(brought.added) })}${tail}`,
    );
  };

  const forget = () => {
    chooses.current?.focus();
    setLocked(null);
    setKey("");
  };

  const unlock = async () => {
    if (locked === null || key.length === 0) {
      return;
    }
    setCame(null);
    setBusy("in");
    try {
      const brought = await invoke<Brought>("load_backup", {
        path: locked,
        at: Date.now(),
        password: key,
      });
      forget();
      told(brought);
    } catch (why) {
      setKey("");
      setCame(refused("failedIn", why));
      if (String(why) !== "wrong-password") {
        forget();
      }
    } finally {
      setBusy(null);
    }
  };

  const bring = async () => {
    setCame(null);
    forget();
    setBusy("in");
    const chosen = await open({
      multiple: false,
      filters: [{ name: "CoPanda", extensions: [EXTENSION] }],
    }).catch(() => null);
    if (typeof chosen !== "string") {
      setBusy(null);
      return;
    }
    const keep = kept && keepOfAll(kept);
    if (!keep || !goesSoon(keep)) {
      await load(chosen);
      return;
    }
    setBusy(null);
    room.erase({
      origin: "import",
      from: "button",
      always: true,
      says: () => t("inGoesSoon", { span: spanSaid(keep, kept) }),
      does: t("inAnyway"),
      count: () => Promise.resolve({ items: 0, bytes: 0, extra: 0 }),
      apply: () => void load(chosen),
    });
  };

  const load = async (chosen: string) => {
    setBusy("in");
    try {
      if (await invoke<boolean>("backup_sealed", { path: chosen })) {
        setLocked(chosen);
        setCame(t("inLocked"));
        return;
      }
      told(await invoke<Brought>("load_backup", { path: chosen, at: Date.now() }));
    } catch (why) {
      setCame(refused("failedIn", why));
    } finally {
      setBusy(null);
    }
  };

  const drop = async () => {
    setCrossed(null);
    setBusy("former");
    try {
      const swept = await invoke<{ files: number; bytes: number }>("drop_former");
      setCrossed(t("formerDropGone", { files: t("formerDropFiles", { count: swept.files }) }));
      chooses.current?.focus();
      setFormer(null);
    } catch (why) {
      setCrossed(wentWrong("failedDrop", why));
    } finally {
      setBusy(null);
    }
  };

  const askToDrop = ({ items, bytes }: Former) =>
    room.erase({
      origin: "former",
      from: "button",
      always: true,
      says: () => t("formerDropWhy", { size: weighed(bytes) }),
      does: t("emptyNow"),
      count: () => Promise.resolve({ items, bytes, extra: items }),
      apply: drop,
    });

  const cross = async () => {
    setCrossed(null);
    setBusy("former");
    try {
      const said = await invoke<Crossed>("bring_former", { at: Date.now() });
      const notes = [
        said.already > 0 ? t("formerCameAlready", { items: items(said.already) }) : null,
        said.refused > 0 ? t("formerCameRefused", { items: items(said.refused) }) : null,
        said.withoutTheirPicture > 0
          ? t("formerCameFlat", { items: items(said.withoutTheirPicture) })
          : null,
        said.swept > 0 ? t("formerCameSwept", { items: items(said.swept) }) : null,
        said.crowded > 0 ? t("formerCameCrowded", { items: items(said.crowded) }) : null,
      ].filter(Boolean);
      const tail = notes.length > 0 ? ` · ${notes.join(" · ")}` : "";
      setCrossed(`${t("formerCame", { items: items(said.added) })}${tail}`);
    } catch (why) {
      setCrossed(wentWrong("failedCross", why));
    } finally {
      setCrossing(null);
      setBusy(null);
    }
  };

  return (
    <>
      <h1>{t("railBackup")}</h1>

      <DataFolder />

      <Card says={t("bandCopies")}>
        <Line says={t("out")} told why={said ?? t("outWhy")}>
          <button
            type="button"
            className="strong"
            disabled={!ready}
            {...whileBusy(busy !== null, out)}
          >
            {busy === "out" ? t("busy") : t("outDo")}
          </button>
        </Line>

        <Lock
          on={locking}
          first={first}
          again={again}
          asleep={busy !== null}
          turn={(on) => {
            setLocking(on);
            setFirst("");
            setAgain("");
          }}
          setFirst={setFirst}
          setAgain={setAgain}
        />

        <Line
          says={t("in")}
          told
          why={came ?? t("inWhy")}
          more={
            locked !== null && (
              <Unlock
                said={key}
                busy={busy === "in"}
                asleep={busy !== null}
                say={setKey}
                open={unlock}
                cancel={forget}
              />
            )
          }
        >
          <button type="button" className="mild" ref={chooses} {...whileBusy(busy !== null, bring)}>
            {busy === "in" && locked === null ? t("busy") : t("inDo")}
          </button>
        </Line>

        {former ? (
          <Line
            says={t("former")}
            told
            why={crossed ?? stillThere(former)}
            more={<Crossing former={former} />}
            hot={hot(room, "former")}
          >
            <button
              type="button"
              className="grave quiet"
              {...whileBusy(busy !== null, () => askToDrop(former))}
            >
              {t("formerDrop")}
            </button>
            <button
              type="button"
              className="mild"
              disabled={former.unreadable !== null || former.items === 0}
              {...whileBusy(busy !== null, cross)}
            >
              {busy !== "former"
                ? t((former.came ?? 0) > 0 ? "formerAgain" : "formerDo")
                : crossing && crossing.total > 0
                  ? t("formerCrossing", { progress: `${crossing.done}/${crossing.total}` })
                  : t("formerBringing")}
            </button>
          </Line>
        ) : (
          (crossed ?? trouble) && <Line says={t("former")} told why={crossed ?? trouble} />
        )}
      </Card>
    </>
  );
}

function stillThere(former: Former): string {
  if ((former.came ?? 0) > 0) {
    return `${t("formerCameOn", { date: onDay(former.cameAt) })} · ${t("formerStillHere", { items: items(former.cameStill) })}`;
  }
  return `${t("formerHas", { items: items(former.items) })} · ${weighed(former.bytes)}`;
}

function Crossing({ former }: { former: Former }) {
  if (former.unreadable) {
    return <div className="alarm">{t("formerUnreadable", { detail: former.unreadable })}</div>;
  }
  if ((former.came ?? 0) > 0) {
    return <p className="aside">{asProse([t("formerGoneStays"), t("formerAgainWhy")])}</p>;
  }
  return (
    <>
      {former.beyondKeep > 0 && (
        <div className="alarm">{t("formerLosesKept", { items: items(former.beyondKeep) })}</div>
      )}
      <details className="crosses">
        <summary>{t("formerCrosses")}</summary>
        {(former.withStyles > 0 || former.picturesGone > 0) && (
          <ul className="facts">
            {former.withStyles > 0 && (
              <li>{t("formerKeepsStyles", { count: former.withStyles })}</li>
            )}
            {former.picturesGone > 0 && (
              <li>{t("formerLosesPictures", { count: former.picturesGone })}</li>
            )}
          </ul>
        )}
        <p className="aside">
          {asProse([
            t("formerKeeps"),
            t("formerLosesPlain"),
            t("formerKeepsSecrets"),
            t("formerPanelRests"),
            t("formerStays"),
          ])}
        </p>
      </details>
    </>
  );
}
