import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import { type Kept, reachable } from "../core";
import { adopt } from "../locales";
import { accentSaid, previewStyle } from "../ui/Appearance";

async function opened() {
  const who = userEvent.setup();
  render(<App />);
  await who.click(await screen.findByRole("button", { name: "Apariencia" }));
  await screen.findByRole("button", { name: /^Fuente:/ });
  return who;
}

async function saved() {
  const { invoke } = await import("@tauri-apps/api/core");
  return vi.mocked(invoke);
}

const KEPT: Kept = {
  locale: "es",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 0,
};

const CHOICES = {
  text: { id: "", label: "SF Pro", css: "-apple-system" },
  texts: [{ id: "avenir-next", label: "Avenir Next", css: '"Avenir Next"' }],
  code: { id: "", label: "Menlo", css: "Menlo" },
  codes: [{ id: "sf-mono", label: "SF Mono", css: "ui-monospace" }],
  plainSystem: true,
  accents: [
    {
      id: "indigo",
      light: "#4F46E5",
      dark: "#A5B4FC",
      lightSelected: "#E9E9FB",
      darkSelected: "#282C46",
    },
    {
      id: "teal",
      light: "#0F766E",
      dark: "#5EEAD4",
      lightSelected: "#DFF3F0",
      darkSelected: "#1E3639",
    },
  ],
};

describe("the appearance", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });

  it("starts on what the panel always looked like, each one marked as the default", async () => {
    await opened();
    const size = screen.getByRole("radiogroup", { name: "Tamaño del texto" });
    expect(within(size).getByRole("radio", { name: "Normal" })).toBeChecked();
    expect(screen.getByRole("radio", { name: "Índigo · predeterminado" })).toBeChecked();
    expect(screen.getByRole("button", { name: /^Fuente:/ })).toHaveTextContent(
      "Sistema (SF Pro) · predeterminado",
    );
    expect(screen.getByRole("button", { name: /^Fuente del código:/ })).toHaveTextContent(
      "Menlo · predeterminado",
    );
    const height = screen.getByRole("radiogroup", { name: "Densidad" });
    expect(within(height).getByRole("radio", { name: "Normal" })).toBeChecked();
  });

  it("each choice is sent to be saved as the panel reads it", async () => {
    const who = await opened();
    const invoke = await saved();
    await who.click(screen.getByRole("radio", { name: "Más grande" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "text-size": "larger" }),
    });
    await who.click(screen.getByRole("radio", { name: "Amplia" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ density: "comfortable" }),
    });
    await who.click(screen.getByRole("radio", { name: "Verde azulado" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ accent: "teal" }),
    });
    await who.click(screen.getByRole("button", { name: /^Fuente:/ }));
    await who.click(screen.getByRole("option", { name: "Avenir Next" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ font: "avenir-next" }),
    });
    await who.click(screen.getByRole("button", { name: /^Fuente del código:/ }));
    await who.click(screen.getByRole("option", { name: "SF Mono" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "code-font": "sf-mono" }),
    });
    await who.click(screen.getByRole("button", { name: /^Fuente:/ }));
    await who.click(screen.getByRole("option", { name: "Sistema (SF Pro) · predeterminado" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ font: null }),
    });
  });

  it("resetting brings back size, fonts, height and colour but leaves the theme alone", async () => {
    const who = await opened();
    const invoke = await saved();
    await who.selectOptions(screen.getByLabelText("Tema"), "dark");
    await who.click(
      within(screen.getByRole("radiogroup", { name: "Tamaño del texto" })).getByRole("radio", {
        name: "Grande",
      }),
    );
    await who.click(screen.getByRole("button", { name: "Restablecer la apariencia" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({
        theme: "dark",
        "text-size": "normal",
        density: "normal",
        font: null,
        "code-font": null,
        accent: "indigo",
        "panel-size": "normal",
        "high-contrast": false,
      }),
    });
  });

  it("the density offers the list and picking it is saved as such", async () => {
    const who = await opened();
    const invoke = await saved();
    const density = screen.getByRole("radiogroup", { name: "Densidad" });
    await who.click(within(density).getByRole("radio", { name: "Lista" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ density: "list" }),
    });
  });

  it("the panel size is offered as normal, large and tall and is saved", async () => {
    const who = await opened();
    const invoke = await saved();
    const panel = screen.getByRole("radiogroup", { name: "Tamaño del panel" });
    expect(within(panel).getAllByRole("radio")).toHaveLength(3);
    expect(within(panel).getByRole("radio", { name: "Normal" })).toBeChecked();
    await who.click(within(panel).getByRole("radio", { name: "Grande" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "panel-size": "large" }),
    });
    await who.click(within(panel).getByRole("radio", { name: "Alto" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "panel-size": "tall" }),
    });
  });

  it("the high contrast switch is saved on and off", async () => {
    const who = await opened();
    const invoke = await saved();
    const contrast = screen.getByRole("switch", { name: "Contraste alto" });
    expect(contrast).not.toBeChecked();
    await who.click(contrast);
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "high-contrast": true }),
    });
  });

  it("the preview shows rows for the list and marks the high contrast", async () => {
    const who = await opened();
    const preview = screen.getByRole("figure");
    expect(preview.querySelectorAll(".mock-row")).toHaveLength(0);
    expect(preview.querySelector(".mock")).not.toHaveClass("strong");
    const density = screen.getByRole("radiogroup", { name: "Densidad" });
    await who.click(within(density).getByRole("radio", { name: "Lista" }));
    await who.click(screen.getByRole("switch", { name: "Contraste alto" }));
    expect(preview.querySelectorAll(".mock-row")).toHaveLength(4);
    expect(preview.querySelector(".mock")).toHaveClass("strong");
  });

  it("the size and the height move with the arrow keys, as one stop each", async () => {
    const who = await opened();
    const size = screen.getByRole("radiogroup", { name: "Tamaño del texto" });
    within(size).getByRole("radio", { name: "Normal" }).focus();
    await who.keyboard("{ArrowRight}");
    expect(within(size).getByRole("radio", { name: "Grande" })).toBeChecked();
  });

  it("the preview wears the chosen size, lines, colour and fonts", () => {
    const style = previewStyle(
      { ...KEPT, "text-size": "large", density: "compact", accent: "teal", font: "avenir-next" },
      CHOICES,
    ) as Record<string, unknown>;
    expect(style["--zoom"]).toBe(1.08);
    expect(style["--lines"]).toBe(1);
    expect(style["--light"]).toBe("#0F766E");
    expect(style["--dark"]).toBe("#5EEAD4");
    expect(style["--light-selected"]).toBe("#DFF3F0");
    expect(style["--dark-selected"]).toBe("#1E3639");
    expect(style["--look-font"]).toBe('"Avenir Next"');
    expect(style["--look-mono"]).toBe("Menlo");
  });

  it("an old file or a font no longer installed previews as the defaults", () => {
    const style = previewStyle({ ...KEPT, font: "gone" }, CHOICES) as Record<string, unknown>;
    expect(style["--zoom"]).toBe(1);
    expect(style["--lines"]).toBe(2);
    expect(style["--light"]).toBe("#4F46E5");
    expect(style["--look-font"]).toBe("-apple-system");
  });

  it("names a colour it does not know by its id", () => {
    expect(accentSaid("teal", false)).toBe("Verde azulado");
    expect(accentSaid("violeta", false)).toBe("violeta");
  });
});

describe("reaching every control with Tab", () => {
  it("asks for a tab stop on every control that does not say otherwise", () => {
    const root = document.createElement("div");
    root.innerHTML =
      '<button>a</button><select></select><input/><a href="#">b</a><div role="switch"></div><button tabindex="-1">c</button><span>d</span>';
    reachable(root);
    const stops = [...root.children].map((one) => one.getAttribute("tabindex"));
    expect(stops).toEqual(["0", "0", "0", "0", "0", "-1", null]);
  });
});

describe("supporting it", () => {
  it("the star takes the whole row and sponsoring and the coffee share the next one", async () => {
    adopt("es");
    const who = userEvent.setup();
    render(<App />);
    await who.click(await screen.findByRole("button", { name: "Acerca de" }));
    const star = await screen.findByRole("button", { name: /estrella/i });
    const sponsor = screen.getByRole("button", { name: /Patrocina/i });
    const coffee = screen.getByRole("button", { name: /café/i });
    expect(star).toHaveClass("wide");
    expect(sponsor).not.toHaveClass("wide");
    expect(coffee).not.toHaveClass("wide");
  });
});

describe("each choice group", () => {
  it("is a single Tab stop on the chosen option", async () => {
    adopt("es");
    const who = userEvent.setup();
    render(<App />);
    await who.click(await screen.findByRole("button", { name: "Apariencia" }));
    await screen.findByRole("button", { name: /^Fuente:/ });
    const size = screen.getByRole("radiogroup", { name: "Tamaño del texto" });
    const stops = within(size)
      .getAllByRole("radio")
      .map((one) => one.getAttribute("tabindex"));
    expect(stops).toEqual(["-1", "0", "-1", "-1"]);
    const colours = screen.getByRole("radiogroup", { name: "Color de acento" });
    expect(
      within(colours)
        .getAllByRole("radio")
        .filter((one) => one.getAttribute("tabindex") === "0"),
    ).toHaveLength(1);
  });
});

describe("the full-text bubble", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });

  it("shows its section with the switch on and the three choices", async () => {
    await opened();
    expect(
      screen.getByText("Burbuja de texto completo", { selector: "h2, h3, div, span" }),
    ).toBeInTheDocument();
    expect(screen.getByRole("switch", { name: "Burbuja de texto completo" })).toBeChecked();
    expect(screen.getByRole("radiogroup", { name: "Color de la burbuja" })).toBeInTheDocument();
    expect(screen.getByRole("radiogroup", { name: "Forma de la burbuja" })).toBeInTheDocument();
    expect(screen.getByRole("radiogroup", { name: "Tamaño de la burbuja" })).toBeInTheDocument();
    expect(screen.getByRole("radio", { name: "Panel · predeterminado" })).toBeChecked();
    expect(screen.getByRole("radio", { name: "Nota" })).not.toBeChecked();
    expect(screen.getByRole("radio", { name: "Con pico" })).toBeChecked();
    expect(screen.getByRole("radio", { name: "M" })).toBeChecked();
  });

  it("starts with the switch off on a Mac when nothing was chosen yet", async () => {
    const agent = vi
      .spyOn(navigator, "userAgent", "get")
      .mockReturnValue("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)");
    try {
      await opened();
      expect(screen.getByRole("switch", { name: "Burbuja de texto completo" })).not.toBeChecked();
    } finally {
      agent.mockRestore();
    }
  });

  it("hides colour, shape and size when the switch is off, and saves it", async () => {
    const who = await opened();
    const invoke = await saved();
    await who.click(screen.getByRole("switch", { name: "Burbuja de texto completo" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ bubble: false }),
    });
    expect(screen.getByRole("switch", { name: "Burbuja de texto completo" })).not.toBeChecked();
    expect(screen.queryByRole("radiogroup", { name: "Color de la burbuja" })).toBeNull();
    expect(screen.queryByRole("radiogroup", { name: "Forma de la burbuja" })).toBeNull();
    expect(screen.queryByRole("radiogroup", { name: "Tamaño de la burbuja" })).toBeNull();
    await who.click(screen.getByRole("switch", { name: "Burbuja de texto completo" }));
    expect(screen.getByRole("radiogroup", { name: "Color de la burbuja" })).toBeInTheDocument();
  });

  it("sends the colour, the shape and the size under their own keys", async () => {
    const who = await opened();
    const invoke = await saved();
    const colour = screen.getByRole("radiogroup", { name: "Color de la burbuja" });
    await who.click(within(colour).getByRole("radio", { name: "Menta" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "bubble-color": "mint" }),
    });
    const shape = screen.getByRole("radiogroup", { name: "Forma de la burbuja" });
    await who.click(within(shape).getByRole("radio", { name: "Redondeada" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "bubble-shape": "rounded" }),
    });
    const size = screen.getByRole("radiogroup", { name: "Tamaño de la burbuja" });
    await who.click(within(size).getByRole("radio", { name: "L" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "bubble-size": "large" }),
    });
  });
});

function lastKept(
  invoke: ReturnType<typeof vi.mocked<typeof import("@tauri-apps/api/core").invoke>>,
) {
  const calls = invoke.mock.calls.filter(([what]) => what === "keep");
  const config = calls.at(-1)?.[1] as { config: { colors?: unknown } } | undefined;
  return config?.config.colors;
}

describe("the colours of the panel", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });

  it("the preview wears only the own tokens, and none under high contrast", () => {
    const kept: Kept = {
      ...KEPT,
      colors: { light: { background: "#102030" }, dark: { card: "#405060", text: "#EEEEEE" } },
    };
    const style = previewStyle(kept, CHOICES) as Record<string, unknown>;
    expect(style["--light-background"]).toBe("#102030");
    expect(style["--dark-card"]).toBe("#405060");
    expect(style["--dark-text"]).toBe("#EEEEEE");
    expect(style["--light-card"]).toBeUndefined();
    expect(style["--dark-background"]).toBeUndefined();
    expect(style["--light-border"]).toBeUndefined();
    const strong = previewStyle({ ...kept, "high-contrast": true }, CHOICES) as Record<
      string,
      unknown
    >;
    for (const name of ["background", "card", "text", "border", "tile", "muted"]) {
      expect(strong[`--light-${name}`]).toBeUndefined();
      expect(strong[`--dark-${name}`]).toBeUndefined();
    }
  });

  it("a colour picked is kept in uppercase, and the cross clears it", async () => {
    const who = await opened();
    const invoke = await saved();
    const picker = screen.getByLabelText("Fondo · Claro");
    fireEvent.change(picker, { target: { value: "#ff8800" } });
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("keep", {
        config: expect.objectContaining({
          colors: { light: { background: "#FF8800" }, dark: {} },
        }),
      }),
    );
    await who.click(await screen.findByRole("button", { name: "Fondo: quitar tu color" }));
    await waitFor(() => expect(lastKept(invoke)).toEqual({ light: {}, dark: {} }));
    expect(screen.queryByRole("button", { name: "Fondo: quitar tu color" })).toBeNull();
  });

  it("resetting the colours, or the whole look, sends no colours", async () => {
    const who = await opened();
    const invoke = await saved();
    fireEvent.change(screen.getByLabelText("Texto · Claro"), { target: { value: "#112233" } });
    await who.click(await screen.findByRole("button", { name: "Restablecer los colores" }));
    await waitFor(() => expect(lastKept(invoke)).toEqual({}));
    fireEvent.change(screen.getByLabelText("Borde · Claro"), { target: { value: "#445566" } });
    await screen.findByRole("button", { name: "Restablecer los colores" });
    await who.click(screen.getByRole("button", { name: "Restablecer la apariencia" }));
    await waitFor(() => expect(lastKept(invoke)).toEqual({}));
    expect(screen.queryByRole("button", { name: "Restablecer los colores" })).toBeNull();
  });

  it("an unreadable pair is warned about and the high contrast says it wins", async () => {
    const who = await opened();
    fireEvent.change(screen.getByLabelText("Texto · Claro"), { target: { value: "#ffffff" } });
    const warning = await screen.findByText(/Texto sobre Tarjeta \(Claro\): 1\.0:1, se lee mal/);
    expect(warning).toBeInTheDocument();
    expect(screen.queryByText(/El contraste alto está activo/)).toBeNull();
    await who.click(screen.getByRole("switch", { name: "Contraste alto" }));
    expect(await screen.findByText(/El contraste alto está activo/)).toBeInTheDocument();
    expect(screen.queryByText(/se lee mal/)).toBeNull();
  });

  it("picking a preset accent takes back your own accent and leaves the rest", async () => {
    const who = await opened();
    const invoke = await saved();
    fireEvent.change(screen.getByLabelText("Acento · Claro"), { target: { value: "#ff8800" } });
    await screen.findByRole("button", { name: "Acento: quitar tu color" });
    fireEvent.change(screen.getByLabelText("Fondo · Claro"), { target: { value: "#fafafa" } });
    await screen.findByRole("button", { name: "Fondo: quitar tu color" });
    await who.click(screen.getByRole("radio", { name: "Verde azulado" }));
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("keep", {
        config: expect.objectContaining({
          accent: "teal",
          colors: { light: { background: "#FAFAFA" }, dark: {} },
        }),
      }),
    );
  });

  it("the colours edited follow the theme chosen", async () => {
    const who = await opened();
    const modes = screen.getByRole("radiogroup", { name: "Colores para" });
    expect(within(modes).getByRole("radio", { name: "Claro" })).toBeChecked();
    await who.selectOptions(screen.getByRole("combobox", { name: "Tema" }), "dark");
    await waitFor(() => expect(within(modes).getByRole("radio", { name: "Oscuro" })).toBeChecked());
  });
});
