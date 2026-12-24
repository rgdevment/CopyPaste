import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { FILES_PANE, PRIVACY_PANE } from "../core";
import { LINKS } from "../ui/About";

type Allowed = { url: string };
type Permission = string | { identifier: string; allow?: Allowed[] };

const TOOLS = ["https://www.tisty.app/", "https://www.tabear.app/"];

function allowed(): string[] {
  const said = readFileSync("src-tauri/capabilities/default.json", "utf8");
  const permissions: Permission[] = JSON.parse(said).permissions;
  const opener = permissions.find(
    (one) => typeof one !== "string" && one.identifier === "opener:allow-open-url",
  );
  if (typeof opener === "string" || !opener?.allow) {
    throw new Error("la ventana no tiene permiso para abrir enlaces");
  }
  return opener.allow.map((one) => one.url);
}

function covers(pattern: string, url: string): boolean {
  const star = pattern.indexOf("*");
  if (star < 0) {
    return pattern === url;
  }
  return url.startsWith(pattern.slice(0, star)) && url.endsWith(pattern.slice(star + 1));
}

describe("the links in About", () => {
  it("are all allowed, so none is born dead", () => {
    const patterns = allowed();
    for (const url of [...LINKS, ...TOOLS]) {
      expect(
        patterns.some((one) => covers(one, url)),
        `${url} no lo permite ningún patrón`,
      ).toBe(true);
    }
  });

  it("the other tools lead to their own page, not to the repository", () => {
    for (const url of TOOLS) {
      expect(url.startsWith("https://github.com/")).toBe(false);
    }
  });

  it("keeps allowing the previous LinkUnbound domain for redirects", () => {
    const patterns = allowed();
    expect(patterns.some((one) => covers(one, "https://www.linkunbound.app/"))).toBe(true);
  });
});

describe("the links to the privacy settings of macOS", () => {
  it.each([PRIVACY_PANE, FILES_PANE])(
    "%s names its pane with no slashes, and is allowed",
    (url) => {
      expect(url).toMatch(/^x-apple\.systempreferences:com\.apple\.preference\.security\?Privacy_/);
      expect(allowed().some((one) => covers(one, url))).toBe(true);
    },
  );
});
