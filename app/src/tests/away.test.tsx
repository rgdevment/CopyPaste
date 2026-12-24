import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import DataFolder from "../ui/DataFolder";
import { scene as asked } from "./setup";

const GONE = "E:LlaveroCoPanda";
const REFUSED = "the folder where CoPanda keeps its own was not found";
const USUAL = { path: "C:UsersquienAppDataLocalCopyPaste", usual: true, unreachable: null };

type Invoke = (what: string, args?: unknown) => Promise<unknown>;
type Heard = (event: { payload: unknown }) => void;

const hearing = new Map<string, Heard[]>();
let settingsFail = true;

async function wire() {
  const { invoke } = await import("@tauri-apps/api/core");
  const { listen } = await import("@tauri-apps/api/event");
  const real = vi.mocked(invoke).getMockImplementation() as Invoke;
  const realListen = vi.mocked(listen).getMockImplementation();
  vi.mocked(invoke).mockImplementation(((what: string, args?: unknown) => {
    if (what === "settings" && settingsFail) return Promise.reject(new Error(REFUSED));
    return real(what, args);
  }) as never);
  vi.mocked(listen).mockImplementation(((name: string, handler: Heard) => {
    hearing.set(name, [...(hearing.get(name) ?? []), handler]);
    return Promise.resolve(() => {});
  }) as never);
  return { invoke, listen, real, realListen };
}

function fire(name: string) {
  for (const handler of hearing.get(name) ?? []) handler({ payload: null });
}

async function callsTo(what: string) {
  const { invoke } = await import("@tauri-apps/api/core");
  return vi.mocked(invoke).mock.calls.filter(([one]) => one === what);
}

describe("the folder is away while the settings are opened", () => {
  let undo: () => void = () => {};

  beforeEach(async () => {
    settingsFail = true;
    hearing.clear();
    asked.lives = { path: GONE, usual: false, unreachable: GONE };
    const wired = await wire();
    undo = () => {
      vi.mocked(wired.invoke).mockImplementation(wired.real as never);
      vi.mocked(wired.listen).mockImplementation(wired.realListen as never);
    };
    vi.mocked(wired.invoke).mockClear();
  });

  afterEach(() => {
    undo();
    settingsFail = true;
    hearing.clear();
    asked.lives = { ...USUAL };
  });

  it("shows the notice and the way back instead of the raw error", async () => {
    render(<App />);
    await screen.findByText(
      `${GONE} no está disponible, así que no se guarda nada nuevo hasta que vuelva. Puedes volver a la de siempre o elegir otra`,
    );
    expect(await screen.findByRole("button", { name: "Volver a la de siempre" })).toBeTruthy();
    expect(screen.queryByText(new RegExp(REFUSED))).toBeNull();
  });

  it("goes back to the usual folder from the button", async () => {
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Volver a la de siempre" }));
    await waitFor(async () =>
      expect((await callsTo("move_data")).at(-1)?.[1]).toEqual({ to: null }),
    );
  });

  it("asks the settings again when the data moves and shows them once they answer", async () => {
    render(<App />);
    await screen.findByRole("button", { name: "Volver a la de siempre" });
    const before = (await callsTo("settings")).length;
    settingsFail = false;
    asked.lives = { ...USUAL };
    fire("moved");
    await waitFor(async () => expect((await callsTo("settings")).length).toBe(before + 1));
    expect(screen.queryByText(new RegExp(REFUSED))).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Historial" }));
    expect(await screen.findByLabelText("Conservar")).toHaveValue("720h");
  });

  it("opens on Backup, where the data folder lives, with no second notice to retry", async () => {
    render(<App />);
    await screen.findByRole("button", { name: "Volver a la de siempre" });
    expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent("Copia de seguridad");
    expect(screen.queryByRole("button", { name: "Reintentar" })).toBeNull();
  });

  it.each(["General", "Apariencia", "Atajos de teclado", "Filtros", "Historial", "Acerca de"])(
    "shows the notice with its retry on %s too",
    async (section) => {
      render(<App />);
      await screen.findByRole("button", { name: "Volver a la de siempre" });
      await userEvent.click(screen.getByRole("button", { name: section }));
      expect(screen.getByRole("button", { name: "Reintentar" })).toBeInTheDocument();
      expect(
        screen.getByText(new RegExp(`${GONE.replaceAll("\\", "\\\\")} no está`)),
      ).toBeInTheDocument();
    },
  );

  it("offers to try again from another pane and asks the settings once more", async () => {
    render(<App />);
    await screen.findByRole("button", { name: "Volver a la de siempre" });
    await userEvent.click(screen.getByRole("button", { name: "General" }));
    const retry = await screen.findByRole("button", { name: "Reintentar" });
    const before = (await callsTo("settings")).length;
    await userEvent.click(retry);
    await waitFor(async () => expect((await callsTo("settings")).length).toBe(before + 1));
  });

  it("asks the settings again when the folder is found", async () => {
    render(<App />);
    await screen.findByRole("button", { name: "Volver a la de siempre" });
    const before = (await callsTo("settings")).length;
    fire("found");
    await waitFor(async () => expect((await callsTo("settings")).length).toBe(before + 1));
  });
});

describe("the data folder card", () => {
  let undo: () => void = () => {};

  beforeEach(async () => {
    hearing.clear();
    settingsFail = false;
    asked.lives = { path: GONE, usual: false, unreachable: GONE };
    const wired = await wire();
    undo = () => {
      vi.mocked(wired.invoke).mockImplementation(wired.real as never);
      vi.mocked(wired.listen).mockImplementation(wired.realListen as never);
    };
    vi.mocked(wired.invoke).mockClear();
  });

  afterEach(() => {
    undo();
    hearing.clear();
    asked.lives = { ...USUAL };
  });

  it("shows where the data lives and the way back, without the keeping choices", async () => {
    settingsFail = true;
    render(<App />);
    expect(await screen.findByRole("button", { name: "Volver a la de siempre" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Mover…" })).toBeTruthy();
    expect(screen.queryByText("Conservar")).toBeNull();
    expect(screen.queryByText("Espacio del historial")).toBeNull();
  });

  it("asks where it lives again when the folder is found", async () => {
    render(<DataFolder />);
    await screen.findByRole("button", { name: "Volver a la de siempre" });
    const before = (await callsTo("where_it_lives")).length;
    asked.lives = { ...USUAL };
    fire("found");
    await waitFor(async () =>
      expect((await callsTo("where_it_lives")).length).toBeGreaterThan(before),
    );
    await waitFor(() =>
      expect(screen.queryByRole("button", { name: "Volver a la de siempre" })).toBeNull(),
    );
  });

  it("cannot open the folder while it is away", async () => {
    render(<DataFolder />);
    await screen.findByRole("button", { name: "Volver a la de siempre" });
    expect(screen.getByRole("button", { name: "Abrir carpeta" })).toBeDisabled();
  });

  it("can open the folder when it is there", async () => {
    asked.lives = { ...USUAL };
    render(<DataFolder />);
    await screen.findByRole("button", { name: "Mover…" });
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Abrir carpeta" })).toBeEnabled(),
    );
  });
});
