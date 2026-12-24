import { invoke } from "@tauri-apps/api/core";
import { cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App, { landing } from "../App";
import { type Kept, keepingAll } from "../core";
import { adopt, panelKeys } from "../locales";
import { scene as asked, forPanel } from "./setup";

describe("the window", () => {
  beforeEach(() => {
    adopt("es");
    document.documentElement.removeAttribute("data-theme");
  });

  it("opens on General, which is where the things touched once live", async () => {
    render(<App />);
    expect(await screen.findByRole("heading", { level: 1 })).toHaveTextContent("General");
    expect(await screen.findByLabelText("Idioma")).toBeDefined();
  });

  it("tells in General how to allow reading the clipboard when macOS refuses it", async () => {
    asked.trust = { offered: true, pastes: true, secureInput: false, clipboard: "denied" };
    render(<App />);
    expect(await screen.findByText(/Pegar desde otras apps/)).toBeInTheDocument();
  });

  it("stays quiet about reading the clipboard when it is allowed", async () => {
    asked.trust = { offered: true, pastes: true, secureInput: false, clipboard: "allowed" };
    render(<App />);
    expect(await screen.findByText("Permiso para pegar")).toBeInTheDocument();
    expect(screen.queryByText(/Pegar desde otras apps/)).toBeNull();
  });

  it("the shortcut and what the panel answers live in their own section", async () => {
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Atajos de teclado" }));
    expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent("Atajos de teclado");
    expect(await screen.findByText("Ctrl + Alt + V")).toBeDefined();
    expect(screen.getByText("Clic")).toBeDefined();
  });

  it("lists every shortcut that works anywhere, the usual paste only as a reminder", async () => {
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Atajos de teclado" }));
    expect(await screen.findByText("Pegar como se copió")).toBeDefined();
    expect(screen.getByText("Ctrl + V")).toBeDefined();
    expect(screen.getByText("Pegar en texto plano")).toBeDefined();
    expect(await screen.findByText("Alt + Shift + V")).toBeDefined();
    expect(screen.getByText("Pegar como…")).toBeDefined();
    expect(screen.getByText("Ctrl + Alt + P")).toBeDefined();
    for (const name of [
      "Cambiar: Atajo del panel",
      "Cambiar: Pegar en texto plano",
      "Cambiar: Pegar como…",
      "Quitar: Pegar en texto plano",
      "Quitar: Pegar como…",
    ]) {
      expect(screen.getByRole("button", { name })).toBeInTheDocument();
    }
  });

  it("a paste shortcut can be left without a combination", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Atajos de teclado" }));
    const [remove] = await screen.findAllByRole("button", { name: /^Quitar: / });
    await who.click(remove);
    const kept = vi
      .mocked(invoke)
      .mock.calls.filter(([what]) => what === "keep")
      .pop();
    const said = kept?.[1] as { config: Record<string, string> } | undefined;
    expect(said?.config["plain-shortcut"]).toBe("");
    expect(said?.config.shortcut).toBe("Ctrl+Alt+V");
  });

  it("refuses the combination every app pastes with", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Atajos de teclado" }));
    const changes = await screen.findAllByRole("button", { name: /^Cambiar: / });
    const before = vi.mocked(invoke).mock.calls.filter(([what]) => what === "keep").length;
    await who.click(changes[1]);
    const stop = await screen.findByRole("button", { name: /^Dejarlo como está: / });
    stop.focus();
    await who.keyboard("{Control>}[KeyV]{/Control}");
    expect(await screen.findByText(/la de copiar, cortar o pegar/)).toBeDefined();
    const after = vi.mocked(invoke).mock.calls.filter(([what]) => what === "keep").length;
    expect(after).toBe(before);
  });

  it("refuses a combination another CoPanda shortcut already answers to", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Atajos de teclado" }));
    const changes = await screen.findAllByRole("button", { name: /^Cambiar: / });
    const before = vi.mocked(invoke).mock.calls.filter(([what]) => what === "keep").length;
    await who.click(changes[2]);
    const stop = await screen.findByRole("button", { name: /^Dejarlo como está: / });
    stop.focus();
    await who.keyboard("{Alt>}{Shift>}[KeyV]{/Shift}{/Alt}");
    expect(await screen.findByText(/ya la usa otro atajo de CoPanda/)).toBeDefined();
    const after = vi.mocked(invoke).mock.calls.filter(([what]) => what === "keep").length;
    expect(after).toBe(before);
  });

  it("offers six sections and About, in this order, and nothing else", () => {
    render(<App />);
    const rail = screen.getByRole("navigation", { name: "Secciones" });
    const says = buttonsIn(rail).map((one) => one.textContent);
    expect(says).toEqual([
      "General",
      "Apariencia",
      "Atajos de teclado",
      "Filtros",
      "Historial",
      "Copia de seguridad",
      "Acerca de",
    ]);
  });

  it("lands on the section asked for, and on General when there is no such one", () => {
    expect(landing("#filters")).toBe("filters");
    expect(landing("#about")).toBe("about");
    expect(landing("#nowhere")).toBe("general");
  });

  it("opens the filters in a section of their own", async () => {
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Filtros" }));
    expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent("Filtros");
    expect(await screen.findByRole("list", { name: "Tipos" })).toBeInTheDocument();
  });

  it("lists what the panel answers in two tables, with nothing lost or said twice", async () => {
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Atajos de teclado" }));
    await screen.findByText("Con el panel abierto");
    const tables = screen.getAllByRole("table");
    expect(tables).toHaveLength(2);
    const said = tables.flatMap((one) =>
      within(one)
        .getAllByRole("row")
        .map((row) => row.textContent),
    );
    expect(said).toEqual(panelKeys(false, true).map((one) => `${one.keys}${one.does}`));
  });

  it("switches section when one is chosen", async () => {
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Historial" }));
    expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent("Historial");
    expect(await screen.findByLabelText("Conservar")).toHaveValue("720h");
  });

  it("the chosen theme is written on the root, which is what paints it", async () => {
    const who = userEvent.setup();
    render(<App />);
    await who.click(await screen.findByRole("button", { name: "Apariencia" }));
    const theme = within(await screen.findByRole("radiogroup", { name: "Tema" }));
    await who.click(theme.getByRole("radio", { name: "Claro" }));
    expect(document.documentElement.getAttribute("data-theme")).toBe("light");
    await who.click(theme.getByRole("radio", { name: "El del sistema" }));
    expect(document.documentElement.hasAttribute("data-theme")).toBe(false);
  });

  it("what changes is sent to be saved, it does not stay in the window", async () => {
    const who = userEvent.setup();
    const { invoke } = await import("@tauri-apps/api/core");
    render(<App />);
    await who.click(await screen.findByRole("button", { name: "Apariencia" }));
    const theme = within(await screen.findByRole("radiogroup", { name: "Tema" }));
    await who.click(theme.getByRole("radio", { name: "Oscuro" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ theme: "dark" }),
    });
  });

  it("its own title bar really minimizes and closes, it does not just draw them", async () => {
    const who = userEvent.setup();
    const { theWindow } = await import("./setup");
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Minimizar" }));
    expect(theWindow.minimize).toHaveBeenCalled();
    await who.click(screen.getByRole("button", { name: "Cerrar" }));
    expect(theWindow.close).toHaveBeenCalled();
  });

  it("choosing «Forever» is saved as zero, which is what the file understands", async () => {
    const who = userEvent.setup();
    const { invoke } = await import("@tauri-apps/api/core");
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Historial" }));
    await who.selectOptions(await screen.findByLabelText("Conservar"), "forever");
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("keep", {
        config: expect.objectContaining({ "keeps-days": 0 }),
      }),
    );
    expect(screen.queryByText(/invalid type/)).toBeNull();
  });

  it("starting with the session is decided by the system, not by the file", async () => {
    const who = userEvent.setup();
    const { invoke } = await import("@tauri-apps/api/core");
    render(<App />);
    const knob = await screen.findByLabelText("Arranca con la sesión");
    expect(knob).toHaveAttribute("aria-checked", "false");
    await who.click(knob);
    expect(invoke).toHaveBeenCalledWith("wake", { wanted: true });
    expect(await screen.findByLabelText("Arranca con la sesión")).toHaveAttribute(
      "aria-checked",
      "true",
    );
  });

  it("an installed Store copy shows who manages the startup instead of a switch", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation(((what: string, args?: never) =>
      what === "waking"
        ? Promise.resolve({ offered: true, wakes: false, theirs: false, managed: true })
        : real?.(what, args)) as never);
    render(<App />);
    expect(await screen.findByText(/Windows gestiona el arranque/)).toBeInTheDocument();
    expect(screen.queryByLabelText("Arranca con la sesión")).toBeNull();
    vi.mocked(invoke).mockImplementation(real as never);
  });

  it("warns when the panel is not working, instead of hiding it", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation(((what: string, args?: never) =>
      what === "trouble" ? Promise.resolve("history-unopened") : real?.(what, args)) as never);
    render(<App />);
    expect(await screen.findByText(/no se pudo abrir el historial/)).toBeDefined();
    expect(screen.getByText(/no se está guardando/)).toBeDefined();
    vi.mocked(invoke).mockImplementation(real as never);
  });

  it("does not invent panel problems when all is well", async () => {
    render(<App />);
    await screen.findByRole("button", { name: "General" });
    expect(screen.queryByText(/no se está guardando/)).toBeNull();
  });

  it("says the shortcut does not answer when another program has taken it", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation(((what: string, args?: never) =>
      what === "keys" && forPanel(args)
        ? Promise.resolve({ wanted: "Ctrl+Alt+V", bound: false })
        : real?.(what, args)) as never);
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Atajos de teclado" }));
    expect(await screen.findByText(/Otro programa ya usa esa combinación/)).toBeDefined();
    vi.mocked(invoke).mockImplementation(real as never);
  });

  it("offers the free combinations and adopts the one pressed", async () => {
    const who = userEvent.setup();
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation(((what: string, args?: never) =>
      what === "keys" && forPanel(args)
        ? Promise.resolve({ wanted: "Ctrl+Alt+V", bound: false })
        : real?.(what, args)) as never);
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Atajos de teclado" }));
    expect(await screen.findByText(/Estas están libres ahora mismo/)).toBeDefined();
    const offered = await screen.findByRole("button", { name: "Ctrl + Alt + Shift + V" });
    await who.click(offered);
    const asked = vi
      .mocked(invoke)
      .mock.calls.filter(([what]) => what === "keep")
      .pop();
    expect(asked).toBeDefined();
    const sent = asked?.[1] as { config: { shortcut: string } } | undefined;
    expect(sent?.config.shortcut).toBe("Ctrl+Alt+Shift+V");
    vi.mocked(invoke).mockImplementation(real as never);
  });

  it("says nothing about the shortcut when the system did give it up", async () => {
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Atajos de teclado" }));
    expect(await screen.findByText("Ctrl + Alt + V")).toBeDefined();
    expect(screen.queryByText(/Otro programa ya usa/)).toBeNull();
  });

  it("an image cap that is not in the list is shown as it is", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation(((what: string, args?: never) =>
      what === "settings"
        ? Promise.resolve({
            locale: "es",
            theme: "system",
            shortcut: "Ctrl+Alt+V",
            "hides-when-left": true,
            "keeps-days": 30,
            "images-quota-mb": 700,
          })
        : real?.(what, args)) as never);
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Historial" }));
    const picked = (await screen.findByLabelText("Espacio del historial")) as HTMLSelectElement;
    expect(picked.value).toBe("700");
    expect(screen.getByRole("option", { name: "700 MB" })).toBeDefined();
    vi.mocked(invoke).mockImplementation(real as never);
  });

  it("exporting writes the chosen file and says how much it kept", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const { save } = await import("@tauri-apps/plugin-dialog");
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
    await userEvent.click(await screen.findByRole("button", { name: "Exportar…" }));
    expect(save).toHaveBeenCalled();
    expect(invoke).toHaveBeenCalledWith(
      "save_backup",
      expect.objectContaining({ path: "/donde/quiera/CopyPaste.cpbackup" }),
    );
    expect(await screen.findByText("Guardado: 3 elementos")).toBeDefined();
  });

  it("without the lock ticked, exporting sends no password and warns the file is plain", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
    expect(await screen.findByText(/El archivo lleva tu historial sin cifrar/)).toBeDefined();
    expect(screen.queryByLabelText("Contraseña")).toBeNull();
    await userEvent.click(await screen.findByRole("button", { name: "Exportar…" }));
    expect(invoke).toHaveBeenCalledWith(
      "save_backup",
      expect.objectContaining({ path: "/donde/quiera/CopyPaste.cpbackup", password: null }),
    );
    expect(await screen.findByText("Guardado: 3 elementos")).toBeDefined();
  });

  it("locking the export asks for the password twice and sends it once both match", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
    await userEvent.click(await screen.findByLabelText(/Proteger con contraseña/));
    const first = (await screen.findByLabelText("Contraseña")) as HTMLInputElement;
    const again = screen.getByLabelText("Repite la contraseña") as HTMLInputElement;
    expect(screen.getByText(/Si olvidas la contraseña/)).toBeDefined();
    expect(screen.queryByText(/El archivo lleva tu historial sin cifrar/)).toBeNull();
    const button = screen.getByRole("button", { name: "Exportar…" }) as HTMLButtonElement;
    expect(button.disabled).toBe(true);

    await userEvent.type(first, "short-one");
    await userEvent.type(again, "short-one");
    expect(screen.getByText("Usa al menos 12 caracteres")).toBeDefined();
    expect(button.disabled).toBe(true);

    await userEvent.clear(first);
    await userEvent.clear(again);
    await userEvent.type(first, "a long enough secret");
    await userEvent.type(again, "a long enough secreX");
    expect(screen.getByText("Las dos contraseñas no coinciden")).toBeDefined();
    expect(button.disabled).toBe(true);

    await userEvent.clear(again);
    await userEvent.type(again, "a long enough secret");
    expect(button.disabled).toBe(false);
    await userEvent.click(button);
    expect(invoke).toHaveBeenCalledWith(
      "save_backup",
      expect.objectContaining({ password: "a long enough secret" }),
    );
    expect(await screen.findByText("Guardado con contraseña: 3 elementos")).toBeDefined();
    expect(screen.queryByLabelText("Contraseña")).toBeNull();
    await userEvent.click(screen.getByLabelText(/Proteger con contraseña/));
    expect((screen.getByLabelText("Contraseña") as HTMLInputElement).value).toBe("");
    expect((screen.getByLabelText("Repite la contraseña") as HTMLInputElement).value).toBe("");
  });

  describe("importing a sealed backup", () => {
    const sealed = async (rejection?: string) => {
      const { invoke } = await import("@tauri-apps/api/core");
      const real = vi.mocked(invoke).getMockImplementation();
      vi.mocked(invoke).mockImplementation(((what: string, args?: never) => {
        if (what === "backup_sealed") {
          return Promise.resolve(true);
        }
        if (what === "load_backup" && rejection) {
          return Promise.reject(rejection);
        }
        return real?.(what, args);
      }) as never);
      render(<App />);
      await userEvent.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
      await userEvent.click(await screen.findByRole("button", { name: "Elegir archivo…" }));
      await userEvent.click(await screen.findByRole("button", { name: "Importar igual" }));
      expect(await screen.findByText("Este archivo está protegido con contraseña")).toBeDefined();
      return { invoke, real };
    };

    it("asks for the password and sends it with the chosen file", async () => {
      const { invoke, real } = await sealed();
      expect(invoke).not.toHaveBeenCalledWith("load_backup", expect.anything());
      await userEvent.type(screen.getByLabelText("Contraseña del respaldo"), "hunter2hunter2");
      await userEvent.click(screen.getByRole("button", { name: "Abrir" }));
      expect(invoke).toHaveBeenCalledWith(
        "load_backup",
        expect.objectContaining({
          path: "/donde/quiera/CopyPaste.cpbackup",
          password: "hunter2hunter2",
        }),
      );
      expect(
        await screen.findByText("Llegaron 2 elementos · 1 elemento ya estaban y no se duplicaron"),
      ).toBeDefined();
      expect(screen.queryByLabelText("Contraseña del respaldo")).toBeNull();
      vi.mocked(invoke).mockImplementation(real as never);
    });

    it("a wrong password is said and the form stays for another try", async () => {
      const { invoke, real } = await sealed("wrong-password");
      await userEvent.type(screen.getByLabelText("Contraseña del respaldo"), "nope-nope-nope");
      await userEvent.click(screen.getByRole("button", { name: "Abrir" }));
      expect(await screen.findByText("Esa contraseña no abre este respaldo")).toBeDefined();
      const field = screen.getByLabelText("Contraseña del respaldo") as HTMLInputElement;
      expect(field.value).toBe("");
      vi.mocked(invoke).mockImplementation(real as never);
    });

    it("a damaged file is said and the form closes", async () => {
      const { invoke, real } = await sealed("damaged");
      await userEvent.type(screen.getByLabelText("Contraseña del respaldo"), "hunter2hunter2");
      await userEvent.click(screen.getByRole("button", { name: "Abrir" }));
      expect(
        await screen.findByText("El archivo está dañado o se modificó después de crearlo"),
      ).toBeDefined();
      expect(screen.queryByLabelText("Contraseña del respaldo")).toBeNull();
      vi.mocked(invoke).mockImplementation(real as never);
    });

    it("cancelling closes the form without trying anything", async () => {
      const { invoke, real } = await sealed();
      await userEvent.click(screen.getByRole("button", { name: "Cancelar" }));
      expect(screen.queryByLabelText("Contraseña del respaldo")).toBeNull();
      expect(invoke).not.toHaveBeenCalledWith("load_backup", expect.anything());
      vi.mocked(invoke).mockImplementation(real as never);
    });
  });

  it("importing brings what is missing and does not duplicate what was there", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
    await userEvent.click(await screen.findByRole("button", { name: "Elegir archivo…" }));
    await userEvent.click(await screen.findByRole("button", { name: "Importar igual" }));
    expect(invoke).toHaveBeenCalledWith(
      "load_backup",
      expect.objectContaining({ path: "/donde/quiera/CopyPaste.cpbackup" }),
    );
    expect(
      await screen.findByText("Llegaron 2 elementos · 1 elemento ya estaban y no se duplicaron"),
    ).toBeDefined();
  });

  it("says what is lost before bringing the 2.x history over", async () => {
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
    expect(
      await screen.findByText("1200 elementos guardados en CopyPaste 2 · 214.0 MB"),
    ).toBeDefined();
    expect(screen.getByText("Qué cruza y qué no").closest("details")).toContainElement(
      screen.getByText(/El resto llega en plano/),
    );
    expect(screen.getByText(/260 conservan sus estilos/)).toBeDefined();
    expect(screen.getByText(/El resto llega en plano/)).toBeDefined();
    expect(screen.getByText(/3 imágenes ya no están en el disco/)).toBeDefined();
    expect(screen.getByText(/Nada de CopyPaste 2 se toca ni se borra/)).toBeDefined();
  });

  it("warns about what the time you keep will take as soon as it arrives", async () => {
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
    expect(
      await screen.findByText(/860 elementos son más antiguos que el tiempo que guardas/),
    ).toBeDefined();
    expect(screen.getByText(/un gestor de contraseñas marca en privado/)).toBeDefined();
    expect(screen.getByText(/El panel se detiene mientras cruza/)).toBeDefined();
  });

  it("brings the history over and tells what arrived and what did not", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const who = userEvent.setup();
    render(<App />);
    await who.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
    await who.click(await screen.findByRole("button", { name: "Traer el historial" }));
    expect(invoke).toHaveBeenCalledWith("bring_former", expect.objectContaining({}));
    expect(
      await screen.findByText(
        "Llegaron 1180 elementos · 3 elementos sin su imagen · 860 elementos se fueron por el tiempo que guardas",
      ),
    ).toBeDefined();
  });

  it("once crossed, the 2.x stops being offered and says when it was", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation(async (what: string, args?: unknown) => {
      const said = await (real as (a: string, b?: unknown) => Promise<unknown>)(what, args);
      if (what !== "former") return said;
      return {
        ...(said as object),
        came: 1180,
        cameStill: 1180,
        cameAt: Date.UTC(2026, 9, 2, 12),
      };
    });
    try {
      const who = userEvent.setup();
      render(<App />);
      await who.click(await screen.findByRole("button", { name: "Copia de seguridad" }));

      expect(await screen.findByText(/Ya lo trajiste el/)).toBeDefined();
      expect(screen.getByText(/1180 elementos de CopyPaste 2 siguen aquí/)).toBeDefined();
      expect(screen.getByText(/Lo que borraste desde entonces no vuelve/)).toBeDefined();
      expect(screen.queryByRole("button", { name: "Traer el historial" })).toBeNull();
      expect(await screen.findByRole("button", { name: "Volver a revisar" })).toBeDefined();
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("deleting the 2.x data asks for confirmation before touching anything", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    vi.mocked(invoke).mockClear();
    const who = userEvent.setup();
    render(<App />);
    await who.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
    const button = await screen.findByRole("button", { name: "Borrar sus datos…" });
    await who.click(button);
    const question = await screen.findByRole("alertdialog");
    expect(question).toHaveTextContent(/CopyPaste 2 \(214\.0 MB\)/);
    expect(question).toHaveTextContent(/Los archivos que copiaste no se tocan/);
    expect(invoke).not.toHaveBeenCalledWith("drop_former");

    await who.click(within(question).getByRole("button", { name: "Cancelar" }));
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(invoke).not.toHaveBeenCalledWith("drop_former");

    await who.click(button);
    await who.click(await screen.findByRole("button", { name: "Borrar" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("drop_former"));
    expect(await screen.findByText("Borrado: 41 archivos")).toBeDefined();
    expect(screen.queryByRole("button", { name: "Borrar sus datos…" })).toBeNull();
  });

  it("asks to delete the 2.x data even when it holds nothing", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation(async (what: string, args?: unknown) => {
      const said = await (real as (a: string, b?: unknown) => Promise<unknown>)(what, args);
      return what === "former" ? { ...(said as object), items: 0 } : said;
    });
    try {
      render(<App />);
      await userEvent.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
      await userEvent.click(await screen.findByRole("button", { name: "Borrar sus datos…" }));
      expect(await screen.findByRole("alertdialog")).toBeInTheDocument();
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("takes the question about the 2.x data back when it starts being imported", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockClear();
    vi.mocked(invoke).mockImplementation((what: string, args?: unknown) =>
      what === "bring_former"
        ? new Promise(() => {})
        : (real as (a: string, b?: unknown) => Promise<unknown>)(what, args),
    );
    try {
      render(<App />);
      await userEvent.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
      await userEvent.click(await screen.findByRole("button", { name: "Borrar sus datos…" }));
      await screen.findByRole("alertdialog");
      await userEvent.click(screen.getByRole("button", { name: "Traer el historial" }));
      await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
      expect(invoke).toHaveBeenCalledWith("bring_former", expect.anything());
      expect(invoke).not.toHaveBeenCalledWith("drop_former");
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("has no CopyPaste 2 row when nothing of it is on this computer", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    asked.former = false;
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("former", expect.anything()));
    await screen.findByRole("button", { name: "Exportar…" });
    expect(screen.queryByText(/CopyPaste 2 ·|guardados en CopyPaste 2/)).toBeNull();
    expect(screen.queryByRole("button", { name: "Borrar sus datos…" })).toBeNull();
    expect(screen.queryByText("Qué cruza y qué no")).toBeNull();
  });

  it("says in the row that what CopyPaste 2 left could not be read", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what: string, args?: unknown) =>
      what === "former"
        ? Promise.reject(new Error("locked"))
        : (real as (a: string, b?: unknown) => Promise<unknown>)(what, args),
    );
    try {
      render(<App />);
      await userEvent.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
      expect(await screen.findByText(/No se pudo leer lo que dejó CopyPaste 2/)).toBeDefined();
      expect(screen.queryByRole("button", { name: "Borrar sus datos…" })).toBeNull();
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("changing the shortcut saves the combination pressed", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    render(<App />);
    await userEvent.click(screen.getByRole("button", { name: "Atajos de teclado" }));
    const [change] = await screen.findAllByRole("button", { name: /^Cambiar: / });
    await userEvent.click(change);
    const stop = await screen.findByRole("button", { name: /^Dejarlo como está: / });
    stop.focus();
    await userEvent.keyboard("{Control>}{Alt>}[F9]{/Alt}{/Control}");
    const kept = vi
      .mocked(invoke)
      .mock.calls.filter(([what]) => what === "keep")
      .pop();
    const said = kept?.[1] as { config: { shortcut: string } } | undefined;
    expect(said?.config.shortcut).toBe("Ctrl+Alt+F9");
  });

  it("emptying the history asks for confirmation before doing it", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    vi.mocked(invoke).mockClear();
    asked.taking = { items: 5, bytes: 0 };
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Historial" }));
    await userEvent.click(await screen.findByRole("button", { name: "Borrar…" }));
    const confirm = await screen.findByRole("button", { name: "Borrar" });
    expect(vi.mocked(invoke).mock.calls.some(([what]) => what === "empty")).toBe(false);
    await userEvent.click(confirm);
    await waitFor(() =>
      expect(vi.mocked(invoke).mock.calls.some(([what]) => what === "empty")).toBe(true),
    );
  });

  it("offers four periods to clear, starting with the last hour", async () => {
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Historial" }));
    const span = await screen.findByRole("combobox", { name: "Qué borrar" });
    const options = within(span)
      .getAllByRole("option")
      .map((one) => (one as HTMLOptionElement).value);
    expect(options).toEqual(["hour", "week", "month", "all"]);
    expect((span as HTMLSelectElement).value).toBe("hour");
  });

  it("clears the period that was chosen", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    asked.taking = { items: 5, bytes: 0 };
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Historial" }));
    await userEvent.click(await screen.findByRole("button", { name: "Borrar…" }));
    await userEvent.click(await screen.findByRole("button", { name: "Borrar" }));
    expect(
      await screen.findByText("Listo, se borró lo copiado en ese tiempo. Lo anclado se queda"),
    ).toBeTruthy();
    const first = vi
      .mocked(invoke)
      .mock.calls.filter(([what]) => what === "empty")
      .pop();
    expect(first?.[1]).toEqual({ span: "hour" });

    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Qué borrar" }), "month");
    await userEvent.click(screen.getByRole("button", { name: "Borrar…" }));
    await userEvent.click(await screen.findByRole("button", { name: "Borrar" }));
    await waitFor(() =>
      expect(
        vi
          .mocked(invoke)
          .mock.calls.filter(([what]) => what === "empty")
          .pop()?.[1],
      ).toEqual({ span: "month" }),
    );
  });

  it("says all that was copied is gone only after clearing everything", async () => {
    asked.taking = { items: 5, bytes: 0 };
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Historial" }));
    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Qué borrar" }), "all");
    await userEvent.click(screen.getByRole("button", { name: "Borrar…" }));
    expect(screen.queryByText("Listo, se borró lo copiado. Lo anclado se queda")).toBeNull();
    await userEvent.click(await screen.findByRole("button", { name: "Borrar" }));
    expect(await screen.findByText("Listo, se borró lo copiado. Lo anclado se queda")).toBeTruthy();
  });

  it("changing the period takes back the question and nothing is cleared", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    vi.mocked(invoke).mockClear();
    asked.taking = { items: 5, bytes: 0 };
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Historial" }));
    await userEvent.click(await screen.findByRole("button", { name: "Borrar…" }));
    expect(await screen.findByRole("alertdialog")).toBeTruthy();
    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Qué borrar" }), "week");
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(screen.queryByRole("button", { name: "Borrar" })).toBeNull();
    expect(screen.getByRole("button", { name: "Borrar…" })).toBeTruthy();
    expect(vi.mocked(invoke).mock.calls.some(([what]) => what === "empty")).toBe(false);
  });

  it("does not claim to be up to date while nobody has checked", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what: string, args?: unknown) => {
      if (what === "update_ready") return new Promise(() => {});
      return (real as (a: string, b?: unknown) => Promise<unknown>)(what, args);
    });
    try {
      const who = userEvent.setup();
      render(<App />);
      await who.click(screen.getByRole("button", { name: "Acerca de" }));
      expect(await screen.findByText(/Se mira una vez al día/)).toBeDefined();
      expect(screen.queryByText("Estás en la última versión")).toBeNull();
      expect(document.querySelector(".newer")).toBeNull();
      expect(screen.queryByText("Recibir versiones de prueba")).toBeNull();
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("only a copy installed from the Store asks to be rated there", async () => {
    render(<App />);
    await userEvent.click(screen.getByRole("button", { name: "Acerca de" }));
    expect(await screen.findByText("Dale una estrella")).toBeDefined();
    expect(screen.queryByText("Valórala en la Store")).toBeNull();

    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what: string, args?: unknown) => {
      if (what === "install_route") {
        return Promise.resolve("store");
      }
      return (real as (a: string, b?: unknown) => Promise<unknown>)(what, args);
    });
    try {
      cleanup();
      render(<App />);
      await userEvent.click(screen.getByRole("button", { name: "Acerca de" }));
      expect(await screen.findByText("Valórala en la Store")).toBeDefined();
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("a Store copy that has not asked claims nothing and can ask the Store", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what: string, args?: unknown) => {
      if (what === "update_ready") {
        return Promise.resolve({ route: "store", looked: false, ready: null });
      }
      return (real as (a: string, b?: unknown) => Promise<unknown>)(what, args);
    });
    try {
      render(<App />);
      await userEvent.click(screen.getByRole("button", { name: "Acerca de" }));
      expect(await screen.findByText("La Microsoft Store se encarga")).toBeDefined();
      expect(screen.queryByText("Estás en la última versión")).toBeNull();
      expect(document.querySelector(".newer")).toBeNull();
      expect(screen.getByRole("button", { name: "Buscar ahora" })).toBeDefined();
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("says you are up to date only after having looked", async () => {
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Acerca de" }));
    expect(await screen.findByText("Estás en la última versión")).toBeDefined();
    expect(document.querySelector(".newer")).toBeNull();
  });

  it("offers to install the version it found, and installs it", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what: string, args?: unknown) => {
      if (what === "update_ready") {
        return Promise.resolve({
          route: "download",
          looked: true,
          ready: { version: "3.1.0", installs: true },
        });
      }
      return (real as (a: string, b?: unknown) => Promise<unknown>)(what, args);
    });
    try {
      const who = userEvent.setup();
      render(<App />);
      await who.click(screen.getByRole("button", { name: "Acerca de" }));
      expect(await screen.findByText("La versión 3.1.0 ya está disponible")).toBeDefined();
      expect(document.querySelector(".newer")).not.toBeNull();
      await who.click(screen.getByRole("button", { name: "Actualizar" }));
      expect(invoke).toHaveBeenCalledWith("update_install");
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("if the version is gone, it says so and stops offering it", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what: string, args?: unknown) => {
      if (what === "update_ready") {
        return Promise.resolve({
          route: "download",
          looked: true,
          ready: { version: "3.1.0", installs: true },
        });
      }
      if (what === "update_install") {
        return Promise.reject("gone");
      }
      return (real as (a: string, b?: unknown) => Promise<unknown>)(what, args);
    });
    try {
      const who = userEvent.setup();
      render(<App />);
      await who.click(screen.getByRole("button", { name: "Acerca de" }));
      await who.click(await screen.findByRole("button", { name: "Actualizar" }));
      expect(await screen.findByText(/ya no está disponible/)).toBeDefined();
      expect(screen.queryByRole("button", { name: "Actualizar" })).toBeNull();
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("a check that fails does not claim to be up to date", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what: string, args?: unknown) => {
      if (what === "update_ready") return Promise.reject("offline");
      return (real as (a: string, b?: unknown) => Promise<unknown>)(what, args);
    });
    try {
      render(<App />);
      await userEvent.click(screen.getByRole("button", { name: "Acerca de" }));
      expect(await screen.findByText(/Revisa tu conexión/)).toBeDefined();
      expect(screen.queryByText("Estás en la última versión")).toBeNull();
      expect(document.querySelector(".newer")).toBeNull();
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("the version comes from the program itself, not from text written by hand", async () => {
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Acerca de" }));
    expect(await screen.findByText("3.0.0")).toBeDefined();
  });

  it("a link that cannot be opened is said, not swallowed", async () => {
    const who = userEvent.setup();
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what: string, args?: unknown) => {
      if (what === "open_web") return Promise.reject(new Error("forbidden"));
      return (real as (a: string, b?: unknown) => Promise<unknown>)(what, args);
    });
    try {
      render(<App />);
      await who.click(screen.getByRole("button", { name: "Acerca de" }));
      await who.click(await screen.findByRole("button", { name: /Dale una estrella/ }));
      expect(await screen.findByText(/No se pudo abrir/)).toBeDefined();
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("links go out through the same door, the one that knows about TaBear", async () => {
    const who = userEvent.setup();
    const { invoke } = await import("@tauri-apps/api/core");
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Acerca de" }));
    await who.click(await screen.findByRole("button", { name: /Dale una estrella/ }));
    expect(invoke).toHaveBeenCalledWith(
      "open_web",
      expect.objectContaining({ url: "https://github.com/rgdevment/CopyPaste" }),
    );
  });

  it("without TaBear it is recommended, and with it it only says links already open through it", async () => {
    const who = userEvent.setup();
    const { invoke } = await import("@tauri-apps/api/core");
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Acerca de" }));
    expect(await screen.findByText(/Elige con qué navegador se abre cada enlace/)).toBeDefined();
    expect(screen.queryByText(/tus enlaces salen por él/)).toBeNull();
    await who.click(screen.getByRole("button", { name: /TaBear/ }));
    expect(invoke).toHaveBeenCalledWith(
      "open_web",
      expect.objectContaining({ url: "https://www.tabear.app/" }),
    );

    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what: string, args?: unknown) => {
      if (what === "linkunbound_here") return Promise.resolve(true);
      return (real as (a: string, b?: unknown) => Promise<unknown>)(what, args);
    });
    try {
      cleanup();
      render(<App />);
      await who.click(screen.getByRole("button", { name: "Acerca de" }));
      expect(await screen.findByText(/tus enlaces salen por él/)).toBeDefined();
      expect(screen.queryByText(/Elige con qué navegador se abre cada enlace/)).toBeNull();
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("the backup warns about the 2.x and what is lost by bringing it over", async () => {
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Copia de seguridad" }));
    expect(await screen.findByText(/214\.0 MB/)).toBeDefined();
    expect(screen.getByText(/El resto llega en plano/)).toBeDefined();
  });

  it("choosing English changes the whole window, not just the language row", async () => {
    const who = userEvent.setup();
    const { invoke } = await import("@tauri-apps/api/core");
    render(<App />);
    await who.selectOptions(await screen.findByLabelText("Idioma"), "en");
    expect(await screen.findByRole("button", { name: "History" })).toBeDefined();
    await who.click(screen.getByRole("button", { name: "Appearance" }));
    expect(screen.getByRole("radiogroup", { name: "Theme" })).toBeDefined();
    await who.click(screen.getByRole("button", { name: "About" }));
    expect(screen.getByText("All local")).toBeDefined();
    expect(invoke).toHaveBeenCalledWith("relabel", { locale: "en" });
  });

  it("About puts updates first and can show the welcome again", async () => {
    const who = userEvent.setup();
    const { invoke } = await import("@tauri-apps/api/core");
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Acerca de" }));
    expect(screen.getAllByRole("heading", { level: 2 })[0]).toHaveTextContent("Actualizaciones");
    await who.click(screen.getByRole("button", { name: "Ver la bienvenida" }));
    expect(invoke).toHaveBeenCalledWith("tour");
  });

  it("About says what it is and that nothing leaves this machine", async () => {
    const who = userEvent.setup();
    render(<App />);
    await who.click(screen.getByRole("button", { name: "Acerca de" }));
    expect(screen.getByText(/sin telemetría/i)).toBeDefined();
    expect(screen.getByText("Todo local")).toBeDefined();
    expect(screen.getByText("Sin nube")).toBeDefined();
  });
});

function buttonsIn(rail: HTMLElement) {
  return Array.from(rail.querySelectorAll("button"));
}

describe("importing while the history lets things go", () => {
  type Invoke = (what: string, args?: unknown) => Promise<unknown>;
  const real = vi.mocked(invoke).getMockImplementation() as Invoke;

  const importing = async (keep: string, sealed = false) => {
    vi.mocked(invoke).mockClear();
    vi.mocked(invoke).mockImplementation((async (what: string, args?: unknown) => {
      if (what === "settings") {
        const kept = (await real(what, args)) as Kept;
        return { ...kept, ...keepingAll(keep) };
      }
      if (what === "backup_sealed") return sealed;
      return real(what, args);
    }) as never);
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Copia de seguridad" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("settings"));
    const choose = await screen.findByRole("button", { name: "Elegir archivo…" });
    await userEvent.click(choose);
    return choose;
  };

  const touched = () =>
    vi
      .mocked(invoke)
      .mock.calls.map(([what]) => what)
      .filter((what) => what === "backup_sealed" || what === "load_backup");

  afterEach(() => {
    vi.mocked(invoke).mockImplementation(real as never);
  });

  it("loads without asking when nothing ever goes", async () => {
    await importing("forever");
    await waitFor(() => expect(touched()).toEqual(["backup_sealed", "load_backup"]));
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it.each([
    ["restart", "Hasta que se reinicie el equipo"],
    ["1h", "1 hora"],
    ["72h", "3 días"],
    ["720h", "30 días"],
    ["87600h", "3650 días"],
  ])("asks before touching the file with %s", async (keep, span) => {
    const choose = await importing(keep);
    const question = await screen.findByRole("alertdialog");
    expect(question).toHaveTextContent(`Conservar está en «${span}»`);
    expect(touched()).toEqual([]);
    expect(choose).not.toHaveAttribute("aria-disabled", "true");

    await userEvent.click(within(question).getByRole("button", { name: "Cancelar" }));
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(touched()).toEqual([]);
    expect(choose).not.toHaveAttribute("aria-disabled", "true");

    await userEvent.click(choose);
    await userEvent.click(await screen.findByRole("button", { name: "Importar igual" }));
    await waitFor(() => expect(touched()).toEqual(["backup_sealed", "load_backup"]));
    expect(await screen.findByText(/Llegaron 2 elementos/)).toBeDefined();
  });

  it("asks for the password of a sealed file only after the warning is accepted", async () => {
    await importing("1h", true);
    const question = await screen.findByRole("alertdialog");
    expect(screen.queryByLabelText("Contraseña del respaldo")).toBeNull();
    expect(touched()).toEqual([]);
    await userEvent.click(within(question).getByRole("button", { name: "Importar igual" }));
    expect(await screen.findByLabelText("Contraseña del respaldo")).toBeDefined();
    expect(touched()).toEqual(["backup_sealed"]);
  });
});
