import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FILES_PANE, type Kept, type Screenshots } from "../core";
import { adopt } from "../locales";
import History from "../ui/History";
import { inRoom } from "./room";

const kept = (on?: boolean): Kept => ({
  locale: "en",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 5120,
  ...(on === undefined ? {} : { "keeps-screenshots": on }),
});

const WINDOWS = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";
const MAC = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";

const looked = (access: Screenshots["access"]): Screenshots => ({
  offered: true,
  access,
  folder: "/Users/someone/Desktop",
});

const original = vi.mocked(invoke).getMockImplementation();

function answering(shown: Screenshots | Promise<Screenshots>) {
  vi.mocked(invoke).mockImplementation((what, ...rest) => {
    if (what === "screenshots") return Promise.resolve(shown);
    return original?.(what, ...rest) ?? Promise.resolve(null);
  });
}

function shown(one: Kept, change: (what: Partial<Kept>) => void) {
  return inRoom(one, change, <History kept={one} change={change} />);
}

function onSystem(agent: string) {
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agent);
}

const calls = (what: string) => vi.mocked(invoke).mock.calls.filter(([one]) => one === what);

describe("keeping the screenshots macOS saves as files", () => {
  beforeEach(() => {
    adopt("en");
    vi.mocked(invoke).mockClear();
    vi.mocked(openUrl).mockClear();
  });

  afterEach(() => {
    vi.restoreAllMocks();
    if (original) vi.mocked(invoke).mockImplementation(original);
    adopt("es");
  });

  it("is not shown on Windows", async () => {
    onSystem(WINDOWS);
    answering(looked("granted"));
    render(shown(kept(), vi.fn()));
    await screen.findByRole("switch", { name: /private windows/i });
    expect(screen.queryByRole("switch", { name: "Keep screenshots" })).toBeNull();
  });

  it("is shown on a Mac as a switch that starts off", async () => {
    onSystem(MAC);
    answering(looked("granted"));
    render(shown(kept(), vi.fn()));
    const knob = await screen.findByRole("switch", { name: "Keep screenshots" });
    expect(knob).toHaveAttribute("aria-checked", "false");
    expect(screen.queryByRole("switch", { name: /private windows/i })).toBeNull();
    expect(calls("screenshots")).toHaveLength(0);
  });

  it("explains first and neither asks macOS nor changes anything when pressed", async () => {
    onSystem(MAC);
    answering(looked("granted"));
    const change = vi.fn();
    render(shown(kept(), change));
    await userEvent.click(await screen.findByRole("switch", { name: "Keep screenshots" }));
    expect(await screen.findByRole("alertdialog")).toBeInTheDocument();
    expect(calls("screenshots")).toHaveLength(0);
    expect(change).not.toHaveBeenCalled();
  });

  it("closes the explanation on Cancel without doing anything", async () => {
    onSystem(MAC);
    answering(looked("granted"));
    const change = vi.fn();
    render(shown(kept(), change));
    await userEvent.click(await screen.findByRole("switch", { name: "Keep screenshots" }));
    await userEvent.click(await screen.findByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(calls("screenshots")).toHaveLength(0);
    expect(change).not.toHaveBeenCalled();
  });

  it("asks with a mild button to cancel", async () => {
    onSystem(MAC);
    answering(looked("granted"));
    render(shown(kept(), vi.fn()));
    await userEvent.click(await screen.findByRole("switch", { name: "Keep screenshots" }));
    expect(await screen.findByRole("button", { name: "Cancel" })).toHaveClass("mild");
  });

  it("offers to turn a blocked folder off with a mild button", async () => {
    onSystem(MAC);
    answering(looked("missing"));
    render(shown(kept(true), vi.fn()));
    expect(await screen.findByRole("button", { name: "Turn off" })).toHaveClass("mild");
  });

  it("turns on only after the folder has been looked at", async () => {
    onSystem(MAC);
    let answer: (said: Screenshots) => void = () => {};
    answering(
      new Promise<Screenshots>((done) => {
        answer = done;
      }),
    );
    const change = vi.fn();
    render(shown(kept(), change));
    await userEvent.click(await screen.findByRole("switch", { name: "Keep screenshots" }));
    await userEvent.click(await screen.findByRole("button", { name: "Continue" }));
    expect(calls("screenshots")).toHaveLength(1);
    expect(change).not.toHaveBeenCalled();
    answer(looked("granted"));
    await waitFor(() => expect(change).toHaveBeenCalledTimes(1));
    expect(change).toHaveBeenCalledWith({ "keeps-screenshots": true });
  });

  it("shows the switch on when it is wanted and the folder is readable", async () => {
    onSystem(MAC);
    answering(looked("granted"));
    render(shown(kept(true), vi.fn()));
    await waitFor(() =>
      expect(screen.getByRole("switch", { name: "Keep screenshots" })).toHaveAttribute(
        "aria-checked",
        "true",
      ),
    );
    expect(calls("screenshots").length).toBeGreaterThanOrEqual(1);
  });

  it("turns off from the switch when it is on", async () => {
    onSystem(MAC);
    answering(looked("granted"));
    const change = vi.fn();
    render(shown(kept(true), change));
    await waitFor(() =>
      expect(screen.getByRole("switch", { name: "Keep screenshots" })).toHaveAttribute(
        "aria-checked",
        "true",
      ),
    );
    await userEvent.click(screen.getByRole("switch", { name: "Keep screenshots" }));
    expect(change).toHaveBeenCalledWith({ "keeps-screenshots": false });
  });

  it("replaces the switch with a button to the privacy settings when macOS says no", async () => {
    onSystem(MAC);
    answering(looked("denied"));
    render(shown(kept(true), vi.fn()));
    const button = await screen.findByRole("button", { name: /No permission/ });
    expect(screen.queryByRole("switch", { name: "Keep screenshots" })).toBeNull();
    await userEvent.click(button);
    expect(openUrl).toHaveBeenCalledWith(FILES_PANE);
  });

  it("notices a permission taken away while the page is open, once the window is back in front", async () => {
    onSystem(MAC);
    answering(looked("granted"));
    render(shown(kept(true), vi.fn()));
    const knob = await screen.findByRole("switch", { name: "Keep screenshots" });
    await waitFor(() => expect(knob.getAttribute("aria-checked")).toBe("true"));
    answering(looked("denied"));
    fireEvent.focus(window);
    expect(await screen.findByRole("button", { name: /No permission/ })).toBeTruthy();
  });

  it("does not look at the folder when the window comes back and it is off", async () => {
    onSystem(MAC);
    answering(looked("granted"));
    render(shown(kept(false), vi.fn()));
    await screen.findByRole("switch", { name: "Keep screenshots" });
    fireEvent.focus(window);
    expect(calls("screenshots")).toHaveLength(0);
  });

  it("lets the person turn it off from the denied state", async () => {
    onSystem(MAC);
    answering(looked("denied"));
    const change = vi.fn();
    render(shown(kept(true), change));
    await screen.findByRole("button", { name: /No permission/ });
    await userEvent.click(screen.getByRole("button", { name: "Turn off" }));
    expect(change).toHaveBeenCalledWith({ "keeps-screenshots": false });
  });

  it("says the folder is missing, with no privacy button", async () => {
    onSystem(MAC);
    answering(looked("missing"));
    render(shown(kept(true), vi.fn()));
    expect(await screen.findByText(/cannot be found or read/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /No permission/ })).toBeNull();
    expect(screen.queryByRole("button", { name: /Open Privacy/ })).toBeNull();
    expect(openUrl).not.toHaveBeenCalled();
  });

  it("treats a look that fails as an unreadable folder that can be turned off", async () => {
    onSystem(MAC);
    vi.mocked(invoke).mockImplementation((what, ...rest) => {
      if (what === "screenshots") return Promise.reject(new Error("no answer"));
      return original?.(what, ...rest) ?? Promise.resolve(null);
    });
    const change = vi.fn();
    render(shown(kept(true), change));
    expect(await screen.findByText(/cannot be found or read/)).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Turn off" }));
    expect(change).toHaveBeenCalledWith({ "keeps-screenshots": false });
  });
});
