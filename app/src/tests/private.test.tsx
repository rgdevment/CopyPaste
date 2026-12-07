import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Kept } from "../core";
import { adopt } from "../locales";
import History from "../ui/History";

const kept = (on?: boolean, span?: Kept["private-for"]): Kept => ({
  locale: "en",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 5120,
  ...(on === undefined ? {} : { "keeps-private-windows": on }),
  ...(span === undefined ? {} : { "private-for": span }),
});

const WINDOWS = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";

function onSystem(agent: string) {
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agent);
}

describe("keeping what is copied in private windows", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    adopt("es");
  });

  it("is a switch that starts off and asks before it turns on", async () => {
    adopt("en");
    onSystem(WINDOWS);
    const change = vi.fn();
    render(<History kept={kept()} change={change} />);
    const knob = await screen.findByRole("switch", { name: /private windows/i });
    expect(knob).toHaveAttribute("aria-checked", "false");
    expect(screen.queryByRole("alertdialog")).toBeNull();
    await userEvent.click(knob);
    expect(await screen.findByRole("alertdialog")).toBeInTheDocument();
    expect(change).not.toHaveBeenCalled();
  });

  it("sends nothing when the confirmation is cancelled", async () => {
    adopt("en");
    onSystem(WINDOWS);
    const change = vi.fn();
    render(<History kept={kept()} change={change} />);
    await userEvent.click(await screen.findByRole("switch", { name: /private windows/i }));
    await userEvent.click(await screen.findByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(change).not.toHaveBeenCalled();
  });

  it("turns on keeping until the window closes once the confirmation is accepted", async () => {
    adopt("en");
    onSystem(WINDOWS);
    const change = vi.fn();
    render(<History kept={kept()} change={change} />);
    await userEvent.click(await screen.findByRole("switch", { name: /private windows/i }));
    await userEvent.click(await screen.findByRole("button", { name: "Keep private copies" }));
    expect(change).toHaveBeenCalledTimes(1);
    expect(change).toHaveBeenCalledWith({
      "keeps-private-windows": true,
      "private-for": "until-closed",
    });
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it("keeps the span that was already chosen when it is turned on again", async () => {
    adopt("en");
    onSystem(WINDOWS);
    const change = vi.fn();
    render(<History kept={kept(false, "seven-days")} change={change} />);
    await userEvent.click(await screen.findByRole("switch", { name: /private windows/i }));
    await userEvent.click(await screen.findByRole("button", { name: "Keep private copies" }));
    expect(change).toHaveBeenCalledWith({
      "keeps-private-windows": true,
      "private-for": "seven-days",
    });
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
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it("shows the span to keep them for only while it is on", async () => {
    adopt("en");
    onSystem(WINDOWS);
    const { rerender } = render(<History kept={kept(false)} change={vi.fn()} />);
    await screen.findByRole("switch", { name: /private windows/i });
    expect(screen.queryByRole("combobox", { name: "Keep private items" })).toBeNull();
    rerender(<History kept={kept(true)} change={vi.fn()} />);
    expect(await screen.findByRole("combobox", { name: "Keep private items" })).toBeInTheDocument();
  });

  it("offers the four spans and starts on twelve hours when none was chosen", async () => {
    adopt("en");
    onSystem(WINDOWS);
    render(<History kept={kept(true)} change={vi.fn()} />);
    const select = await screen.findByRole("combobox", { name: "Keep private items" });
    expect(select).toHaveValue("twelve-hours");
    const offered = within(select)
      .getAllByRole("option")
      .map((one) => (one as HTMLOptionElement).value);
    expect(offered).toEqual(["until-closed", "twelve-hours", "seven-days", "like-history"]);
  });

  it("sends the span that is picked and nothing else", async () => {
    adopt("en");
    onSystem(WINDOWS);
    const change = vi.fn();
    render(<History kept={kept(true, "until-closed")} change={change} />);
    const select = await screen.findByRole("combobox", { name: "Keep private items" });
    expect(select).toHaveValue("until-closed");
    await userEvent.selectOptions(select, "seven-days");
    expect(change).toHaveBeenCalledWith({ "private-for": "seven-days" });
  });

  it("is not offered on a Mac", async () => {
    adopt("en");
    onSystem("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)");
    render(<History kept={kept()} change={vi.fn()} />);
    await screen.findAllByRole("combobox");
    expect(screen.queryByRole("switch", { name: /private windows/i })).toBeNull();
  });
});
