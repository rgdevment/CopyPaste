import {
  createContext,
  type ReactNode,
  type RefObject,
  useCallback,
  useContext,
  useEffect,
  useId,
  useMemo,
  useRef,
  useState,
} from "react";
import type { Kept, Taking } from "../core";
import { sizeSaid, t } from "../locales";
import { wentWrong } from "./Bits";
import { Cross, Warn } from "./Icons";

type Change = (what: Partial<Kept>) => Promise<void> | void;

type Asked = {
  origin: string;
  from: "button" | "list";
  shows?: unknown;
  says?: (taking: Taking) => string;
  does?: string;
  always?: boolean;
  dropped?: () => void;
};

export type Edit = Asked & {
  edit: (kept: Kept) => Partial<Kept>;
  count: (next: Partial<Kept>) => Promise<Taking>;
};

export type Erase = Asked & {
  count: () => Promise<Taking>;
  apply: () => Promise<void> | void;
  nothing?: string;
};

type Question = { work: Erase; taking: Taking };

type Room = {
  asked: string | null;
  dropped: number;
  proposed: <T>(origin: string) => T | undefined;
  change: (one: Edit) => void;
  erase: (one: Erase) => void;
  tell: (said: string) => void;
  cancel: () => void;
};

const Erasing = createContext<Room | null>(null);

export function useErasing(): Room {
  const room = useContext(Erasing);
  if (!room) throw new Error("nothing here asks before erasing");
  return room;
}

export function hot(room: Room, origin: string): string {
  return room.asked === origin ? " hot" : "";
}

export default function EraseRoom({
  kept,
  change,
  section,
  children,
}: {
  kept: Kept | null;
  change: Change;
  section?: string;
  children: ReactNode;
}) {
  const [question, setQuestion] = useState<Question | null>(null);
  const [said, setSaid] = useState<string | null>(null);
  const [dropped, setDropped] = useState(0);
  const now = useRef(kept);
  now.current = kept;
  const write = useRef(change);
  write.current = change;
  const latest = useRef(kept);
  const waiting = useRef(0);
  const queue = useRef<Promise<unknown>>(Promise.resolve());
  const open = useRef<Question | null>(null);
  const visit = useRef(0);
  const cancelled = useRef(0);
  const cameFrom = useRef<HTMLElement | null>(null);

  const ask = useCallback((next: Question | null, by?: Erase) => {
    const was = open.current;
    open.current = next;
    setQuestion(next);
    if (!was) return;
    setDropped((times) => times + 1);
    if (was.work !== by) was.work.dropped?.();
  }, []);

  const close = useCallback(() => {
    setSaid(null);
    ask(null);
  }, [ask]);

  const drop = useCallback(() => {
    cancelled.current += 1;
    close();
  }, [close]);

  const weigh = useCallback(
    (work: Erase, granted: number | null, from?: HTMLElement | null) => {
      const here = visit.current;
      const standing = cancelled.current;
      setSaid(null);
      if (waiting.current === 0) latest.current = now.current;
      waiting.current += 1;
      queue.current = queue.current
        .then(async () => {
          const taking = await work.count();
          if (granted !== null && standing !== cancelled.current) return;
          const fine =
            granted === null ? taking.extra === 0 && !work.always : taking.items <= granted;
          if (taking.extra === 0 && work.nothing) {
            ask(null, work);
            setSaid(work.nothing);
          } else if (fine) {
            if (granted !== null || open.current?.work.origin === work.origin) ask(null, work);
            await work.apply();
          } else if (here === visit.current) {
            if (from !== undefined) cameFrom.current = from;
            ask({ work, taking }, work);
          } else {
            setDropped((times) => times + 1);
            work.dropped?.();
          }
        })
        .catch((why) => {
          ask(null, work);
          work.dropped?.();
          setSaid(wentWrong("failedWeigh", why));
        })
        .finally(() => {
          waiting.current -= 1;
        });
    },
    [ask],
  );

  const room = useMemo<Room>(() => {
    const propose = (work: Erase) => {
      const active = document.activeElement;
      const held = active instanceof HTMLElement && active !== document.body;
      weigh(work, null, held ? active : null);
    };
    return {
      asked: question?.work.origin ?? null,
      dropped,
      proposed: <T,>(origin: string) =>
        question?.work.origin === origin ? (question.work.shows as T | undefined) : undefined,
      change: ({ edit, count, ...asked }) => {
        const next = () => (latest.current ? edit(latest.current) : {});
        propose({
          ...asked,
          count: () => count(next()),
          apply: () => {
            const settled = next();
            if (latest.current) latest.current = { ...latest.current, ...settled };
            return write.current(settled);
          },
        });
      },
      erase: propose,
      tell: setSaid,
      cancel: () => {
        visit.current += 1;
        drop();
      },
    };
  }, [question, dropped, weigh, drop]);

  // biome-ignore lint/correctness/useExhaustiveDependencies: leaving a section answers its question with a no
  useEffect(
    () => () => {
      visit.current += 1;
      close();
    },
    [section, close],
  );

  const shown = question !== null || said !== null;
  useEffect(() => {
    if (!shown) return;
    const escaped = (event: KeyboardEvent) => {
      if (event.key === "Escape") drop();
    };
    window.addEventListener("keydown", escaped);
    return () => window.removeEventListener("keydown", escaped);
  }, [shown, drop]);

  useEffect(() => {
    if (question) return;
    const lost = !document.activeElement || document.activeElement === document.body;
    if (lost && cameFrom.current?.isConnected) cameFrom.current.focus();
    cameFrom.current = null;
  }, [question]);

  return (
    <Erasing.Provider value={room}>
      {children}
      {question && (
        <Bar
          key={`${question.work.origin}-${question.taking.items}`}
          question={question}
          confirm={() => weigh(question.work, question.taking.items)}
          cancel={drop}
          cameFrom={cameFrom}
        />
      )}
      {said && (
        <div className="foot" role="alert">
          <Warn />
          <span>{said}</span>
          <button
            type="button"
            className="chip-tool"
            aria-label={t("chromeClose")}
            onClick={() => setSaid(null)}
          >
            <Cross />
          </button>
        </div>
      )}
    </Erasing.Provider>
  );
}

export function takes({ items: count, bytes }: Taking): string {
  const size = sizeSaid(bytes);
  return size ? t("rulesTakes", { count, size }) : t("rulesTakesBare", { count });
}

function Bar({
  question: { work, taking },
  confirm,
  cancel,
  cameFrom,
}: {
  question: Question;
  confirm: () => void;
  cancel: () => void;
  cameFrom: RefObject<HTMLElement | null>;
}) {
  const named = useId();
  const yes = useRef<HTMLButtonElement>(null);
  const no = useRef<HTMLButtonElement>(null);
  const answered = useRef(false);
  const button = work.from === "button";

  useEffect(() => {
    const lost = !document.activeElement || document.activeElement === document.body;
    if (button || lost) no.current?.focus();
    document.querySelector(".hot")?.scrollIntoView({ block: "nearest" });
  }, [button]);

  // the bar is last in the page, so Tab jumps to it from what asked and Shift+Tab goes back there
  useEffect(() => {
    const jump = (event: KeyboardEvent) => {
      if (event.key !== "Tab" || event.defaultPrevented) return;
      const [from, to] = event.shiftKey
        ? [yes.current, cameFrom.current]
        : [cameFrom.current, yes.current];
      if (!to?.isConnected || document.activeElement !== from) return;
      event.preventDefault();
      to.focus();
    };
    window.addEventListener("keydown", jump);
    return () => window.removeEventListener("keydown", jump);
  }, [cameFrom]);

  return (
    <div
      className="foot"
      {...(button ? { role: "alertdialog", "aria-labelledby": named } : { role: "alert" })}
    >
      <Warn />
      <span id={named}>{(work.says ?? takes)(taking)}</span>
      <button
        type="button"
        className="grave"
        ref={yes}
        onClick={() => {
          if (answered.current) return;
          answered.current = true;
          confirm();
        }}
      >
        {work.does ?? t("rulesApply")}
      </button>
      <button type="button" className="mild" ref={no} onClick={cancel}>
        {t("rulesCancel")}
      </button>
    </div>
  );
}
