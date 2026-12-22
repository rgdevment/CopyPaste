import { readFileSync } from "node:fs";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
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
import { chipName } from "../ui/Filters";
import { AppRules, KindRules, spanSaid, useHeld } from "../ui/KeepRules";
import { inRoom, Living } from "./room";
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

function Rules({ kept }: { kept: Kept }) {
  const rows = useHeld();
  return (
    <>
      <KindRules kept={kept} rows={rows} />
      <AppRules kept={kept} rows={rows} />
    </>
  );
}

const shown = (kept: Kept, change = vi.fn()) => {
  adopt("en");
  render(inRoom(kept, change, <Rules kept={kept} />));
  return change;
};

const living = (first: Kept, keeping: () => Promise<void> | void = () => {}) => {
  adopt("en");
  const written: unknown[] = [];
  render(
    <Living
      first={first}
      written={(what) => {
        written.push(what.rules);
        return keeping();
      }}
    >
      {(kept) => <Rules kept={kept} />}
    </Living>,
  );
  return written;
};

const bar = () => document.querySelector(".foot");

const styleOf = (selector: string) => {
  const sheet = readFileSync("src/index.css", "utf8").replaceAll("\r\n", "\n");
  const from = sheet.indexOf(`\n${selector} {`);
  expect(from, selector).toBeGreaterThan(-1);
  return sheet.slice(from, sheet.indexOf("}", from));
};

const newApp = () =>
  screen.getAllByPlaceholderText("App name, as the panel shows it").at(-1) as HTMLElement;

async function asksOf(name: string) {
  const { invoke } = await import("@tauri-apps/api/core");
  return vi.mocked(invoke).mock.calls.filter(([what]) => what === name);
}

afterEach(async () => {
  const { invoke } = await import("@tauri-apps/api/core");
  vi.mocked(invoke).mockClear();
});

describe("what counts as a restart", () => {
  const FAST = /fast startup/;
  const on = (agent: string) =>
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(`Mozilla/5.0 (${agent})`);
  const WINDOWS = "Windows NT 10.0; Win64; x64";

  afterEach(() => vi.restoreAllMocks());

  it("is explained on Windows under the kinds that last until then", () => {
    on(WINDOWS);
    shown({ ...base, rules: [{ kind: "text", keep: "restart" }] });
    expect(screen.getAllByText(FAST)).toHaveLength(1);
    expect(screen.getByRole("region", { name: "By kind" })).toHaveAccessibleDescription(FAST);
  });

  it("is explained on Windows under the apps that last until then", () => {
    on(WINDOWS);
    shown({ ...base, rules: [{ app: "Code", keep: "restart" }] });
    expect(screen.getAllByText(FAST)).toHaveLength(1);
    expect(screen.getByRole("region", { name: "By app" })).toHaveAccessibleDescription(FAST);
  });

  it("is left out while nothing lasts until a restart", () => {
    on(WINDOWS);
    shown({ ...base, rules: [{ kind: "text", keep: "forever" }] });
    expect(screen.queryByText(FAST)).not.toBeInTheDocument();
  });

  it("never names fast startup on a Mac", () => {
    on("Macintosh; Intel Mac OS X 10_15_7");
    shown({ ...base, rules: [{ kind: "text", keep: "restart" }] });
    expect(screen.queryByText(FAST)).not.toBeInTheDocument();
  });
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
  it("always lists all fifteen kinds, with what each holds", async () => {
    asked.held = [
      { kind: "image", app: "ShareX", items: 326, bytes: 1.8 * GB },
      { kind: "image", app: "Super Animal Royale", items: 250, bytes: 2 * GB },
    ];
    shown({ ...base, "hidden-chips": ["token"] });
    const image = screen.getByLabelText("Keep Image").closest("tr") as HTMLElement;
    expect(await within(image).findAllByText("576 items · 3.8 GB")).toHaveLength(2);
    for (const kind of KINDS) {
      expect(screen.getByLabelText(`Keep ${chipName(kind)}`)).toBeInTheDocument();
    }
    const token = screen.getByLabelText("Keep Token").closest("tr") as HTMLElement;
    expect(within(token).getAllByText("Nothing yet")).toHaveLength(2);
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
    const scrolled = vi.mocked(Element.prototype.scrollIntoView);
    scrolled.mockClear();
    await userEvent.selectOptions(screen.getByLabelText("What to do with ShareX"), "1h");
    const warning = await screen.findByRole("alert");
    expect(warning).toHaveTextContent("This removes 4 items");
    expect(warning).toHaveClass("foot");
    expect(scrolled).toHaveBeenCalledWith({ block: "nearest" });
    expect(scrolled.mock.contexts.at(-1)).toBe(
      screen.getByLabelText("What to do with ShareX").closest("li"),
    );
    expect(screen.getByRole("main")).not.toContainElement(warning);
    expect(styleOf(".foot")).toContain("flex: none");
    expect(styleOf(".stage")).toContain("flex-direction: column");
    expect(styleOf(".pane")).toContain("overflow-y: auto");
  });

  it("keeps the answers together and lets a row fold when the window is narrow", async () => {
    asked.taking = { items: 4, bytes: 0 };
    shown({ ...base, rules: [{ app: "ShareX", keep: "forever" }] });
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "1h");
    const cancel = await screen.findByRole("button", { name: "Cancel" });
    const answers = cancel.closest(".foot") as HTMLElement;
    expect(within(answers).getByRole("button", { name: "Remove and apply" })).toBeInTheDocument();
    await userEvent.selectOptions(screen.getByLabelText("What to do with ShareX"), "custom");
    const custom = screen.getByLabelText("How many").closest(".keep-custom") as HTMLElement;
    expect(within(custom).getByRole("button", { name: "Set" })).toBeInTheDocument();
    expect(screen.getByLabelText("What to do with ShareX").closest("li")).toHaveClass("line");
    expect(styleOf(".foot")).toContain("flex-wrap: wrap");
    expect(styleOf(".line")).toContain("flex-wrap: wrap");
    const sheet = readFileSync("src/index.css", "utf8").replaceAll("\r\n", "\n");
    const narrow = sheet.slice(sheet.indexOf("@container (max-width: 699px) {"));
    expect(narrow.slice(0, narrow.indexOf("\n}"))).toMatch(/\.kinds \.slim \{\s+display: block;/);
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
    expect((await asksOf("would_erase")).at(-1)?.[1]).toEqual({
      proposal: { rules: [{ app: "ShareX", keep: "history" }] },
    });
  });

  it("adds the app with Enter, and does nothing while the field is empty", async () => {
    const change = shown(base);
    await userEvent.type(newApp(), "   {Enter}");
    expect(await asksOf("would_erase")).toHaveLength(0);
    await userEvent.type(newApp(), "ShareX{Enter}");
    await waitFor(() =>
      expect(change).toHaveBeenCalledWith({ rules: [{ app: "ShareX", keep: "history" }] }),
    );
    expect(newApp()).toHaveValue("");
    expect(await asksOf("would_erase")).toHaveLength(1);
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
    expect(await asksOf("would_erase")).toHaveLength(0);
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

  it("opens the card of the apps straight on the row that adds one, with their names at hand", () => {
    shown(base);
    const field = screen.getByLabelText("App");
    const row = field.closest(".line") as HTMLElement;
    expect(row.parentElement).toHaveClass("card");
    expect(row.parentElement?.firstElementChild).toBe(row);
    expect(document.getElementById(field.getAttribute("list") ?? "")?.tagName).toBe("DATALIST");
  });

  it("keeps the removal being confirmed while the press that leaves a renamed field is held", async () => {
    asked.taking = { items: 5, bytes: 0 };
    const written = living({ ...base, rules: [{ app: "ShareX", keep: "skip" }] });
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "24h");
    const confirm = await screen.findByRole("button", { name: "Remove and apply" });
    asked.taking = { items: 0, bytes: 0 };
    const field = screen.getAllByLabelText("App")[0];
    await userEvent.clear(field);
    await userEvent.type(field, "Greenshot");
    const who = userEvent.setup();
    await who.pointer({ keys: "[MouseLeft>]", target: confirm });
    await new Promise((done) => setTimeout(done, 50));
    await who.pointer({ keys: "[/MouseLeft]" });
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
      proposes: ["Keep Image", "1h", "tr"],
    },
    {
      what: "the time of an app",
      act: () => userEvent.selectOptions(screen.getByLabelText("What to do with ShareX"), "1h"),
      next: [
        { app: "ShareX", keep: "1h" },
        { kind: "image", keep: "forever" },
      ],
      proposes: ["What to do with ShareX", "1h", "li"],
    },
    {
      what: "the kind of an app rule",
      act: () => userEvent.selectOptions(screen.getByLabelText("Which kind from ShareX"), "text"),
      next: [
        { app: "ShareX", kind: "text", keep: "forever" },
        { kind: "image", keep: "forever" },
      ],
      proposes: ["Which kind from ShareX", "text", "li"],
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
    if (one.proposes) {
      const [label, value, holder] = one.proposes as [string, string, string];
      expect(screen.getByLabelText(label)).toHaveValue(value);
      expect(screen.getByLabelText(label).closest(holder)).toHaveClass("hot");
    }
    await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
    await new Promise((done) => setTimeout(done, 50));
    expect(bar()).toBeNull();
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

  it("asks again on the whole figure, even when only what was going anyway grew", async () => {
    asked.taking = { items: 3, bytes: 0, extra: 3 };
    const written = living(guarded);
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "1h");
    const confirm = await screen.findByRole("button", { name: "Remove and apply" });
    asked.taking = { items: 9, bytes: 0, extra: 3 };
    await userEvent.click(confirm);
    expect(await screen.findByText(/This removes 9 items/)).toBeInTheDocument();
    expect(written).toEqual([]);
  });

  it("applies what was confirmed when no more would go, whatever part is new", async () => {
    asked.taking = { items: 9, bytes: 0, extra: 3 };
    const written = living(guarded);
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "1h");
    const confirm = await screen.findByRole("button", { name: "Remove and apply" });
    asked.taking = { items: 9, bytes: 0, extra: 9 };
    await userEvent.click(confirm);
    await waitFor(() => expect(written).toHaveLength(1));
    expect(bar()).toBeNull();
  });

  it("leaves out of the question a size that rounds to nothing", async () => {
    asked.taking = { items: 4, bytes: 120 };
    shown(base);
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "1h");
    expect(
      await screen.findByText("This removes 4 items right now. It cannot be undone"),
    ).toBeInTheDocument();
  });

  it("applies without asking what takes nothing beyond what was already going", async () => {
    asked.taking = { items: 40, bytes: 0, extra: 0 };
    const written = living(guarded);
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "1h");
    await waitFor(() => expect(written).toHaveLength(1));
    expect(bar()).toBeNull();
  });

  it("counts the second of two changes only once the first one is written", async () => {
    let settle = () => {};
    const written = living(
      base,
      () =>
        new Promise<void>((done) => {
          settle = done;
        }),
    );
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "72h");
    await waitFor(() => expect(written).toHaveLength(1));
    await userEvent.selectOptions(screen.getByLabelText("Keep Text"), "72h");
    await new Promise((done) => setTimeout(done, 50));
    expect(await asksOf("would_erase")).toHaveLength(1);
    settle();
    await waitFor(() => expect(written).toHaveLength(2));
    expect((await asksOf("would_erase")).at(-1)?.[1]).toEqual({
      proposal: {
        rules: [
          { kind: "image", keep: "72h" },
          { kind: "text", keep: "72h" },
        ],
      },
    });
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
    expect(await asksOf("would_erase")).toHaveLength(1);
    expect(screen.getAllByLabelText("App")[0]).toHaveValue("ShareX");
    expect(written).toEqual([]);
  });

  it("goes on with the next change after one could not be weighed", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const written = living(base);
    vi.mocked(invoke).mockImplementationOnce(() => Promise.reject(new Error("busy")));
    await userEvent.selectOptions(screen.getByLabelText("Keep Image"), "72h");
    expect(
      await screen.findByText(
        /What this would remove could not be counted, so nothing was changed/,
      ),
    ).toBeInTheDocument();
    await userEvent.selectOptions(screen.getByLabelText("Keep Text"), "72h");
    await waitFor(() => expect(written).toEqual([[{ kind: "text", keep: "72h" }]]));
  });
});
