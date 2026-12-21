import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { openUrl, revealItemInDir } from "@tauri-apps/plugin-opener";
import { useCallback, useEffect, useState } from "react";
import {
  A_MEGABYTE,
  empty,
  FILES_PANE,
  type Kept,
  type Lives,
  lookAtScreenshots,
  moveData,
  nearLimit,
  onMac,
  PRIVATE_SPANS,
  type PrivateFor,
  privateSpan,
  type Screenshots,
  SPANS,
  type Span,
  storageUsed,
  THUMB_QUALITIES,
  type ThumbQuality,
  whereItLives,
} from "../core";
import { sized, t } from "../locales";
import { Band, Knob, Line, wentWrong } from "./Bits";
import Filters from "./Filters";
import KeepRules from "./KeepRules";
import Skips from "./Skips";

const KEPT = [7, 30, 90];
const QUOTA = [0, 512, 1024, 2048, 5120, 10240];
const THUMBS_SAID = {
  low: "thumbsLow",
  medium: "thumbsMedium",
  high: "thumbsHigh",
} as const satisfies Record<ThumbQuality, string>;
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

export default function History({ kept, change }: { kept: Kept | null; change: Change }) {
  const [lives, setLives] = useState<Lives | null>(null);
  const [moving, setMoving] = useState(false);
  const [moved, setMoved] = useState<string | null>(null);
  const where = lives?.path ?? null;
  const [sure, setSure] = useState(false);
  const [span, setSpan] = useState<Span>("hour");
  const [said, setSaid] = useState<string | null>(null);
  const [used, setUsed] = useState<number | null>(null);

  const weigh = useCallback(() => {
    storageUsed()
      .then(setUsed)
      .catch(() => setUsed(null));
  }, []);

  const look = useCallback(() => {
    whereItLives()
      .then(setLives)
      .catch(() => setLives(null));
  }, []);

  useEffect(look, [look]);

  useEffect(() => {
    const found = listen("found", look);
    return () => {
      void found.then((drop) => drop());
    };
  }, [look]);

  const move = async (back: boolean) => {
    setMoved(null);
    let to: string | null = null;
    if (!back) {
      const chosen = await open({ directory: true, multiple: false }).catch(() => null);
      if (typeof chosen !== "string") {
        return;
      }
      to = chosen;
    }
    setMoving(true);
    try {
      const done = await moveData(to);
      const behind = done.stayed > 0 ? ` · ${t("whereLeftBehind", { count: done.stayed })}` : "";
      setMoved(t(done.adopted ? "whereAdopted" : "whereMoved", { path: done.path }) + behind);
    } catch (why) {
      setMoved(wentWrong("failedMove", why));
    } finally {
      setMoving(false);
      look();
      weigh();
    }
  };

  useEffect(() => {
    weigh();
    const heard = ["kept", "crossed", "emptied"].map((name) => listen(name, weigh));
    return () => {
      for (const one of heard) void one.then((drop) => drop());
    };
  }, [weigh]);

  useEffect(() => {
    if (!sure) {
      return;
    }
    const forgets = setTimeout(() => setSure(false), 4_000);
    return () => clearTimeout(forgets);
  }, [sure]);

  return (
    <>
      <h1>{t("railHistory")}</h1>

      {kept && <Keeping kept={kept} change={change} used={used} />}

      {kept && <Filters kept={kept} change={change} />}

      {kept && <Skips kept={kept} change={change} />}

      {kept && <KeepRules kept={kept} change={change} />}

      <Band says={t("bandWhere")} />

      <Line
        says={t("where")}
        why={<span className="path">{where ?? t("whereUnknown")}</span>}
        more={
          <>
            {lives?.unreachable && (
              <div className="alarm">{t("whereUnreachable", { path: lives.unreachable })}</div>
            )}
            <div className="said-plain">
              {moving ? t("whereMoving") : (moved ?? t("whereEmptyOnly"))}
            </div>
          </>
        }
      >
        <button
          type="button"
          className="mild"
          disabled={!where || Boolean(lives?.unreachable)}
          onClick={() => {
            if (where) void revealItemInDir(where).catch(() => {});
          }}
        >
          {t("whereOpen")}
        </button>
        {lives && !lives.usual && (
          <button type="button" className="mild" disabled={moving} onClick={() => void move(true)}>
            {t("whereUsual")}
          </button>
        )}
        <button
          type="button"
          className="mild"
          disabled={!where || moving}
          onClick={() => void move(false)}
        >
          {t("whereMove")}
        </button>
      </Line>

      <Line says={t("empty")} why={said ?? t("emptyWhy")}>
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
          className="grave"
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
    </>
  );
}

function Keeping({ kept, change, used }: { kept: Kept; change: Change; used: number | null }) {
  const days = kept["keeps-days"];
  const DAYS = KEPT.includes(days) || days === 0 ? KEPT : [...KEPT, days].sort((a, b) => a - b);
  const mb = kept["images-quota-mb"];
  const QUOTAS = QUOTA.includes(mb) ? QUOTA : [...QUOTA, mb].sort((a, b) => a - b);

  return (
    <>
      <Band says={t("bandKeeps")} />

      <Line says={t("keeps")} why={t("keepsWhy")}>
        <select
          aria-label={t("keeps")}
          value={String(kept["keeps-days"])}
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
        why={t("quotaWhy")}
        more={
          mb > 0 && used !== null ? (
            <>
              <div className="said-plain">
                {t("quotaUsed", { used: sized(used), total: sized(mb * A_MEGABYTE) })}
              </div>
              {nearLimit(used, mb) && <div className="said-plain">{t("quotaNear")}</div>}
            </>
          ) : null
        }
      >
        <select
          aria-label={t("quota")}
          value={String(kept["images-quota-mb"])}
          onChange={(event) => change({ "images-quota-mb": Number(event.target.value) })}
        >
          {QUOTAS.map((one) => (
            <option key={one} value={String(one)}>
              {one === 0 ? t("quotaNone") : one >= 1024 ? `${one / 1024} GB` : `${one} MB`}
            </option>
          ))}
        </select>
      </Line>

      <Line says={t("thumbs")} why={t("thumbsWhy")}>
        <select
          aria-label={t("thumbs")}
          value={kept["thumb-quality"] ?? "medium"}
          onChange={(event) => change({ "thumb-quality": event.target.value as ThumbQuality })}
        >
          {THUMB_QUALITIES.map((one) => (
            <option key={one} value={one}>
              {t(THUMBS_SAID[one])}
            </option>
          ))}
        </select>
      </Line>

      {onMac() && <Shots kept={kept} change={change} />}

      {!onMac() && <Private kept={kept} change={change} />}
    </>
  );
}

function Private({ kept, change }: { kept: Kept; change: Change }) {
  const [asking, setAsking] = useState(false);
  const on = kept["keeps-private-windows"] === true;

  return (
    <>
      <Band says={t("bandPrivate")} />

      <Line
        says={t("keepsPrivate")}
        why={t("keepsPrivateWhy")}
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
        <Line says={t("keepsPrivateFor")} why={t("keepsPrivateForWhy")} stacked>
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
    </>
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
    <>
      <Band says={t("bandScreenshots")} />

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
    </>
  );
}
