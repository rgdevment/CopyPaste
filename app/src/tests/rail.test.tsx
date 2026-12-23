import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";

type Heard = (event: { payload: unknown }) => void;

async function heardOn(name: string): Promise<Heard> {
  const { listen } = await import("@tauri-apps/api/event");
  const call = vi.mocked(listen).mock.calls.find(([what]) => what === name) as
    | [string, Heard]
    | undefined;
  expect(call, `nobody is listening for «${name}»`).toBeDefined();
  return (call as [string, Heard])[1];
}

describe("the window", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("lands on the shortcuts when the panel asks for settings", async () => {
    render(<App />);
    await screen.findByLabelText("Idioma");

    const rail = await heardOn("rail");
    rail({ payload: "backup" });
    expect(await screen.findByText("Exportar")).toBeDefined();

    rail({ payload: "keys" });
    expect(await screen.findByText("Atajo del panel")).toBeDefined();
  });

  it("does not move when asked for a section that does not exist", async () => {
    render(<App />);
    await screen.findByLabelText("Idioma");

    const rail = await heardOn("rail");
    rail({ payload: "inventada" });
    await waitFor(() => {
      expect(screen.getByLabelText("Idioma")).toBeDefined();
    });
  });
});

describe("scrolling the window", () => {
  const opened = async () => {
    render(<App />);
    await screen.findByLabelText("Idioma");
    const pane = screen.getByRole("main");
    const scrollBy = vi.fn((by: ScrollToOptions) => {
      pane.scrollTop += by.top ?? 0;
    });
    Object.defineProperty(pane, "scrollBy", { value: scrollBy });
    return { pane, bar: screen.getByRole("navigation"), scrollBy };
  };

  it("opens every section at its top", async () => {
    const { pane } = await opened();
    pane.scrollTop = 120;
    await userEvent.click(screen.getByRole("button", { name: "Atajos de teclado" }));
    expect(screen.getByRole("main")).toBe(pane);
    expect(pane.scrollTop).toBe(0);
  });

  it("moves the section when the wheel turns over the side bar", async () => {
    const { pane, bar, scrollBy } = await opened();
    fireEvent.wheel(bar, { deltaY: 90 });
    expect(scrollBy).toHaveBeenCalledWith({ top: 90 });
    expect(pane.scrollTop).toBe(90);
  });

  it("leaves the section alone when the wheel zooms with Ctrl", async () => {
    const { bar, scrollBy } = await opened();
    fireEvent.wheel(bar, { deltaY: 90, ctrlKey: true });
    expect(scrollBy).not.toHaveBeenCalled();
  });

  it("leaves the section alone while the side bar has its own scroll", async () => {
    const { bar, scrollBy } = await opened();
    Object.defineProperty(bar, "scrollHeight", { value: 500 });
    Object.defineProperty(bar, "clientHeight", { value: 300 });
    fireEvent.wheel(bar, { deltaY: 90 });
    expect(scrollBy).not.toHaveBeenCalled();
  });
});
