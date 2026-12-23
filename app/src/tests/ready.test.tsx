import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { adopt } from "../locales";
import Ready, { keepsPrivate, LASTS_MS, LASTS_PRIVATE_MS, midnight } from "../ui/Ready";
import { scene, theWindow } from "./setup";

async function asked() {
  const { invoke } = await import("@tauri-apps/api/core");
  return vi.mocked(invoke);
}

describe("the ready card", () => {
  afterEach(() => {
    vi.useRealTimers();
    theWindow.close.mockClear();
  });

  it("tells what the history holds", async () => {
    adopt("es");
    scene.glance = { items: 12480, today: 37, pinned: 18, bytes: 84 * 1024 ** 2 };
    render(<Ready />);
    expect(await screen.findByText("CoPanda está listo")).toBeInTheDocument();
    expect(screen.getByText("12.480")).toBeInTheDocument();
    expect(screen.getByText("37")).toBeInTheDocument();
    expect(screen.getByText("18")).toBeInTheDocument();
    expect(screen.getByText("84 MB")).toBeInTheDocument();
    expect(screen.getByText("Ctrl")).toBeInTheDocument();
  });

  it("shows the saved shortcut with its Shift on Windows", async () => {
    adopt("es");
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(WINDOWS);
    const restore = await settingsWith({ shortcut: "Ctrl+Alt+Shift+V" });
    const { container } = render(<Ready />);
    await screen.findByText("CoPanda está listo");
    await waitFor(() => {
      const keys = [...container.querySelectorAll("kbd")].map((one) => one.textContent);
      expect(keys).toEqual(["Ctrl", "Alt", "Shift", "V"]);
    });
    restore();
    vi.restoreAllMocks();
  });

  it("invites to copy something when the history is empty", async () => {
    adopt("es");
    render(<Ready />);
    expect(await screen.findByText(/Todavía no hay nada guardado/)).toBeInTheDocument();
    expect(screen.queryByText("guardados")).toBeNull();
  });

  it("says nothing about the history when it could not be read", async () => {
    adopt("es");
    const invoke = await asked();
    const real = invoke.getMockImplementation() as (what: string, args?: never) => Promise<unknown>;
    invoke.mockImplementation(((what: string, args?: never) =>
      what === "glance" ? Promise.reject(new Error("locked")) : real(what, args)) as never);
    render(<Ready />);
    expect(await screen.findByText("CoPanda está listo")).toBeInTheDocument();
    expect(screen.queryByText(/Todavía no hay nada guardado/)).toBeNull();
    expect(screen.queryByText("guardados")).toBeNull();
    invoke.mockImplementation(real as never);
  });

  it("counts today from local midnight", async () => {
    adopt("es");
    render(<Ready />);
    await screen.findByText("CoPanda está listo");
    expect(await asked()).toHaveBeenCalledWith("glance", { since: midnight() });
  });

  it("opens the history or the settings and goes away", async () => {
    adopt("es");
    const who = userEvent.setup();
    render(<Ready />);
    await who.click(await screen.findByRole("button", { name: "Ver historial" }));
    expect(await asked()).toHaveBeenCalledWith("show_panel");
    await who.click(screen.getByRole("button", { name: "Ajustes" }));
    expect(await asked()).toHaveBeenCalledWith("open_settings", { rail: "general" });
    expect(theWindow.close).toHaveBeenCalled();
  });

  it("leaves on its own, but waits while the mouse is over it", async () => {
    adopt("es");
    vi.useFakeTimers({ shouldAdvanceTime: true });
    render(<Ready />);
    await screen.findByText("CoPanda está listo");
    const card = document.documentElement;
    fireEvent.mouseEnter(card);
    act(() => vi.advanceTimersByTime(LASTS_MS * 2));
    expect(theWindow.close).not.toHaveBeenCalled();
    fireEvent.mouseLeave(card);
    act(() => vi.advanceTimersByTime(LASTS_MS));
    expect(theWindow.close).toHaveBeenCalled();
  });
});

const WINDOWS = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";
const MAC = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";

async function settingsWith(extra: Record<string, unknown>) {
  const invoke = await asked();
  const real = invoke.getMockImplementation() as (what: string, args?: never) => Promise<unknown>;
  invoke.mockImplementation(((what: string, args?: never) =>
    what === "settings"
      ? real(what, args).then((one) => ({ ...(one as object), ...extra }))
      : real(what, args)) as never);
  return () => invoke.mockImplementation(real as never);
}

describe("the ready card and private windows", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    vi.useRealTimers();
  });

  it("says nothing about private windows while they are not kept", async () => {
    scene.locale = "en";
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(WINDOWS);
    const { container } = render(<Ready />);
    await screen.findByText("CoPanda is ready");
    expect(container.querySelector(".ready-private")).toBeNull();
    expect(container.querySelector(".ready-bar i")?.getAttribute("style")).toContain(
      `${LASTS_MS}ms`,
    );
  });

  it("says private windows are kept until they close, with the twelve hour cap", async () => {
    scene.locale = "en";
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(WINDOWS);
    const restore = await settingsWith({
      "keeps-private-windows": true,
      "private-for": "until-closed",
    });
    const { container } = render(<Ready />);
    await screen.findByText("CoPanda is ready");
    const line = container.querySelector(".ready-private");
    expect(line).not.toBeNull();
    expect(line?.textContent).toContain("Private windows:");
    expect(line?.textContent).toContain("kept until you close them");
    expect(line?.textContent).toContain("12 h max.");
    expect(container.querySelector(".ready-bar i")?.getAttribute("style")).toContain(
      `${LASTS_PRIVATE_MS}ms`,
    );
    restore();
  });

  it("names the other spans without the cap", async () => {
    scene.locale = "en";
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(WINDOWS);
    const restore = await settingsWith({
      "keeps-private-windows": true,
      "private-for": "seven-days",
    });
    const { container } = render(<Ready />);
    await screen.findByText("CoPanda is ready");
    const line = container.querySelector(".ready-private");
    expect(line?.textContent).toContain("kept 7 days");
    expect(line?.textContent).not.toContain("12 h max.");
    restore();
  });

  it("does not mention private windows on a Mac even when the setting is on", async () => {
    scene.locale = "en";
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(MAC);
    const restore = await settingsWith({ "keeps-private-windows": true });
    const { container } = render(<Ready />);
    await screen.findByText("CoPanda is ready");
    expect(container.querySelector(".ready-private")).toBeNull();
    restore();
  });

  it("stays longer while private windows are kept", async () => {
    scene.locale = "en";
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(WINDOWS);
    const restore = await settingsWith({ "keeps-private-windows": true });
    vi.useFakeTimers({ shouldAdvanceTime: true });
    theWindow.close.mockClear();
    render(<Ready />);
    await screen.findByText("CoPanda is ready");
    await act(() => vi.advanceTimersByTimeAsync(0));
    await act(() => vi.advanceTimersByTimeAsync(LASTS_MS + 1000));
    expect(theWindow.close).not.toHaveBeenCalled();
    await act(() => vi.advanceTimersByTimeAsync(LASTS_PRIVATE_MS));
    expect(theWindow.close).toHaveBeenCalled();
    restore();
  });

  it("is a private notice only for a kept setting that is on, away from a Mac", () => {
    const on = { "keeps-private-windows": true } as never;
    const off = { "keeps-private-windows": false } as never;
    expect(keepsPrivate(on, false)).toBe(true);
    expect(keepsPrivate(on, true)).toBe(false);
    expect(keepsPrivate(off, false)).toBe(false);
    expect(keepsPrivate({} as never, false)).toBe(false);
    expect(keepsPrivate(null, false)).toBe(false);
  });
});

describe("midnight", () => {
  it("is the start of the local day", () => {
    const at = new Date(2026, 9, 16, 15, 42, 7);
    expect(midnight(at)).toBe(new Date(2026, 9, 16).getTime());
  });
});
