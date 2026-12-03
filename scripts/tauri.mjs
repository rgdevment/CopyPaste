import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { REPO, write } from "./installer-locales.mjs";

const BUNDLING = new Set(["build", "bundle"]);

const commandAt = (args) => args.findIndex((one) => !one.startsWith("-"));

export const bundles = (args) => BUNDLING.has(args[commandAt(args)]);

export function argsFor(args, configPath) {
  if (!bundles(args)) return args;
  const at = commandAt(args) + 1;
  return [...args.slice(0, at), "--config", configPath, ...args.slice(at)];
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const args = process.argv.slice(2);
  let configPath = null;
  if (bundles(args)) {
    const made = write();
    for (const one of made.warnings) console.warn(`warning: ${one}`);
    configPath = made.configPath;
  }
  const cli = createRequire(join(REPO, "app", "package.json")).resolve("@tauri-apps/cli/tauri.js");
  const run = spawnSync(process.execPath, [cli, ...argsFor(args, configPath)], { stdio: "inherit" });
  if (run.error) throw run.error;
  process.exit(run.status ?? 1);
}
