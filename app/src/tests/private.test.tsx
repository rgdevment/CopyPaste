import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Kept } from "../core";
import { adopt } from "../locales";
import History from "../ui/History";

const kept = (on?: boolean): Kept => ({
  locale: "en",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 5120,
  ...(on === undefined ? {} : { "keeps-private-windows": on }),
});

function onSystem(agent: string) {
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agent);
}

describe("keeping what is copied in private windows", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    adopt("es");
  });

  it("is a switch that starts off and turns on when pressed", async () => {
    adopt("en");
    onSystem("Mozilla/5.0 (Windows NT 10.0; Win64; x64)");
    const change = vi.fn();
    render(<History kept={kept()} change={change} />);
    const knob = await screen.findByRole("switch", { name: /private windows/i });
    expect(knob).toHaveAttribute("aria-checked", "false");
    await userEvent.click(knob);
    expect(change).toHaveBeenCalledWith({ "keeps-private-windows": true });
  });

  it("turns off when it was on", async () => {
    adopt("en");
    onSystem("Mozilla/5.0 (Windows NT 10.0; Win64; x64)");
    const change = vi.fn();
    render(<History kept={kept(true)} change={change} />);
    const knob = await screen.findByRole("switch", { name: /private windows/i });
    expect(knob).toHaveAttribute("aria-checked", "true");
    await userEvent.click(knob);
    expect(change).toHaveBeenCalledWith({ "keeps-private-windows": false });
  });

  it("is not offered on a Mac", async () => {
    adopt("en");
    onSystem("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)");
    render(<History kept={kept()} change={vi.fn()} />);
    await screen.findAllByRole("combobox");
    expect(screen.queryByRole("switch", { name: /private windows/i })).toBeNull();
  });
});
