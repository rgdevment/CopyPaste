import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Kept } from "../core";
import { adopt } from "../locales";
import Keys from "../ui/Keys";

const MAC = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15";
const WINDOWS = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36";

function kept(shortcut: string): Kept {
  return {
    locale: "en",
    theme: "system",
    shortcut,
    "plain-shortcut": "Alt+Shift+V",
    "forms-shortcut": "Ctrl+Alt+P",
    "hides-when-left": true,
    "keeps-days": 30,
    "images-quota-mb": 0,
  } as Kept;
}

async function unbound() {
  const { invoke } = await import("@tauri-apps/api/core");
  const real = vi.mocked(invoke).getMockImplementation();
  vi.mocked(invoke).mockImplementation(((what: string, args?: { role?: string }) => {
    if (what === "keys") {
      return Promise.resolve({
        wanted: "x",
        bound: args?.role !== undefined && args.role !== "panel",
      });
    }
    if (what === "spare") {
      return Promise.resolve([]);
    }
    return (real as (a: string, b?: unknown) => Promise<unknown>)(what, args);
  }) as never);
}

describe("the shortcut settings and the Windows key", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    adopt("es");
  });

  it("shows the saved shortcut with its Shift on Windows", async () => {
    adopt("en");
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(WINDOWS);
    render(<Keys kept={kept("Ctrl+Alt+Shift+V")} change={() => Promise.resolve()} />);
    expect(await screen.findByText("Ctrl + Alt + Shift + V")).toBeInTheDocument();
  });

  it("accepts Win+V off the Mac", async () => {
    adopt("en");
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(WINDOWS);
    const change = vi.fn(() => Promise.resolve());
    render(<Keys kept={kept("Ctrl+Alt+V")} change={change} />);
    const [panel] = await screen.findAllByRole("button", { name: /^Change: / });
    await userEvent.setup().click(panel);
    fireEvent.keyDown(panel, { code: "KeyV", metaKey: true });
    await waitFor(() => expect(change).toHaveBeenCalledWith({ shortcut: "Cmd+V" }));
    expect(screen.queryByText(/copies, cuts or pastes/)).toBeNull();
  });

  it("still refuses Ctrl+V off the Mac", async () => {
    adopt("en");
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(WINDOWS);
    const change = vi.fn(() => Promise.resolve());
    render(<Keys kept={kept("Ctrl+Alt+V")} change={change} />);
    const [panel] = await screen.findAllByRole("button", { name: /^Change: / });
    await userEvent.setup().click(panel);
    fireEvent.keyDown(panel, { code: "KeyV", ctrlKey: true });
    expect(await screen.findByText(/copies, cuts or pastes/)).toBeInTheDocument();
    expect(change).not.toHaveBeenCalled();
  });

  it("still refuses Cmd+V on the Mac", async () => {
    adopt("en");
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(MAC);
    const change = vi.fn(() => Promise.resolve());
    render(<Keys kept={kept("Ctrl+Alt+V")} change={change} />);
    const [panel] = await screen.findAllByRole("button", { name: /^Change: / });
    await userEvent.setup().click(panel);
    fireEvent.keyDown(panel, { code: "KeyV", metaKey: true });
    expect(await screen.findByText(/copies, cuts or pastes/)).toBeInTheDocument();
    expect(change).not.toHaveBeenCalled();
  });

  it("says Windows keeps a taken Win combination", async () => {
    adopt("en");
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(WINDOWS);
    await unbound();
    render(<Keys kept={kept("Cmd+V")} change={() => Promise.resolve()} />);
    expect(
      await screen.findByText(/Windows keeps that combination for itself/),
    ).toBeInTheDocument();
    expect(screen.getByText("Win + V")).toBeInTheDocument();
    expect(screen.queryByText(/Another program already uses/)).toBeNull();
  });

  it("keeps the old text for a taken combination without the Windows key", async () => {
    adopt("en");
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(WINDOWS);
    await unbound();
    render(<Keys kept={kept("Ctrl+Alt+V")} change={() => Promise.resolve()} />);
    expect(
      await screen.findByText(/Another program already uses that combination/),
    ).toBeInTheDocument();
    expect(screen.queryByText(/Windows keeps that combination/)).toBeNull();
  });
});
