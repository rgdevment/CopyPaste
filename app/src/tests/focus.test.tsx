import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import type { Kept } from "../core";
import { adopt } from "../locales";
import About from "../ui/About";
import Filters from "../ui/Filters";
import FontPicker from "../ui/FontPicker";
import History from "../ui/History";
import { AppRules, KindRules } from "../ui/KeepRules";
import Tokens from "../ui/Tokens";
import Welcome from "../ui/Welcome";
import { Living } from "./room";
import { scene as asked, theWindow } from "./setup";

const base: Kept = {
  locale: "en",
  theme: "light",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 0,
};

type Invoke = (what: string, args?: unknown) => Promise<unknown>;

const FONTS = Array.from({ length: 30 }, (_, at) => ({ id: `f${at}`, label: `Font ${at}` }));

function Picker() {
  const [chosen, pick] = useState<string | null>(null);
  return <FontPicker says="Font" first="System" others={FONTS} chosen={chosen} pick={pick} />;
}

const undo: (() => void)[] = [];

async function answering(answers: Record<string, () => Promise<unknown>>) {
  const { invoke } = await import("@tauri-apps/api/core");
  const real = vi.mocked(invoke).getMockImplementation() as Invoke;
  const calls: string[] = [];
  vi.mocked(invoke).mockImplementation(((what: string, args?: unknown) => {
    calls.push(what);
    return answers[what]?.() ?? real(what, args);
  }) as never);
  undo.push(() => vi.mocked(invoke).mockImplementation(real as never));
  return (what: string) => calls.filter((one) => one === what).length;
}

function held<T>() {
  let settle: (value: T) => void = () => {};
  const promise = new Promise<T>((done) => {
    settle = done;
  });
  return { promise, settle };
}

const button = (name: string | RegExp) => screen.getByRole("button", { name });

async function pressing(target: HTMLElement, keys = "{Enter}") {
  target.focus();
  await userEvent.keyboard(keys);
}

// an effect moves the focus once what it goes to is painted, so finding it can come first
const focused = (target: () => Element | null | undefined) =>
  waitFor(() => expect(target()).toHaveFocus());

beforeEach(() => adopt("en"));

afterEach(() => {
  while (undo.length > 0) undo.pop()?.();
  vi.restoreAllMocks();
});

describe.each([
  ["private windows", "Windows NT 10.0", /private windows/i, "Keep private copies"],
  ["screenshots", "Macintosh; Mac OS X", /screenshots/i, /./],
] as const)("the question about %s", (_, agent, name, yes) => {
  const open = async () => {
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(`Mozilla/5.0 (${agent})`);
    const written = vi.fn();
    render(
      <Living first={base} written={written}>
        {(kept, change) => <History kept={kept} change={change} />}
      </Living>,
    );
    const knob = await screen.findByRole("switch", { name });
    await pressing(knob);
    const answers = within(screen.getByRole("alertdialog")).getAllByRole("button");
    return { knob, written, no: answers[0], yes: answers[1] };
  };

  it("takes the focus on the answer that changes nothing", async () => {
    const { no, yes: agrees } = await open();
    expect(no).toHaveFocus();
    expect(agrees).toHaveAccessibleName(yes);
  });

  it("gives the focus to the switch even when a click never focused it", async () => {
    const { knob, no } = await open();
    no.blur();
    await userEvent.keyboard("{Escape}");
    expect(knob).toHaveFocus();
  });

  it.each(["{Escape}", "{Enter}"])("closes with %s and gives the focus back", async (key) => {
    const { knob, written } = await open();
    await userEvent.keyboard(key);
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(knob).toHaveFocus();
    expect(written).not.toHaveBeenCalled();
  });

  it("leaves the focus on the switch once it is accepted", async () => {
    await answering({
      screenshots: () => Promise.resolve({ offered: true, access: "granted", folder: null }),
    });
    const { knob, written, yes: agrees } = await open();
    await pressing(agrees);
    await waitFor(() => expect(written).toHaveBeenCalledTimes(1));
    expect(knob).toHaveFocus();
  });
});

describe("the question about private windows when it would erase", () => {
  it("gives the focus back to the switch when the erasing is refused", async () => {
    asked.taking = { items: 4, bytes: 0 };
    render(
      <Living first={base} written={() => {}}>
        {(kept, change) => <History kept={kept} change={change} />}
      </Living>,
    );
    const knob = await screen.findByRole("switch", { name: /private windows/i });
    await pressing(knob);
    await pressing(button("Keep private copies"));
    await screen.findByRole("alertdialog");
    await userEvent.keyboard("{Escape}");
    expect(knob).toHaveFocus();
  });
});

describe("screenshots that macOS refuses", () => {
  it("moves the focus to the button that opens the permission", async () => {
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue("Mozilla/5.0 (Macintosh; Mac OS X)");
    const looking = held<unknown>();
    await answering({ screenshots: () => looking.promise });
    render(
      <Living first={base} written={() => {}}>
        {(kept, change) => <History kept={kept} change={change} />}
      </Living>,
    );
    const knob = await screen.findByRole("switch", { name: /screenshots/i });
    await pressing(knob);
    await pressing(within(screen.getByRole("alertdialog")).getAllByRole("button")[1]);
    expect(knob).toHaveFocus();
    expect(knob).toHaveAttribute("aria-disabled", "true");
    expect(knob).not.toBeDisabled();
    await act(async () => looking.settle({ offered: true, access: "denied", folder: null }));
    await waitFor(() => expect(screen.queryByRole("switch", { name: /screenshots/i })).toBeNull());
    await waitFor(() => expect(document.activeElement).toHaveClass("strong"));
  });
});

describe("removing the rule of an app", () => {
  const rules = (...apps: string[]) => ({
    ...base,
    rules: apps.map((app) => ({ app, keep: "24h" })),
  });
  const living = (first: Kept) =>
    render(
      <Living first={first} written={() => {}}>
        {(kept) => <AppRules kept={kept} rows={[]} />}
      </Living>,
    );
  const crosses = () => screen.getAllByRole("button", { name: /^Remove/ });
  const names = () => screen.getAllByRole("combobox", { name: "App" }).slice(0, -1);
  const adding = () => screen.getAllByRole("combobox", { name: "App" }).at(-1);

  it("goes to the next row", async () => {
    living(rules("One", "Two", "Three"));
    await pressing(crosses()[1]);
    await waitFor(() => expect(names()).toHaveLength(2));
    expect(names()[1]).toHaveValue("Three");
    await focused(() => names()[1]);
  });

  it("goes to the row before when it was the last one", async () => {
    living(rules("One", "Two"));
    await pressing(crosses()[1]);
    await waitFor(() => expect(names()).toHaveLength(1));
    await focused(() => names()[0]);
  });

  it("goes to the field that adds one when none is left", async () => {
    living(rules("One"));
    await pressing(crosses()[0]);
    await waitFor(() => expect(names()).toHaveLength(0));
    await focused(adding);
  });

  it("stays on its own button when the erasing is refused", async () => {
    asked.taking = { items: 4, bytes: 0 };
    living(rules("One", "Two"));
    await pressing(crosses()[0]);
    await screen.findByRole("alertdialog");
    await focused(() => button("Cancel"));
    await userEvent.keyboard("{Enter}");
    expect(crosses()).toHaveLength(2);
    expect(crosses()[0]).toHaveFocus();
  });

  it("goes to the next row when the erasing is accepted", async () => {
    asked.taking = { items: 4, bytes: 0 };
    living(rules("One", "Two"));
    await pressing(crosses()[0]);
    const bar = await screen.findByRole("alertdialog");
    await pressing(within(bar).getAllByRole("button")[0]);
    await waitFor(() => expect(names()).toHaveLength(1));
    await focused(() => names()[0]);
  });
});

describe("a question that another one replaces", () => {
  it("still goes to the next row when the second is accepted", async () => {
    asked.taking = { items: 4, bytes: 0 };
    render(
      <Living
        first={{ ...base, rules: ["One", "Two", "Three"].map((app) => ({ app, keep: "24h" })) }}
        written={() => {}}
      >
        {(kept) => <AppRules kept={kept} rows={[]} />}
      </Living>,
    );
    const crosses = () => screen.getAllByRole("button", { name: /^Remove/ });
    await pressing(crosses()[0]);
    const first = await screen.findByRole("alertdialog");
    await pressing(crosses()[1]);
    await waitFor(() => expect(first).not.toBeInTheDocument());
    await pressing(within(screen.getByRole("alertdialog")).getAllByRole("button")[0]);
    await waitFor(() => expect(crosses()).toHaveLength(2));
    expect(screen.getAllByRole("combobox", { name: "App" })[1]).toHaveValue("Three");
    await focused(() => screen.getAllByRole("combobox", { name: "App" })[1]);
  });
});

describe("a span of one's own", () => {
  const custom = async (keys: "button" | "field") => {
    render(
      <Living first={base} written={() => {}}>
        {(kept) => <KindRules kept={kept} rows={[]} />}
      </Living>,
    );
    const span = screen.getByRole("combobox", { name: /Image/ });
    await userEvent.selectOptions(span, "custom");
    await pressing(keys === "button" ? button("Set") : screen.getByRole("spinbutton"));
    return span;
  };

  it.each(["button", "field"] as const)("returns to its list when set from the %s", async (by) => {
    const span = await custom(by);
    await waitFor(() => expect(span).toHaveValue("48h"));
    expect(screen.queryByRole("spinbutton")).toBeNull();
    await focused(() => span);
  });

  it("is where the focus returns when the erasing is refused", async () => {
    asked.taking = { items: 4, bytes: 0 };
    const span = await custom("button");
    await screen.findByRole("alert");
    await userEvent.keyboard("{Escape}");
    expect(span).toHaveFocus();
  });
});

describe("forgetting a tag", () => {
  const living = (...tags: string[]) =>
    render(
      <Living first={{ ...base, "own-tags": tags }} written={() => {}}>
        {(kept, change) => <Filters kept={kept} change={change} />}
      </Living>,
    );

  it("goes to the row beside it, and to the new name when none is left", async () => {
    await answering({ tag_forgotten: () => Promise.resolve(null) });
    living("one", "two");
    const forget = () => screen.getAllByRole("button", { name: /^(Remove|Forget|Delete)/ });
    await pressing(forget()[0]);
    const rows = within(screen.getByRole("list", { name: "Your tags" })).getAllByRole("listitem");
    expect(rows).toHaveLength(1);
    expect(within(rows[0]).getAllByRole("button")[0]).toHaveFocus();
    await pressing(forget()[0]);
    expect(screen.getByRole("textbox")).toHaveFocus();
  });
});

describe("clearing a colour", () => {
  const living = () =>
    render(
      <Living first={{ ...base, colors: { light: { accent: "#123456" } } }} written={() => {}}>
        {(kept, change) => (
          <Tokens kept={kept} choices={null} change={async (what) => void change(what)} />
        )}
      </Living>,
    );

  it("goes to its own colour, which shows the usual one again", async () => {
    const { container } = living();
    const field = container.querySelector<HTMLInputElement>(".token input");
    expect(field).toHaveValue("#123456");
    await pressing(container.querySelector(".token-clear") as HTMLElement);
    expect(container.querySelector(".token-clear")).toBeNull();
    expect(field).toHaveFocus();
    expect(field).not.toHaveValue("#123456");
  });

  it("goes to the chosen mode when every colour is put back", async () => {
    const { container } = living();
    await pressing(container.querySelector(".token-reset button") as HTMLElement);
    expect(container.querySelector(".token-reset")).toBeNull();
    expect(screen.getByRole("radio", { checked: true })).toHaveFocus();
  });
});

describe("a button whose work is under way", () => {
  const keepsFocus = async (press: HTMLElement, what: string, count: (what: string) => number) => {
    const before = count(what);
    await pressing(press);
    await waitFor(() => expect(count(what)).toBe(before + 1));
    expect(press).toHaveAttribute("aria-disabled", "true");
    expect(press).not.toBeDisabled();
    await userEvent.keyboard("{Enter}");
    await userEvent.click(press);
    expect(count(what)).toBe(before + 1);
    expect(press).toHaveFocus();
  };

  it("keeps the focus while the report is saved", async () => {
    const saving = held<string | null>();
    const count = await answering({ save_report: () => saving.promise });
    render(<About kept={base} change={() => Promise.resolve()} />);
    const press = button("Save a report…");
    await keepsFocus(press, "save_report", count);
    await act(async () => saving.settle(null));
    expect(press).not.toHaveAttribute("aria-disabled", "true");
  });

  it("keeps the focus while it looks for a version", async () => {
    let slow: Promise<unknown> | null = null;
    const answer = { route: "download", looked: true, ready: null };
    const count = await answering({ update_ready: () => slow ?? Promise.resolve(answer) });
    render(<About kept={base} change={() => Promise.resolve()} />);
    const press = await screen.findByRole("button", { name: "Check now" });
    await waitFor(() => expect(press).not.toHaveAttribute("aria-disabled", "true"));
    const looking = held<unknown>();
    slow = looking.promise;
    await keepsFocus(press, "update_ready", count);
    await act(async () => looking.settle(answer));
    expect(press).toHaveFocus();
  });

  it("installs a version only once", async () => {
    const installing = held<unknown>();
    const count = await answering({
      update_ready: () =>
        Promise.resolve({
          route: "download",
          looked: true,
          ready: { version: "9.0.0", installs: true },
        }),
      update_install: () => installing.promise,
    });
    const { container } = render(<About kept={base} change={() => Promise.resolve()} />);
    await waitFor(() => expect(container.querySelector(".newer .strong")).not.toBeNull());
    await keepsFocus(
      container.querySelector(".newer .strong") as HTMLElement,
      "update_install",
      count,
    );
  });
});

describe("copies", () => {
  const open = async () => {
    adopt("es");
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
  };

  it("exporting keeps the focus, runs once and says how it went", async () => {
    const saving = held<unknown>();
    const count = await answering({ save_backup: () => saving.promise });
    await open();
    const press = button("Exportar…");
    await pressing(press);
    await waitFor(() => expect(count("save_backup")).toBe(1));
    expect(press).toHaveAttribute("aria-disabled", "true");
    await userEvent.keyboard("{Enter}");
    expect(count("save_backup")).toBe(1);
    await act(async () => saving.settle({ path: "x", items: 3, missing: 0, bytes: 1 }));
    expect(press).toHaveFocus();
    expect(screen.getByText(/3 elementos/, { selector: '[role="status"]' })).toBeInTheDocument();
  });

  it("erasing the former history goes to the button that brings a copy", async () => {
    await open();
    await pressing(await screen.findByRole("button", { name: /Borrar la copia vieja|Borrar/ }));
    await pressing(within(await screen.findByRole("alertdialog")).getAllByRole("button")[0]);
    await screen.findByText(/41/, { selector: '[role="status"]' });
    await focused(() => button("Elegir archivo…"));
  });

  it("importing keeps the focus and says how it went", async () => {
    await open();
    const press = button("Elegir archivo…");
    await pressing(press);
    await pressing(await screen.findByRole("button", { name: "Importar igual" }));
    expect(
      await screen.findByText(/Llegaron 2 elementos/, { selector: '[role="status"]' }),
    ).toBeInTheDocument();
    expect(press).toHaveFocus();
  });

  it("a sealed copy returns the focus to where it was chosen", async () => {
    const loading = held<unknown>();
    const count = await answering({
      backup_sealed: () => Promise.resolve(true),
      load_backup: () => loading.promise,
    });
    await open();
    await pressing(button("Elegir archivo…"));
    await pressing(await screen.findByRole("button", { name: "Importar igual" }));
    const field = await screen.findByLabelText("Contraseña del respaldo");
    await focused(() => field);
    await userEvent.keyboard("hunter2hunter2{Enter}");
    expect(count("load_backup")).toBe(1);
    expect(field).not.toBeDisabled();
    await userEvent.keyboard("{Enter}x");
    expect(count("load_backup")).toBe(1);
    expect(field).toHaveValue("hunter2hunter2");
    await act(async () => loading.settle({ added: 2, already: 0, refused: 0 }));
    expect(screen.queryByLabelText("Contraseña del respaldo")).toBeNull();
    expect(button("Elegir archivo…")).toHaveFocus();
  });
});

describe("the list of fonts", () => {
  const open = async () => {
    vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(240);
    vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockReturnValue(30);
    render(<Picker />);
    await userEvent.click(button(/^Font/));
    return screen.getByRole("combobox");
  };
  const lit = () =>
    document.getElementById(
      screen.getByRole("combobox").getAttribute("aria-activedescendant") ?? "",
    )?.textContent;

  it("moves a page at a time and stops at the ends", async () => {
    await open();
    await userEvent.keyboard("{PageDown}");
    expect(lit()).toBe("Font 6");
    await userEvent.keyboard("{PageDown}{PageUp}");
    expect(lit()).toBe("Font 6");
    await userEvent.keyboard("{PageUp}{PageUp}");
    expect(lit()).toBe("System");
    await userEvent.keyboard("{PageDown}{PageDown}{PageDown}{PageDown}{PageDown}");
    expect(lit()).toBe("Font 29");
  });

  it("closes on Tab from its own button, so the browser moves on from there", async () => {
    const field = await open();
    expect(fireEvent.keyDown(field, { key: "Tab" })).toBe(true);
    expect(screen.queryByRole("listbox")).toBeNull();
    expect(button(/^Font/)).toHaveFocus();
  });

  it("returns to its button on Shift+Tab", async () => {
    const field = await open();
    expect(fireEvent.keyDown(field, { key: "Tab", shiftKey: true })).toBe(false);
    expect(button(/^Font/)).toHaveFocus();
  });
});

describe("the welcome", () => {
  const shown = async () => {
    const { listen } = await import("@tauri-apps/api/event");
    const call = [...vi.mocked(listen).mock.calls]
      .reverse()
      .find(([what]) => what === "panel-shown");
    act(() => (call as unknown as [string, (event: unknown) => void])[1]({ payload: null }));
  };

  beforeEach(() => {
    adopt("es");
    theWindow.close.mockClear();
  });

  it("puts the focus on the main button of every step", async () => {
    render(<Welcome />);
    const bring = await screen.findByRole("button", { name: "Importar historial" });
    await focused(() => bring);
    await userEvent.keyboard("{Enter}");
    await screen.findByText(/1180 elementos/);
    await focused(() => button("Siguiente"));
    await userEvent.keyboard("{Enter}");
    expect(button("Comenzar")).toHaveFocus();
    await userEvent.keyboard("{Enter}");
    expect(await screen.findByText("Pruébalo ahora")).toBeInTheDocument();
    await waitFor(() => expect(document.activeElement).toHaveClass("welcome-quiet"));
    await shown();
    expect(button("Siguiente")).toHaveFocus();
    await userEvent.keyboard("{Enter}");
    expect(screen.getByText("Junto al reloj")).toBeInTheDocument();
    expect(button("Siguiente")).toHaveFocus();
    await userEvent.keyboard("{Enter}");
    expect(screen.getByText("Lo esencial")).toBeInTheDocument();
    await userEvent.keyboard("{Enter}");
    expect(button("Entendido")).toHaveFocus();
  });

  it("brings the old history only once, with the focus still on the button", async () => {
    const bringing = held<unknown>();
    const count = await answering({ bring_former: () => bringing.promise });
    render(<Welcome />);
    const bring = await screen.findByRole("button", { name: "Importar historial" });
    await focused(() => bring);
    await userEvent.keyboard("{Enter}{Enter}");
    expect(count("bring_former")).toBe(1);
    expect(bring).toHaveAttribute("aria-disabled", "true");
    expect(bring).toHaveFocus();
  });

  it("keeps the focus when another shortcut is chosen", async () => {
    asked.greeting = { kind: "keys" };
    asked.bound = false;
    render(<Welcome />);
    const spare = await screen.findByRole("button", { name: "Alt + Shift + V" });
    asked.bound = true;
    await pressing(spare);
    await screen.findByText("Pruébalo ahora");
    await focused(() => button("Cerrar"));
  });

  it.each([
    { kind: "tour", former: false },
    { kind: "tour", former: true },
    { kind: "keys" },
    { kind: "news", versions: ["3.0.0"] },
  ])("closes with Esc like Skip: %o", async (greeting) => {
    asked.greeting = greeting;
    render(<Welcome />);
    await screen.findByRole("main");
    await waitFor(() => expect(document.activeElement).not.toBe(document.body));
    expect(theWindow.close).not.toHaveBeenCalled();
    await userEvent.keyboard("{Escape}");
    expect(theWindow.close).toHaveBeenCalledTimes(1);
  });
});
