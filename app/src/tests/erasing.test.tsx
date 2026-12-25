import { invoke } from "@tauri-apps/api/core";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import type { Kept, Taking } from "../core";
import EraseRoom, { useErasing } from "../ui/Erasing";
import History from "../ui/History";
import { inRoom } from "./room";
import { scene as asked } from "./setup";

const kept: Kept = {
  locale: "es",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 0,
};

const calls = (what: string) => vi.mocked(invoke).mock.calls.filter(([one]) => one === what);
const settled = () => new Promise((done) => setTimeout(done, 50));
const bar = () => document.querySelector<HTMLElement>(".foot");

const real = vi.mocked(invoke).getMockImplementation() as (
  what: string,
  args?: unknown,
) => Promise<unknown>;

beforeEach(() => {
  vi.mocked(invoke).mockClear();
});
afterEach(() => {
  vi.mocked(invoke).mockImplementation(real as never);
});

function Asker({ apply, always, taking }: { apply: () => void; always?: boolean; taking: Taking }) {
  const room = useErasing();
  return (
    <>
      <button
        type="button"
        onClick={() =>
          room.erase({
            origin: "one",
            from: "button",
            always,
            count: () => Promise.resolve(taking),
            apply,
          })
        }
      >
        Go
      </button>
      <button type="button" onClick={() => room.tell("Something to say")}>
        Tell
      </button>
    </>
  );
}

function asker(taking: Taking, always?: boolean) {
  const apply = vi.fn();
  render(
    <EraseRoom kept={kept} change={vi.fn()}>
      <Asker apply={apply} always={always} taking={taking} />
    </EraseRoom>,
  );
  return apply;
}

const go = () => userEvent.click(screen.getByRole("button", { name: "Go" }));

describe("the bar that asks before erasing", () => {
  it("applies at once, asking nothing, what would remove nothing new", async () => {
    const apply = asker({ items: 3, bytes: 0, extra: 0 });
    await go();
    await waitFor(() => expect(apply).toHaveBeenCalledTimes(1));
    expect(bar()).toBeNull();
  });

  it("asks even over zero items when it always asks", async () => {
    const apply = asker({ items: 0, bytes: 0, extra: 0 }, true);
    await go();
    expect(await screen.findByRole("alertdialog")).toBeInTheDocument();
    expect(apply).not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("button", { name: "Borrar y aplicar" }));
    await waitFor(() => expect(apply).toHaveBeenCalledTimes(1));
  });

  it("focuses Cancel for a question born from a button and gives the focus back", async () => {
    asker({ items: 2, bytes: 0, extra: 2 });
    await go();
    const question = await screen.findByRole("alertdialog");
    expect(question).toHaveAccessibleName(
      "Esto borra 2 elementos ahora mismo. No se puede deshacer",
    );
    const cancel = within(question).getByRole("button", { name: "Cancelar" });
    await waitFor(() => expect(cancel).toHaveFocus());
    await userEvent.click(cancel);
    expect(bar()).toBeNull();
    expect(screen.getByRole("button", { name: "Go" })).toHaveFocus();
  });

  it("does not apply twice on a second click", async () => {
    const apply = asker({ items: 2, bytes: 0, extra: 2 });
    await go();
    const confirm = await screen.findByRole("button", { name: "Borrar y aplicar" });
    fireEvent.click(confirm);
    fireEvent.click(confirm);
    await settled();
    expect(apply).toHaveBeenCalledTimes(1);
  });

  it("shows what it is told until it is closed", async () => {
    asker({ items: 0, bytes: 0, extra: 0 });
    await userEvent.click(screen.getByRole("button", { name: "Tell" }));
    expect(screen.getByRole("alert")).toHaveTextContent("Something to say");
    await userEvent.click(screen.getByRole("button", { name: "Cerrar" }));
    expect(bar()).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Tell" }));
    await userEvent.keyboard("{Escape}");
    expect(bar()).toBeNull();
  });
});

const history = () => {
  const change = vi.fn();
  const view = (section: string) => (
    <EraseRoom kept={kept} change={change} section={section}>
      <History kept={kept} change={change} />
    </EraseRoom>
  );
  const { rerender } = render(view("history"));
  return { change, visit: (section: string) => rerender(view(section)) };
};

const keep = () => screen.getByRole("combobox", { name: "Conservar" });

// React may draw the question before the effects that make it hear the keyboard have run
const askedAndListening = async () => {
  const heard = vi.spyOn(window, "addEventListener");
  await userEvent.selectOptions(keep(), "168h");
  await screen.findByRole("alert");
  await waitFor(() => expect(heard).toHaveBeenCalledWith("keydown", expect.any(Function)));
  heard.mockRestore();
};

describe("a question that is open", () => {
  it("keeps the focus on the list it was born from and announces itself", async () => {
    asked.taking = { items: 4, bytes: 0 };
    render(inRoom(kept, vi.fn(), <History kept={kept} change={vi.fn()} />));
    await userEvent.selectOptions(keep(), "168h");
    const question = await screen.findByRole("alert");
    expect(question).toHaveClass("foot");
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(keep()).toHaveFocus();
  });

  it("is one Tab away from the list it was born from, and Shift+Tab goes back", async () => {
    asked.taking = { items: 4, bytes: 0 };
    history();
    await askedAndListening();
    await userEvent.tab();
    expect(screen.getByRole("button", { name: "Borrar y aplicar" })).toHaveFocus();
    await userEvent.tab();
    expect(screen.getByRole("button", { name: "Cancelar" })).toHaveFocus();
    await userEvent.tab({ shift: true });
    await userEvent.tab({ shift: true });
    expect(keep()).toHaveFocus();
    await userEvent.tab({ shift: true });
    expect(keep()).not.toHaveFocus();
  });

  it("does not swallow Shift+Tab when nothing held the focus as it was asked", async () => {
    asker({ items: 2, bytes: 0, extra: 2 });
    fireEvent.click(screen.getByRole("button", { name: "Go" }));
    const confirm = await screen.findByRole("button", { name: "Borrar y aplicar" });
    await waitFor(() => expect(screen.getByRole("button", { name: "Cancelar" })).toHaveFocus());
    confirm.focus();
    await userEvent.tab({ shift: true });
    expect(screen.getByRole("button", { name: "Tell" })).toHaveFocus();
  });

  it("goes back to the list that asked, even after another control saves", async () => {
    asked.taking = { items: 4, bytes: 0 };
    const { change } = history();
    await askedAndListening();
    asked.taking = { items: 0, bytes: 0 };
    const quota = screen.getByRole("combobox", { name: "Espacio del historial" });
    await userEvent.selectOptions(quota, "512");
    await waitFor(() => expect(change).toHaveBeenCalledWith({ "images-quota-mb": 512 }));
    screen.getByRole("button", { name: "Borrar y aplicar" }).focus();
    await userEvent.tab({ shift: true });
    expect(keep()).toHaveFocus();
  });

  it("leaves Tab alone once it is answered", async () => {
    asked.taking = { items: 4, bytes: 0 };
    history();
    await userEvent.selectOptions(keep(), "168h");
    await userEvent.click(await screen.findByRole("button", { name: "Cancelar" }));
    keep().focus();
    await userEvent.tab();
    expect(screen.getByRole("combobox", { name: "Espacio del historial" })).toHaveFocus();
  });

  it("is cancelled by Escape, and the control goes back", async () => {
    asked.taking = { items: 4, bytes: 0 };
    const { change } = history();
    await askedAndListening();
    expect(keep()).toHaveValue("168h");
    await userEvent.keyboard("{Escape}");
    await settled();
    expect(bar()).toBeNull();
    expect(keep()).toHaveValue("720h");
    expect(change).not.toHaveBeenCalled();
  });

  it("is cancelled by leaving the section", async () => {
    asked.taking = { items: 4, bytes: 0 };
    const { change, visit } = history();
    await userEvent.selectOptions(keep(), "168h");
    await screen.findByRole("alert");
    visit("general");
    await settled();
    expect(bar()).toBeNull();
    expect(keep()).toHaveValue("720h");
    expect(change).not.toHaveBeenCalled();
  });

  it("never opens for a count that comes back after the section was left", async () => {
    let answer = (_: Taking) => {};
    vi.mocked(invoke).mockImplementation(((what: string, args?: unknown) =>
      what === "would_erase"
        ? new Promise<Taking>((done) => {
            answer = done;
          })
        : real(what, args)) as never);
    const { change, visit } = history();
    await userEvent.selectOptions(keep(), "168h");
    await waitFor(() => expect(calls("would_erase")).toHaveLength(1));
    visit("general");
    answer({ items: 4, bytes: 0, extra: 4 });
    await settled();
    expect(bar()).toBeNull();
    expect(change).not.toHaveBeenCalled();
  });

  it("never opens for a period that was changed while it was being counted", async () => {
    let answer = (_: Taking) => {};
    vi.mocked(invoke).mockImplementation(((what: string, args?: unknown) =>
      what === "would_erase"
        ? new Promise<Taking>((done) => {
            answer = done;
          })
        : real(what, args)) as never);
    history();
    const span = screen.getByRole("combobox", { name: "Qué borrar" });
    await userEvent.selectOptions(span, "all");
    await userEvent.click(screen.getByRole("button", { name: "Borrar…" }));
    await waitFor(() => expect(calls("would_erase")).toHaveLength(1));
    await userEvent.selectOptions(span, "hour");
    answer({ items: 4, bytes: 0, extra: 4 });
    await settled();
    expect(bar()).toBeNull();
    expect(calls("empty")).toHaveLength(0);
  });

  it("stays open while another control saves something that removes nothing", async () => {
    asked.taking = { items: 4, bytes: 0 };
    const { change } = history();
    await userEvent.selectOptions(keep(), "168h");
    await screen.findByRole("alert");
    asked.taking = { items: 0, bytes: 0 };
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Espacio del historial" }),
      "512",
    );
    await waitFor(() => expect(change).toHaveBeenCalledWith({ "images-quota-mb": 512 }));
    expect(bar()).not.toBeNull();
    expect(keep()).toHaveValue("168h");
    await userEvent.click(screen.getByRole("button", { name: "Borrar y aplicar" }));
    await waitFor(() => expect(change).toHaveBeenCalledWith({ keeps: null, "keeps-days": 7 }));
  });

  const confirming = async () => {
    asked.taking = { items: 4, bytes: 0 };
    const shown = history();
    await userEvent.selectOptions(keep(), "168h");
    const confirm = await screen.findByRole("button", { name: "Borrar y aplicar" });
    let answer = (_: Taking) => {};
    vi.mocked(invoke).mockClear();
    vi.mocked(invoke).mockImplementation(((what: string, args?: unknown) =>
      what === "would_erase"
        ? new Promise<Taking>((done) => {
            answer = done;
          })
        : real(what, args)) as never);
    await userEvent.click(confirm);
    await waitFor(() => expect(calls("would_erase")).toHaveLength(1));
    return { ...shown, answer: () => answer({ items: 4, bytes: 0, extra: 4 }) };
  };

  it("deletes nothing when it is cancelled while what was confirmed is counted again", async () => {
    const { change, answer } = await confirming();
    await userEvent.click(screen.getByRole("button", { name: "Cancelar" }));
    answer();
    await settled();
    expect(bar()).toBeNull();
    expect(change).not.toHaveBeenCalled();
    expect(keep()).toHaveValue("720h");
  });

  it("still applies what was confirmed when the section is left right after", async () => {
    const { change, visit, answer } = await confirming();
    visit("general");
    answer();
    await waitFor(() => expect(change).toHaveBeenCalledWith({ keeps: null, "keeps-days": 7 }));
  });

  it("counts the second of two changes only once the first one is saved", async () => {
    let save = () => {};
    vi.mocked(invoke).mockImplementation(((what: string, args?: unknown) =>
      what === "keep"
        ? new Promise((done) => {
            save = () => done((args as { config: unknown }).config);
          })
        : real(what, args)) as never);
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Historial" }));
    await userEvent.selectOptions(
      await screen.findByRole("combobox", { name: "Conservar" }),
      "168h",
    );
    await waitFor(() => expect(calls("keep")).toHaveLength(1));
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Espacio del historial" }),
      "512",
    );
    await settled();
    expect(calls("would_erase")).toHaveLength(1);
    save();
    await waitFor(() => expect(calls("would_erase")).toHaveLength(2));
  });

  it("is dropped by a click on the rail, and nothing is written", async () => {
    asked.taking = { items: 4, bytes: 0 };
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Historial" }));
    await userEvent.selectOptions(
      await screen.findByRole("combobox", { name: "Conservar" }),
      "168h",
    );
    await screen.findByText(/Esto borra 4 elementos/);
    await userEvent.click(screen.getByRole("button", { name: "General" }));
    await settled();
    expect(bar()).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Historial" }));
    expect(keep()).toHaveValue("720h");
    expect(calls("keep")).toHaveLength(0);
  });
});
