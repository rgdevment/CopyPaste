import { type ReactNode, useState } from "react";
import type { Kept } from "../core";
import EraseRoom from "../ui/Erasing";

type Change = (what: Partial<Kept>) => Promise<void> | void;

export function inRoom(kept: Kept, change: Change, node: ReactNode) {
  return (
    <EraseRoom kept={kept} change={change}>
      <main>{node}</main>
    </EraseRoom>
  );
}

export function Living({
  first,
  written,
  children,
}: {
  first: Kept;
  written: (what: Partial<Kept>) => Promise<void> | void;
  children: (kept: Kept, change: Change) => ReactNode;
}) {
  const [kept, setKept] = useState(first);
  const change = (what: Partial<Kept>) => {
    setKept((was) => ({ ...was, ...what }));
    return written(what);
  };
  return inRoom(kept, change, children(kept, change));
}
