import { useEffect, useId, useRef, useState } from "react";
import {
  chipOf,
  type Kept,
  type Matches,
  sameChip,
  TAG_HOWS,
  type TagHow,
  type TagRule,
  tagKept,
  tagMatches,
  tagRuled,
  tagRuleOf,
  tagUnruled,
} from "../core";
import { currentLanguage, type Said, t } from "../locales";
import { Segments, wentWrong } from "./Bits";

const HOW_SAID = {
  contains: "tagRuleContains",
  regex: "tagRuleRegex",
} as const satisfies Record<TagHow, Said>;

const HOW_WHY = {
  contains: "tagRuleContainsWhy",
  regex: "tagRuleRegexWhy",
} as const satisfies Record<TagHow, Said>;

const UNREAD_SAID: Record<string, Said> = {
  broken: "tagRuleBroken",
  "looks-around": "tagRuleLooksAround",
  "refers-back": "tagRuleRefersBack",
  "too-big": "tagRuleTooBig",
};

const EXAMPLES: Record<TagHow, () => string> = {
  contains: () => t("tagRuleExample"),
  regex: () => "FAC-\\d{4,}",
};

const TEXT_ROOM = 1000;

const A_PAUSE_MS = 250;

const counted = (count: number) => count.toLocaleString(currentLanguage());

export function TagRuleSaid({ rule, unread }: { rule?: TagRule; unread: boolean }) {
  if (!rule) return <small>{t("tagRuleByHand")}</small>;
  return (
    <small>
      {t(rule.how === "regex" ? "tagRuleFits" : "tagRuleHolds")} <code>{rule.text}</code>
      {unread && <em>{t("tagRuleUnread")}</em>}
    </small>
  );
}

type Answer = { how: TagHow; text: string; found?: Matches; unread?: string };

function useMatches(how: TagHow, text: string): Answer | null {
  const [answer, setAnswer] = useState<Answer | null>(null);
  useEffect(() => {
    if (!text) return;
    let live = true;
    const land = (one: Answer) => live && setAnswer(one);
    const asking = setTimeout(() => {
      tagMatches(how, text)
        .then((found) => land({ how, text, found }))
        .catch((why) => land({ how, text, unread: String(why) }));
    }, A_PAUSE_MS);
    return () => {
      live = false;
      clearTimeout(asking);
    };
  }, [how, text]);
  return text && answer?.how === how && answer.text === text ? answer : null;
}

function matchesSaid(text: string, answer: Answer | null): string {
  if (!text) return t("tagRuleEmpty");
  if (!answer) return t("tagRuleCounting");
  if (!answer.found) return t(UNREAD_SAID[answer.unread ?? ""] ?? "tagRuleUncounted");
  const { items, of } = answer.found;
  const all = items > 0 && items === of;
  return t(all ? "tagRuleAll" : "tagRuleMatches", {
    count: of,
    found: counted(items),
    total: counted(of),
  });
}

export default function TagRuleEditor({
  chip,
  kept,
  change,
  tagged,
  close,
}: {
  chip: string;
  kept: Kept;
  change: (what: Partial<Kept>) => Promise<void> | void;
  tagged: () => void;
  close: () => void;
}) {
  const had = tagRuleOf(kept, chip);
  const [how, setHow] = useState<TagHow>(TAG_HOWS.find((one) => one === had?.how) ?? "contains");
  const [typed, setTyped] = useState(had?.text ?? "");
  const [past, setPast] = useState(true);
  const [working, setWorking] = useState(false);
  const [trouble, setTrouble] = useState<string | null>(null);
  const form = useRef<HTMLFormElement>(null);
  const field = useRef<HTMLInputElement>(null);
  const named = useId();
  const text = typed.trim();
  const answer = useMatches(how, text);
  const wrong = answer !== null && !answer.found;

  useEffect(() => field.current?.focus(), []);

  useEffect(() => {
    const shown = form.current;
    const leave = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !working) close();
    };
    shown?.addEventListener("keydown", leave);
    return () => shown?.removeEventListener("keydown", leave);
  }, [working, close]);

  const save = async () => {
    const rule = { tag: chip.replace(/^#/, ""), how, text };
    setWorking(true);
    setTrouble(null);
    const own = kept["own-tags"] ?? [];
    await change({
      "tag-rules": tagRuled(kept, rule),
      "own-tags": own.some((one) => sameChip(chipOf(one), chip)) ? own : [...own, rule.tag],
    });
    try {
      if (past) await tagKept(rule);
      tagged();
      close();
    } catch (why) {
      setTrouble(wentWrong("failedTag", why));
      setWorking(false);
    }
  };

  const drop = async () => {
    await change({ "tag-rules": tagUnruled(kept, chip) });
    tagged();
    close();
  };

  return (
    <form
      ref={form}
      className="tag-rule"
      onSubmit={(event) => {
        event.preventDefault();
        if (answer?.found && !working) void save();
      }}
    >
      <div className="tag-rule-how">
        <b>{t("tagRuleWhen")}</b>
        <Segments
          name={`${named}-how`}
          says={t("tagRuleHow")}
          all={TAG_HOWS}
          chosen={how}
          label={(one) => t(HOW_SAID[one])}
          pick={setHow}
        />
      </div>
      <input
        ref={field}
        type="text"
        className="field"
        spellCheck={false}
        autoComplete="off"
        maxLength={TEXT_ROOM}
        aria-label={t("tagRuleText")}
        aria-invalid={wrong}
        aria-describedby={`${named}-why ${named}-said`}
        placeholder={EXAMPLES[how]()}
        value={typed}
        onChange={(event) => setTyped(event.target.value)}
      />
      <div id={`${named}-why`} className="tag-rule-said">
        {t(HOW_WHY[how])}
      </div>
      <div
        id={`${named}-said`}
        role="status"
        className={wrong ? "tag-rule-said wrong" : "tag-rule-said"}
      >
        {matchesSaid(text, answer)}
      </div>
      <label className="tag-rule-past">
        <input type="checkbox" checked={past} onChange={() => setPast(!past)} />
        {t("tagRulePast")}
      </label>
      {trouble && (
        <div className="alarm" role="alert">
          {trouble}
        </div>
      )}
      <div className="tag-rule-does">
        {had && (
          <button type="button" className="grave" disabled={working} onClick={() => void drop()}>
            {t("tagRuleDrop")}
          </button>
        )}
        <button type="button" className="mild" disabled={working} onClick={close}>
          {t("tagRuleCancel")}
        </button>
        <button type="submit" className="strong" disabled={!answer?.found || working}>
          {t(working ? "tagRuleSaving" : "tagRuleSave")}
        </button>
      </div>
    </form>
  );
}
