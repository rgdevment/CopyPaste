import { listen } from "@tauri-apps/api/event";
import {
  type CSSProperties,
  type PointerEvent as Pressed,
  useCallback,
  useEffect,
  useRef,
  useState,
} from "react";
import {
  CHIPS_ORDERS,
  type ChipRow,
  type ChipRows,
  type ChipsOrder,
  type ChipsSeen,
  chipOf,
  chipRows,
  chipStrip,
  chipsForgotten,
  chipsHidden,
  chipsMoved,
  chipsReset,
  chipsSeen,
  type Kept,
  ownChip,
  sameChip,
  tagNamed,
} from "../core";
import { currentLanguage, type Said, t } from "../locales";
import { Band, Line, Segments } from "./Bits";
import { Cross, Down, Eye, EyeOff, Grip, Up } from "./Icons";

const HUES: Record<string, [string, string]> = {
  text: ["#4F46E5", "#A5B4FC"],
  code: ["#0369A1", "#7DD3FC"],
  json: ["#7C3AED", "#C4B5FD"],
  link: ["#1D4ED8", "#93C5FD"],
  email: ["#B91C1C", "#FCA5A5"],
  phone: ["#92570A", "#FCD34D"],
  color: ["#A21CAF", "#F0ABFC"],
  ip: ["#475569", "#94A3B8"],
  uuid: ["#475569", "#94A3B8"],
  token: ["#B83D0B", "#FDBA74"],
  image: ["#137238", "#86EFAC"],
  file: ["#525252", "#A3A3A3"],
  folder: ["#A64D0A", "#FBBF24"],
  audio: ["#BE185D", "#F9A8D4"],
  video: ["#0E7490", "#67E8F9"],
};

const KIND_SAID = {
  text: "kindText",
  code: "kindCode",
  json: "kindJson",
  link: "kindLink",
  email: "kindEmail",
  phone: "kindPhone",
  color: "kindColor",
  ip: "kindIp",
  uuid: "kindUuid",
  image: "kindImage",
  file: "kindFile",
  folder: "kindFolder",
  audio: "kindAudio",
  video: "kindVideo",
  token: "kindToken",
} as const satisfies Record<string, Said>;

const ORDER_SAID = {
  "by-use": "chipsByUse",
  "by-hand": "chipsByHand",
} as const satisfies Record<ChipsOrder, Said>;

export function chipName(key: string): string {
  if (ownChip(key) || !Object.hasOwn(KIND_SAID, key)) return key;
  return t(KIND_SAID[key as keyof typeof KIND_SAID]);
}

function hue(key: string): CSSProperties {
  const [light, dark] = HUES[key] ?? HUES.text;
  return { "--light": light, "--dark": dark } as CSSProperties;
}

export function Mark({ chip }: { chip: string }) {
  return ownChip(chip) ? (
    <span className="chip-ring" />
  ) : (
    <span className="chip-hue" style={hue(chip)} />
  );
}

const counted = (count: number) => count.toLocaleString(currentLanguage());

type Drag = { own: boolean; from: number; to: number; key: string };

type Aim = { key: string; way: "up" | "down" };

function slid(rows: ChipRows, drag: Drag | null): ChipRows {
  if (!drag) return rows;
  const group = [...(drag.own ? rows.tags : rows.kinds)];
  const [one] = group.splice(drag.from, 1);
  if (one) group.splice(drag.to, 0, one);
  return drag.own ? { ...rows, tags: group } : { ...rows, kinds: group };
}

type Change = (what: Partial<Kept>) => void;

export default function Filters({ kept, change }: { kept: Kept; change: Change }) {
  const [seen, setSeen] = useState<ChipsSeen | null>(null);
  const [drag, setDrag] = useState<Drag | null>(null);
  const [naming, setNaming] = useState(false);
  const [name, setName] = useState("");
  const [refused, setRefused] = useState<string | null>(null);
  const kindList = useRef<HTMLUListElement>(null);
  const tagList = useRef<HTMLUListElement>(null);
  const field = useRef<HTMLInputElement>(null);
  const aim = useRef<Aim | null>(null);

  const look = useCallback(() => {
    chipsSeen()
      .then(setSeen)
      .catch(() => setSeen(null));
  }, []);

  useEffect(() => {
    look();
    const heard = ["crossed", "emptied"].map((one) => listen(one, look));
    window.addEventListener("focus", look);
    return () => {
      window.removeEventListener("focus", look);
      for (const one of heard) void one.then((drop) => drop());
    };
  }, [look]);

  useEffect(() => {
    if (naming) field.current?.focus();
  }, [naming]);

  const rows = chipRows(seen ?? { kinds: [], tags: [] }, kept);
  const shown = slid(rows, drag);
  const strip = chipStrip(shown);
  const hand = kept["chips-order"] === "by-hand";

  const move = (own: boolean, from: number, to: number) => {
    if (from !== to) change({ chips: chipsMoved(rows, own, from, to) });
  };
  const moving = useRef(move);
  moving.current = move;

  useEffect(() => {
    if (!drag) return;
    const slide = (event: PointerEvent) => {
      const list = (drag.own ? tagList : kindList).current;
      if (!list) return;
      const to = [...list.querySelectorAll<HTMLElement>("[data-key]")]
        .filter((one) => one.dataset.key !== drag.key)
        .filter((one) => {
          const box = one.getBoundingClientRect();
          return box.top + box.height / 2 < event.clientY;
        }).length;
      if (to !== drag.to) setDrag({ ...drag, to });
    };
    const drop = () => {
      moving.current(drag.own, drag.from, drag.to);
      setDrag(null);
    };
    const stop = () => setDrag(null);
    window.addEventListener("pointermove", slide);
    window.addEventListener("pointerup", drop);
    window.addEventListener("pointercancel", stop);
    return () => {
      window.removeEventListener("pointermove", slide);
      window.removeEventListener("pointerup", drop);
      window.removeEventListener("pointercancel", stop);
    };
  }, [drag]);

  useEffect(() => {
    const wanted = aim.current;
    if (!wanted || (document.activeElement && document.activeElement !== document.body)) return;
    const row = [...(kindList.current?.children ?? []), ...(tagList.current?.children ?? [])].find(
      (one) => one instanceof HTMLElement && one.dataset.key === wanted.key,
    );
    const ways = [wanted.way, wanted.way === "up" ? "down" : "up"];
    const button = ways
      .map((way) => row?.querySelector<HTMLButtonElement>(`[data-way="${way}"]`))
      .find((one) => one && !one.disabled);
    button?.focus();
  });

  const nudge = (own: boolean, one: ChipRow, at: number, way: Aim["way"]) => {
    aim.current = { key: one.key, way };
    move(own, at, way === "up" ? at - 1 : at + 1);
  };

  const grab = (own: boolean, at: number, key: string) => (event: Pressed<HTMLSpanElement>) => {
    if (!hand) return;
    event.preventDefault();
    aim.current = null;
    setDrag({ own, from: at, to: at, key });
  };

  const stopNaming = () => {
    setNaming(false);
    setName("");
    setRefused(null);
  };

  const create = () => {
    tagNamed(name)
      .then((tag) => {
        if (!rows.tags.some((one) => sameChip(one.key, chipOf(tag)))) {
          change({ "own-tags": [...(kept["own-tags"] ?? []), tag] });
        }
        stopNaming();
      })
      .catch((why) => setRefused(t(String(why) === "taken" ? "chipsTaken" : "chipsEmptyName")));
  };

  const row = (one: ChipRow, own: boolean, at: number, all: number) => {
    const said = chipName(one.key);
    const lifted = drag !== null && drag.own === own && drag.to === at;
    const look = ["chip-row", one.hidden && "off", lifted && "lifted"].filter(Boolean).join(" ");
    return (
      <li key={one.key} data-key={one.key} className={look}>
        <span
          className={hand ? "chip-grip" : "chip-grip idle"}
          aria-hidden="true"
          onPointerDown={grab(own, at, one.key)}
        >
          <Grip />
        </span>
        <Mark chip={one.key} />
        <span className="chip-name">{said}</span>
        <span className="chip-count">{counted(one.count)}</span>
        {hand && (
          <>
            <button
              type="button"
              className="chip-tool"
              data-way="up"
              aria-label={t("chipsUp", { name: said })}
              disabled={at === 0}
              onClick={() => nudge(own, one, at, "up")}
            >
              <Up />
            </button>
            <button
              type="button"
              className="chip-tool"
              data-way="down"
              aria-label={t("chipsDown", { name: said })}
              disabled={at === all - 1}
              onClick={() => nudge(own, one, at, "down")}
            >
              <Down />
            </button>
          </>
        )}
        <button
          type="button"
          className="chip-tool"
          aria-label={t(one.hidden ? "chipsShow" : "chipsHide", { name: said })}
          onClick={() => change({ "hidden-chips": chipsHidden(kept, one.key) })}
        >
          {one.hidden ? <EyeOff /> : <Eye />}
        </button>
        {own && one.count === 0 && (
          <button
            type="button"
            className="chip-tool"
            aria-label={t("chipsForget", { name: said })}
            onClick={() => change(chipsForgotten(kept, one.key))}
          >
            <Cross />
          </button>
        )}
      </li>
    );
  };

  return (
    <>
      <Band says={t("chipsBand")} />
      <p className="chips-why">{t("chipsWhy")}</p>

      <div className="chips-preview">
        <span className="chips-caption">{t("chipsPreview")}</span>
        <ul className="chips-strip" aria-label={t("chipsPreview")}>
          <li className="chip-pill on">{t("chipsAll")}</li>
          {strip.kinds.map((one) => (
            <li key={one.key} className="chip-pill">
              <Mark chip={one.key} />
              {chipName(one.key)}
              <span className="chip-count">{counted(one.count)}</span>
            </li>
          ))}
          {strip.kinds.length > 0 && strip.tags.length > 0 && (
            <li className="chips-divider" aria-hidden="true" />
          )}
          {strip.tags.map((one) => (
            <li key={one.key} className="chip-pill">
              <Mark chip={one.key} />
              {one.key}
              <span className="chip-count">{counted(one.count)}</span>
            </li>
          ))}
        </ul>
        {strip.kinds.length + strip.tags.length === 0 && (
          <div className="said-plain">{t("chipsNothing")}</div>
        )}
      </div>

      <Line says={t("chipsOrder")}>
        <Segments
          name="chips-order"
          says={t("chipsOrder")}
          all={CHIPS_ORDERS}
          chosen={kept["chips-order"] ?? "by-use"}
          label={(one) => t(ORDER_SAID[one])}
          pick={(one) => change({ "chips-order": one })}
        />
        <button type="button" className="mild" onClick={() => change(chipsReset())}>
          {t("chipsReset")}
        </button>
      </Line>

      <div className="chips-group">
        <div className="chips-head">
          <b>{t("chipsKinds")}</b>
        </div>
        <ul ref={kindList} className="chips-rows" aria-label={t("chipsKinds")}>
          {shown.kinds.map((one, at) => row(one, false, at, shown.kinds.length))}
        </ul>
      </div>

      <div className="chips-group">
        <div className="chips-head">
          <b>{t("chipsTags")}</b>
          {!naming && (
            <button type="button" className="mild" onClick={() => setNaming(true)}>
              {t("chipsNew")}
            </button>
          )}
        </div>
        {naming && (
          <form
            className="chips-new"
            onSubmit={(event) => {
              event.preventDefault();
              create();
            }}
          >
            <input
              ref={field}
              type="text"
              spellCheck={false}
              autoComplete="off"
              maxLength={80}
              aria-label={t("chipsNewName")}
              aria-invalid={refused !== null}
              placeholder={t("chipsNewName")}
              value={name}
              onChange={(event) => {
                setName(event.target.value);
                setRefused(null);
              }}
              onKeyDown={(event) => {
                if (event.key === "Escape") stopNaming();
              }}
            />
            <button type="submit" className="strong">
              {t("chipsCreate")}
            </button>
            <button type="button" className="mild" onClick={stopNaming}>
              {t("chipsCancel")}
            </button>
            {refused && (
              <div className="alarm" role="alert">
                {refused}
              </div>
            )}
          </form>
        )}
        {shown.tags.length === 0 ? (
          <div className="said-plain">{t("chipsNoTags")}</div>
        ) : (
          <ul ref={tagList} className="chips-rows" aria-label={t("chipsTags")}>
            {shown.tags.map((one, at) => row(one, true, at, shown.tags.length))}
          </ul>
        )}
      </div>
    </>
  );
}
