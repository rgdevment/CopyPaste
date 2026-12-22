import { openUrl } from "@tauri-apps/plugin-opener";
import {
  type Kept,
  type OpensAt,
  onMac,
  type PasteWith,
  PRIVACY_PANE,
  useTrust,
  useWaking,
} from "../core";
import { languages, resolved, t } from "../locales";
import { Card, Knob, Line } from "./Bits";

export default function General({
  kept,
  change,
}: {
  kept: Kept;
  change: (what: Partial<Kept>) => Promise<void>;
}) {
  const { waking, trouble, ask } = useWaking();
  const { trust, asked, ask: askTrust } = useTrust();

  return (
    <>
      <h1>{t("railGeneral")}</h1>

      <Card says={t("bandSystem")}>
        <Line says={t("tongue")}>
          <select
            aria-label={t("tongue")}
            value={resolved(kept.locale)}
            onChange={(event) => change({ locale: event.target.value || null })}
          >
            <option value="">{t("tongueTheirs")}</option>
            {languages.map((one) => (
              <option key={one.code} value={one.code}>
                {one.name}
              </option>
            ))}
          </select>
        </Line>

        {waking?.managed && <Line says={t("wake")} why={t("wakeManaged")} />}

        {waking && !waking.managed && waking.offered && (
          <Line
            says={t("wake")}
            more={
              waking.theirs ? (
                <div className="said">{t(onMac() ? "wakeTheirsMac" : "wakeTheirs")}</div>
              ) : trouble ? (
                <div className="alarm">{trouble}</div>
              ) : null
            }
          >
            <Knob
              on={waking.wakes}
              says={t("wake")}
              asleep={waking.theirs && !waking.wakes}
              onPress={() => ask(!waking.wakes)}
            />
          </Line>
        )}

        {trust?.offered && (
          <Line
            says={t("trust")}
            why={trust.pastes ? t("trustGranted") : t("trustMissing")}
            more={
              <>
                {trust.secureInput && <div className="said">{t("trustSecure")}</div>}
                {trust.clipboard !== "allowed" && (
                  <div className="said">
                    {trust.clipboard === "denied" ? t("clipboardDenied") : t("clipboardAsks")}
                  </div>
                )}
              </>
            }
          >
            {trust.pastes ? (
              <Knob on says={t("trust")} asleep onPress={() => {}} />
            ) : asked ? (
              <button
                type="button"
                className="strong"
                onClick={() => {
                  void openUrl(PRIVACY_PANE).catch(() => {});
                }}
              >
                {t("trustOpen")}
              </button>
            ) : (
              <button type="button" className="strong" onClick={askTrust}>
                {t("trustAsk")}
              </button>
            )}
          </Line>
        )}
      </Card>

      <Card says={t("bandPanel")}>
        <Line says={t("opensAt")}>
          <select
            aria-label={t("opensAt")}
            value={kept["opens-at"] ?? "newest"}
            onChange={(event) => change({ "opens-at": event.target.value as OpensAt })}
          >
            <option value="newest">{t("opensAtNewest")}</option>
            <option value="where-left">{t("opensAtWhereLeft")}</option>
          </select>
        </Line>

        <Line says={t("pasteWith")} why={t("pasteWithWhy")}>
          <select
            aria-label={t("pasteWith")}
            value={kept["paste-with"] ?? "single-click"}
            onChange={(event) => change({ "paste-with": event.target.value as PasteWith })}
          >
            <option value="double-click">{t("pasteWithDouble")}</option>
            <option value="single-click">{t("pasteWithSingle")}</option>
          </select>
        </Line>

        <Line says={t("hides")}>
          <Knob
            on={kept["hides-when-left"]}
            says={t("hides")}
            onPress={() => change({ "hides-when-left": !kept["hides-when-left"] })}
          />
        </Line>
      </Card>
    </>
  );
}
