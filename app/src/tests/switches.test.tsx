import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { Kept } from "../core";
import { Knob, Line } from "../ui/Bits";
import General from "../ui/General";

const KEPT: Kept = {
  locale: "es",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 0,
};

const line = (press: () => void, asleep?: boolean) =>
  render(
    <Line says="Burbuja" why="Aparece junto al cursor">
      <Knob on={false} says="Burbuja" asleep={asleep} onPress={press} />
    </Line>,
  );

describe("the words next to a switch", () => {
  it("flip it once when the title is clicked", async () => {
    const press = vi.fn();
    line(press);
    await userEvent.click(screen.getByText("Burbuja"));
    expect(press).toHaveBeenCalledTimes(1);
  });

  it("flip it once when the explanation is clicked", async () => {
    const press = vi.fn();
    line(press);
    await userEvent.click(screen.getByText("Aparece junto al cursor"));
    expect(press).toHaveBeenCalledTimes(1);
  });

  it("do nothing while the switch is disabled", async () => {
    const press = vi.fn();
    line(press, true);
    await userEvent.click(screen.getByText("Burbuja"));
    await userEvent.click(screen.getByText("Aparece junto al cursor"));
    expect(press).not.toHaveBeenCalled();
  });

  it("describe the switch with the explanation", () => {
    line(vi.fn());
    expect(screen.getByRole("switch", { name: "Burbuja" })).toHaveAccessibleDescription(
      "Aparece junto al cursor",
    );
  });

  it("flip a switch of General from its title", async () => {
    const change = vi.fn(() => Promise.resolve());
    render(<General kept={KEPT} change={change} />);
    await userEvent.click(await screen.findByText("Ocultar al hacer clic fuera"));
    expect(change).toHaveBeenCalledTimes(1);
    expect(change).toHaveBeenCalledWith({ "hides-when-left": false });
  });
});
