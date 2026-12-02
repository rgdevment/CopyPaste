import path from "node:path";
import { fileURLToPath } from "node:url";
import type { Plugin } from "vite";
import { checkLocales } from "./locales-check.ts";

const LOCALES = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../locales");

// fails the build when a language folder breaks the standard; untranslated keys only warn
export function localesPlugin(root = LOCALES): Plugin {
  return {
    name: "copanda-locales",
    buildStart() {
      const report = checkLocales(root);
      for (const one of report.warnings) {
        this.warn(one);
      }
      if (report.errors.length > 0) {
        const list = report.errors.map((one) => `  - ${one}`).join("\n");
        this.error(`The translations are not valid:\n${list}`);
      }
    },
  };
}
