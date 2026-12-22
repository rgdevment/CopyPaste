import { act, configure, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ChipsSeen, Kept, Matches, TagRule } from "../core";
import Filters from "../ui/Filters";
import { scene as asked } from "./setup";

configure({ asyncUtilTimeout: 4000 });

const base: Kept = {
  locale: "es",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 0,
};

const seen: ChipsSeen = {
  kinds: [{ key: "text", count: 5 }],
  tags: [{ key: "#casa", count: 1 }],
};

const casa: TagRule = { tag: "casa", how: "contains", text: "casa" };
const work: TagRule = { tag: "work", how: "regex", text: "W-\\d+" };

type Args = Record<string, unknown>;

let answers: Record<string, (args: Args) => Promise<unknown>>;
let sent: [string, Args][];
let restore: () => void;

const callsOf = (what: string) => sent.filter(([name]) => name === what).map(([, args]) => args);

beforeEach(async () => {
  const { invoke } = await import("@tauri-apps/api/core");
  const real = vi.mocked(invoke).getMockImplementation();
  sent = [];
  answers = {
    tag_matches: () => Promise.resolve({ items: 2, of: 5 }),
    tag_kept: () => Promise.resolve(1),
    tag_forgotten: () => Promise.resolve(),
  };
  vi.mocked(invoke).mockImplementation((what, args) => {
    sent.push([what, (args ?? {}) as Args]);
    const answer = answers[what];
    if (answer) return answer((args ?? {}) as Args);
    return real ? real(what, args) : Promise.reject(new Error(what));
  });
  restore = () => vi.mocked(invoke).mockImplementation(real ?? (() => Promise.resolve()));
  asked.chipsSeen = seen;
});

afterEach(() => {
  restore();
  vi.restoreAllMocks();
  vi.clearAllMocks();
});

const counts = (found: Matches) => {
  answers.tag_matches = () => Promise.resolve(found);
};

const pause = (ms = 400) => act(() => new Promise<void>((done) => setTimeout(done, ms)));

async function shown(kept: Kept = base, change = vi.fn()) {
  const view = render(<Filters kept={kept} change={change} />);
  await screen.findByRole("button", { name: "Regla de #casa" });
  return { change, view };
}

const pencil = (name = "#casa") => screen.getByRole("button", { name: `Regla de ${name}` });
const field = () => screen.getByRole("textbox", { name: "Texto o expresión" });
const save = () => screen.getByRole("button", { name: "Guardar la regla" });
const said = () => screen.getByRole("status");
const editor = () => screen.queryByRole("textbox", { name: "Texto o expresión" });

async function typed(text: string) {
  await userEvent.click(pencil());
  await userEvent.type(field(), text);
}

async function counted() {
  await waitFor(() => expect(save()).toBeEnabled());
}

function Held() {
  const [kept, setKept] = useState<Kept>(base);
  return <Filters kept={kept} change={(what) => setKept((was) => ({ ...was, ...what }))} />;
}

describe("the rule of a tag in its row", () => {
  it("says a tag without a rule is put only by hand", async () => {
    await shown();
    expect(screen.getByText("Solo a mano")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Regla de Texto" })).toBeNull();
  });

  it("says what each mode of rule looks for", async () => {
    asked.chipsSeen = {
      kinds: [],
      tags: [
        { key: "#casa", count: 1 },
        { key: "#work", count: 0 },
      ],
    };
    render(<Filters kept={{ ...base, "tag-rules": [casa, work] }} change={vi.fn()} />);
    const rows = within(await screen.findByRole("list", { name: "Tus etiquetas" })).getAllByRole(
      "listitem",
    );
    expect(rows[0]).toHaveTextContent("Sola, si contiene casa");
    expect(rows[1]).toHaveTextContent("Sola, con W-\\d+");
    expect(screen.queryByText("No se puede leer, así que no hace nada")).toBeNull();
  });

  it("marks the rule that cannot be read", async () => {
    const unread: ChipsSeen = { ...seen, unread: ["#CASA"] };
    asked.chipsSeen = unread;
    await shown({ ...base, "tag-rules": [{ ...casa, how: "regex", text: "FAC-(" }] });
    expect(screen.getByText("No se puede leer, así que no hace nada")).toBeInTheDocument();
  });

  it("forgets the vetoes of a tag that is removed with its cross", async () => {
    asked.chipsSeen = { kinds: [], tags: [] };
    const change = vi.fn();
    render(
      <Filters kept={{ ...base, "own-tags": ["casa"], "tag-rules": [casa] }} change={change} />,
    );
    await userEvent.click(await screen.findByRole("button", { name: /^Quitar #casa/ }));
    expect(change).toHaveBeenCalledWith({
      chips: [],
      "hidden-chips": [],
      "own-tags": [],
      "tag-rules": [],
    });
    expect(callsOf("tag_forgotten")).toEqual([{ tag: "#casa" }]);
  });
});

describe("the editor of the rule of a tag", () => {
  it("opens with the pencil, focused and empty, and closes with it", async () => {
    await shown();
    expect(pencil()).toHaveAttribute("aria-expanded", "false");
    await userEvent.click(pencil());
    expect(pencil()).toHaveAttribute("aria-expanded", "true");
    expect(field()).toHaveFocus();
    expect(field()).toHaveValue("");
    expect(screen.getByRole("radio", { name: "Contiene" })).toBeChecked();
    expect(said()).toHaveTextContent("Escribe algo para ver con qué coincide");
    expect(screen.queryByRole("button", { name: "Quitar la regla" })).toBeNull();
    await userEvent.click(pencil());
    expect(editor()).toBeNull();
  });

  it("opens with the rule the tag already has", async () => {
    await shown({ ...base, "tag-rules": [{ ...casa, how: "regex", text: "ca.a" }] });
    await userEvent.click(pencil());
    expect(field()).toHaveValue("ca.a");
    expect(screen.getByRole("radio", { name: "Regex" })).toBeChecked();
    expect(screen.getByRole("button", { name: "Quitar la regla" })).toBeInTheDocument();
  });

  it("starts in contains, with the text, for a mode it does not know", async () => {
    await shown({ ...base, "tag-rules": [{ ...casa, how: "regexp" as TagRule["how"] }] });
    await userEvent.click(pencil());
    expect(screen.getByRole("radio", { name: "Contiene" })).toBeChecked();
    expect(field()).toHaveValue("casa");
  });

  it("explains each mode under the field, and the field is described by it", async () => {
    await shown();
    await userEvent.click(pencil());
    expect(field()).toHaveAccessibleDescription(/No distingue mayúsculas ni tildes/);
    await userEvent.click(screen.getByRole("radio", { name: "Regex" }));
    expect(field()).toHaveAccessibleDescription(
      /Distingue mayúsculas y tildes\. Con \(\?i\) al inicio no distingue mayúsculas/,
    );
    expect(screen.queryByText("No distingue mayúsculas ni tildes")).toBeNull();
  });

  it("counts in the mode chosen, with the text trimmed, before saving", async () => {
    await shown();
    await userEvent.click(pencil());
    fireEvent.change(field(), { target: { value: "  ca  " } });
    expect(said()).toHaveTextContent("Contando…");
    expect(save()).toBeDisabled();
    await counted();
    expect(said()).toHaveTextContent("Coincide con 2 de 5 elementos con texto");
    expect(callsOf("tag_matches")).toEqual([{ how: "contains", text: "ca" }]);
    await userEvent.click(screen.getByRole("radio", { name: "Regex" }));
    await counted();
    expect(callsOf("tag_matches").at(-1)).toEqual({ how: "regex", text: "ca" });
  });

  it.each([
    [{ items: 5, of: 5 }, "Coincide con todo: 5 de 5 elementos con texto"],
    [{ items: 1, of: 1 }, "Coincide con todo: 1 de 1 elemento con texto"],
    [{ items: 0, of: 0 }, "Coincide con 0 de 0 elementos con texto"],
  ])("says %o as it is", async (found, words) => {
    counts(found);
    await shown();
    await typed("a");
    await counted();
    expect(said()).toHaveTextContent(words);
  });

  it.each([
    ["broken", "Esa expresión no se puede leer. Revisa los paréntesis y corchetes"],
    ["looks-around", "Esa expresión mira hacia delante o atrás"],
    ["refers-back", "Esa expresión repite un grupo"],
    ["too-big", "Esa expresión es demasiado grande"],
    ["not-counted", "No se pudo contar con qué coincide"],
  ])("says what is wrong on %s and saves nothing", async (why, words) => {
    answers.tag_matches = () => Promise.reject(why);
    const { change } = await shown();
    await typed("x");
    await waitFor(() => expect(said()).toHaveTextContent(words));
    expect(field()).toHaveAttribute("aria-invalid", "true");
    expect(save()).toBeDisabled();
    await userEvent.type(field(), "{Enter}");
    expect(change).not.toHaveBeenCalled();
    expect(callsOf("tag_kept")).toEqual([]);
  });

  it("saves nothing while there is no count", async () => {
    answers.tag_matches = () => new Promise(() => {});
    const { change } = await shown();
    await typed("x{Enter}");
    await pause();
    expect(save()).toBeDisabled();
    await userEvent.type(field(), "{Enter}");
    expect(change).not.toHaveBeenCalled();
  });

  it("saves nothing with nothing written", async () => {
    const { change } = await shown();
    await typed("   {Enter}");
    await pause();
    expect(save()).toBeDisabled();
    expect(callsOf("tag_matches")).toEqual([]);
    expect(change).not.toHaveBeenCalled();
  });

  it("does not take a count that arrives late for what is written now", async () => {
    const waiting: Record<string, (found: Matches) => void> = {};
    answers.tag_matches = (args) =>
      new Promise((answer) => {
        waiting[String(args.text)] = answer;
      });
    await shown();
    await typed("a");
    await waitFor(() => expect(waiting.a).toBeDefined());
    await userEvent.type(field(), "b");
    await waitFor(() => expect(waiting.ab).toBeDefined());
    await act(async () => waiting.ab?.({ items: 1, of: 9 }));
    await act(async () => waiting.a?.({ items: 7, of: 9 }));
    expect(said()).toHaveTextContent("Coincide con 1 de 9 elementos con texto");
  });

  it("saves the rule and only then tags what is kept", async () => {
    let landed: () => void = () => {};
    const change = vi.fn(
      () =>
        new Promise<void>((done) => {
          landed = done;
        }),
    );
    await shown(base, change);
    await typed("hogar");
    await counted();
    expect(
      screen.getByRole("checkbox", { name: "Ponerla también a lo ya guardado" }),
    ).toBeChecked();
    await userEvent.click(save());
    expect(change).toHaveBeenCalledWith({
      "tag-rules": [{ tag: "casa", how: "contains", text: "hogar" }],
      "own-tags": ["casa"],
    });
    expect(screen.getByRole("button", { name: "Guardando…" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Cancelar" })).toBeDisabled();
    await userEvent.type(field(), "{Escape}");
    expect(editor()).not.toBeNull();
    expect(callsOf("tag_kept")).toEqual([]);
    await act(async () => landed());
    await waitFor(() => expect(editor()).toBeNull());
    expect(callsOf("tag_kept")).toEqual([
      { rule: { tag: "casa", how: "contains", text: "hogar" } },
    ]);
    expect(pencil()).toHaveFocus();
    expect(callsOf("chips_seen")).toHaveLength(2);
  });

  it("saves without touching what is kept when the box is off", async () => {
    const { change } = await shown();
    await typed("hogar");
    await counted();
    await userEvent.click(screen.getByRole("checkbox"));
    await userEvent.click(save());
    await waitFor(() => expect(editor()).toBeNull());
    expect(change).toHaveBeenCalledTimes(1);
    expect(callsOf("tag_kept")).toEqual([]);
  });

  it("keeps the other rules and does not list the tag twice among the own ones", async () => {
    const { change } = await shown({ ...base, "own-tags": ["CASA"], "tag-rules": [casa, work] });
    await userEvent.click(pencil());
    await counted();
    await userEvent.click(save());
    expect(change).toHaveBeenCalledWith({ "tag-rules": [work, casa], "own-tags": ["CASA"] });
  });

  it("shows the saved rule in the row", async () => {
    render(<Held />);
    await screen.findByRole("button", { name: "Regla de #casa" });
    await typed("hogar");
    await counted();
    await userEvent.click(save());
    await waitFor(() => expect(editor()).toBeNull());
    expect(screen.getByText("hogar").closest("small")).toHaveTextContent("Sola, si contiene hogar");
  });

  it("says when what is kept could not be tagged and stays open", async () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    answers.tag_kept = () => Promise.reject("locked");
    await shown();
    await typed("hogar");
    await counted();
    await userEvent.click(save());
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "No se pudo poner la etiqueta a lo ya guardado",
    );
    expect(editor()).not.toBeNull();
    expect(save()).toBeEnabled();
  });

  it("leaves open the editor of another tag when a slow one finishes", async () => {
    asked.chipsSeen = {
      kinds: [],
      tags: [
        { key: "#casa", count: 1 },
        { key: "#work", count: 0 },
      ],
    };
    let finish = () => {};
    answers.tag_kept = () => new Promise<number>((done) => (finish = () => done(1)));
    await shown();
    await typed("casa");
    await counted();
    await userEvent.click(save());
    await waitFor(() => expect(callsOf("tag_kept")).toHaveLength(1));
    await userEvent.click(pencil("#work"));
    await userEvent.type(field(), "W-1");
    await act(async () => finish());
    expect(field()).toHaveValue("W-1");
    expect(field()).toHaveFocus();
  });

  it("removes the rule and takes no tag off", async () => {
    const { change } = await shown({ ...base, "tag-rules": [casa, work] });
    await userEvent.click(pencil());
    await userEvent.click(screen.getByRole("button", { name: "Quitar la regla" }));
    expect(change).toHaveBeenCalledWith({ "tag-rules": [work] });
    await waitFor(() => expect(editor()).toBeNull());
    expect(callsOf("tag_kept")).toEqual([]);
    expect(callsOf("tag_forgotten")).toEqual([]);
  });

  it("changes nothing when it is cancelled or left with Escape", async () => {
    const { change } = await shown({ ...base, "tag-rules": [casa] });
    await typed("zzz");
    await userEvent.click(screen.getByRole("button", { name: "Cancelar" }));
    expect(editor()).toBeNull();
    expect(pencil()).toHaveFocus();
    await userEvent.click(pencil());
    expect(field()).toHaveValue("casa");
    fireEvent.keyDown(field(), { key: "Escape" });
    expect(editor()).toBeNull();
    expect(pencil()).toHaveFocus();
    expect(change).not.toHaveBeenCalled();
  });
});
