import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { useCallback, useEffect, useState } from "react";
import { type Lives, moveData, whereItLives } from "../core";
import { t } from "../locales";
import { Card, wentWrong } from "./Bits";

export default function DataFolder() {
  const [lives, setLives] = useState<Lives | null>(null);
  const [moving, setMoving] = useState(false);
  const [moved, setMoved] = useState<string | null>(null);
  const where = lives?.path ?? null;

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
    }
  };

  const told = moving ? t("whereMoving") : moved;

  return (
    <Card says={t("where")} note={t("whereEmptyOnly")}>
      <div className="line">
        <div className="what">
          <span className="path">{where ?? t("whereUnknown")}</span>
          {lives?.unreachable && (
            <div className="alarm">{t("whereUnreachable", { path: lives.unreachable })}</div>
          )}
          <div className="told" role="status">
            {told}
          </div>
        </div>
        <div className="does">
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
            <button
              type="button"
              className="mild"
              disabled={moving}
              onClick={() => void move(true)}
            >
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
        </div>
      </div>
    </Card>
  );
}
