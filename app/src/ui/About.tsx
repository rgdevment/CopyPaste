import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { openUrl, revealItemInDir } from "@tauri-apps/plugin-opener";
import { useEffect, useRef, useState } from "react";
import {
  asksToUpdateItself,
  CHANGELOG,
  CHANGELOG_ES,
  type Coming,
  featureLine,
  type Kept,
  type Looked,
  licences,
  notices,
  RELEASES,
  RELEASES_ES,
  type Route,
  releases,
  type Underway,
  updateBase,
  useUpdate,
} from "../core";
import { type Said, t } from "../locales";
import { composed } from "../markdown";
import panda from "../panda.svg";
import tabear from "../tabear.svg";
import tisty from "../tisty.svg";
import { Band, Card, Knob, Line, whileBusy } from "./Bits";

const STARS = "https://github.com/rgment-dev/CopyPaste";
const SPONSOR = "https://github.com/sponsors/rgment-dev";
const COFFEE = "https://buymeacoffee.com/rgdevment";
const ALTERNATIVE = "https://alternativeto.net/software/copypaste/about/";
const RATING = "ms-windows-store://review/?ProductId=9NBJRZF3K856";
const PRIVACY = "https://github.com/rgment-dev/CopyPaste/blob/main/PRIVACY.md";

const SHELF = "ms-windows-store://downloadsandupdates";

const WAITS: Record<Coming, Said> = {
  queued: "updateComingWhy",
  paused: "updatePausedWhy",
  notYet: "updateNotYetWhy",
};

function headline(seen: Looked | null, looked: boolean): string {
  const store = seen?.route === "store";
  const ready = seen?.ready;
  if (ready?.version) return t("updateThere", { version: ready.version });
  if (ready)
    return t(ready.installs || ready.coming === "paused" ? "updateStoreHas" : "updateStoreBrings");
  if (seen?.notSold) return t("updateStoreNotHere");
  if (store) return t(looked ? "updateNoneStore" : "updateStore");
  return t(looked ? "updateNone" : "updateLook");
}

function howItGoes(seen: Looked | null): string {
  const store = seen?.route === "store";
  const ready = seen?.ready;
  if (ready && store) {
    if (ready.installs) return t("updateStoreTakes");
    return t(ready.coming ? WAITS[ready.coming] : "updateLanded");
  }
  if (ready) return t(ready.installs ? "updateTake" : "updateMove");
  if (store) return t(seen?.notSold ? "updateNotSold" : "updateStoreWhy");
  return t("updateWhen");
}

function underway(seen: Looked | null, busy: boolean, step: Underway | null): string | null {
  const store = seen?.route === "store";
  if (step?.stage === "installing") {
    return t(store ? "updateInstallingStore" : "updateInstalling");
  }
  if (step) {
    const name = seen?.ready?.version;
    const progress = `${step.far} %`;
    return name ? t("updateGettingThis", { name, progress }) : t("updateGettingFar", { progress });
  }
  return busy && seen?.ready?.installs ? t("updateStarting") : null;
}

function AsksItself({
  offered,
  change,
}: Readonly<{
  offered: string;
  change: (what: Partial<Kept>) => Promise<void>;
}>) {
  return (
    <span className="asks">
      {t("itselfAsk")}
      <span className="answers">
        <button
          type="button"
          className="welcome-link"
          onClick={() => change({ "updates-itself": true })}
        >
          {t("itselfYes")}
        </button>
        <i aria-hidden="true">·</i>
        <button
          type="button"
          className="welcome-link"
          onClick={() => change({ "updates-itself-put-off": featureLine(offered) })}
        >
          {t("itselfLater")}
        </button>
        <i aria-hidden="true">·</i>
        <button
          type="button"
          className="welcome-link"
          onClick={() => change({ "updates-itself": false })}
        >
          {t("itselfNever")}
        </button>
      </span>
    </span>
  );
}

function Status({
  seen,
  trouble,
  stranded,
  onWeb,
}: Readonly<{
  seen: Looked | null;
  trouble: string | null;
  stranded: boolean;
  onWeb: () => void;
}>) {
  if (!trouble) return <span>{howItGoes(seen)}</span>;
  return (
    <>
      <span>{trouble}</span>
      {stranded && (
        <span className="asks">
          <button type="button" className="welcome-link" onClick={onWeb}>
            {t("updateFromWeb")}
          </button>
        </span>
      )}
    </>
  );
}

function Action({
  seen,
  busy,
  onInstall,
  onLook,
  onShelf,
}: Readonly<{
  seen: Looked | null;
  busy: boolean;
  onInstall: () => void;
  onLook: () => void;
  onShelf: () => void;
}>) {
  const ready = seen?.ready ?? null;
  if (ready?.installs) {
    return (
      <button type="button" className="strong" {...whileBusy(busy, onInstall)}>
        {busy ? t("updateGetting") : t("updateDo")}
      </button>
    );
  }
  if (ready?.coming) {
    return (
      <button type="button" className="mild" onClick={onShelf}>
        {t("updateOpenShop")}
      </button>
    );
  }
  if ((ready && seen?.route === "store") || seen?.notSold) return null;
  return (
    <button type="button" className="mild" {...whileBusy(busy, onLook)}>
      {busy ? t("busy") : t("updateLook")}
    </button>
  );
}

export function candidate(version: string | null): boolean {
  return /^\d+\.\d+\.\d+-/.test(version ?? "");
}

function Newer({
  kept,
  here,
  route,
  change,
  onShelf,
  onWeb,
}: Readonly<{
  kept: Kept | null;
  here: string | null;
  route: Route | null;
  change: (what: Partial<Kept>) => Promise<void>;
  onShelf: () => void;
  onWeb: () => void;
}>) {
  const { seen, busy, trouble, stranded, step, look, install } = useUpdate();
  const ready = seen?.ready ?? null;
  const looked = !trouble && (seen?.looked ?? false);
  const itself = kept?.["updates-itself"] === true;
  const candidates = kept?.candidates ?? candidate(here);
  const looksAlone = kept?.["looks-for-updates"] !== false;
  const asks = ready && !busy && !step && asksToUpdateItself(seen, kept, here);

  const going = trouble ? null : underway(seen, busy, step);

  return (
    <Card says={t("bandUpdates")}>
      <div className={ready || going ? "line newer" : "line"}>
        <div className="what" aria-live="polite">
          <b>{going ?? headline(seen, looked)}</b>
          {going ? (
            step?.stage === "getting" && (
              <progress className="bar" aria-label={t("updateDo")} value={step.far} max={100} />
            )
          ) : (
            <Status seen={seen} trouble={trouble} stranded={stranded} onWeb={onWeb} />
          )}
          {asks && <AsksItself offered={ready.version} change={change} />}
        </div>
        <div className="does">
          <Action
            seen={seen}
            busy={busy}
            onInstall={install}
            onLook={() => look(true)}
            onShelf={onShelf}
          />
        </div>
      </div>
      {kept && seen?.replacesItself && (
        <Line says={t("itself")} why={t("itselfWhy")}>
          <Knob
            on={itself}
            says={t("itself")}
            onPress={() => change({ "updates-itself": !itself })}
          />
        </Line>
      )}
      {kept && here && route === "download" && (
        <Line says={t("candidates")} why={t("candidatesWhy")}>
          <Knob
            on={candidates}
            says={t("candidates")}
            onPress={() => {
              void change({ candidates: !candidates }).then(() => look(true));
            }}
          />
        </Line>
      )}
      {kept && route === "download" && (
        <Line says={t("looksAlone")} why={t("looksAloneWhy")}>
          <Knob
            on={looksAlone}
            says={t("looksAlone")}
            onPress={() => change({ "looks-for-updates": !looksAlone })}
          />
        </Line>
      )}
      {kept && route === "download" && (
        <OwnSource saved={kept["update-source"] ?? ""} change={change} onSaved={() => look(true)} />
      )}
    </Card>
  );
}

function OwnSource({
  saved,
  change,
  onSaved,
}: Readonly<{
  saved: string;
  change: (what: Partial<Kept>) => Promise<void>;
  onSaved: () => void;
}>) {
  const [said, setSaid] = useState(saved);
  const [bad, setBad] = useState(false);
  const [open, setOpen] = useState(saved !== "");
  useEffect(() => setSaid(saved), [saved]);

  const save = () => {
    const base = updateBase(said);
    if (base === undefined) {
      setBad(true);
      return;
    }
    setBad(false);
    setSaid(base ?? "");
    if ((base ?? "") === saved) return;
    void change({ "update-source": base }).then(onSaved);
  };

  return (
    <>
      <Line says={t("ownSource")}>
        <button type="button" className="mild" aria-expanded={open} onClick={() => setOpen(!open)}>
          {t("ownSourceOpen")}
        </button>
      </Line>
      {open && (
        <div className="unfolded secret">
          <p className="note">{t("ownSourceWhy")}</p>
          <input
            type="url"
            inputMode="url"
            spellCheck={false}
            autoComplete="off"
            aria-label={t("ownSource")}
            aria-invalid={bad}
            placeholder="https://"
            value={said}
            onChange={(event) => {
              setSaid(event.target.value);
              setBad(false);
            }}
            onKeyDown={(event) => {
              if (event.key === "Enter") save();
            }}
          />
          {bad && (
            <p className="alarm" role="alert">
              {t("ownSourceBad")}
            </p>
          )}
          <div className="secret-does">
            <button type="button" className="mild" onClick={save}>
              {t("ownSourceSave")}
            </button>
          </div>
        </div>
      )}
    </>
  );
}

const TOOLS = [
  {
    name: "Tisty",
    icon: tisty,
    says: "toolTisty",
    at: "https://www.tisty.app/",
  },
  {
    name: "TaBear",
    icon: tabear,
    says: "toolTaBear",
    at: "https://www.tabear.app/",
  },
];

function Notices({
  text,
  label,
  onLink,
}: {
  text: string;
  label: string;
  onLink: (url: string) => void;
}) {
  const box = useRef<HTMLElement>(null);
  const follow = useRef(onLink);
  follow.current = onLink;

  useEffect(() => {
    const holder = box.current;
    if (!holder) return;
    holder.innerHTML = composed(text);
    const clicked = (event: Event) => {
      const link = (event.target as HTMLElement).closest("a");
      if (!link) return;
      event.preventDefault();
      follow.current(link.href);
    };
    holder.addEventListener("click", clicked);
    return () => holder.removeEventListener("click", clicked);
  }, [text]);

  return <section ref={box} className="notices" aria-label={label} />;
}

export const LINKS = [
  STARS,
  SPONSOR,
  COFFEE,
  ALTERNATIVE,
  RATING,
  PRIVACY,
  SHELF,
  RELEASES,
  RELEASES_ES,
  CHANGELOG,
  CHANGELOG_ES,
];

export default function About({
  kept,
  change,
}: {
  kept: Kept | null;
  change: (what: Partial<Kept>) => Promise<void>;
}) {
  const [trouble, setTrouble] = useState<string | null>(null);
  const [version, setVersion] = useState<string | null>(null);
  const [unbound, setUnbound] = useState(false);
  const [route, setRoute] = useState<Route | null>(null);
  const fromStore = route === "store";
  const [said, setSaid] = useState<string | null>(null);
  const [texts, setTexts] = useState<string | null>(null);
  const [report, setReport] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    getVersion()
      .then(setVersion)
      .catch(() => setVersion(null));
  }, []);

  useEffect(() => {
    invoke<Route>("install_route")
      .then(setRoute)
      .catch(() => setRoute(null));
  }, []);

  useEffect(() => {
    invoke<boolean>("linkunbound_here")
      .then(setUnbound)
      .catch(() => setUnbound(false));
  }, []);

  const go = (where: string) => {
    setTrouble(null);
    const asked =
      where.startsWith("http://") || where.startsWith("https://")
        ? invoke("open_web", { url: where })
        : openUrl(where);
    asked.catch(() => setTrouble(t("linkRefused", { url: where })));
  };

  const saveReport = () => {
    setTrouble(null);
    setSaving(true);
    invoke<string | null>("save_report")
      .then((path) => {
        if (path) setReport(path);
      })
      .catch(() => setTrouble(t("reportRefused")))
      .finally(() => setSaving(false));
  };

  const openLog = () => {
    setTrouble(null);
    invoke("open_log").catch(() => setTrouble(t("logRefused")));
  };

  return (
    <>
      {trouble && <p className="alarm">{trouble}</p>}

      <div className="brow">
        <img className="mark" src={panda} alt="" />
        <div className="who">
          <h1>
            CoPanda{" "}
            <span className="total">
              <span>{version ?? "—"}</span> · GPL-3.0
            </span>
          </h1>
          <p>{t("aboutWhat")}</p>
          <p className="badges">
            {(["badgeLocal", "badgeOpen", "badgeFree", "badgeQuiet"] as const).map((one) => (
              <span key={one}>{t(one)}</span>
            ))}
          </p>
        </div>
        <button
          type="button"
          className="mild"
          onClick={() => {
            invoke("tour").catch(() => {});
          }}
        >
          {t("welcomeShowAgain")}
        </button>
      </div>

      <Newer
        kept={kept}
        here={version}
        route={route}
        change={change}
        onShelf={() => go(SHELF)}
        onWeb={() => go(releases())}
      />

      <Card says={t("troubleTitle")} note={t("troubleWhat")}>
        <Line
          says={t("troubleRow")}
          why={t("troubleNeverSent")}
          more={
            report && (
              <div className="said-plain">
                {t("reportSaved")}{" "}
                <button
                  type="button"
                  className="welcome-link"
                  onClick={() => {
                    revealItemInDir(report).catch(() => setTrouble(t("reportShowRefused")));
                  }}
                >
                  {t("reportShow")}
                </button>
              </div>
            )
          }
        >
          <button type="button" className="mild" {...whileBusy(saving, saveReport)}>
            {saving ? t("busy") : t("troubleReport")}
          </button>
          <button type="button" className="mild" onClick={openLog}>
            {t("troubleLog")}
          </button>
        </Line>
      </Card>

      <Band says={t("supportTitle")} />
      <div className="gives">
        <button type="button" className="give" onClick={() => go(STARS)}>
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path
              fill="#e3b341"
              d="M8 1.2l2.1 4.3 4.7.7-3.4 3.3.8 4.7L8 12l-4.2 2.2.8-4.7L1.2 6.2l4.7-.7L8 1.2z"
            />
          </svg>
          <span>
            <b>{t("supportStar")}</b>
          </span>
        </button>
        {fromStore && (
          <button type="button" className="give" onClick={() => go(RATING)}>
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path
                fill="#0078d4"
                d="M2 3h12a1 1 0 0 1 1 1v7a1 1 0 0 1-1 1H6l-4 3V4a1 1 0 0 1 1-1Z"
              />
            </svg>
            <span>
              <b>{t("supportRate")}</b>
            </span>
          </button>
        )}
        <button type="button" className="give" onClick={() => go(SPONSOR)}>
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path
              fill="#db61a2"
              d="M8 14.25 6.84 13.2C2.72 9.47 0 7.01 0 4.5 0 2.42 1.57 1 3.5 1c1.1 0 2.16.51 2.84 1.32h1.32C8.34 1.51 9.4 1 10.5 1 12.43 1 14 2.42 14 4.5c0 2.51-2.72 4.97-6.84 8.7L8 14.25Z"
            />
          </svg>
          <span>
            <b>{t("supportSponsor")}</b>
          </span>
        </button>
        <button type="button" className="give" onClick={() => go(COFFEE)}>
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path
              fill="#c8892a"
              d="M2 5h9v5a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3V5Zm10 0h1.5A2.5 2.5 0 0 1 16 7.5 2.5 2.5 0 0 1 13.5 10H12V5ZM2 14h9v1H2v-1Z"
            />
          </svg>
          <span>
            <b>{t("supportCoffee")}</b>
          </span>
        </button>
      </div>

      <Band says={t("otherTools")} />
      <div className="tools">
        {TOOLS.map((tool) => (
          <button key={tool.name} type="button" className="tool" onClick={() => go(tool.at)}>
            <img className="ico" src={tool.icon} alt="" />
            <span style={{ flex: 1, minWidth: 0 }}>
              <b>{tool.name}</b>
              <span>
                {unbound && tool.name === "TaBear"
                  ? t("toolTaBearHere")
                  : t(tool.says as "toolTisty")}
              </span>
            </span>
          </button>
        ))}
      </div>

      <p className="note about-end">{t("aboutPrivacy")}</p>

      <div className="links">
        <button type="button" onClick={() => go(STARS)}>
          {t("aboutRepo")}
        </button>
        <button type="button" onClick={() => go(ALTERNATIVE)}>
          AlternativeTo
        </button>
        <button type="button" onClick={() => go(PRIVACY)}>
          {t("aboutPrivacyLink")}
        </button>
        <button
          type="button"
          aria-expanded={said !== null}
          onClick={() => {
            if (said !== null) return setSaid(null);
            setTrouble(null);
            notices()
              .then(setSaid)
              .catch(() => setTrouble(t("noticesRefused")));
          }}
        >
          {t("aboutNotices")}
        </button>
        <button
          type="button"
          aria-expanded={texts !== null}
          onClick={() => {
            if (texts !== null) return setTexts(null);
            setTrouble(null);
            licences()
              .then(setTexts)
              .catch(() => setTrouble(t("licencesRefused")));
          }}
        >
          {t("aboutLicences")}
        </button>
      </div>
      {said !== null && <Notices text={said} label={t("aboutNotices")} onLink={go} />}
      {texts !== null && <Notices text={texts} label={t("aboutLicences")} onLink={go} />}
    </>
  );
}
