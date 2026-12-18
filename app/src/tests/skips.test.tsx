import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { type Kept, KINDS, kindSkipped, kindsSkipping } from "../core";
import { adopt } from "../locales";
import { chipName } from "../ui/Filters";
import Skips from "../ui/Skips";

const base: Kept = {
  locale: "en",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 0,
};

const shown = (kept: Kept, change = vi.fn()) => {
  adopt("en");
  render(<Skips kept={kept} change={change} />);
  return change;
};

describe("which kinds are skipped", () => {
  it("is none when the setting is missing", () => {
    expect(kindSkipped(base, "image")).toBe(false);
  });

  it("is exactly the kinds listed", () => {
    const kept = { ...base, "skipped-kinds": ["image", "token"] };
    expect(kindSkipped(kept, "image")).toBe(true);
    expect(kindSkipped(kept, "token")).toBe(true);
    expect(kindSkipped(kept, "text")).toBe(false);
  });

  it("adds a kind to skip at the end, once", () => {
    expect(kindsSkipping(base, "image", true)).toEqual(["image"]);
    const kept = { ...base, "skipped-kinds": ["token", "image"] };
    expect(kindsSkipping(kept, "link", true)).toEqual(["token", "image", "link"]);
    expect(kindsSkipping(kept, "image", true)).toEqual(["token", "image"]);
  });

  it("takes a kind out and keeps the others in order", () => {
    const kept = { ...base, "skipped-kinds": ["token", "image", "link"] };
    expect(kindsSkipping(kept, "image", false)).toEqual(["token", "link"]);
    expect(kindsSkipping(base, "image", false)).toEqual([]);
  });

  it("knows the fifteen kinds", () => {
    expect(KINDS).toHaveLength(15);
    expect(new Set(KINDS).size).toBe(15);
  });

  it("names every kind the way the panel filters do", () => {
    adopt("en");
    for (const kind of KINDS) expect(chipName(kind)).not.toBe(kind);
  });
});

describe("the kinds CoPanda saves", () => {
  it("has a switch for each kind, all saving by default", () => {
    shown(base);
    const switches = screen.getAllByRole("switch");
    expect(switches).toHaveLength(15);
    for (const one of switches) expect(one).toHaveAttribute("aria-checked", "true");
    expect(screen.getByRole("switch", { name: "Save Image" })).toBeInTheDocument();
  });

  it("explains that the clipboard and what is saved stay as they are", () => {
    shown(base);
    expect(screen.getByText("Kinds CoPanda saves")).toBeInTheDocument();
    expect(screen.getByText(/system clipboard works as always/)).toBeInTheDocument();
    expect(screen.getAllByText("Saved")).toHaveLength(15);
    expect(screen.queryByText("Not saved")).not.toBeInTheDocument();
  });

  it("shows only the skipped kind as off", () => {
    shown({ ...base, "skipped-kinds": ["image"] });
    expect(screen.getByRole("switch", { name: "Save Image" })).toHaveAttribute(
      "aria-checked",
      "false",
    );
    expect(screen.getByRole("switch", { name: "Save Text" })).toHaveAttribute(
      "aria-checked",
      "true",
    );
    expect(screen.getAllByText("Not saved")).toHaveLength(1);
    expect(screen.getAllByText("Saved")).toHaveLength(14);
  });

  it("turning a saved kind off adds it to the list", async () => {
    const change = shown({ ...base, "skipped-kinds": ["token"] });
    await userEvent.click(screen.getByRole("switch", { name: "Save Image" }));
    expect(change).toHaveBeenCalledWith({ "skipped-kinds": ["token", "image"] });
  });

  it("turning a skipped kind on takes only it out", async () => {
    const change = shown({ ...base, "skipped-kinds": ["token", "image", "link"] });
    await userEvent.click(screen.getByRole("switch", { name: "Save Image" }));
    expect(change).toHaveBeenCalledWith({ "skipped-kinds": ["token", "link"] });
  });
});
