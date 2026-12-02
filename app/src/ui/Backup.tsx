import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { items, t } from "../locales";
import { asProse, Band, Line, wentWrong } from "./Bits";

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

export default function Backup() {
  const [former, setFormer] = useState<Former | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [busy, setBusy] = useState<"out" | "in" | "former" | null>(null);
  const [said, setSaid] = useState<string | null>(null);
  const [came, setCame] = useState<string | null>(null);
  const [crossed, setCrossed] = useState<string | null>(null);
  const [crossing, setCrossing] = useState<Underway | null>(null);
  const [sure, setSure] = useState(false);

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

  const out = async () => {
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
      const kept = await invoke<Saved>("save_backup", { path: where, at: Date.now() });
      const lost = kept.missing > 0 ? ` · ${t("outMissing", { items: items(kept.missing) })}` : "";
      setSaid(`${t("outDone", { items: items(kept.items) })}${lost}`);
    } catch (why) {
      setSaid(wentWrong("failedOut", why));
    } finally {
      setBusy(null);
    }
  };

  const bring = async () => {
    setCame(null);
    setBusy("in");
    const chosen = await open({
      multiple: false,
      filters: [{ name: "CoPanda", extensions: [EXTENSION] }],
    }).catch(() => null);
    if (typeof chosen !== "string") {
      setBusy(null);
      return;
    }
    try {
      const brought = await invoke<Brought>("load_backup", { path: chosen, at: Date.now() });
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
    } catch (why) {
      setCame(wentWrong("failedIn", why));
    } finally {
      setBusy(null);
    }
  };

  useEffect(() => {
    if (!sure) {
      return;
    }
    const forgets = setTimeout(() => setSure(false), 4_000);
    return () => clearTimeout(forgets);
  }, [sure]);

  const drop = async () => {
    if (!sure) {
      setSure(true);
      return;
    }
    setSure(false);
    setCrossed(null);
    setBusy("former");
    try {
      const swept = await invoke<{ files: number; bytes: number }>("drop_former");
      setCrossed(t("formerDropGone", { files: t("formerDropFiles", { count: swept.files }) }));
      setFormer(null);
    } catch (why) {
      setCrossed(wentWrong("failedDrop", why));
    } finally {
      setBusy(null);
    }
  };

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

      <Band says={t("bandCopies")} />

      <Line
        says={t("out")}
        why={said ?? t("outWhy")}
        more={<div className="said">{t("outPlain")}</div>}
      >
        <button type="button" className="strong" disabled={busy !== null} onClick={out}>
          {busy === "out" ? t("busy") : t("outDo")}
        </button>
      </Line>

      <Line says={t("in")} why={came ?? t("inWhy")}>
        <button type="button" className="mild" disabled={busy !== null} onClick={bring}>
          {busy === "in" ? t("busy") : t("inDo")}
        </button>
      </Line>

      <Band says={t("bandFormer")} />

      {former ? (
        <Line
          stacked
          says={t("former")}
          why={
            crossed ?? <span className="path">{`${former.path} · ${weighed(former.bytes)}`}</span>
          }
          more={
            former.unreadable ? (
              <div className="alarm">{t("formerUnreadable", { detail: former.unreadable })}</div>
            ) : (former.came ?? 0) > 0 ? (
              <>
                <p className="done">
                  <strong>{t("formerCameOn", { date: onDay(former.cameAt) })}</strong>
                  {` · ${t("formerStillHere", { items: items(former.cameStill) })}`}
                </p>
                <p className="aside">{asProse([t("formerGoneStays"), t("formerAgainWhy")])}</p>
                {sure && <div className="alarm">{t("formerDropWhy")}</div>}
              </>
            ) : (
              <>
                <ul className="facts">
                  <li>{t("formerHas", { items: items(former.items) })}</li>
                  {former.withStyles > 0 ? (
                    <li>{t("formerKeepsStyles", { count: former.withStyles })}</li>
                  ) : null}
                  {former.picturesGone > 0 && (
                    <li>{t("formerLosesPictures", { count: former.picturesGone })}</li>
                  )}
                </ul>
                <p className="aside">
                  {asProse([
                    t("formerKeeps"),
                    t("formerLosesPlain"),
                    t("formerKeepsSecrets"),
                    t("formerPanelRests"),
                    t("formerStays"),
                  ])}
                </p>
                {former.beyondKeep > 0 && (
                  <div className="alarm">
                    {t("formerLosesKept", { items: items(former.beyondKeep) })}
                  </div>
                )}
                {sure && <div className="alarm">{t("formerDropWhy")}</div>}
              </>
            )
          }
        >
          <button
            type="button"
            className={(former.came ?? 0) > 0 ? "mild" : "strong"}
            disabled={busy !== null || former.unreadable !== null || former.items === 0}
            onClick={cross}
          >
            {busy !== "former"
              ? t((former.came ?? 0) > 0 ? "formerAgain" : "formerDo")
              : crossing && crossing.total > 0
                ? t("formerCrossing", { progress: `${crossing.done}/${crossing.total}` })
                : t("formerBringing")}
          </button>
          <button
            type="button"
            className={sure ? "grave" : "grave quiet"}
            disabled={busy !== null}
            onClick={drop}
          >
            {sure ? t("formerDropSure") : t("formerDrop")}
          </button>
        </Line>
      ) : (
        <Line says={t("former")} why={crossed ?? trouble ?? t("formerNone")} />
      )}
    </>
  );
}
