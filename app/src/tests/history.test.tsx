import { invoke } from "@tauri-apps/api/core";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Kept } from "../core";
import { adopt } from "../locales";
import History from "../ui/History";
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

const calls = (what: string) => vi.mocked(invoke).mock.calls.filter(([one]) => one === what);
const counted = () =>
  calls("would_erase").map(([, args]) => (args as { proposal: unknown }).proposal);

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
const row = (control: HTMLElement) => control.closest(".line") as HTMLElement;
const bar = () => document.querySelector<HTMLElement>(".foot");

const real = vi.mocked(invoke).getMockImplementation() as (
  what: string,
  args?: unknown,
) => Promise<unknown>;

function answering(command: string, answer: () => Promise<unknown>) {
  vi.mocked(invoke).mockImplementation(((what: string, args?: unknown) =>
    what === command ? answer() : real(what, args)) as never);
}

beforeEach(() => {
  adopt("en");
  vi.mocked(invoke).mockClear();
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue(
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64)",
  );
});

afterEach(() => {
  vi.restoreAllMocks();
  vi.mocked(invoke).mockImplementation(real as never);
});

const LISTS = [
  {
    label: "Keep",
    kept: base,
    was: "720h",
    picked: "168h",
    proposal: { keeps: "168h" },
    written: { keeps: null, "keeps-days": 7 },
  },
  {
    label: "History size",
    kept: base,
    was: "5120",
    picked: "512",
    proposal: { "images-quota-mb": 512 },
    written: { "images-quota-mb": 512 },
  },
  {
    label: "Keep private items",
    kept: { ...base, "keeps-private-windows": true },
    was: "twelve-hours",
    picked: "until-closed",
    proposal: { "private-for": "until-closed" },
    written: { "private-for": "until-closed" },
  },
];

describe("a limit picked from a list", () => {
  it.each(LISTS)("asks before $label removes anything", async (one) => {
    asked.taking = { items: 6, bytes: 0 };
    const written = shown(one.kept);
    const list = screen.getByRole("combobox", { name: one.label });
    await userEvent.selectOptions(list, one.picked);
    expect(await screen.findByRole("alert")).toHaveTextContent("This removes 6 items right now");
    expect(counted()).toEqual([one.proposal]);
    expect(list).toHaveValue(one.picked);
    expect(row(list)).toHaveClass("hot");
    expect(written).not.toHaveBeenCalled();

    await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
    await settled();
    expect(list).toHaveValue(one.was);
    expect(row(list)).not.toHaveClass("hot");
    expect(written).not.toHaveBeenCalled();

    await userEvent.selectOptions(list, one.picked);
    await userEvent.click(await screen.findByRole("button", { name: "Remove and apply" }));
    await waitFor(() => expect(written).toHaveBeenCalledTimes(1));
    expect(written).toHaveBeenCalledWith(one.written);
    expect(list).toHaveValue(one.picked);
    expect(bar()).toBeNull();
  });

  it.each(LISTS)("saves $label without asking when nothing new would go", async (one) => {
    asked.taking = { items: 40, bytes: 0, extra: 0 };
    const written = shown(one.kept);
    await userEvent.selectOptions(screen.getByRole("combobox", { name: one.label }), one.picked);
    await waitFor(() => expect(written).toHaveBeenCalledWith(one.written));
    expect(bar()).toBeNull();
  });

  it.each([
    ["Keep", "Forever", { keeps: "forever" }, { keeps: null, "keeps-days": 0 }],
    ["History size", "No limit", { "images-quota-mb": 0 }, { "images-quota-mb": 0 }],
  ])("counts and saves %s set to %s as zero", async (label, said, proposal, saved) => {
    const written = shown();
    await userEvent.selectOptions(screen.getByRole("combobox", { name: label }), said);
    await waitFor(() => expect(written).toHaveBeenCalledWith(saved));
    expect(counted()).toEqual([proposal]);
  });
});

describe("turning private windows on", () => {
  const turnOn = async () => {
    await userEvent.click(screen.getByRole("switch", { name: /private windows/i }));
    await userEvent.click(screen.getByRole("button", { name: "Keep private copies" }));
  };

  it("asks what it would remove too, and writes nothing on cancel", async () => {
    asked.taking = { items: 2, bytes: 0 };
    const written = shown();
    await turnOn();
    const question = await screen.findByRole("alertdialog");
    expect(question).toHaveTextContent("This removes 2 items right now");
    expect(counted()).toEqual([{ "private-for": "until-closed" }]);
    const knob = screen.getByRole("switch", { name: /private windows/i });
    expect(row(knob)).toHaveClass("hot");
    await userEvent.click(within(question).getByRole("button", { name: "Cancel" }));
    await settled();
    expect(knob).toHaveAttribute("aria-checked", "false");
    expect(written).not.toHaveBeenCalled();

    await turnOn();
    await userEvent.click(await screen.findByRole("button", { name: "Remove and apply" }));
    await waitFor(() =>
      expect(written).toHaveBeenCalledWith({
        "keeps-private-windows": true,
        "private-for": "until-closed",
      }),
    );
  });
});

const openPeriod = () => userEvent.click(screen.getByRole("button", { name: "Delete…" }));

describe("deleting what was copied", () => {
  it("asks with the figures, empties only after Delete and writes no setting", async () => {
    asked.taking = { items: 12, bytes: 3 * 1024 * 1024 };
    const written = shown();
    await openPeriod();
    const question = await screen.findByRole("alertdialog");
    expect(question).toHaveTextContent("This removes 12 items (3 MB) right now");
    expect(counted()).toEqual([{ span: "hour" }]);
    await userEvent.click(within(question).getByRole("button", { name: "Cancel" }));
    await settled();
    expect(calls("empty")).toHaveLength(0);

    await openPeriod();
    await userEvent.click(await screen.findByRole("button", { name: "Delete" }));
    await waitFor(() => expect(calls("empty")).toHaveLength(1));
    expect(calls("empty")[0]?.[1]).toEqual({ span: "hour" });
    expect(written).not.toHaveBeenCalled();
  });

  it("says there is nothing to delete and deletes nothing", async () => {
    asked.taking = { items: 4, bytes: 0, extra: 0 };
    shown();
    await openPeriod();
    expect(
      await screen.findByText("There is nothing to delete. What you pinned stays"),
    ).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Delete" })).toBeNull();
    expect(calls("empty")).toHaveLength(0);
  });

  it("takes the question back when the period changes", async () => {
    asked.taking = { items: 4, bytes: 0 };
    shown();
    await openPeriod();
    await screen.findByRole("alertdialog");
    await userEvent.selectOptions(screen.getByRole("combobox", { name: "What to delete" }), "all");
    expect(bar()).toBeNull();
    expect(calls("empty")).toHaveLength(0);
  });

  it("tells in the bar that emptying failed", async () => {
    asked.taking = { items: 4, bytes: 0 };
    answering("empty", () => Promise.reject(new Error("locked")));
    vi.spyOn(console, "error").mockImplementation(() => {});
    shown();
    await openPeriod();
    await userEvent.click(await screen.findByRole("button", { name: "Delete" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("The history could not be emptied");
    expect(bar()).toContainElement(screen.getByRole("alert").querySelector("span"));
    expect(screen.queryByText("Done, what you copied in that time is gone")).toBeNull();
  });
});

describe("while what was copied is being deleted", () => {
  const button = () => screen.getByRole("button", { name: "Delete…" });
  const status = () => within(row(button())).getByRole("status");
  const chooses = () => screen.getByRole("combobox", { name: "What to delete" });

  function unanswered() {
    const answer = { resolve: () => {}, reject: (_why: Error) => {} };
    answering(
      "empty",
      () =>
        new Promise<void>((resolve, reject) => {
          answer.resolve = resolve;
          answer.reject = reject;
        }),
    );
    return answer;
  }

  const confirm = async () => {
    await openPeriod();
    await userEvent.click(await screen.findByRole("button", { name: "Delete" }));
    await waitFor(() => expect(calls("empty")).toHaveLength(1));
  };

  beforeEach(() => {
    asked.taking = { items: 4, bytes: 0 };
  });

  it("says it is deleting and says done only once the panel answers", async () => {
    const answer = unanswered();
    shown();
    await confirm();
    expect(status()).toHaveTextContent("Deleting what you copied…");
    expect(screen.queryByText(/^Done, /)).toBeNull();
    expect(button()).toHaveAttribute("aria-disabled", "true");
    const asks = counted().length;
    await userEvent.click(button());
    await settled();
    expect(bar()).toBeNull();
    expect(counted()).toHaveLength(asks);
    expect(calls("empty")).toHaveLength(1);

    const said = status();
    answer.resolve();
    await waitFor(() =>
      expect(said).toHaveTextContent(
        "Done, what you copied in that time is gone. What you pinned stays",
      ),
    );
    expect(status()).toBe(said);
    expect(button()).not.toHaveAttribute("aria-disabled");
  });

  it("never says done when the deleting fails", async () => {
    const answer = unanswered();
    vi.spyOn(console, "error").mockImplementation(() => {});
    shown();
    await confirm();
    answer.reject(new Error("locked"));
    expect(await screen.findByRole("alert")).toHaveTextContent("The history could not be emptied");
    expect(status()).toBeEmptyDOMElement();
    expect(screen.queryByText(/^Done, /)).toBeNull();
    expect(button()).not.toHaveAttribute("aria-disabled");
  });

  it("still takes another change meanwhile", async () => {
    unanswered();
    const written = shown();
    await confirm();
    asked.taking = { items: 40, bytes: 0, extra: 0 };
    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Keep" }), "168h");
    await waitFor(() => expect(written).toHaveBeenCalledWith({ keeps: null, "keeps-days": 7 }));
  });

  it("leaves another question open when the deleting fails late", async () => {
    const answer = unanswered();
    vi.spyOn(console, "error").mockImplementation(() => {});
    const written = shown();
    await confirm();
    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Keep" }), "168h");
    const apply = await screen.findByRole("button", { name: "Remove and apply" });
    answer.reject(new Error("locked"));
    const failed = await screen.findByText(/^The history could not be emptied/);
    expect(apply).toBeInTheDocument();
    const said = failed.closest<HTMLElement>(".foot") as HTMLElement;
    await userEvent.click(within(said).getByRole("button"));
    expect(failed).not.toBeInTheDocument();
    expect(apply).toBeInTheDocument();
    await userEvent.click(apply);
    await waitFor(() => expect(written).toHaveBeenCalledWith({ keeps: null, "keeps-days": 7 }));
  });

  it("keeps saying it when the period changes", async () => {
    unanswered();
    shown();
    await confirm();
    await userEvent.selectOptions(chooses(), "month");
    expect(status()).toHaveTextContent("Deleting what you copied…");
  });

  it("says all that was copied is gone after deleting everything", async () => {
    const answer = unanswered();
    shown();
    await userEvent.selectOptions(chooses(), "all");
    await confirm();
    answer.resolve();
    await waitFor(() =>
      expect(status()).toHaveTextContent("Done, what you copied is gone. What you pinned stays"),
    );
  });
});

describe("the bin of a kind", () => {
  const holding = () => {
    asked.held = [{ kind: "ip", app: null, items: 12, bytes: 3 * 1024 * 1024 }];
  };
  const bin = () => screen.getByRole("button", { name: "Borrar IP ahora" });
  const ready = async () => {
    await waitFor(() => expect(bin()).toBeEnabled());
    await userEvent.click(bin());
  };

  beforeEach(() => adopt("es"));

  it("is disabled for a kind with no items", async () => {
    holding();
    shown();
    await waitFor(() => expect(bin()).toBeEnabled());
    expect(screen.getByRole("button", { name: "Borrar Texto ahora" })).toBeDisabled();
  });

  it("asks by name, and empties the kind only after Borrar without writing settings", async () => {
    holding();
    asked.taking = { items: 12, bytes: 3 * 1024 * 1024 };
    const written = shown();
    await ready();
    const question = await screen.findByRole("alertdialog");
    expect(question).toHaveTextContent(
      "Esto borra 12 elementos de IP (3 MB) ahora mismo. No se puede deshacer",
    );
    expect(counted()).toEqual([{ kind: "ip" }]);
    expect(bin().closest("tr")).toHaveClass("hot");
    await userEvent.click(within(question).getByRole("button", { name: "Cancelar" }));
    await settled();
    expect(calls("empty_kind")).toHaveLength(0);

    await userEvent.click(bin());
    await userEvent.click(await screen.findByRole("button", { name: "Borrar" }));
    await waitFor(() => expect(calls("empty_kind")).toHaveLength(1));
    expect(calls("empty_kind")[0]?.[1]).toEqual({ kind: "ip" });
    expect(written).not.toHaveBeenCalled();
    expect(calls("keep")).toHaveLength(0);
  });

  it("leaves out a size that rounds to nothing", async () => {
    holding();
    asked.taking = { items: 1, bytes: 90 };
    shown();
    await ready();
    expect(await screen.findByRole("alertdialog")).toHaveTextContent(
      "Esto borra 1 elemento de IP ahora mismo. No se puede deshacer",
    );
  });

  it("says there is nothing to delete and calls nothing", async () => {
    holding();
    asked.taking = { items: 12, bytes: 0, extra: 0 };
    shown();
    await ready();
    expect(
      await screen.findByText("No hay nada que borrar. Lo anclado se queda"),
    ).toBeInTheDocument();
    expect(calls("empty_kind")).toHaveLength(0);
  });

  it("takes another question while the panel has not answered", async () => {
    holding();
    asked.taking = { items: 12, bytes: 0 };
    answering("empty_kind", () => new Promise(() => {}));
    shown();
    await ready();
    await userEvent.click(await screen.findByRole("button", { name: "Borrar" }));
    await waitFor(() => expect(calls("empty_kind")).toHaveLength(1));
    await userEvent.click(screen.getByRole("button", { name: "Borrar…" }));
    expect(await screen.findByRole("alertdialog")).toBeInTheDocument();
    expect(counted().at(-1)).toEqual({ span: "hour" });
  });

  it("tells in the bar that emptying the kind failed", async () => {
    holding();
    asked.taking = { items: 12, bytes: 0 };
    answering("empty_kind", () => Promise.reject(new Error("locked")));
    vi.spyOn(console, "error").mockImplementation(() => {});
    shown();
    await ready();
    await userEvent.click(await screen.findByRole("button", { name: "Borrar" }));
    await waitFor(() => expect(bar()).toHaveTextContent("No se pudo vaciar el historial"));
  });
});
