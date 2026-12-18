import { type Kept, KINDS, kindSkipped, kindsSkipping } from "../core";
import { t } from "../locales";
import { Band, Knob } from "./Bits";
import { chipName, Mark } from "./Filters";

type Change = (what: Partial<Kept>) => void;

export default function Skips({ kept, change }: { kept: Kept; change: Change }) {
  return (
    <>
      <Band says={t("skipsBand")} />
      <p className="chips-why">{t("skipsWhy")}</p>
      <div className="chips-group">
        <ul className="chips-rows" aria-label={t("skipsBand")}>
          {KINDS.map((kind) => {
            const skipped = kindSkipped(kept, kind);
            const said = chipName(kind);
            return (
              <li key={kind} className={skipped ? "chip-row off" : "chip-row"}>
                <Mark chip={kind} />
                <span className="chip-name">{said}</span>
                <span className="chip-count">{t(skipped ? "skipsOff" : "skipsOn")}</span>
                <Knob
                  on={!skipped}
                  says={t("skipsKeep", { name: said })}
                  onPress={() => change({ "skipped-kinds": kindsSkipping(kept, kind, !skipped) })}
                />
              </li>
            );
          })}
        </ul>
      </div>
    </>
  );
}
