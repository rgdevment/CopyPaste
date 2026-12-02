import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Kept } from "../core";
import History from "../ui/History";
import { scene as asked } from "./setup";

const kept: Kept = {
  locale: "es",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 0,
};

const USUAL = { path: "C:UsersquienAppDataLocalCopyPaste", usual: true, unreachable: null };

async function movesAsked() {
  const { invoke } = await import("@tauri-apps/api/core");
  return vi.mocked(invoke).mock.calls.filter(([what]) => what === "move_data");
}

describe("choosing where the data lives", () => {
  afterEach(async () => {
    asked.lives = { ...USUAL };
    const { invoke } = await import("@tauri-apps/api/core");
    vi.mocked(invoke).mockClear();
  });

  it("moves the data to the folder picked and says where it went", async () => {
    const { open } = await import("@tauri-apps/plugin-dialog");
    vi.mocked(open).mockResolvedValueOnce("/donde/quiera");
    render(<History kept={kept} change={() => {}} />);
    await userEvent.click(await screen.findByRole("button", { name: "Mover…" }));
    expect(open).toHaveBeenLastCalledWith({ directory: true, multiple: false });
    await screen.findByText("Listo, tus datos viven ahora en /donde/quiera");
    expect((await movesAsked()).at(-1)?.[1]).toEqual({ to: "/donde/quiera" });
  });

  it("moves nothing when the picker is closed without choosing", async () => {
    const { open } = await import("@tauri-apps/plugin-dialog");
    vi.mocked(open).mockResolvedValueOnce(null);
    render(<History kept={kept} change={() => {}} />);
    await userEvent.click(await screen.findByRole("button", { name: "Mover…" }));
    await waitFor(() => expect(open).toHaveBeenCalled());
    expect(await movesAsked()).toHaveLength(0);
  });

  it("offers the usual folder back only when the data lives elsewhere", async () => {
    const first = render(<History kept={kept} change={() => {}} />);
    await screen.findByRole("button", { name: "Mover…" });
    expect(screen.queryByRole("button", { name: "Volver a la de siempre" })).toBeNull();
    first.unmount();

    asked.lives = { path: "D:DatosCoPanda", usual: false, unreachable: null };
    render(<History kept={kept} change={() => {}} />);
    await userEvent.click(await screen.findByRole("button", { name: "Volver a la de siempre" }));
    await waitFor(async () => expect((await movesAsked()).at(-1)?.[1]).toEqual({ to: null }));
  });

  it("warns when the chosen folder cannot be reached", async () => {
    asked.lives = { path: "E:LlaveroCoPanda", usual: false, unreachable: "E:LlaveroCoPanda" };
    render(<History kept={kept} change={() => {}} />);
    await screen.findByText(
      "E:LlaveroCoPanda no está disponible, así que no se guarda nada nuevo hasta que vuelva. Puedes volver a la de siempre o elegir otra",
    );
    expect(await screen.findByRole("button", { name: "Volver a la de siempre" })).toBeTruthy();
  });
});
