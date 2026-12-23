import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useCallback, useEffect, useRef, useState } from "react";
import {
  A_MEGABYTE,
  empty,
  FILES_PANE,
  type Kept,
  keepingAll,
  keepOfAll,
  lookAtScreenshots,
  nearLimit,
  onMac,
  PRIVATE_SPANS,
  type PrivateFor,
  privateSpan,
  type Screenshots,
  SPANS,
  type Span,
  storageUsed,
  wouldErase,
} from "../core";
import { sized, t } from "../locales";
import { asProse, Card, focusLost, Knob, Line, wentWrong, whileBusy } from "./Bits";
import { hot, takes, useErasing } from "./Erasing";
import { AppRules, heldSaid, KindRules, SpanPicker, sum, useHeld } from "./KeepRules";

const QUOTA = [0, 512, 1024, 2048, 5120, 10240];
const PRIVATE_SAID = {
  "until-closed": "privateUntilClosed",
  "twelve-hours": "privateTwelveHours",
  "seven-days": "privateSevenDays",
  "like-history": "privateLikeHistory",
} as const satisfies Record<PrivateFor, string>;

const SPAN_SAID = {
  hour: "emptyHour",
  week: "emptyWeek",
  month: "emptyMonth",
  all: "emptyAll",
} as const satisfies Record<Span, string>;

type Change = (what: Partial<Kept>) => void;

export default function History({ kept, change }: { kept: Kept; change: Change }) {
  const rows = useHeld();
  const [used, setUsed] = useState<number | null>(null);

  const weigh = useCallback(() => {
    storageUsed()
      .then(setUsed)
      .catch(() => setUsed(null));
  }, []);

  useEffect(() => {
    weigh();
    const heard = ["kept", "crossed", "emptied"].map((name) => listen(name, weigh));
    return () => {
      for (const one of heard) void one.then((drop) => drop());
    };
  }, [weigh]);

  return (
    <>
      <div className="head">
        <h1>{t("railHistory")}</h1>
        {used !== null && (
          <span className="total">{heldSaid({ items: sum(rows).items, bytes: used })}</span>
        )}
      </div>

      <Limits kept={kept} used={used} />

      <KindRules kept={kept} rows={rows} />

      <AppRules kept={kept} rows={rows} />

      {onMac() ? <Shots kept={kept} change={change} /> : <Private kept={kept} change={change} />}

      <Emptying />
    </>
  );
}

function Limits({ kept, used }: { kept: Kept; used: number | null }) {
  const room = useErasing();
  const keep = keepOfAll(kept);
  const mb = kept["images-quota-mb"];
  const QUOTAS = QUOTA.includes(mb) ? QUOTA : [...QUOTA, mb].sort((a, b) => a - b);
  const limited = mb > 0 && used !== null;

  return (
    <Card says={t("bandKeeps")}>
      <Line
        says={t("keeps")}
        why={
          keep === "restart"
            ? asProse([t("keepsRestartWhy"), ...(onMac() ? [] : [t("keepRestartWhy")])])
            : t("keepsWhy")
        }
        hot={hot(room, "keeps")}
      >
        <SpanPicker
          keep={room.proposed<string>("keeps") ?? keep}
          kept={kept}
          whole
          label={t("keeps")}
          choose={(next) =>
            room.change({
              origin: "keeps",
              from: "list",
              shows: next,
              ...(next === "restart" && {
                always: true,
                does: t("keepsRestartDo"),
                says: (taking) =>
                  asProse([...(taking.items > 0 ? [takes(taking)] : []), t("keepsRestartWhy")]),
              }),
              edit: () => keepingAll(next),
              count: () => wouldErase({ keeps: next }),
            })
          }
        />
      </Line>

      <Line
        says={t("quota")}
        hot={hot(room, "quota")}
        why={
          limited
            ? t("quotaUsed", { used: sized(used), total: sized(mb * A_MEGABYTE) })
            : used !== null
              ? t("quotaHolds", { used: sized(used) })
              : t("quotaWhy")
        }
        more={
          limited && (
            <>
              <div className="meter" aria-hidden="true">
                <i style={{ width: `${Math.min(100, (used / (mb * A_MEGABYTE)) * 100)}%` }} />
              </div>
              {nearLimit(used, mb) && <div className="said-plain">{t("quotaNear")}</div>}
            </>
          )
        }
      >
        <select
          aria-label={t("quota")}
          value={String(room.proposed<number>("quota") ?? mb)}
          onChange={(event) => {
            const next = { "images-quota-mb": Number(event.target.value) };
            room.change({
              origin: "quota",
              from: "list",
              shows: next["images-quota-mb"],
              edit: () => next,
              count: () => wouldErase(next),
            });
          }}
        >
          {QUOTAS.map((one) => (
            <option key={one} value={String(one)}>
              {one === 0 ? t("quotaNone") : one >= 1024 ? `${one / 1024} GB` : `${one} MB`}
            </option>
          ))}
        </select>
      </Line>
    </Card>
  );
}

function Emptying() {
  const room = useErasing();
  const [span, setSpan] = useState<Span>("hour");
  const [said, setSaid] = useState<string | null>(null);
  const [emptying, setEmptying] = useState(false);
  const told = emptying ? t("emptyDoing") : said;

  const wipe = () => {
    setSaid(null);
    room.erase({
      origin: "empty",
      from: "button",
      does: t("emptyNow"),
      nothing: t("emptyNothing"),
      count: () => wouldErase({ span }),
      apply: () => {
        setEmptying(true);
        void empty(span)
          .then(() => setSaid(t(span === "all" ? "emptyGone" : "emptyGoneSome")))
          .catch((why) => room.tell(wentWrong("failedEmpty", why)))
          .finally(() => setEmptying(false));
      },
    });
  };

  return (
    <Card says={t("empty")}>
      <Line
        says={t("emptyWhat")}
        why={
          <>
            <span role="status">{told}</span>
            {told === null && t("emptyWhy")}
          </>
        }
        hot={hot(room, "empty")}
      >
        <select
          aria-label={t("emptySpan")}
          value={span}
          onChange={(event) => {
            setSpan(event.target.value as Span);
            setSaid(null);
            if (room.asked === null || room.asked === "empty") room.cancel();
          }}
        >
          {SPANS.map((one) => (
            <option key={one} value={one}>
              {t(SPAN_SAID[one])}
            </option>
          ))}
        </select>
        <button type="button" className="grave quiet" {...whileBusy(emptying, wipe)}>
          {t("emptyDo")}
        </button>
      </Line>
    </Card>
  );
}

function Ask({
  says,
  why,
  no,
  yes,
  cancel,
  accept,
}: {
  says: string;
  why: string;
  no: string;
  yes: string;
  cancel: () => void;
  accept: () => void;
}) {
  const refuse = useRef<HTMLButtonElement>(null);

  useEffect(() => refuse.current?.focus(), []);

  const answer = (then: () => void) => {
    const line = refuse.current?.closest(".line");
    line?.querySelector<HTMLElement>('[role="switch"]')?.focus();
    then();
  };

  useEffect(() => {
    const escaped = (event: KeyboardEvent) => {
      if (event.key === "Escape") answer(cancel);
    };
    window.addEventListener("keydown", escaped);
    return () => window.removeEventListener("keydown", escaped);
  });

  return (
    <div className="ask" role="alertdialog" aria-label={says}>
      <b>{says}</b>
      {why}
      <div className="ask-answers">
        <button type="button" className="mild" ref={refuse} onClick={() => answer(cancel)}>
          {no}
        </button>
        <button type="button" className="strong" onClick={() => answer(accept)}>
          {yes}
        </button>
      </div>
    </div>
  );
}

function Private({ kept, change }: { kept: Kept; change: Change }) {
  const room = useErasing();
  const [asking, setAsking] = useState(false);
  const on = kept["keeps-private-windows"] === true;

  const settle = (lasts: PrivateFor, from: "button" | "list", what: Partial<Kept>) =>
    room.change({
      origin: "private",
      from,
      shows: lasts,
      edit: () => ({ ...what, "private-for": lasts }),
      count: () => wouldErase({ "private-for": lasts }),
    });

  return (
    <Card
      says={t("bandPrivate")}
      note={asProse([t("keepsPrivateWhy"), ...(on ? [t("keepsPrivateForWhy")] : [])])}
    >
      <Line
        says={t("keepsPrivate")}
        hot={on ? "" : hot(room, "private")}
        more={
          asking ? (
            <Ask
              says={t("privateAsk")}
              why={t("privateAskWhy")}
              no={t("privateAskNo")}
              yes={t("privateAskYes")}
              cancel={() => setAsking(false)}
              accept={() => {
                setAsking(false);
                settle(kept["private-for"] ?? "until-closed", "button", {
                  "keeps-private-windows": true,
                });
              }}
            />
          ) : null
        }
      >
        <Knob
          on={on}
          says={t("keepsPrivate")}
          onPress={() => {
            if (on) {
              setAsking(false);
              change({ "keeps-private-windows": false });
            } else {
              setAsking(true);
            }
          }}
        />
      </Line>

      {on && (
        <Line says={t("keepsPrivateFor")} hot={hot(room, "private")}>
          <select
            aria-label={t("keepsPrivateFor")}
            value={room.proposed<PrivateFor>("private") ?? privateSpan(kept)}
            onChange={(event) => settle(event.target.value as PrivateFor, "list", {})}
          >
            {PRIVATE_SPANS.map((one) => (
              <option key={one} value={one}>
                {t(PRIVATE_SAID[one])}
              </option>
            ))}
          </select>
        </Line>
      )}
    </Card>
  );
}

const UNLOOKED: Screenshots = { offered: true, access: "unreadable", folder: null };

function Shots({ kept, change }: { kept: Kept; change: Change }) {
  const wanted = kept["keeps-screenshots"] === true;
  const [asking, setAsking] = useState(false);
  const [looking, setLooking] = useState(false);
  const [looked, setLooked] = useState<Screenshots | null>(null);
  const opens = useRef<HTMLButtonElement>(null);
  const turnedOn = useRef(false);

  const look = useCallback(() => {
    lookAtScreenshots()
      .then(setLooked)
      .catch(() => setLooked(UNLOOKED));
  }, []);

  useEffect(() => {
    if (!wanted) return;
    look();
    window.addEventListener("focus", look);
    return () => window.removeEventListener("focus", look);
  }, [wanted, look]);

  const granted = looked?.access === "granted";
  const blocked = wanted && looked !== null && !granted;

  useEffect(() => {
    if (!blocked) return;
    const again = setInterval(look, 4_000);
    return () => clearInterval(again);
  }, [blocked, look]);

  const turnOn = () => {
    turnedOn.current = true;
    setAsking(false);
    setLooking(true);
    lookAtScreenshots()
      .then(setLooked)
      .catch(() => setLooked(UNLOOKED))
      .finally(() => {
        setLooking(false);
        change({ "keeps-screenshots": true });
      });
  };

  const denied = blocked && looked?.access === "denied";

  useEffect(() => {
    if (denied && turnedOn.current && focusLost()) opens.current?.focus();
    if (denied) turnedOn.current = false;
  }, [denied]);

  return (
    <Card says={t("bandScreenshots")}>
      <Line
        says={t("screenshots")}
        why={t("screenshotsWhy")}
        more={
          asking ? (
            <Ask
              says={t("screenshotsAsk")}
              why={t("screenshotsAskWhy")}
              no={t("screenshotsAskNo")}
              yes={t("screenshotsAskYes")}
              cancel={() => setAsking(false)}
              accept={turnOn}
            />
          ) : blocked ? (
            <>
              <div className="alarm">
                {denied ? t("screenshotsDeniedWhy") : t("screenshotsMissing")}
              </div>
              <div className="ask-answers">
                <button
                  type="button"
                  className="mild"
                  onClick={() => change({ "keeps-screenshots": false })}
                >
                  {t("screenshotsOff")}
                </button>
              </div>
            </>
          ) : null
        }
      >
        {denied ? (
          <button
            type="button"
            className="strong"
            ref={opens}
            title={t("screenshotsDenied")}
            onClick={() => {
              void openUrl(FILES_PANE).catch(() => {});
            }}
          >
            {t("screenshotsDenied")} · {t("screenshotsOpen")}
          </button>
        ) : (
          <Knob
            on={wanted && granted}
            says={t("screenshots")}
            busy={looking}
            onPress={() => {
              if (wanted) {
                change({ "keeps-screenshots": false });
              } else {
                setAsking(true);
              }
            }}
          />
        )}
      </Line>
    </Card>
  );
}
