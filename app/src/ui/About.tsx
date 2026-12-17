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
import { Knob, Line } from "./Bits";
import { CloudOff, Code, Gift, Info, Key } from "./Icons";

const STARS = "https://github.com/rgdevment/CopyPaste";
const SPONSOR = "https://github.com/sponsors/rgdevment";
const COFFEE = "https://buymeacoffee.com/rgdevment";
const ALTERNATIVE = "https://alternativeto.net/software/copypaste/about/";
const RATING = "ms-windows-store://review/?ProductId=9NBJRZF3K856";
const PRIVACY = "https://github.com/rgdevment/CopyPaste/blob/main/PRIVACY.md";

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

function Progress({ step, store }: Readonly<{ step: Underway; store: boolean }>) {
  if (step.stage === "installing") {
    return <span>{t(store ? "updateInstallingStore" : "updateInstalling")}</span>;
  }
  return (
    <>
      <span>{t("updateGettingFar", { progress: `${step.far} %` })}</span>
      <progress className="bar" aria-label={t("updateDo")} value={step.far} max={100} />
    </>
  );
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
  busy,
  trouble,
  stranded,
  step,
  onWeb,
}: Readonly<{
  seen: Looked | null;
  busy: boolean;
  trouble: string | null;
  stranded: boolean;
  step: Underway | null;
  onWeb: () => void;
}>) {
  if (trouble && stranded) {
    return (
      <>
        <span>{trouble}</span>
        <span className="asks">
          <button type="button" className="welcome-link" onClick={onWeb}>
            {t("updateFromWeb")}
          </button>
        </span>
      </>
    );
  }
  if (trouble) return <span>{trouble}</span>;
  if (step) return <Progress step={step} store={seen?.route === "store"} />;
  return <span>{busy && seen?.ready?.installs ? t("updateStarting") : howItGoes(seen)}</span>;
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
      <button type="button" className="strong" disabled={busy} onClick={onInstall}>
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
    <button type="button" className="mild" disabled={busy} onClick={onLook}>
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

  return (
    <>
      <div className="newer">
        <span className={looked && !ready ? "pip ok" : "pip"} />
        <span className="grow" aria-live="polite">
          <b>{headline(seen, looked)}</b>
          <Status
            seen={seen}
            busy={busy}
            trouble={trouble}
            stranded={stranded}
            step={step}
            onWeb={onWeb}
          />
          {asks && <AsksItself offered={ready.version} change={change} />}
        </span>
        <Action
          seen={seen}
          busy={busy}
          onInstall={install}
          onLook={() => look(true)}
          onShelf={onShelf}
        />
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
    </>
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
    <details className="own-source" open={saved !== ""}>
      <summary>{t("ownSource")}</summary>
      <p className="quiet">{t("ownSourceWhy")}</p>
      <div className="secret">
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
    </details>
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
        <span>
          <h1>CoPanda</h1>
          <span className="line2">
            <span>{version ?? "—"}</span>
            <i />
            <span>GPL-3.0</span>
          </span>
        </span>
      </div>

      <div className="what-is">
        <p className="eyebrow">
          <Info />
          {t("aboutIs")}
        </p>
        <p>{t("aboutWhat")}</p>
        <p>{t("aboutPrivacy")}</p>
        <button
          type="button"
          className="welcome-link"
          onClick={() => {
            invoke("tour").catch(() => {});
          }}
        >
          {t("welcomeShowAgain")}
        </button>
        <div className="badges">
          <span className="badge">
            <Key />
            {t("badgeLocal")}
          </span>
          <span className="badge">
            <Code />
            {t("badgeOpen")}
          </span>
          <span className="badge">
            <Gift />
            {t("badgeFree")}
          </span>
          <span className="badge">
            <CloudOff />
            {t("badgeQuiet")}
          </span>
        </div>
      </div>

      <Newer
        kept={kept}
        here={version}
        route={route}
        change={change}
        onShelf={() => go(SHELF)}
        onWeb={() => go(releases())}
      />

      <div className="rule">{t("supportTitle")}</div>
      <p className="quiet">{t("supportWhy")}</p>
      <div className="gives" style={{ marginTop: 10 }}>
        <button type="button" className="give wide" onClick={() => go(STARS)}>
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path
              fill="#e3b341"
              d="M8 1.2l2.1 4.3 4.7.7-3.4 3.3.8 4.7L8 12l-4.2 2.2.8-4.7L1.2 6.2l4.7-.7L8 1.2z"
            />
          </svg>
          <span>
            <b>{t("supportStar")}</b>
            <span>github.com/rgdevment/CopyPaste</span>
          </span>
        </button>
        {fromStore && (
          <button type="button" className="give wide" onClick={() => go(RATING)}>
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path
                fill="#0078d4"
                d="M2 3h12a1 1 0 0 1 1 1v7a1 1 0 0 1-1 1H6l-4 3V4a1 1 0 0 1 1-1Z"
              />
            </svg>
            <span>
              <b>{t("supportRate")}</b>
              <span>Microsoft Store</span>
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
            <span>github.com/sponsors</span>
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
            <span>buymeacoffee.com</span>
          </span>
        </button>
      </div>

      <div className="rule">{t("otherTools")}</div>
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

      <div className="trouble">
        <div className="rule" style={{ marginTop: 0 }}>
          {t("troubleTitle")}
        </div>
        <p className="quiet">
          {t("troubleWhat")} <em>{t("troubleNeverSent")}</em>
          {t("troubleYours")}
        </p>
        <div className="feet">
          <button type="button" className="mild" disabled={saving} onClick={saveReport}>
            {saving ? t("busy") : t("troubleReport")}
          </button>
          <button type="button" className="mild" onClick={openLog}>
            {t("troubleLog")}
          </button>
        </div>
        {report && (
          <p className="quiet">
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
          </p>
        )}
      </div>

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
