import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useCallback, useEffect, useState } from "react";
import {
  A_MEGABYTE,
  empty,
  FILES_PANE,
  type Kept,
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
} from "../core";
import { sized, t } from "../locales";
import { Card, Knob, Line, wentWrong } from "./Bits";
import { AppRules, heldSaid, KindRules, sum, useHeld } from "./KeepRules";

const KEPT = [7, 30, 90];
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

      <Limits kept={kept} change={change} used={used} />

      <KindRules kept={kept} rows={rows} />

      <AppRules kept={kept} rows={rows} />

      {onMac() ? <Shots kept={kept} change={change} /> : <Private kept={kept} change={change} />}

      <Emptying />
    </>
  );
}

function Limits({ kept, change, used }: { kept: Kept; change: Change; used: number | null }) {
  const days = kept["keeps-days"];
  const DAYS = KEPT.includes(days) || days === 0 ? KEPT : [...KEPT, days].sort((a, b) => a - b);
  const mb = kept["images-quota-mb"];
  const QUOTAS = QUOTA.includes(mb) ? QUOTA : [...QUOTA, mb].sort((a, b) => a - b);
  const limited = mb > 0 && used !== null;

  return (
    <Card says={t("bandKeeps")}>
      <Line says={t("keeps")} why={t("keepsWhy")}>
        <select
          aria-label={t("keeps")}
          value={String(days)}
          onChange={(event) => change({ "keeps-days": Number(event.target.value) })}
        >
          {DAYS.map((days) => (
            <option key={days} value={String(days)}>
              {t("keepsDays", { count: days })}
            </option>
          ))}
          <option value="0">{t("keepsForever")}</option>
        </select>
      </Line>

      <Line
        says={t("quota")}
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
          value={String(mb)}
          onChange={(event) => change({ "images-quota-mb": Number(event.target.value) })}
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
  const [sure, setSure] = useState(false);
  const [span, setSpan] = useState<Span>("hour");
  const [said, setSaid] = useState<string | null>(null);

  useEffect(() => {
    if (!sure) {
      return;
    }
    const forgets = setTimeout(() => setSure(false), 4_000);
    return () => clearTimeout(forgets);
  }, [sure]);

  return (
    <Card says={t("empty")}>
      <Line says={t("emptyWhat")} why={said ?? t("emptyWhy")}>
        <select
          aria-label={t("emptySpan")}
          value={span}
          onChange={(event) => {
            setSpan(event.target.value as Span);
            setSure(false);
            setSaid(null);
          }}
        >
          {SPANS.map((one) => (
            <option key={one} value={one}>
              {t(SPAN_SAID[one])}
            </option>
          ))}
        </select>
        <button
          type="button"
          className={sure ? "grave" : "grave quiet"}
          onClick={() => {
            if (!sure) {
              setSure(true);
              return;
            }
            setSure(false);
            empty(span)
              .then(() => setSaid(t(span === "all" ? "emptyGone" : "emptyGoneSome")))
              .catch((why) => setSaid(wentWrong("failedEmpty", why)));
          }}
        >
          {sure ? t("emptySure") : t("emptyDo")}
        </button>
      </Line>
    </Card>
  );
}

function Private({ kept, change }: { kept: Kept; change: Change }) {
  const [asking, setAsking] = useState(false);
  const on = kept["keeps-private-windows"] === true;

  return (
    <Card
      says={t("bandPrivate")}
      note={
        on ? (
          <>
            {t("keepsPrivateWhy")}
            <br />
            {t("keepsPrivateForWhy")}
          </>
        ) : (
          t("keepsPrivateWhy")
        )
      }
    >
      <Line
        says={t("keepsPrivate")}
        more={
          asking ? (
            <div className="ask" role="alertdialog" aria-label={t("privateAsk")}>
              <b>{t("privateAsk")}</b>
              {t("privateAskWhy")}
              <div className="ask-answers">
                <button type="button" onClick={() => setAsking(false)}>
                  {t("privateAskNo")}
                </button>
                <button
                  type="button"
                  className="strong"
                  onClick={() => {
                    setAsking(false);
                    change({
                      "keeps-private-windows": true,
                      "private-for": kept["private-for"] ?? "until-closed",
                    });
                  }}
                >
                  {t("privateAskYes")}
                </button>
              </div>
            </div>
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
        <Line says={t("keepsPrivateFor")}>
          <select
            aria-label={t("keepsPrivateFor")}
            value={privateSpan(kept)}
            onChange={(event) => change({ "private-for": event.target.value as PrivateFor })}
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

  const look = useCallback(() => {
    lookAtScreenshots()
      .then(setLooked)
      .catch(() => setLooked(UNLOOKED));
  }, []);

  useEffect(() => {
    if (wanted) look();
  }, [wanted, look]);

  const granted = looked?.access === "granted";
  const blocked = wanted && looked !== null && !granted;

  useEffect(() => {
    if (!blocked) return;
    const again = setInterval(look, 4_000);
    return () => clearInterval(again);
  }, [blocked, look]);

  const turnOn = () => {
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

  return (
    <Card says={t("bandScreenshots")}>
      <Line
        says={t("screenshots")}
        why={t("screenshotsWhy")}
        more={
          asking ? (
            <div className="ask" role="alertdialog" aria-label={t("screenshotsAsk")}>
              <b>{t("screenshotsAsk")}</b>
              {t("screenshotsAskWhy")}
              <div className="ask-answers">
                <button type="button" onClick={() => setAsking(false)}>
                  {t("screenshotsAskNo")}
                </button>
                <button type="button" className="strong" onClick={turnOn}>
                  {t("screenshotsAskYes")}
                </button>
              </div>
            </div>
          ) : blocked ? (
            <>
              <div className="alarm">
                {denied ? t("screenshotsDeniedWhy") : t("screenshotsMissing")}
              </div>
              <div className="ask-answers">
                <button type="button" onClick={() => change({ "keeps-screenshots": false })}>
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
            asleep={looking}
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
