import { describe, expect, it } from "vitest";
import { asKeys, caps, combination, copiesOrPastes, holdsWindowsKey, sameKeys } from "../core";

function press(code: string, held: Partial<Record<"ctrl" | "alt" | "shift" | "meta", boolean>>) {
  return {
    code,
    ctrlKey: held.ctrl === true,
    altKey: held.alt === true,
    shiftKey: held.shift === true,
    metaKey: held.meta === true,
  };
}

describe("the combination the user presses", () => {
  it("is written the way the system expects it", () => {
    expect(combination(press("KeyV", { ctrl: true, alt: true }))).toBe("Ctrl+Alt+V");
    expect(combination(press("F9", { ctrl: true, alt: true }))).toBe("Ctrl+Alt+F9");
    expect(combination(press("Digit1", { ctrl: true, shift: true }))).toBe("Ctrl+Shift+1");
    expect(combination(press("Space", { meta: true, alt: true }))).toBe("Alt+Cmd+Space");
  });

  it("refuses a lone key, which would hijack the whole keyboard", () => {
    expect(combination(press("KeyV", {}))).toBeNull();
    expect(combination(press("F9", {}))).toBeNull();
  });

  it("refuses Shift alone, which would take a capital letter from every app", () => {
    expect(combination(press("KeyV", { shift: true }))).toBeNull();
    expect(combination(press("Digit1", { shift: true }))).toBeNull();
    expect(combination(press("Space", { shift: true }))).toBeNull();
  });

  it("takes Shift alone with a function key, which types nothing", () => {
    expect(combination(press("F9", { shift: true }))).toBe("Shift+F9");
    expect(combination(press("F24", { shift: true }))).toBe("Shift+F24");
  });

  it("takes Shift beside a real modifier", () => {
    expect(combination(press("KeyV", { shift: true, meta: true }))).toBe("Shift+Cmd+V");
    expect(combination(press("KeyV", { shift: true, alt: true }))).toBe("Alt+Shift+V");
  });

  it("refuses modifiers without a real key", () => {
    expect(combination(press("ControlLeft", { ctrl: true }))).toBeNull();
    expect(combination(press("AltLeft", { ctrl: true, alt: true }))).toBeNull();
  });
});

describe("two combinations", () => {
  it("are the same however they are spelled or ordered", () => {
    expect(sameKeys("Shift+Alt+V", "Alt+Shift+V")).toBe(true);
    expect(sameKeys("Control+Alt+P", "ctrl + alt + p")).toBe(true);
    expect(sameKeys("Option+Super+1", "Alt+Cmd+1")).toBe(true);
    expect(sameKeys("Ctrl+Alt+V", "Ctrl+Alt+Shift+V")).toBe(false);
    expect(sameKeys("", "")).toBe(false);
    expect(sameKeys("Ctrl+Alt+KeyV", "Ctrl+Alt+V")).toBe(true);
    expect(sameKeys("Ctrl+Digit1", "Ctrl+1")).toBe(true);
    expect(sameKeys("CommandOrControl+Alt+V", "Ctrl+Alt+V", false)).toBe(true);
    expect(sameKeys("CmdOrCtrl+Alt+V", "Cmd+Alt+V", true)).toBe(true);
    expect(sameKeys("CmdOrCtrl+Alt+V", "Cmd+Alt+V", false)).toBe(false);
  });
});

describe("the Windows key", () => {
  it("is part of the combination as Cmd, with a second key", () => {
    expect(combination(press("KeyV", { meta: true }))).toBe("Cmd+V");
    expect(combination(press("KeyJ", { meta: true, shift: true }))).toBe("Shift+Cmd+J");
  });

  it("is refused as copy, cut or paste only on the Mac", () => {
    for (const one of ["Cmd+V", "Cmd+C", "Cmd+X", "Super+V", "Meta+V"]) {
      expect(copiesOrPastes(one, true)).toBe(true);
      expect(copiesOrPastes(one, false)).toBe(false);
    }
  });

  it("never lets Ctrl or Shift pastes through, on either system", () => {
    for (const one of [
      "Ctrl+V",
      "Ctrl+C",
      "Ctrl+X",
      "Ctrl+Insert",
      "Shift+Insert",
      "Shift+Delete",
    ]) {
      expect(copiesOrPastes(one, true)).toBe(true);
      expect(copiesOrPastes(one, false)).toBe(true);
    }
    expect(copiesOrPastes("Ctrl+Alt+V", false)).toBe(false);
    expect(copiesOrPastes("Cmd+Shift+V", false)).toBe(false);
  });

  it("is held by a combination only off the Mac", () => {
    expect(holdsWindowsKey("Cmd+V", false)).toBe(true);
    expect(holdsWindowsKey("Super+J", false)).toBe(true);
    expect(holdsWindowsKey("Meta+Shift+V", false)).toBe(true);
    expect(holdsWindowsKey("Cmd+V", true)).toBe(false);
    expect(holdsWindowsKey("Ctrl+Alt+V", false)).toBe(false);
    expect(holdsWindowsKey("", false)).toBe(false);
  });

  it("is named Win off the Mac and stays the command glyph on it", () => {
    expect(caps("Cmd+V", false)).toEqual(["Win", "V"]);
    expect(asKeys("Cmd+V", false)).toBe("Win + V");
    expect(asKeys("Ctrl+Alt+V", false)).toBe("Ctrl + Alt + V");
    expect(asKeys("Cmd+V", true)).toBe("⌘V");
  });
});
