import { Children, cloneElement, isValidElement, type ReactNode, useId } from "react";
import { t } from "../locales";

export function wentWrong(
  key:
    | "failedLook"
    | "failedOut"
    | "failedIn"
    | "failedCross"
    | "failedDrop"
    | "failedEmpty"
    | "failedMove"
    | "failedWeigh"
    | "failedTag",
  why: unknown,
): string {
  console.error(key, why);
  return `${t(key)} · ${t("inTheLog")}`;
}

export function asProse(parts: string[]): string {
  return parts
    .map((one) => one.trim())
    .filter((one) => one.length > 0)
    .map((one) => (/[.!?:。！？：]$/.test(one) ? one : `${one}${t("sentenceEnd")}`))
    .join(t("sentenceGap"));
}

export function whileBusy(busy: boolean, onClick: () => void) {
  return { "aria-disabled": busy || undefined, onClick: busy ? undefined : onClick };
}

export function focusLost(): boolean {
  return !document.activeElement || document.activeElement === document.body;
}

export function besideRow(button: HTMLElement): HTMLElement | null {
  const row = button.closest("li");
  const near =
    row?.nextElementSibling ??
    row?.previousElementSibling ??
    row?.parentElement?.nextElementSibling;
  return near?.querySelector<HTMLElement>("input, select, button") ?? null;
}

export function Band({ says, named }: { says: string; named?: string }) {
  return (
    <h2 className="band" id={named}>
      {says}
    </h2>
  );
}

export function Card({
  says,
  note,
  children,
}: {
  says: string;
  note?: ReactNode;
  children: ReactNode;
}) {
  const named = useId();
  return (
    <section aria-labelledby={named} aria-describedby={note ? `${named}-note` : undefined}>
      <Band says={says} named={named} />
      <div className="card">{children}</div>
      {note && (
        <p className="note" id={`${named}-note`}>
          {note}
        </p>
      )}
    </section>
  );
}

export function Line({
  says,
  why,
  told,
  more,
  stacked,
  hot,
  children,
}: {
  says: string;
  why?: ReactNode;
  told?: boolean;
  more?: ReactNode;
  stacked?: boolean;
  hot?: string;
  children?: ReactNode;
}) {
  const named = `why-${says.replace(/[^\p{L}\p{N}]+/gu, "-").toLowerCase()}`;
  const knob = useId();
  const turns = Children.toArray(children).some((one) => isValidElement(one) && one.type === Knob);
  const words = (
    <>
      <b>{says}</b>
      {why && (
        <span id={named} role={told ? "status" : undefined}>
          {why}
        </span>
      )}
    </>
  );
  return (
    <div className={`${stacked ? "line stacked" : "line"}${hot ?? ""}`}>
      <div className="what">
        {turns ? <label htmlFor={knob}>{words}</label> : words}
        {more}
      </div>
      {children && (
        <div className="does">
          <Told named={why ? named : undefined} knob={knob}>
            {children}
          </Told>
        </div>
      )}
    </div>
  );
}

function Told({ named, knob, children }: { named?: string; knob: string; children: ReactNode }) {
  return (
    <>
      {Children.map(children, (one) => {
        if (!isValidElement<{ id?: string; "aria-describedby"?: string }>(one)) return one;
        return cloneElement(one, {
          ...(named && { "aria-describedby": named }),
          ...(one.type === Knob && { id: knob }),
        });
      })}
    </>
  );
}

export function Knob({
  on,
  says,
  asleep,
  busy = false,
  onPress,
  id,
  "aria-describedby": described,
}: {
  on: boolean;
  says: string;
  asleep?: boolean;
  busy?: boolean;
  onPress: () => void;
  id?: string;
  "aria-describedby"?: string;
}) {
  return (
    <button
      type="button"
      id={id}
      className="knob"
      role="switch"
      aria-checked={on}
      aria-label={says}
      aria-describedby={described}
      disabled={asleep}
      {...whileBusy(busy, onPress)}
    />
  );
}

export function Segments<T extends string>({
  name,
  says,
  all,
  chosen,
  label,
  pick,
}: {
  name: string;
  says: string;
  all: T[];
  chosen: T;
  label: (one: T) => string;
  pick: (one: T) => void;
}) {
  return (
    <div className="segments" role="radiogroup" aria-label={says}>
      {all.map((one) => (
        <label key={one} className={one === chosen ? "segment on" : "segment"}>
          <input
            type="radio"
            name={name}
            value={one}
            checked={one === chosen}
            tabIndex={one === chosen ? 0 : -1}
            onChange={() => pick(one)}
          />
          {label(one)}
        </label>
      ))}
    </div>
  );
}
