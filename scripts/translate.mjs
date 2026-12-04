import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { check, codeProblem, plain } from "./locales.mjs";

const GROUPS = ["app", "shell"];
const REFERENCE = "en";
const LOCALES = path.join(path.dirname(fileURLToPath(import.meta.url)), "..", "locales");

export function refusal(code) {
  if (!code) return "Say which language: npm run translate -- <code>, for example npm run translate -- fr";
  if (code === REFERENCE) return "en is English, the reference every language copies. Pick the code of the language you translate into.";
  return codeProblem(code);
}

export function scaffold(dir, code) {
  const target = path.join(dir, code);
  if (fs.existsSync(target)) return { created: false, target };
  for (const group of GROUPS) {
    const from = path.join(dir, REFERENCE, group);
    if (!fs.existsSync(from)) throw new Error(`${from} is not here, so there is nothing to copy.`);
  }
  fs.mkdirSync(target);
  try {
    for (const group of GROUPS) {
      fs.cpSync(path.join(dir, REFERENCE, group), path.join(target, group), {
        recursive: true,
        filter: (from) => fs.statSync(from).isDirectory() || from.endsWith(".json"),
      });
    }
    fs.writeFileSync(path.join(target, "meta.json"), '{ "name": "" }\n');
  } catch (e) {
    fs.rmSync(target, { recursive: true, force: true });
    throw e;
  }
  return { created: true, target };
}

const within = (file, base) => file === base || file.startsWith(`${base}/`);

export function report(dir, code, shown = "locales") {
  const result = check(dir, shown);
  const base = `${shown}/${code}`;
  const problems = result.problems.filter((p) => within(p.file, base) || within(p.file, `${shown}/${REFERENCE}`));
  const errors = problems.filter((p) => p.level === "error").length;
  const language = result.languages.find((l) => l.code === code);
  const lines = problems.map(plain);
  if (language) lines.push("", `${code}: ${language.done} of ${language.total} texts in the files (${language.percent}%).`);
  lines.push(errors ? `${errors} ${errors === 1 ? "error" : "errors"} to fix.` : "No errors.");
  return { errors, text: lines.join("\n") };
}

export function watch(dir, code, say, wait = 150, lost = () => {}) {
  let timer;
  const run = () => say(report(dir, code).text);
  // editors save through a temporary file and a rename, so one save fires several events
  const watcher = fs.watch(path.join(dir, code), { recursive: true }, () => {
    clearTimeout(timer);
    timer = setTimeout(run, wait);
  });
  watcher.on("error", (e) => {
    clearTimeout(timer);
    watcher.close();
    lost(e);
  });
  run();
  return () => {
    clearTimeout(timer);
    watcher.close();
  };
}

function main(argv) {
  const dirIndex = argv.indexOf("--dir");
  const dir = dirIndex >= 0 && argv[dirIndex + 1] ? argv[dirIndex + 1] : LOCALES;
  const code = argv.find((a, at) => !a.startsWith("--") && argv[at - 1] !== "--dir");
  const refused = refusal(code);
  if (refused) {
    console.error(refused);
    return 1;
  }
  const { created } = scaffold(dir, code);
  const shown = `locales/${code}`;
  if (created) {
    console.log(`Made ${shown}/ with a copy of every English file.`);
    console.log(`Write the name of your language in ${shown}/meta.json, then translate the files in ${shown}/app and ${shown}/shell.`);
  } else {
    console.log(`${shown}/ is already here, so nothing was copied or changed.`);
  }
  if (argv.includes("--once")) {
    const { errors, text } = report(dir, code);
    console.log(text);
    return errors ? 1 : 0;
  }
  console.log("Watching it: every time you save, the check runs again. Press Ctrl+C to stop.");
  const lost = (e) => {
    console.error(`\n${shown}/ can no longer be watched (${e.code ?? e.message}), so the check stopped. Run the command again.`);
    process.exitCode = 1;
  };
  watch(dir, code, (text) => console.log(`\n--- ${new Date().toLocaleTimeString()} ---\n${text}`), 150, lost);
  return undefined;
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const code = main(process.argv.slice(2));
  if (code !== undefined) process.exitCode = code;
}
