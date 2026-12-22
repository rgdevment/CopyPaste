import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  type ChipsSeen,
  chipRows,
  chipStrip,
  chipsForgotten,
  chipsHidden,
  chipsMoved,
  chipsReset,
  type Kept,
  KINDS,
  sameChip,
} from "../core";
import { adopt } from "../locales";
import Filters, { chipName } from "../ui/Filters";
import { scene as asked } from "./setup";

const base: Kept = {
  locale: "es",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 0,
};

const seen: ChipsSeen = {
  kinds: [
    { key: "text", count: 5 },
    { key: "link", count: 9 },
    { key: "code", count: 5 },
    { key: "image", count: 0 },
  ],
  tags: [
    { key: "#Work", count: 4 },
    { key: "#casa", count: 1 },
  ],
};

const keys = (list: { key: string }[]) => list.map((one) => one.key);

describe("the kinds there are", () => {
  afterEach(() => adopt("es"));

  it("knows the fifteen kinds", () => {
    expect(KINDS).toHaveLength(15);
    expect(new Set(KINDS).size).toBe(15);
  });

  it("names every kind the way the panel filters do", () => {
    adopt("en");
    for (const kind of KINDS) expect(chipName(kind)).not.toBe(kind);
  });
});

describe("the order of the chips", () => {
  it("by use goes by count, and a tie by name, kinds and tags apart", () => {
    const rows = chipRows(seen, base);
    expect(keys(rows.kinds)).toEqual(["link", "code", "text", "image"]);
    expect(keys(rows.tags)).toEqual(["#Work", "#casa"]);
  });

  it("brings in the tags made from here even when nothing carries them", () => {
    const rows = chipRows(seen, { ...base, "own-tags": ["Ideas", "work", "#Notas"] });
    expect(rows.tags).toEqual([
      { key: "#Work", count: 4, hidden: false },
      { key: "#casa", count: 1, hidden: false },
      { key: "#Ideas", count: 0, hidden: false },
      { key: "#Notas", count: 0, hidden: false },
    ]);
  });

  it("forgets a tag that only the order kept once nothing carries it", () => {
    const kept: Kept = { ...base, "chips-order": "by-hand", chips: ["#Vieja", "#casa", "text"] };
    expect(keys(chipRows(seen, kept).tags)).toEqual(["#casa", "#Work"]);
  });

  it("by hand follows the order kept and leaves what it does not list at the end", () => {
    const rows = chipRows(seen, {
      ...base,
      "chips-order": "by-hand",
      chips: ["text", "#casa", "image"],
    });
    expect(keys(rows.kinds)).toEqual(["text", "image", "link", "code"]);
    expect(keys(rows.tags)).toEqual(["#casa", "#Work"]);
  });

  it("marks as hidden a tag whatever its case or accents", () => {
    const rows = chipRows(
      { kinds: [], tags: [{ key: "#Café", count: 2 }] },
      { ...base, "hidden-chips": ["#cafe"] },
    );
    expect(rows.tags[0]?.hidden).toBe(true);
    expect(sameChip("#Café", "#CAFE")).toBe(true);
    expect(sameChip("text", "#text")).toBe(false);
    expect(sameChip("text", "Text")).toBe(false);
  });

  it("leaves out of the strip what is hidden and what holds nothing", () => {
    const rows = chipRows(seen, {
      ...base,
      "own-tags": ["Ideas"],
      "hidden-chips": ["code", "#casa"],
    });
    const strip = chipStrip(rows);
    expect(keys(strip.kinds)).toEqual(["link", "text"]);
    expect(keys(strip.tags)).toEqual(["#Work"]);
  });

  it("writes the whole order on a move, kinds first and tags after", () => {
    const rows = chipRows(seen, { ...base, "own-tags": ["Ideas"] });
    expect(chipsMoved(rows, false, 2, 0)).toEqual([
      "text",
      "link",
      "code",
      "image",
      "#Work",
      "#casa",
      "#Ideas",
    ]);
    expect(chipsMoved(rows, true, 0, 2)).toEqual([
      "link",
      "code",
      "text",
      "image",
      "#casa",
      "#Ideas",
      "#Work",
    ]);
  });

  it("hides and shows again the same chip", () => {
    expect(chipsHidden(base, "#Work")).toEqual(["#Work"]);
    expect(chipsHidden({ ...base, "hidden-chips": ["#work", "code"] }, "#Work")).toEqual(["code"]);
  });

  it("forgets a tag in the order, in the hidden list and among the ones made here", () => {
    const kept: Kept = {
      ...base,
      chips: ["text", "#Ideas", "#casa"],
      "hidden-chips": ["#ideas"],
      "own-tags": ["IDEAS", "Notas"],
    };
    expect(chipsForgotten(kept, "#Ideas")).toEqual({
      chips: ["text", "#casa"],
      "hidden-chips": [],
      "own-tags": ["Notas"],
      "tag-rules": [],
    });
  });

  it("returns to the factory order and leaves the tags made here alone", () => {
    expect(chipsReset()).toEqual({ "chips-order": "by-use", "hidden-chips": [], chips: [] });
    expect(Object.hasOwn(chipsReset(), "own-tags")).toBe(false);
  });
});

function Held() {
  const [kept, setKept] = useState<Kept>({ ...base, "chips-order": "by-hand" });
  return <Filters kept={kept} change={(what) => setKept((was) => ({ ...was, ...what }))} />;
}

describe("the panel filters in Settings", () => {
  afterEach(() => {
    vi.clearAllMocks();
  });

  const shown = async (kept: Kept, change = vi.fn()) => {
    asked.chipsSeen = seen;
    const view = render(<Filters kept={kept} change={change} />);
    await screen.findByRole("button", { name: "Regla de #Work" });
    return { change, view };
  };

  it("previews the strip as the panel will draw it", async () => {
    await shown({ ...base, "hidden-chips": ["code"] });
    const strip = screen.getByRole("list", { name: "Así se verá" });
    const pills = within(strip)
      .getAllByRole("listitem")
      .map((one) => one.textContent);
    expect(pills).toEqual(["Todo", "Enlace9", "Texto5", "#Work4", "#casa1"]);
    expect(strip.querySelector(".chips-divider")?.previousElementSibling).toHaveTextContent(
      "Texto5",
    );
  });

  it("lists every kind and tag with its count", async () => {
    await shown(base);
    const kinds = within(screen.getByRole("list", { name: "Tipos" })).getAllByRole("listitem");
    expect(kinds.map((one) => one.textContent)).toEqual([
      "Enlace9",
      "Código5",
      "Texto5",
      "Imagen0",
    ]);
    const tags = within(screen.getByRole("list", { name: "Tus etiquetas" })).getAllByRole(
      "listitem",
    );
    expect(tags.map((one) => one.textContent)).toEqual(["#WorkSolo a mano4", "#casaSolo a mano1"]);
  });

  it("hides a chip with its eye and shows it again", async () => {
    const { change } = await shown({ ...base, "hidden-chips": ["#casa"] });
    await userEvent.click(screen.getByRole("button", { name: "Ocultar Enlace" }));
    expect(change).toHaveBeenCalledWith({ "hidden-chips": ["#casa", "link"] });
    await userEvent.click(screen.getByRole("button", { name: "Mostrar #casa" }));
    expect(change).toHaveBeenCalledWith({ "hidden-chips": [] });
  });

  it("offers to remove only a tag that no item carries", async () => {
    const { change } = await shown({
      ...base,
      chips: ["#Ideas"],
      "hidden-chips": ["#Ideas"],
      "own-tags": ["Ideas"],
    });
    expect(screen.queryByRole("button", { name: /^Quitar #Work/ })).toBeNull();
    expect(screen.queryByRole("button", { name: /^Quitar Enlace/ })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: /^Quitar #Ideas/ }));
    expect(change).toHaveBeenCalledWith({
      chips: [],
      "hidden-chips": [],
      "own-tags": [],
      "tag-rules": [],
    });
  });

  it("moves nothing by use, and offers the arrows by hand", async () => {
    const { change, view } = await shown(base);
    expect(screen.queryByRole("button", { name: "Subir Texto" })).toBeNull();
    expect(document.querySelector(".chip-grip")).toBeNull();
    await userEvent.click(screen.getByRole("radio", { name: "A mano" }));
    expect(change).toHaveBeenCalledWith({ "chips-order": "by-hand" });

    view.rerender(<Filters kept={{ ...base, "chips-order": "by-hand" }} change={change} />);
    expect(document.querySelectorAll(".chip-grip")).toHaveLength(6);
    expect(screen.getByRole("button", { name: "Subir Enlace" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Bajar Imagen" })).toBeDisabled();
    await userEvent.click(screen.getByRole("button", { name: "Subir Texto" }));
    expect(change).toHaveBeenLastCalledWith({
      chips: ["link", "text", "code", "image", "#Work", "#casa"],
    });
    await userEvent.click(screen.getByRole("button", { name: "Bajar #Work" }));
    expect(change).toHaveBeenLastCalledWith({
      chips: ["link", "code", "text", "image", "#casa", "#Work"],
    });
  });

  it("drags a row by its handle to where it is let go", async () => {
    const { change } = await shown({ ...base, "chips-order": "by-hand" });
    const list = screen.getByRole("list", { name: "Tipos" });
    const rows = within(list).getAllByRole("listitem");
    rows.forEach((one, at) => {
      one.getBoundingClientRect = () => ({ top: at * 30, height: 30 }) as DOMRect;
    });
    const grip = rows[0]?.querySelector(".chip-grip") as HTMLElement;
    fireEvent.pointerDown(grip, { pointerId: 1, clientY: 10 });
    fireEvent.pointerMove(window, { pointerId: 1, clientY: 80 });
    expect(rows[0]?.querySelector(".chip-row")).toHaveClass("lifted");
    fireEvent.pointerUp(window, { pointerId: 1, clientY: 80 });
    expect(change).toHaveBeenCalledWith({
      chips: ["code", "text", "link", "image", "#Work", "#casa"],
    });
    expect(list.querySelector(".lifted")).toBeNull();
  });

  it("lets a drag that is called off change nothing", async () => {
    const { change } = await shown({ ...base, "chips-order": "by-hand" });
    const list = screen.getByRole("list", { name: "Tipos" });
    const grip = within(list)
      .getAllByRole("listitem")[1]
      ?.querySelector(".chip-grip") as HTMLElement;
    fireEvent.pointerDown(grip, { pointerId: 1, clientY: 10 });
    fireEvent.pointerCancel(window, { pointerId: 1 });
    fireEvent.pointerUp(window, { pointerId: 1, clientY: 80 });
    expect(change).not.toHaveBeenCalled();
  });

  it("keeps the focus on the arrow of the row it moves", async () => {
    asked.chipsSeen = seen;
    render(<Held />);
    await userEvent.click(await screen.findByRole("button", { name: "Bajar Enlace" }));
    expect(screen.getByRole("button", { name: "Bajar Enlace" })).toHaveFocus();
    await userEvent.keyboard("{Enter}");
    const kinds = within(screen.getByRole("list", { name: "Tipos" }));
    expect(kinds.getAllByRole("listitem").map((one) => one.textContent)).toEqual([
      "Código5",
      "Texto5",
      "Enlace9",
      "Imagen0",
    ]);
    await userEvent.keyboard("{Enter}");
    expect(screen.getByRole("button", { name: "Subir Enlace" })).toHaveFocus();
  });

  it("creates a tag from here, cleaned as the panel cleans it", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what, args) => {
      if (what === "tag_named") {
        const said = (args as { said: string }).said;
        return said === "enlace"
          ? Promise.reject("taken")
          : Promise.resolve(said.trim().replace(/\s+/g, "-"));
      }
      return real ? real(what, args) : Promise.reject(new Error(what));
    });
    const { change } = await shown({ ...base, chips: ["text"], "own-tags": ["Ideas"] });

    const field = screen.getByRole("textbox", { name: "Nombre de la etiqueta" });
    await userEvent.type(field, "enlace{Enter}");
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Ese nombre es de un tipo o un color de CoPanda; elige otro",
    );
    expect(change).not.toHaveBeenCalled();

    await userEvent.clear(field);
    await userEvent.type(field, "mi proyecto");
    expect(screen.queryByRole("alert")).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "+ Nueva" }));
    await waitFor(() =>
      expect(change).toHaveBeenCalledWith({ "own-tags": ["Ideas", "mi-proyecto"] }),
    );
    expect(field).toHaveValue("");
    vi.mocked(invoke).mockImplementation(real ?? (() => Promise.resolve()));
  });

  it("does not repeat a tag that is already there", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what, args) =>
      what === "tag_named"
        ? Promise.resolve("WORK")
        : real
          ? real(what, args)
          : Promise.reject(new Error(what)),
    );
    const { change } = await shown(base);
    await userEvent.type(screen.getByRole("textbox"), "WORK{Enter}");
    await waitFor(() => expect(screen.getByRole("textbox")).toHaveValue(""));
    expect(change).not.toHaveBeenCalled();
    vi.mocked(invoke).mockImplementation(real ?? (() => Promise.resolve()));
  });

  it("clears the name and what was said about it with Escape", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what, args) =>
      what === "tag_named"
        ? Promise.reject("taken")
        : real
          ? real(what, args)
          : Promise.reject(new Error(what)),
    );
    const { change } = await shown(base);
    const field = screen.getByRole("textbox", { name: "Nombre de la etiqueta" });
    await userEvent.type(field, "enlace{Enter}");
    expect(await screen.findByRole("alert")).toBeInTheDocument();
    await userEvent.keyboard("{Escape}");
    expect(field).toHaveValue("");
    expect(screen.queryByRole("alert")).toBeNull();
    expect(change).not.toHaveBeenCalled();
    vi.mocked(invoke).mockImplementation(real ?? (() => Promise.resolve()));
  });

  it("resets order and visibility, and drops what only a move had kept", async () => {
    const { change } = await shown({
      ...base,
      "chips-order": "by-hand",
      chips: ["text", "#Ideas", "#Vieja"],
      "hidden-chips": ["link"],
      "own-tags": ["Ideas"],
    });
    const tags = within(screen.getByRole("list", { name: "Tus etiquetas" })).getAllByRole(
      "listitem",
    );
    expect(tags.map((one) => one.textContent)).toEqual([
      "#IdeasSolo a mano0",
      "#WorkSolo a mano4",
      "#casaSolo a mano1",
    ]);
    await userEvent.click(screen.getByRole("button", { name: "Restablecer" }));
    expect(change).toHaveBeenCalledWith({ "chips-order": "by-use", "hidden-chips": [], chips: [] });
  });

  it("says there are no tags yet when there are none", async () => {
    asked.chipsSeen = { kinds: [], tags: [] };
    render(<Filters kept={base} change={vi.fn()} />);
    expect(await screen.findByText(/Aún no tienes etiquetas/)).toBeInTheDocument();
    expect(screen.getByText("Aún no hay nada que filtrar")).toBeInTheDocument();
  });
});
