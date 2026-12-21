import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { hoursOf, type Kept, keepingKind, keepOfKind } from "../core";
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
    await userEvent.type(screen.getByPlaceholderText("App name, as the panel shows it"), "ShareX");
    await userEvent.click(screen.getByRole("button", { name: "+ Add" }));
    await waitFor(() =>
      expect(change).toHaveBeenCalledWith({ rules: [{ app: "ShareX", keep: "history" }] }),
    );
    expect((await asksOf("would_take")).at(-1)?.[1]).toEqual({
      rules: [{ app: "ShareX", keep: "history" }],
    });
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
});
