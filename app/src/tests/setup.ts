import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach, beforeEach, vi } from "vitest";
import { adopt } from "../locales";

Element.prototype.scrollIntoView = vi.fn();
const asked = vi.hoisted(() => ({
  greeting: { kind: "tour", former: true } as unknown,
  bound: true,
  locale: "es",
  trust: { offered: false, pastes: false, secureInput: false, clipboard: "allowed" },
  usedBytes: 0,
  held: [] as { kind: string | null; app: string | null; items: number; bytes: number }[],
  taking: { items: 0, bytes: 0 } as { items: number; bytes: number; extra?: number },
  former: true,
  lives: {
    path: "C:UsersquienAppDataLocalCopyPaste",
    usual: true,
    unreachable: null as string | null,
  },
  glance: { items: 0, today: 0, pinned: 0, bytes: 0 },
  chipsSeen: {
    kinds: [] as { key: string; count: number }[],
    tags: [] as { key: string; count: number }[],
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  save: vi.fn(() => Promise.resolve("/donde/quiera/CopyPaste.cpbackup")),
  open: vi.fn(() => Promise.resolve("/donde/quiera/CopyPaste.cpbackup")),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
}));

vi.mock("@tauri-apps/plugin-opener", () => ({
  openUrl: vi.fn(() => Promise.resolve()),
  revealItemInDir: vi.fn(() => Promise.resolve()),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn((what: string, args?: { config?: unknown; wanted?: boolean }) => {
    if (what === "settings") {
      return Promise.resolve({
        locale: asked.locale,
        theme: "system",
        shortcut: "Ctrl+Alt+V",
        "plain-shortcut": "Alt+Shift+V",
        "forms-shortcut": "Ctrl+Alt+P",
        "hides-when-left": true,
        "keeps-days": 30,
        "images-quota-mb": 0,
      });
    }
    if (what === "keep") {
      const config = args?.config as Record<string, unknown>;
      for (const key of ["keeps-days", "images-quota-mb"]) {
        if (typeof config?.[key] !== "number") {
          return Promise.reject(new Error(`invalid type for ${key}: expected a number`));
        }
      }
      return Promise.resolve(config);
    }
    if (what === "looks") {
      return Promise.resolve({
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
      });
    }
    if (what === "relabel") return Promise.resolve(null);
    if (what === "empty") return Promise.resolve(null);
    if (what === "trouble") return Promise.resolve(null);
    if (what === "keys") {
      const role = (args as { role?: string } | undefined)?.role ?? "panel";
      const wanted = { panel: "Ctrl+Alt+V", plain: "Alt+Shift+V", forms: "Ctrl+Alt+P" }[role];
      return Promise.resolve({ wanted, bound: role === "panel" ? asked.bound : true });
    }
    if (what === "waking") {
      return Promise.resolve({ offered: true, wakes: false, theirs: false, managed: false });
    }
    if (what === "wake") {
      return Promise.resolve({
        offered: true,
        wakes: Boolean(args?.wanted),
        theirs: false,
        managed: false,
      });
    }
    if (what === "former") {
      if (!asked.former) return Promise.resolve(null);
      return Promise.resolve({
        path: "C:UsersquienAppDataLocalCopyPasteclipboard.db",
        bytes: 224395264,
        items: 1200,
        pictures: 40,
        picturesGone: 3,
        pinned: 12,
        labelled: 5,
        withStyles: 260,
        beyondKeep: 860,
        came: 0,
        cameStill: 0,
        cameAt: null,
        unreadable: null,
      });
    }
    if (what === "bring_former") {
      return Promise.resolve({
        added: 1180,
        already: 0,
        refused: 0,
        withoutTheirPicture: 3,
        swept: 860,
        crowded: 0,
      });
    }
    if (what === "storage_used") return Promise.resolve(asked.usedBytes);
    if (what === "held") return Promise.resolve([...asked.held]);
    if (what === "would_erase") {
      return Promise.resolve({ extra: asked.taking.items, ...asked.taking });
    }
    if (what === "empty_kind") return Promise.resolve(null);
    if (what === "drop_former") return Promise.resolve({ files: 41, bytes: 900 });
    if (what === "where_it_lives") return Promise.resolve({ ...asked.lives });
    if (what === "move_data") {
      return Promise.resolve({
        path: "/donde/quiera",
        files: 4,
        bytes: 2048,
        stayed: 0,
        adopted: false,
      });
    }
    if (what === "trust" || what === "ask_trust") {
      return Promise.resolve({ ...asked.trust });
    }
    if (what === "update_ready") {
      return Promise.resolve({ route: "download", looked: true, ready: null });
    }
    if (what === "install_route") {
      return Promise.resolve("download");
    }
    if (what === "update_install") {
      return Promise.resolve(null);
    }
    if (what === "save_backup") {
      return Promise.resolve({ path: "/donde/quiera/CopyPaste.cpbackup", items: 3, bytes: 2048 });
    }
    if (what === "spare") {
      return Promise.resolve(["Alt+Shift+V", "Ctrl+Alt+Shift+V"]);
    }
    if (what === "backup_sealed") {
      return Promise.resolve(false);
    }
    if (what === "load_backup") {
      return Promise.resolve({ added: 2, already: 1 });
    }
    if (what === "linkunbound_here") {
      return Promise.resolve(false);
    }
    if (what === "open_web") {
      return Promise.resolve();
    }
    if (what === "greeting") return Promise.resolve(asked.greeting);
    if (what === "glance") return Promise.resolve({ ...asked.glance });
    if (what === "show_panel") return Promise.resolve(null);
    if (what === "chips_seen") return Promise.resolve(JSON.parse(JSON.stringify(asked.chipsSeen)));
    if (what === "open_settings" || what === "tour") return Promise.resolve(null);
    return Promise.reject(new Error(`sin simular: ${what}`));
  }),
}));

vi.mock("@tauri-apps/api/app", () => ({
  getVersion: vi.fn(() => Promise.resolve("3.0.0")),
}));

export const scene = asked;

export const theWindow = {
  minimize: vi.fn(() => Promise.resolve()),
  close: vi.fn(() => Promise.resolve()),
};

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => theWindow,
}));

const USUAL = { ...asked.lives };

beforeEach(() => adopt("es"));

afterEach(() => {
  cleanup();
  asked.greeting = { kind: "tour", former: true };
  asked.bound = true;
  asked.locale = "es";
  asked.trust = { offered: false, pastes: false, secureInput: false, clipboard: "allowed" };
  asked.usedBytes = 0;
  asked.glance = { items: 0, today: 0, pinned: 0, bytes: 0 };
  asked.chipsSeen = { kinds: [], tags: [] };
  asked.held = [];
  asked.taking = { items: 0, bytes: 0 };
  asked.former = true;
  asked.lives = { ...USUAL };
});

export function forPanel(args: unknown) {
  const role = (args as { role?: string } | undefined)?.role;
  return role === undefined || role === "panel";
}
