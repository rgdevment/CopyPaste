import { invoke } from "@tauri-apps/api/core";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { KEEP_PRESETS, type Kept, keepingAll, keepOfAll } from "../core";
import { adopt } from "../locales";
import History from "../ui/History";
import { spanSaid } from "../ui/KeepRules";
import { Living } from "./room";
import { scene as asked } from "./setup";

const base: Kept = {
  locale: "en",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 5120,
};

const WHY =
  "Every time the computer restarts, all you copied is deleted, except what you pinned and the kinds or apps with their own time";
const FAST = "Windows fast startup";
const WINDOWS = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";
const MAC = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";

const counted = () =>
  vi
    .mocked(invoke)
    .mock.calls.filter(([one]) => one === "would_erase")
    .map(([, args]) => (args as { proposal: unknown }).proposal);

function shown(first: Kept = base) {
  const written = vi.fn();
  render(
    <Living first={first} written={written}>
      {(kept, change) => <History kept={kept} change={change} />}
    </Living>,
  );
  return written;
}

const settled = () => new Promise((done) => setTimeout(done, 50));
const list = () => screen.getByRole("combobox", { name: "Keep" });
const line = () => list().closest(".line") as HTMLElement;
const values = (select: Element) =>
  [...select.querySelectorAll("option")].map((option) => option.value);

async function other(amount: string, unit: string) {
  await userEvent.selectOptions(list(), "custom");
  const field = within(line()).getByRole("spinbutton", { name: "How many" });
  await userEvent.clear(field);
  await userEvent.type(field, amount);
  await userEvent.selectOptions(within(line()).getByRole("combobox", { name: "Unit" }), unit);
  await userEvent.click(within(line()).getByRole("button", { name: "Set" }));
}

const windows = (agent = WINDOWS) => vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agent);

beforeEach(() => {
  adopt("en");
  vi.mocked(invoke).mockClear();
  windows();
});

afterEach(() => {
  vi.restoreAllMocks();
});

describe("the time of the whole history", () => {
  it.each([...KEEP_PRESETS, "36h", "48h", "25h"])("comes back as it was said: %s", (keep) => {
    expect(keepOfAll({ ...base, ...keepingAll(keep) })).toBe(keep);
  });

  it("writes the hours only when days cannot say them", () => {
    expect(keepingAll("36h")).toEqual({ keeps: "36h", "keeps-days": 2 });
    expect(keepingAll("48h")).toEqual({ keeps: null, "keeps-days": 2 });
    expect(keepingAll("1h")).toEqual({ keeps: "1h", "keeps-days": 1 });
    expect(keepingAll("restart")).toEqual({ keeps: "restart", "keeps-days": 0 });
    expect(keepingAll("forever")).toEqual({ keeps: null, "keeps-days": 0 });
  });

  it("takes the old hours away when the new time is whole days", async () => {
    const written = shown({ ...base, keeps: "36h", "keeps-days": 2 });
    expect(list()).toHaveValue("36h");
    await other("2", "days");
    await waitFor(() => expect(written).toHaveBeenCalledWith({ keeps: null, "keeps-days": 2 }));
    expect(list()).toHaveValue("48h");
  });

  it("takes 36 hours typed under Other", async () => {
    const written = shown();
    await other("36", "hours");
    await waitFor(() => expect(written).toHaveBeenCalledWith({ keeps: "36h", "keeps-days": 2 }));
    expect(counted()).toEqual([{ keeps: "36h" }]);
    expect(list()).toHaveValue("36h");
  });

  it.each([
    ["720h", "Older items are deleted automatically"],
    ["restart", WHY],
  ])("is read out with what it means: %s", (keep, why) => {
    shown({ ...base, ...keepingAll(keep) });
    expect(list()).toHaveAccessibleDescription(expect.stringContaining(why));
  });

  it("offers what a kind offers, except being like the history", () => {
    shown();
    const kind = document.querySelectorAll("select.keep-span")[1];
    expect(values(kind)).toContain("history");
    expect(values(list())).toEqual(values(kind).filter((one) => one !== "history"));
  });

  it.each([
    ["36h", 2, "Like the history (36 hours)"],
    ["restart", 0, "Like the history (until restart)"],
    [null, 7, "Like the history (1 week)"],
    [null, 0, "Like the history (Forever)"],
  ])("is what the kinds are like: %s and %s days", (keeps, days, said) => {
    const kept = { ...base, keeps, "keeps-days": days };
    expect(spanSaid("history", kept)).toBe(said);
    shown(kept);
    expect(screen.getAllByRole("option", { name: said }).length).toBeGreaterThan(0);
  });

  it("says it shortly in Spanish when it is a restart", () => {
    adopt("es");
    expect(spanSaid("history", { ...base, ...keepingAll("restart") })).toBe(
      "Como el historial (al reiniciar)",
    );
  });
});

describe("clearing at every restart", () => {
  it.each([
    ["nothing to take", { items: 0, bytes: 0, extra: 0 }, null],
    ["items to take", { items: 6, bytes: 0, extra: 6 }, "This removes 6 items right now"],
  ])("always asks, with %s", async (_, taking, figures) => {
    asked.taking = taking;
    const written = shown();
    await userEvent.selectOptions(list(), "restart");
    const question = await screen.findByRole("alert");
    expect(question).toHaveTextContent(WHY);
    if (figures) expect(question).toHaveTextContent(figures);
    else expect(question).not.toHaveTextContent("This removes");
    expect(counted()).toEqual([{ keeps: "restart" }]);
    expect(written).not.toHaveBeenCalled();

    await userEvent.click(within(question).getByRole("button", { name: "Cancel" }));
    await settled();
    expect(list()).toHaveValue("720h");
    expect(written).not.toHaveBeenCalled();
    expect(screen.queryByRole("alert")).toBeNull();

    await userEvent.selectOptions(list(), "restart");
    await userEvent.click(await screen.findByRole("button", { name: "Clear at every restart" }));
    await waitFor(() => expect(written).toHaveBeenCalledTimes(1));
    expect(written).toHaveBeenCalledWith({ keeps: "restart", "keeps-days": 0 });
    expect(list()).toHaveValue("restart");
  });

  it.each([
    ["Windows", WINDOWS, true],
    ["macOS", MAC, false],
  ])("stays explained on the line on %s", (_, agent, fast) => {
    windows(agent);
    shown({ ...base, ...keepingAll("restart") });
    expect(line()).toHaveTextContent(WHY);
    expect(line().textContent?.includes(FAST)).toBe(fast);
  });
});
