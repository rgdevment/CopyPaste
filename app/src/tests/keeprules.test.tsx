import { readFileSync } from "node:fs";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  AT_MOST_HOURS,
  addingApp,
  hoursOf,
  type Kept,
  KINDS,
  keepingKind,
  keepOfKind,
  ruleTaken,
} from "../core";
import { adopt } from "../locales";
import KeepRules, { spanSaid } from "../ui/KeepRules";
import { scene as asked } from "./setup";

const base: Kept = {
  locale: "en",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 0,
};

const GB = 1024 ** 3;

const shown = (kept: Kept, change = vi.fn()) => {
  adopt("en");
  render(<KeepRules kept={kept} change={change} />);
  return change;
};

function Living({ first, written }: { first: Kept; written: unknown[] }) {
  const [kept, setKept] = useState(first);
  const change = (what: Partial<Kept>) => {
    written.push(what.rules);
    setKept((was) => ({ ...was, ...what }));
  };
  return <KeepRules kept={kept} change={change} />;
}

const living = (first: Kept) => {
  adopt("en");
  const written: unknown[] = [];
  render(<Living first={first} written={written} />);
  return written;
};

const newApp = () =>
  screen.getAllByPlaceholderText("App name, as the panel shows it").at(-1) as HTMLElement;

async function asksOf(name: string) {
  const { invoke } = await import("@tauri-apps/api/core");
  return vi.mocked(invoke).mock.calls.filter(([what]) => what === name);
}

afterEach(async () => {
  asked.held = [];
  asked.taking = { items: 0, bytes: 0 };
  const { invoke } = await import("@tauri-apps/api/core");
  vi.mocked(invoke).mockClear();
});

describe("what a kind keeps", () => {
  it("is like the history until a rule says otherwise", () => {
    expect(keepOfKind(base, "image")).toBe("history");
    const kept = {
      ...base,
      rules: [
        { kind: "image", keep: "72h" },
        { app: "ShareX", keep: "skip" },
      ],
    };
    expect(keepOfKind(kept, "image")).toBe("72h");
    expect(keepOfKind(kept, "text")).toBe("history");
  });

  it("drops the kind's rule when it goes back to the history and leaves app rules alone", () => {
    const kept = {
      ...base,
      rules: [
        { kind: "image", keep: "72h" },
        { app: "ShareX", kind: "image", keep: "1h" },
      ],
    };
    expect(keepingKind(kept, "image", "history")).toEqual([
      { app: "ShareX", kind: "image", keep: "1h" },
    ]);
    expect(keepingKind(kept, "image", "24h")).toEqual([
      { app: "ShareX", kind: "image", keep: "1h" },
      { kind: "image", keep: "24h" },
    ]);
  });

  it("reads hours only from what is written in hours", () => {
    expect(hoursOf("72h")).toBe(72);
    expect(hoursOf("forever")).toBeNull();
    expect(hoursOf("3d")).toBeNull();
  });

  it("says each span in the largest whole unit", () => {
    adopt("en");
    expect(spanSaid("168h", base)).toBe("1 week");
    expect(spanSaid("72h", base)).toBe("3 days");
    expect(spanSaid("5h", base)).toBe("5 hours");
    expect(spanSaid("history", base)).toBe("Like the history (30 days)");
    expect(spanSaid("history", { ...base, "keeps-days": 0 })).toBe("Like the history (Forever)");
    expect(spanSaid("restart", base)).toBe("Until the computer restarts");
  });
});

describe("an app that already has rules", () => {
  it("gets the next kind free, copying what the rule for any kind says", () => {
    const rules = [{ app: "ShareX", keep: "skip" }];
    expect(addingApp(rules, "sharex")).toEqual([
      { app: "ShareX", keep: "skip" },
      { app: "ShareX", kind: "text", keep: "skip" },
    ]);
  });

  it("is the same app whatever the shape of its last sigma", () => {
    expect(addingApp([{ app: "ΟΔΟΣ", keep: "skip" }], "οδοσ")).toEqual([
      { app: "ΟΔΟΣ", keep: "skip" },
      { app: "ΟΔΟΣ", kind: "text", keep: "skip" },
    ]);
  });

  it("gets the rule for any kind when it has only rules for kinds", () => {
    const rules = [{ app: "ShareX", kind: "image", keep: "1h" }];
    expect(addingApp(rules, " sharex ")).toEqual([
      { app: "ShareX", kind: "image", keep: "1h" },
      { app: "ShareX", keep: "history" },
    ]);
  });

  it("is added as typed when it has none, and refused when every kind is taken", () => {
    expect(addingApp([], "  Vivaldi ")).toEqual([{ app: "Vivaldi", keep: "history" }]);
    const every = [
      { app: "ShareX", keep: "24h" },
      ...KINDS.map((kind) => ({ app: "ShareX", kind, keep: "24h" })),
    ];
    expect(addingApp(every, "sharex")).toBeNull();
  });

  it("is taken at a pair of app and kind that another rule holds, whatever the case", () => {
    const one = { app: "ShareX", kind: "image", keep: "1h" };
    const two = { app: "ShareX", keep: "skip" };
    const rules = [one, two];
    expect(ruleTaken(rules, { app: "sharex", kind: "image", keep: "5h" }, two)).toBe(true);
    expect(ruleTaken(rules, { app: "sharex", kind: "image", keep: "5h" }, one)).toBe(false);
    expect(ruleTaken(rules, { app: " ShareX ", keep: "5h" }, one)).toBe(true);
    expect(ruleTaken(rules, { app: "ShareX", kind: "text", keep: "5h" }, one)).toBe(false);
    expect(ruleTaken(rules, { app: "Vivaldi", kind: "image", keep: "5h" }, one)).toBe(false);
    expect(
      ruleTaken([{ kind: "image", keep: "1h" }], { app: "", kind: "image", keep: "1h" }, one),
    ).toBe(false);
  });
});

describe("the keep rules in Settings", () => {
  it("lists only the kinds CoPanda saves, with what each holds", async () => {
    asked.held = [
      { kind: "image", app: "ShareX", items: 326, bytes: 1.8 * GB },
      { kind: "image", app: "Super Animal Royale", items: 250, bytes: 2 * GB },
    ];
    shown({ ...base, "skipped-kinds": ["token"] });
    expect(await screen.findByText("576 items · 3.8 GB")).toBeInTheDocument();
    expect(screen.getByLabelText("Keep Image")).toBeInTheDocument();
    expect(screen.queryByLabelText("Keep Token")).toBeNull();
  });

  it("saves a span that removes nothing at once", async () => {
    const change = shown(base);
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "72h");
    await waitFor(() =>
      expect(change).toHaveBeenCalledWith({ rules: [{ kind: "image", keep: "72h" }] }),
    );
  });

  it("asks before a span that removes items now, and saves nothing on cancel", async () => {
    asked.taking = { items: 690, bytes: 3.6 * GB };
    const change = shown(base);
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "24h");
    expect(
      await screen.findByText("This removes 690 items (3.6 GB) right now. It cannot be undone"),
    ).toBeInTheDocument();
    expect(change).not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(change).not.toHaveBeenCalled();
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "24h");
    await userEvent.click(await screen.findByRole("button", { name: "Remove and apply" }));
    expect(change).toHaveBeenCalledWith({ rules: [{ kind: "image", keep: "24h" }] });
  });

  it("holds the warning in view however far down the list was, and announces it", async () => {
    asked.taking = { items: 4, bytes: 0 };
    shown({ ...base, rules: [{ app: "ShareX", keep: "forever" }] });
    await userEvent.selectOptions(screen.getByLabelText("What to do with ShareX"), "1h");
    const warning = await screen.findByRole("alert");
    expect(warning).toHaveTextContent("This removes 4 items");
    expect(warning).toHaveClass("keep-said");
    const sheet = readFileSync("src/index.css", "utf8").replaceAll("\r\n", "\n");
    const held = sheet.slice(sheet.indexOf("\n.keep-said {"));
    expect(held.slice(0, held.indexOf("}"))).toContain("position: sticky");
  });

  it("keeps the answers together and lets a row fold when the window is narrow", async () => {
    asked.taking = { items: 4, bytes: 0 };
    shown({ ...base, rules: [{ app: "ShareX", keep: "forever" }] });
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "1h");
    const cancel = await screen.findByRole("button", { name: "Cancel" });
    const answers = cancel.closest(".keep-answers") as HTMLElement;
    expect(within(answers).getByRole("button", { name: "Remove and apply" })).toBeInTheDocument();
    await userEvent.selectOptions(screen.getByLabelText("What to do with ShareX"), "custom");
    const custom = screen.getByLabelText("How many").closest(".keep-custom") as HTMLElement;
    expect(within(custom).getByRole("button", { name: "Set" })).toBeInTheDocument();
    for (const label of ["Keep Image", "What to do with ShareX"]) {
      expect(screen.getByLabelText(label).closest("li")).toHaveClass("keep-row");
    }
    const sheet = readFileSync("src/index.css", "utf8").replaceAll("\r\n", "\n");
    const row = sheet.slice(sheet.indexOf("\n.keep-row {"));
    expect(row.slice(0, row.indexOf("}"))).toContain("flex-wrap: wrap");
  });

  it("sets another span in the unit chosen", async () => {
    const change = shown(base);
    await userEvent.selectOptions(screen.getByLabelText("Keep Video"), "custom");
    const amount = screen.getByLabelText("How many");
    await userEvent.clear(amount);
    await userEvent.type(amount, "2");
    await userEvent.selectOptions(screen.getByLabelText("Unit"), "weeks");
    await userEvent.click(screen.getByRole("button", { name: "Set" }));
    await waitFor(() =>
      expect(change).toHaveBeenCalledWith({ rules: [{ kind: "video", keep: "336h" }] }),
    );
  });

  it("adds an app rule that changes nothing until a span is picked", async () => {
    const change = shown(base);
    await userEvent.type(newApp(), "ShareX");
    await userEvent.click(screen.getByRole("button", { name: "+ Add" }));
    await waitFor(() =>
      expect(change).toHaveBeenCalledWith({ rules: [{ app: "ShareX", keep: "history" }] }),
    );
    expect((await asksOf("would_take")).at(-1)?.[1]).toEqual({
      rules: [{ app: "ShareX", keep: "history" }],
    });
  });

  it("adds the app with Enter, and does nothing while the field is empty", async () => {
    const change = shown(base);
    await userEvent.type(newApp(), "   {Enter}");
    expect(await asksOf("would_take")).toHaveLength(0);
    await userEvent.type(newApp(), "ShareX{Enter}");
    await waitFor(() =>
      expect(change).toHaveBeenCalledWith({ rules: [{ app: "ShareX", keep: "history" }] }),
    );
    expect(newApp()).toHaveValue("");
    expect(await asksOf("would_take")).toHaveLength(1);
  });

  it("changes, narrows and removes an app rule", async () => {
    const kept = {
      ...base,
      rules: [
        { app: "ShareX", keep: "history" },
        { kind: "image", keep: "72h" },
      ],
    };
    const change = shown(kept);
    await userEvent.selectOptions(screen.getByLabelText("What to do with ShareX"), "skip");
    await waitFor(() =>
      expect(change).toHaveBeenLastCalledWith({
        rules: [
          { app: "ShareX", keep: "skip" },
          { kind: "image", keep: "72h" },
        ],
      }),
    );
    await userEvent.selectOptions(screen.getByLabelText("Which kind from ShareX"), "image");
    await waitFor(() =>
      expect(change).toHaveBeenLastCalledWith({
        rules: [
          { app: "ShareX", kind: "image", keep: "history" },
          { kind: "image", keep: "72h" },
        ],
      }),
    );
    await userEvent.click(screen.getByRole("button", { name: "Remove the rule for ShareX" }));
    await waitFor(() =>
      expect(change).toHaveBeenLastCalledWith({ rules: [{ kind: "image", keep: "72h" }] }),
    );
  });

  it("adds a second rule for an app that already skips every kind", async () => {
    const kept = { ...base, rules: [{ app: "ShareX", keep: "skip" }] };
    const change = shown(kept);
    await userEvent.type(newApp(), "sharex");
    await userEvent.click(screen.getByRole("button", { name: "+ Add" }));
    await waitFor(() =>
      expect(change).toHaveBeenCalledWith({
        rules: [
          { app: "ShareX", keep: "skip" },
          { app: "ShareX", kind: "text", keep: "skip" },
        ],
      }),
    );
  });

  it("gives an app that has only a rule for a kind the rule for any kind", async () => {
    const kept = { ...base, rules: [{ app: "ShareX", kind: "image", keep: "1h" }] };
    const change = shown(kept);
    await userEvent.type(newApp(), "sharex");
    await userEvent.click(screen.getByRole("button", { name: "+ Add" }));
    await waitFor(() =>
      expect(change).toHaveBeenCalledWith({
        rules: [
          { app: "ShareX", kind: "image", keep: "1h" },
          { app: "ShareX", keep: "history" },
        ],
      }),
    );
  });

  it("changes nothing and says so when every kind of the app has its rule", async () => {
    const rules = [
      { app: "ShareX", keep: "24h" },
      ...KINDS.map((kind) => ({ app: "ShareX", kind, keep: "24h" })),
    ];
    const change = shown({ ...base, rules });
    await userEvent.type(newApp(), "ShareX");
    await userEvent.click(screen.getByRole("button", { name: "+ Add" }));
    expect(await screen.findByText("ShareX already has that rule")).toBeInTheDocument();
    expect(change).not.toHaveBeenCalled();
    expect(await asksOf("would_take")).toHaveLength(0);
  });

  it("refuses a name that lands on a rule already there, and the field goes back", async () => {
    const kept = {
      ...base,
      rules: [
        { app: "ShareX", keep: "skip" },
        { app: "Vivaldi", keep: "history" },
      ],
    };
    const change = shown(kept);
    const field = screen.getAllByLabelText("App")[1];
    await userEvent.clear(field);
    await userEvent.type(field, "sharex{Enter}");
    expect(await screen.findByText("sharex already has that rule")).toBeInTheDocument();
    expect(change).not.toHaveBeenCalled();
    expect(screen.getAllByLabelText("App")[1]).toHaveValue("Vivaldi");
  });

  it("renames a rule to the same name in another case", async () => {
    const change = shown({ ...base, rules: [{ app: "ShareX", keep: "skip" }] });
    const field = screen.getAllByLabelText("App")[0];
    await userEvent.clear(field);
    await userEvent.type(field, "sharex{Enter}");
    await waitFor(() =>
      expect(change).toHaveBeenCalledWith({ rules: [{ app: "sharex", keep: "skip" }] }),
    );
    expect(screen.queryByText(/already has that rule/)).toBeNull();
  });

  it("disables in the kind select the kinds the app already has a rule for", () => {
    const kept = {
      ...base,
      rules: [
        { app: "ShareX", keep: "skip" },
        { app: "ShareX", kind: "image", keep: "1h" },
      ],
    };
    shown(kept);
    const [any, image] = screen.getAllByLabelText("Which kind from ShareX");
    expect(within(any).getByRole("option", { name: "Image" })).toBeDisabled();
    expect(within(any).getByRole("option", { name: "Any kind" })).toBeEnabled();
    expect(within(any).getByRole("option", { name: "Text" })).toBeEnabled();
    expect(within(image).getByRole("option", { name: "Any kind" })).toBeDisabled();
    expect(within(image).getByRole("option", { name: "Image" })).toBeEnabled();
  });

  it("lists a kind left unsaved only while it has a rule of its own", async () => {
    const kept = {
      ...base,
      "skipped-kinds": ["image", "token"],
      rules: [{ kind: "image", keep: "72h" }],
    };
    shown(kept);
    expect(screen.getByLabelText("Keep Image")).toBeInTheDocument();
    expect(await screen.findByText("Not saved · Nothing yet")).toBeInTheDocument();
    expect(screen.queryByLabelText("Keep Token")).toBeNull();
  });

  it("holds a span of any size to ten years", async () => {
    const change = shown(base);
    await userEvent.selectOptions(screen.getByLabelText("Keep Video"), "custom");
    const amount = screen.getByLabelText("How many");
    await userEvent.clear(amount);
    await userEvent.type(amount, "999999");
    await userEvent.click(screen.getByRole("button", { name: "Set" }));
    await waitFor(() =>
      expect(change).toHaveBeenCalledWith({
        rules: [{ kind: "video", keep: `${AT_MOST_HOURS}h` }],
      }),
    );
    expect(AT_MOST_HOURS).toBe(87600);
  });

  it("keeps a rename when the click that leaves the field changes another rule", async () => {
    const written = living({
      ...base,
      rules: [
        { app: "ShareX", keep: "skip" },
        { app: "Vivaldi", keep: "24h" },
      ],
    });
    const field = screen.getAllByLabelText("App")[0];
    await userEvent.clear(field);
    await userEvent.type(field, "Greenshot");
    await userEvent.click(screen.getByRole("button", { name: "Remove the rule for Vivaldi" }));
    await waitFor(() => expect(written).toHaveLength(2));
    expect(written.at(-1)).toEqual([{ app: "Greenshot", keep: "skip" }]);
  });

  it("keeps a rename when the click that leaves the field confirms a removal", async () => {
    asked.taking = { items: 5, bytes: 0 };
    const written = living({ ...base, rules: [{ app: "ShareX", keep: "skip" }] });
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "24h");
    const confirm = await screen.findByRole("button", { name: "Remove and apply" });
    asked.taking = { items: 0, bytes: 0 };
    const field = screen.getAllByLabelText("App")[0];
    await userEvent.clear(field);
    await userEvent.type(field, "Greenshot");
    await userEvent.click(confirm);
    await waitFor(() =>
      expect(written.at(-1)).toEqual([
        { app: "Greenshot", keep: "skip" },
        { kind: "image", keep: "24h" },
      ]),
    );
  });

  const guarded: Kept = {
    ...base,
    rules: [
      { app: "ShareX", keep: "forever" },
      { kind: "image", keep: "forever" },
    ],
  };
  const removing = [
    {
      what: "the time of a kind",
      act: () => userEvent.selectOptions(screen.getByLabelText("Keep Image"), "1h"),
      next: [
        { app: "ShareX", keep: "forever" },
        { kind: "image", keep: "1h" },
      ],
    },
    {
      what: "the time of an app",
      act: () => userEvent.selectOptions(screen.getByLabelText("What to do with ShareX"), "1h"),
      next: [
        { app: "ShareX", keep: "1h" },
        { kind: "image", keep: "forever" },
      ],
    },
    {
      what: "the kind of an app rule",
      act: () => userEvent.selectOptions(screen.getByLabelText("Which kind from ShareX"), "text"),
      next: [
        { app: "ShareX", kind: "text", keep: "forever" },
        { kind: "image", keep: "forever" },
      ],
    },
    {
      what: "the name of an app rule",
      act: async () => {
        await userEvent.clear(screen.getAllByLabelText("App")[0]);
        await userEvent.type(screen.getAllByLabelText("App")[0], "Greenshot{Enter}");
      },
      next: [
        { app: "Greenshot", keep: "forever" },
        { kind: "image", keep: "forever" },
      ],
    },
    {
      what: "an app rule that goes",
      act: () =>
        userEvent.click(screen.getByRole("button", { name: "Remove the rule for ShareX" })),
      next: [{ kind: "image", keep: "forever" }],
    },
    {
      what: "an app added with the button",
      act: async () => {
        await userEvent.type(newApp(), "Vivaldi");
        await userEvent.click(screen.getByRole("button", { name: "+ Add" }));
      },
      next: [
        { app: "ShareX", keep: "forever" },
        { kind: "image", keep: "forever" },
        { app: "Vivaldi", keep: "history" },
      ],
      typed: "Vivaldi",
    },
    {
      what: "an app added with Enter",
      act: () => userEvent.type(newApp(), "Vivaldi{Enter}"),
      next: [
        { app: "ShareX", keep: "forever" },
        { kind: "image", keep: "forever" },
        { app: "Vivaldi", keep: "history" },
      ],
      typed: "Vivaldi",
    },
  ];

  it.each(removing)("removes nothing over $what until it is confirmed", async (one) => {
    asked.taking = { items: 3, bytes: 0 };
    const written = living(guarded);
    await one.act();
    await screen.findByText(/This removes 3 items/);
    expect(written).toEqual([]);
    await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
    await new Promise((done) => setTimeout(done, 50));
    expect(screen.queryByRole("alert")).toBeNull();
    expect(written).toEqual([]);
    expect(screen.getByLabelText("Keep Image")).toHaveValue("forever");
    expect(screen.getByLabelText("What to do with ShareX")).toHaveValue("forever");
    expect(screen.getByLabelText("Which kind from ShareX")).toHaveValue("");
    expect(screen.getAllByLabelText("App")[0]).toHaveValue("ShareX");
    expect(newApp()).toHaveValue(one.typed ?? "");
    if (one.typed) await userEvent.clear(newApp());
    await one.act();
    await userEvent.click(await screen.findByRole("button", { name: "Remove and apply" }));
    await waitFor(() => expect(written).toEqual([one.next]));
    expect(newApp()).toHaveValue("");
  });

  it("confirms only the last of two changes that remove something", async () => {
    asked.taking = { items: 3, bytes: 0 };
    const written = living(guarded);
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "1h");
    await screen.findByRole("alert");
    asked.taking = { items: 8, bytes: 0 };
    await userEvent.selectOptions(screen.getByLabelText("Keep Text"), "1h");
    await screen.findByText(/This removes 8 items/);
    expect(written).toEqual([]);
    await userEvent.click(screen.getByRole("button", { name: "Remove and apply" }));
    await waitFor(() =>
      expect(written).toEqual([[...(guarded.rules ?? []), { kind: "text", keep: "1h" }]]),
    );
  });

  it("asks again when what was confirmed would by now remove more", async () => {
    asked.taking = { items: 3, bytes: 0 };
    const written = living(guarded);
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "1h");
    const confirm = await screen.findByRole("button", { name: "Remove and apply" });
    asked.taking = { items: 9, bytes: 0 };
    await userEvent.click(confirm);
    expect(await screen.findByText(/This removes 9 items/)).toBeInTheDocument();
    expect(written).toEqual([]);
    await userEvent.click(screen.getByRole("button", { name: "Remove and apply" }));
    await waitFor(() => expect(written).toHaveLength(1));
  });

  it("asks once about a rename made with Enter, and cancelling puts the name back", async () => {
    asked.taking = { items: 12, bytes: 0 };
    const written = living({ ...base, rules: [{ app: "ShareX", keep: "forever" }] });
    const field = screen.getAllByLabelText("App")[0];
    await userEvent.clear(field);
    await userEvent.type(field, "Greenshot{Enter}");
    await userEvent.click(await screen.findByRole("button", { name: "Cancel" }));
    await new Promise((done) => setTimeout(done, 50));
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
    expect(await asksOf("would_take")).toHaveLength(1);
    expect(screen.getAllByLabelText("App")[0]).toHaveValue("ShareX");
    expect(written).toEqual([]);
  });

  it("goes on with the next change after one could not be weighed", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const written = living(base);
    vi.mocked(invoke).mockImplementationOnce(() => Promise.reject(new Error("busy")));
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "72h");
    expect(await screen.findByText(/The rules could not be weighed/)).toBeInTheDocument();
    await userEvent.selectOptions(screen.getByLabelText("Keep Text"), "72h");
    await waitFor(() => expect(written).toEqual([[{ kind: "text", keep: "72h" }]]));
  });
});
