import { readFileSync } from "node:fs";
import { join } from "node:path";
import { listen } from "@tauri-apps/api/event";
import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import {
  BUBBLE_COLORS,
  BUBBLE_CORNERS,
  BUBBLE_INKS,
  BUBBLE_TEXTS,
  type Kept,
  reachable,
} from "../core";
import { languages } from "../languages";
import { adopt, t } from "../locales";
import { contrast, READABLE, rgbOf } from "../tokens";
import Appearance, { accentSaid, previewStyle } from "../ui/Appearance";

async function opened() {
  const who = userEvent.setup();
  render(<App />);
  await who.click(await screen.findByRole("button", { name: "Apariencia" }));
  await screen.findByRole("button", { name: /^Fuente:/ });
  return who;
}

async function painting() {
  const who = await opened();
  await who.click(screen.getByRole("button", { name: "Personalizar" }));
  return who;
}

const theme = (name: string) =>
  within(screen.getByRole("radiogroup", { name: "Tema" })).getByRole("radio", { name });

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
      lightSelected: "#E5EBFF",
      darkSelected: "#2C3364",
    },
    {
      id: "teal",
      light: "#0F766E",
      dark: "#5EEAD4",
      lightSelected: "#D1F4EF",
      darkSelected: "#1C4740",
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
    await who.click(theme("Oscuro"));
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
    expect(style["--light-selected"]).toBe("#D1F4EF");
    expect(style["--dark-selected"]).toBe("#1C4740");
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
  it("offers the star first, then sponsoring and the coffee, side by side", async () => {
    adopt("es");
    const who = userEvent.setup();
    render(<App />);
    await who.click(await screen.findByRole("button", { name: "Acerca de" }));
    const star = await screen.findByRole("button", { name: /estrella/i });
    const sponsor = screen.getByRole("button", { name: /Patrocina/i });
    const coffee = screen.getByRole("button", { name: /café/i });
    expect([...(star.closest(".gives") as HTMLElement).children]).toEqual([star, sponsor, coffee]);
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
    expect(screen.getByRole("heading", { name: "Burbuja" })).toBeInTheDocument();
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

const drawn = () => screen.getByRole("figure").querySelector<HTMLElement>(".mock-bubble");

const worn = (name: string) => drawn()?.style.getPropertyValue(name);

const bubbleChoice = (group: string, name: string) =>
  within(screen.getByRole("radiogroup", { name: group })).getByRole("radio", { name });

const bubbleSwitch = () => screen.getByRole("switch", { name: "Burbuja de texto completo" });

describe("the bubble drawn in the preview", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  const onAMac = () =>
    vi
      .spyOn(navigator, "userAgent", "get")
      .mockReturnValue("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)");

  it("wears the paper and the inks of the colour chosen", async () => {
    const who = await opened();
    await who.click(bubbleChoice("Color de la burbuja", "Menta"));
    expect(worn("--b-paper")).toBe("#DDF5E8");
    expect(worn("--b-body")).toBe(BUBBLE_INKS.mint.body);
    expect(worn("--b-hue")).toBe(BUBBLE_INKS.mint.hue);
    expect(worn("--b-edge")).toBe(BUBBLE_INKS.mint.edge);
  });

  it("takes the corner of the shape, and only the pointed one has a tail", async () => {
    const who = await opened();
    for (const [name, corner, pointed] of [
      ["Recta", "3px", false],
      ["Redondeada", "14px", false],
      ["Con pico", "12px", true],
    ] as const) {
      await who.click(bubbleChoice("Forma de la burbuja", name));
      expect(worn("--b-corner")).toBe(corner);
      expect(drawn()?.classList.contains("pointed")).toBe(pointed);
    }
  });

  it("takes the letter and the share of the width of the size", async () => {
    const who = await opened();
    for (const [name, font, share] of [
      ["S", "12px", "0.75"],
      ["M", "13px", "0.85"],
      ["L", "15px", "1"],
    ]) {
      await who.click(bubbleChoice("Tamaño de la burbuja", name));
      expect(worn("--b-size")).toBe(font);
      expect(worn("--b-share")).toBe(share);
    }
  });

  it("leaves with the switch off and comes back with it on", async () => {
    const who = await opened();
    expect(drawn()).not.toBeNull();
    await who.click(bubbleSwitch());
    expect(drawn()).toBeNull();
    await who.click(bubbleSwitch());
    expect(drawn()).not.toBeNull();
  });

  const shapes = () =>
    within(screen.getByRole("radiogroup", { name: "Forma de la burbuja" }))
      .getAllByRole("radio")
      .map((one) => one.closest("label")?.textContent);

  it("offers the tail on Windows, where it is the shape it comes with", async () => {
    await opened();
    expect(shapes()).toEqual(["Recta", "Redondeada", "Con pico"]);
    expect(bubbleChoice("Forma de la burbuja", "Con pico")).toBeChecked();
    expect(drawn()).toHaveClass("pointed");
  });

  it("is not drawn on a Mac until turned on, and is rounded there in place of pointed", async () => {
    onAMac();
    const who = await opened();
    expect(drawn()).toBeNull();
    await who.click(bubbleSwitch());
    expect(shapes()).toEqual(["Recta", "Redondeada"]);
    expect(bubbleChoice("Forma de la burbuja", "Redondeada")).toBeChecked();
    expect(drawn()).not.toHaveClass("pointed");
    expect(worn("--b-corner")).toBe("14px");
    await who.click(bubbleChoice("Forma de la burbuja", "Recta"));
    expect(worn("--b-corner")).toBe("3px");
  });

  it("leaves the pointed shape written on a Mac, for the file may go to a Windows", async () => {
    onAMac();
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what, args) =>
      what === "settings"
        ? Promise.resolve({ ...KEPT, bubble: true, "bubble-shape": "pointed" })
        : (real?.(what, args) as Promise<unknown>),
    );
    try {
      const who = await opened();
      expect(bubbleChoice("Forma de la burbuja", "Redondeada")).toBeChecked();
      await who.click(bubbleChoice("Forma de la burbuja", "Redondeada"));
      expect(invoke).not.toHaveBeenCalledWith("keep", expect.anything());
      await who.click(bubbleChoice("Tamaño de la burbuja", "L"));
      expect(invoke).toHaveBeenCalledWith("keep", {
        config: expect.objectContaining({ "bubble-shape": "pointed", "bubble-size": "large" }),
      });
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("is marked strong under high contrast", async () => {
    const who = await opened();
    expect(drawn()).not.toHaveClass("strong");
    await who.click(screen.getByRole("switch", { name: "Contraste alto" }));
    expect(drawn()).toHaveClass("strong");
  });

  it("draws the factory colour for one it does not know", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what, args) =>
      what === "settings"
        ? Promise.resolve({ ...KEPT, "bubble-color": "violet" })
        : (real?.(what, args) as Promise<unknown>),
    );
    try {
      await opened();
      expect(worn("--b-paper")).toBe(BUBBLE_COLORS[0].light);
      expect(worn("--b-body")).toBe(BUBBLE_INKS.panel.body);
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("is hidden from readers and says the whole text of the marked card", async () => {
    await opened();
    const marked = screen.getByRole("figure").querySelector(".mock-card.lit p");
    expect(drawn()).toHaveAttribute("aria-hidden", "true");
    expect(marked?.textContent).toBeTruthy();
    expect(drawn()?.querySelector("p")?.textContent).toBe(marked?.textContent);
  });

  it("sits under the marked card, which ends the drawing, in cards and in list", async () => {
    const who = await opened();
    const last = () =>
      [...(screen.getByRole("figure").querySelector(".mock")?.children ?? [])]
        .filter((one) => !(one as HTMLElement).hidden)
        .at(-1);
    expect(last()).toHaveClass("mock-card", "lit");
    await who.click(
      within(screen.getByRole("radiogroup", { name: "Densidad" })).getByRole("radio", {
        name: "Lista",
      }),
    );
    expect(last()).toHaveClass("mock-row", "lit");
  });
});

describe("the measures and inks of the bubble", () => {
  it("keeps its own colours under a contrast theme of the system", () => {
    const sheet = readFileSync("src/index.css", "utf8");
    const from = sheet.indexOf("\n.mock-bubble {");
    expect(from).toBeGreaterThan(-1);
    expect(sheet.slice(from, sheet.indexOf("}", from))).toContain("forced-color-adjust: none;");
  });

  const look = readFileSync(
    join(__dirname, "..", "..", "..", "crates", "cp-config", "src", "look.rs"),
    "utf8",
  ).replaceAll("\r\n", "\n");

  const said = (type: string, method: string) => {
    const from = look.indexOf(`impl ${type} {`);
    expect(from, type).toBeGreaterThan(-1);
    const start = look.indexOf(`fn ${method}(`, from);
    expect(start, method).toBeGreaterThan(-1);
    const body = look.slice(start, look.indexOf("\n    }", start));
    return Object.fromEntries(
      [...body.matchAll(/Self::(\w+) => ([\d.]+)/g)].map(([, name, value]) => [
        name.toLowerCase(),
        Number(value),
      ]),
    );
  };

  it("measures the shapes and the sizes as the panel does", () => {
    expect(BUBBLE_CORNERS).toEqual(said("BubbleShape", "radius"));
    const font = said("BubbleSize", "font");
    const width = said("BubbleSize", "width");
    expect(Object.keys(width)).toEqual(Object.keys(font));
    expect(BUBBLE_TEXTS).toEqual(
      Object.fromEntries(
        Object.keys(font).map((size) => [size, { font: font[size], width: width[size] }]),
      ),
    );
  });

  it.each(BUBBLE_COLORS)("reads on the $id paper", ({ id, light, dark }) => {
    for (const paper of [light, dark]) {
      for (const ink of [BUBBLE_INKS[id].body, BUBBLE_INKS[id].hue]) {
        expect(rgbOf(ink)).not.toBeNull();
        expect(rgbOf(paper)).not.toBeNull();
        expect(contrast(ink, paper), `${ink} on ${paper}`).toBeGreaterThanOrEqual(READABLE);
      }
    }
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

  it("the preview wears the own tokens and what they change, and none under high contrast", () => {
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
    expect(style["--light-border"]).toBe("#293644");
    expect(contrast(String(style["--light-title"]), "#102030")).toBeGreaterThanOrEqual(4.5);
    expect(style["--dark-lit-text"]).toBe("#EEEEEE");
    const strong = previewStyle({ ...kept, "high-contrast": true }, CHOICES) as Record<
      string,
      unknown
    >;
    for (const name of ["background", "card", "text", "border", "tile", "muted"]) {
      expect(strong[`--light-${name}`]).toBeUndefined();
      expect(strong[`--dark-${name}`]).toBeUndefined();
    }
  });

  it.each([
    [
      "accent",
      "#FF8800",
      {
        "": "#FF8800",
        "-focused-edge": "#FF8800",
        "-selected": "#FFF1E0",
        "-lit-top": "#FFF6EC",
        "-lit-rim-top": "#FFE5C7",
        "-lit-rim-mid": "#FFDAB0",
        "-lit-rim-low": "#FFCF99",
      },
    ],
    [
      "background",
      "#102030",
      {
        "": "#4F46E5",
        "-focused-edge": "#4F46E5",
        "-selected": "#E5EBFF",
        "-background": "#102030",
        "-title": "#8D8E93",
        "-border": "#293644",
        "-edge": "#CDCDCF",
        "-under": "#09131C",
      },
    ],
    [
      "text",
      "#123456",
      {
        "": "#4F46E5",
        "-focused-edge": "#4F46E5",
        "-selected": "#E5EBFF",
        "-title": "#123456",
        "-placeholder": "#5B6F83",
        "-text": "#123456",
        "-muted": "#4D6780",
        "-lit-text": "#123456",
        "-lit-muted": "#4D6780",
      },
    ],
    [
      "card",
      "#405060",
      {
        "": "#4F46E5",
        "-focused-edge": "#9A9BD0",
        "-selected": "#424E75",
        "-card": "#405060",
        "-tile": "#495867",
        "-edge": "#5F6C79",
        "-placeholder": "#C9CCD0",
        "-text": "#CFCFD1",
        "-muted": "#CDCFD3",
        "-hue-text": "#C5CEFD",
        "-hue-code": "#91DAFC",
        "-lit-text": "#CFCFD1",
        "-lit-muted": "#C0C3C8",
        "-lit-hue-text": "#B3BFFC",
        "-card-top": "#435362",
        "-card-low": "#3E4E5D",
        "-rim-top": "#4B5B6A",
        "-rim-mid": "#445464",
        "-rim-low": "#415161",
        "-lit-top": "#434E7B",
        "-lit-rim-top": "#464C93",
        "-lit-rim-mid": "#444D89",
        "-lit-rim-low": "#434D7E",
      },
    ],
    [
      "border",
      "#FF00FF",
      {
        "": "#4F46E5",
        "-focused-edge": "#4F46E5",
        "-selected": "#E5EBFF",
        "-border": "#FF00FF",
        "-edge": "#FF00FF",
        "-rim-top": "#FF00FF",
        "-rim-mid": "#FF00FF",
        "-rim-low": "#FF00FF",
        "-lit-rim-top": "#FF00FF",
        "-lit-rim-mid": "#FF00FF",
        "-lit-rim-low": "#FF00FF",
      },
    ],
    [
      "highlight",
      "#123456",
      {
        "": "#4F46E5",
        "-focused-edge": "#4F46E5",
        "-selected": "#123456",
        "-lit-text": "#A4A5A9",
        "-lit-muted": "#9E9FA6",
        "-lit-hue-text": "#A5B4FC",
        "-lit-top": "#15355D",
        "-lit-rim-top": "#22397D",
        "-lit-rim-mid": "#1D3770",
        "-lit-rim-low": "#173561",
      },
    ],
  ])("the preview emits what an own %s changes, in its mode only", (token, said, light) => {
    const style = previewStyle({ ...KEPT, colors: { light: { [token]: said } } }, CHOICES);
    const painted = (mode: string) =>
      Object.fromEntries(Object.entries(style).filter(([name]) => name.startsWith(`--${mode}`)));
    expect(painted("light")).toEqual(
      Object.fromEntries(Object.entries(light).map(([name, value]) => [`--light${name}`, value])),
    );
    expect(painted("dark")).toEqual({
      "--dark": "#A5B4FC",
      "--dark-selected": "#2C3364",
      "--dark-focused-edge": "#6A75A5",
    });
  });

  it("the preview emits the accent, its highlight and the ink that highlight lifts, high contrast or not", () => {
    const paint = {
      "--light": "#0F766E",
      "--light-focused-edge": "#0F766E",
      "--light-selected": "#D1F4EF",
      "--light-lit-top": "#E2F8F5",
      "--light-lit-rim-top": "#CAE1DF",
      "--light-lit-rim-mid": "#B5D5D2",
      "--light-lit-rim-low": "#9FC8C5",
      "--dark": "#5EEAD4",
      "--dark-selected": "#1C4740",
      "--dark-lit-muted": "#B4B6C4",
      "--dark-lit-top": "#1F4F47",
      "--dark-lit-rim-top": "#2E7368",
      "--dark-lit-rim-mid": "#28645B",
      "--dark-lit-rim-low": "#21544C",
    };
    const sheet = {
      "--zoom": 1,
      "--lines": 2,
      "--look-font": "-apple-system",
      "--look-mono": "Menlo",
    };
    expect(previewStyle({ ...KEPT, accent: "teal" }, CHOICES)).toEqual({
      ...sheet,
      ...paint,
      "--dark-focused-edge": "#42938F",
    });
    const every = {
      accent: "#FF8800",
      background: "#102030",
      text: "#123456",
      card: "#405060",
      border: "#FF00FF",
      highlight: "#654321",
    };
    const strong: Kept = {
      ...KEPT,
      accent: "teal",
      "high-contrast": true,
      colors: { light: every, dark: every },
    };
    expect(previewStyle(strong, CHOICES)).toEqual({
      ...sheet,
      ...paint,
      "--dark-focused-edge": "#5EEAD4",
    });
  });

  it("the preview lifts the lit inks when the highlight of another accent needs it", () => {
    const choices = {
      ...CHOICES,
      accents: CHOICES.accents.map((one) =>
        one.id === "teal" ? { ...one, lightSelected: "#1C4740" } : one,
      ),
    };
    const style = previewStyle({ ...KEPT, accent: "teal" }, choices) as Record<string, unknown>;
    for (const name of ["text", "muted", "hue-text"]) {
      expect(contrast(String(style[`--light-lit-${name}`]), "#1C4740")).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("keeps them folded behind a button until there are colours of your own", async () => {
    const who = await opened();
    const button = screen.getByRole("button", { name: "Personalizar" });
    expect(button).toHaveAttribute("aria-expanded", "false");
    expect(screen.queryByLabelText("Fondo · Claro")).toBeNull();
    await who.click(button);
    expect(screen.getByLabelText("Fondo · Claro")).toBeInTheDocument();
    await who.click(button);
    expect(screen.queryByLabelText("Fondo · Claro")).toBeNull();
  });

  it("starts with them open when there are colours of your own", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what, args) =>
      what === "settings"
        ? Promise.resolve({ ...KEPT, colors: { light: { background: "#102030" } } })
        : (real?.(what, args) as Promise<unknown>),
    );
    try {
      await opened();
      expect(screen.getByRole("button", { name: "Personalizar" })).toHaveAttribute(
        "aria-expanded",
        "true",
      );
      expect(screen.getByLabelText("Fondo · Claro")).toHaveValue("#102030");
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("a colour picked is kept in uppercase, and the cross clears it", async () => {
    const who = await painting();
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
    const who = await painting();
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
    const who = await painting();
    fireEvent.change(screen.getByLabelText("Texto · Claro"), { target: { value: "#ffffff" } });
    const warning = await screen.findByText(/Texto sobre Tarjeta \(Claro\): 1\.0:1, se lee mal/);
    expect(warning).toBeInTheDocument();
    expect(screen.queryByText(/El contraste alto está activo/)).toBeNull();
    await who.click(screen.getByRole("switch", { name: "Contraste alto" }));
    expect(await screen.findByText(/El contraste alto está activo/)).toBeInTheDocument();
    expect(screen.queryByText(/se lee mal/)).toBeNull();
  });

  it("picking a preset accent takes back your own accent and leaves the rest", async () => {
    const who = await painting();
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
    const who = await painting();
    const modes = screen.getByRole("radiogroup", { name: "Colores para" });
    expect(within(modes).getByRole("radio", { name: "Claro" })).toBeChecked();
    await who.click(theme("Oscuro"));
    await waitFor(() => expect(within(modes).getByRole("radio", { name: "Oscuro" })).toBeChecked());
  });
});

const COLORS_WHY =
  "Un color tuyo para cada parte, en claro y en oscuro; lo que dejes vacío sigue los colores que elegiste";

function systemDark(initial: boolean) {
  const listeners: Array<(event: { matches: boolean }) => void> = [];
  const state = { matches: initial };
  vi.stubGlobal(
    "matchMedia",
    vi.fn((query: string) => ({
      get matches() {
        return query === "(prefers-color-scheme: dark)" && state.matches;
      },
      media: query,
      addEventListener: (_: string, fn: (event: { matches: boolean }) => void) => {
        listeners.push(fn);
      },
      removeEventListener: (_: string, fn: (event: { matches: boolean }) => void) => {
        const at = listeners.indexOf(fn);
        if (at >= 0) listeners.splice(at, 1);
      },
      addListener: (fn: (event: { matches: boolean }) => void) => {
        listeners.push(fn);
      },
      removeListener: (fn: (event: { matches: boolean }) => void) => {
        const at = listeners.indexOf(fn);
        if (at >= 0) listeners.splice(at, 1);
      },
    })),
  );
  return {
    flip(matches: boolean) {
      state.matches = matches;
      act(() => {
        for (const one of [...listeners]) one({ matches });
      });
    },
  };
}

function keptHandler() {
  const calls = vi.mocked(listen).mock.calls.filter(([name]) => name === "kept");
  const handler = calls.at(-1)?.[1] as ((event: { payload: Kept }) => void) | undefined;
  if (!handler) throw new Error("the kept event is not listened to");
  return handler;
}

describe("the colours follow the system and the other windows", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("with the theme on System, the colours edited follow the system going dark", async () => {
    const system = systemDark(false);
    await painting();
    const modes = screen.getByRole("radiogroup", { name: "Colores para" });
    expect(within(modes).getByRole("radio", { name: "Claro" })).toBeChecked();
    system.flip(true);
    await waitFor(() => expect(within(modes).getByRole("radio", { name: "Oscuro" })).toBeChecked());
    expect(screen.getByLabelText("Fondo · Oscuro")).toBeInTheDocument();
  });

  it("with the theme set to light, the system going dark does not switch the colours edited", async () => {
    const system = systemDark(false);
    const who = await painting();
    await who.click(theme("Claro"));
    const modes = screen.getByRole("radiogroup", { name: "Colores para" });
    system.flip(true);
    expect(within(modes).getByRole("radio", { name: "Claro" })).toBeChecked();
    expect(within(modes).getByRole("radio", { name: "Oscuro" })).not.toBeChecked();
  });

  it("a colour being chosen survives another window saving a different background", async () => {
    await painting();
    const input = screen.getByLabelText("Fondo · Claro") as HTMLInputElement;
    input.focus();
    input.value = "#123456";
    fireEvent.input(input);
    const invoke = await saved();
    act(() => {
      keptHandler()({
        payload: { ...KEPT, colors: { light: { background: "#ABCDEF" } } },
      });
    });
    const after = screen.getByLabelText("Fondo · Claro") as HTMLInputElement;
    expect(after).toBe(input);
    expect(after.value).toBe("#123456");
    fireEvent.change(after, { target: { value: "#123456" } });
    await waitFor(() =>
      expect((lastKept(invoke) as { light?: { background?: string } })?.light?.background).toBe(
        "#123456",
      ),
    );
  });

  it("a colour drafted in a chooser that outlives the focus is still the one saved", async () => {
    await painting();
    const input = screen.getByLabelText("Fondo · Claro") as HTMLInputElement;
    const plain = input.value;
    input.focus();
    input.blur();
    expect(input.value).toBe(plain);
    input.focus();
    input.value = "#123456";
    fireEvent.input(input);
    const invoke = await saved();
    fireEvent.blur(input);
    expect(input.value).toBe("#123456");
    fireEvent.change(input);
    await waitFor(() =>
      expect((lastKept(invoke) as { light?: { background?: string } })?.light?.background).toBe(
        "#123456",
      ),
    );
  });

  it("a colour being chosen survives another window saving a different accent", async () => {
    await painting();
    const input = screen.getByLabelText("Acento · Claro") as HTMLInputElement;
    input.focus();
    input.value = "#123456";
    fireEvent.input(input);
    const invoke = await saved();
    act(() => {
      keptHandler()({ payload: { ...KEPT, accent: "teal" } });
    });
    const after = screen.getByLabelText("Acento · Claro") as HTMLInputElement;
    expect(after).toBe(input);
    expect(after.value).toBe("#123456");
    fireEvent.change(after, { target: { value: "#123456" } });
    await waitFor(() =>
      expect((lastKept(invoke) as { light?: { accent?: string } })?.light?.accent).toBe("#123456"),
    );
  });

  it("a colour not being edited follows what another window saved", async () => {
    await painting();
    act(() => {
      keptHandler()({
        payload: { ...KEPT, colors: { light: { background: "#ABCDEF" } } },
      });
    });
    await waitFor(() =>
      expect((screen.getByLabelText("Fondo · Claro") as HTMLInputElement).value).toBe("#abcdef"),
    );
  });

  it("the cross and the reset give the plain value back to the inputs", async () => {
    const who = await painting();
    const plain = (screen.getByLabelText("Fondo · Claro") as HTMLInputElement).value;
    fireEvent.change(screen.getByLabelText("Fondo · Claro"), { target: { value: "#fafafa" } });
    fireEvent.change(screen.getByLabelText("Texto · Claro"), { target: { value: "#112233" } });
    await who.click(await screen.findByRole("button", { name: "Fondo: quitar tu color" }));
    await waitFor(() =>
      expect((screen.getByLabelText("Fondo · Claro") as HTMLInputElement).value).toBe(plain),
    );
    const plainText = (screen.getByLabelText("Texto · Claro") as HTMLInputElement).value;
    expect(plainText).toBe("#112233");
    await who.click(screen.getByRole("button", { name: "Restablecer los colores" }));
    await waitFor(() =>
      expect((screen.getByLabelText("Texto · Claro") as HTMLInputElement).value).not.toBe(
        "#112233",
      ),
    );
  });

  it("picking a preset accent shows the accent of that preset in the input", async () => {
    const who = await painting();
    fireEvent.change(screen.getByLabelText("Acento · Claro"), { target: { value: "#ff8800" } });
    await screen.findByRole("button", { name: "Acento: quitar tu color" });
    await who.click(screen.getByRole("radio", { name: "Verde azulado" }));
    await waitFor(() =>
      expect((screen.getByLabelText("Acento · Claro") as HTMLInputElement).value).toBe("#0f766e"),
    );
  });

  it("every colour input is described by what the colours are for", async () => {
    await painting();
    for (const token of ["Acento", "Fondo", "Texto", "Tarjeta", "Borde", "Resaltado"]) {
      expect(screen.getByLabelText(`${token} · Claro`)).toHaveAccessibleDescription(COLORS_WHY);
    }
  });
});

describe("the words of the preview", () => {
  afterEach(() => adopt("es"));

  it.each(languages.map((one) => one.code))("are the ones of the language, in %s", (code) => {
    adopt(code);
    const { container, rerender } = render(
      <Appearance kept={{ ...KEPT, density: "compact" }} change={vi.fn()} choices={null} />,
    );
    const said = (where: string) => container.querySelector(where)?.textContent;
    expect(said(".mock-card code")).toBe(t("previewCommit"));
    expect(said(".mock-card.lit .mock-head span")).toBe(`· ${t("previewNotes")}`);
    expect(said(".mock-card em")).toBe(t("previewAge", { minutes: 2 }));
    rerender(<Appearance kept={KEPT} change={vi.fn()} choices={null} />);
    expect(said(".mock-card code")).toBe(`${t("previewCommit")}\ngit push`);
    rerender(<Appearance kept={{ ...KEPT, density: "list" }} change={vi.fn()} choices={null} />);
    expect(said(".mock-row span")).toBe(t("previewCommit"));
    expect([...container.querySelectorAll(".mock-row em")].map((one) => one.textContent)).toEqual(
      [2, 4, 9, 15].map((minutes) => t("previewAge", { minutes })),
    );
  });
});

describe("the quality of the previews", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });

  it("shows medium by default and saves the quality that is chosen", async () => {
    const who = await opened();
    const invoke = await saved();
    const select = screen.getByRole("combobox", { name: "Calidad de las vistas previas" });
    expect(select).toHaveValue("medium");
    await who.selectOptions(select, "high");
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "thumb-quality": "high" }),
    });
  });

  it("shows the quality that was saved", () => {
    const kept: Kept = { ...KEPT, "thumb-quality": "low" };
    render(<Appearance kept={kept} change={vi.fn()} choices={null} />);
    expect(screen.getByRole("combobox", { name: "Calidad de las vistas previas" })).toHaveValue(
      "low",
    );
  });
});
