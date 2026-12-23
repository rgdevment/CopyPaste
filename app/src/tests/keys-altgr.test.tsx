import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Kept } from "../core";
import { adopt } from "../locales";
import Keys from "../ui/Keys";

const WINDOWS = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36";

const KEPT = {
  locale: "en",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "plain-shortcut": "Alt+Shift+V",
  "forms-shortcut": "Ctrl+Alt+P",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 0,
} as Kept;

function Settings({ change }: { change: (what: Partial<Kept>) => void }) {
  const [kept, setKept] = useState(KEPT);
  return (
    <Keys
      kept={kept}
      change={(what) => {
        change(what);
        setKept({ ...kept, ...what });
        return Promise.resolve();
      }}
    />
  );
}

describe("a shortcut that types a character with AltGr", () => {
  let undo = () => {};
  let types: string | null = "@";
  let bound = true;

  beforeEach(async () => {
    adopt("en");
    types = "@";
    bound = true;
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(WINDOWS);
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation(((what: string, args?: { role?: string }) => {
      if (what === "keys") {
        const panel = args?.role === "panel";
        return Promise.resolve({
          wanted: "x",
          bound: panel ? bound : true,
          types: panel ? types : null,
        });
      }
      return (real as (a: string, b?: unknown) => Promise<unknown>)(what, args);
    }) as never);
    undo = () => vi.mocked(invoke).mockImplementation(real as never);
  });

  afterEach(() => {
    undo();
    vi.restoreAllMocks();
    adopt("es");
  });

  it("is said, with the character it costs, and is not shown as one that fails", async () => {
    render(<Settings change={vi.fn()} />);
    expect(await screen.findByText(/types @ with AltGr/)).toBeInTheDocument();
    expect(screen.getByText("Ctrl + Alt + V")).not.toHaveClass("taken");
    expect(screen.queryByText(/Another program already uses/)).toBeNull();
  });

  it("offers others, and taking one leaves the focus on its Change button", async () => {
    const change = vi.fn();
    render(<Settings change={change} />);
    const offered = await screen.findByRole("button", { name: "Ctrl + Alt + Shift + V" });
    types = null;
    await userEvent.setup().click(offered);
    expect(change).toHaveBeenCalledWith({ shortcut: "Ctrl+Alt+Shift+V" });
    await waitFor(() => expect(screen.queryByText(/with AltGr/)).toBeNull());
    expect(screen.queryByText(/free right now/)).toBeNull();
    expect(screen.getByRole("button", { name: "Change: Panel shortcut" })).toHaveFocus();
  });

  it("gives way to the program that already holds it", async () => {
    bound = false;
    render(<Settings change={vi.fn()} />);
    expect(await screen.findByText(/Another program already uses/)).toBeInTheDocument();
    expect(screen.queryByText(/with AltGr/)).toBeNull();
  });

  it("says nothing when no keyboard types with it", async () => {
    types = null;
    render(<Settings change={vi.fn()} />);
    await screen.findByText("Ctrl + Alt + V");
    expect(screen.queryByText(/with AltGr/)).toBeNull();
    expect(screen.queryByText(/free right now/)).toBeNull();
  });
});

describe("the buttons of each shortcut", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    adopt("es");
  });

  it("says that Esc cancels while it waits for a combination", async () => {
    adopt("en");
    const change = vi.fn();
    render(<Settings change={change} />);
    await userEvent
      .setup()
      .click(await screen.findByRole("button", { name: "Change: Paste as plain text" }));
    const stop = screen.getByRole("button", { name: "Leave it as it is: Paste as plain text" });
    expect(stop).toHaveAccessibleDescription(/Esc/);
    fireEvent.keyDown(stop, { code: "Escape" });
    expect(screen.queryByText(/or Esc/)).toBeNull();
    expect(change).not.toHaveBeenCalled();
  });

  it("records the combination that types on the keyboard in use, which arrives as AltGr alone", async () => {
    adopt("en");
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(WINDOWS);
    const change = vi.fn();
    render(<Settings change={change} />);
    const button = await screen.findByRole("button", { name: "Change: Paste as…" });
    await userEvent.setup().click(button);
    fireEvent.keyDown(button, { code: "KeyE", key: "€", modifierAltGraph: true });
    expect(change).toHaveBeenCalledWith({ "forms-shortcut": "Ctrl+Alt+E" });
  });

  it("removing one leaves the focus on the button beside it", async () => {
    adopt("en");
    render(<Settings change={vi.fn()} />);
    await userEvent
      .setup()
      .click(await screen.findByRole("button", { name: "Remove: Paste as plain text" }));
    expect(screen.getByRole("button", { name: "Set: Paste as plain text" })).toHaveFocus();
  });
});
