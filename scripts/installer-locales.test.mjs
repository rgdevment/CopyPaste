import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import {
  REPO,
  appleOf,
  chainOf,
  nshOf,
  nsisOf,
  nsisText,
  permissionsOf,
  plistKeyOf,
  render,
  stringsOf,
  textsOf,
  write,
} from "./installer-locales.mjs";
import { argsFor, bundles } from "./tauri.mjs";

const realLocales = path.join(REPO, "locales");
const realPlist = path.join(REPO, "app", "src-tauri", "Info.plist");
const nsiFile = path.join(REPO, "app", "src-tauri", "installer.nsi");
const nsh = (made, name) => made.nsh.get(name);

const temp = () => fs.mkdtempSync(path.join(os.tmpdir(), "installer-locales-"));

function localesDir(languages) {
  const root = temp();
  for (const [code, texts] of Object.entries(languages)) {
    fs.mkdirSync(path.join(root, code, "shell"), { recursive: true });
    fs.writeFileSync(path.join(root, code, "meta.json"), JSON.stringify({ name: code }));
    if (texts) fs.writeFileSync(path.join(root, code, "shell", "installer.json"), JSON.stringify(texts));
  }
  return root;
}

const plistSource = fs.readFileSync(realPlist, "utf8");
const strings = (plist) => {
  const block = /<key>CFBundleLocalizations<\/key>\s*<array>([\s\S]*?)<\/array>/.exec(plist);
  return [...block[1].matchAll(/<string>(.*?)<\/string>/g)].map((m) => m[1]);
};
const names = (made) => made.languages.map((one) => one.name);

test("the real locales give the four installer languages in order, without warnings", () => {
  const made = render(realLocales, plistSource);
  assert.deepEqual(names(made), ["English", "Spanish", "SimpChinese", "TradChinese"]);
  assert.deepEqual(made.warnings, []);
});

test("the real plist lists every Apple localization and keeps LSUIElement", () => {
  const made = render(realLocales, plistSource);
  assert.deepEqual(strings(made.plist), ["en", "es", "zh_CN", "zh_TW", "zh_HK", "zh_MO"]);
  assert.match(made.plist, /<key>LSUIElement<\/key>/);
  assert.equal(made.plist.match(/<key>CFBundleLocalizations<\/key>/g).length, 1);
});

test("rendering twice over its own output does not repeat CFBundleLocalizations", () => {
  const first = render(realLocales, plistSource);
  const second = render(realLocales, first.plist);
  assert.equal(second.plist, first.plist);
});

test("every key the installer script uses exists in the English texts", () => {
  const nsi = fs.readFileSync(nsiFile, "utf8");
  const used = new Set([...nsi.matchAll(/\$\(([^)]+)\)/g)].map((m) => m[1]).filter((key) => !key.startsWith("^")));
  // Read by the files Tauri writes beside the script: process.nsh, webview2.nsh and pages\uninstall-confirm.nsh.
  const besides = [
    "appRunning",
    "appRunningOkKill",
    "failedToKillApp",
    "noPermissionToCloseApp",
    "installingWebview2",
    "webview2AbortError",
    "webview2DownloadError",
    "webview2DownloadSuccess",
    "webview2Downloading",
    "webview2InstallError",
    "webview2InstallSuccess",
    "deleteAppData",
  ];
  for (const key of besides) used.add(key);
  const english = JSON.parse(fs.readFileSync(path.join(realLocales, "en", "shell", "installer.json"), "utf8"));
  const missing = [...used].filter((key) => !Object.hasOwn(english, key));
  assert.deepEqual(missing, []);
});

test("the installer script has no language branches and no old typo", () => {
  const nsi = fs.readFileSync(nsiFile, "utf8");
  assert.doesNotMatch(nsi, /\$LANGUAGE\s*==/);
  assert.doesNotMatch(nsi, /choowHowToInstall/);
});

test("the English file has the golden lines", () => {
  const english = nsh(render(realLocales, plistSource), "English");
  assert.ok(english.includes('LangString chooseHowToInstall ${LANG_ENGLISH} "Choose how you want to install ${PRODUCTNAME}."'));
  assert.ok(english.includes('LangString webview2InstallError ${LANG_ENGLISH} "Error: Installing WebView2 failed with exit code $Webview2InstallExitCode"'));
  const older = english.split("\n").find((line) => line.startsWith("LangString olderOrUnknownVersionInstalled "));
  assert.ok(older.includes("$ExistingVersionKind"));
});

test("Spanish keeps its blank line as an NSIS newline pair", () => {
  const spanish = nsh(render(realLocales, plistSource), "Spanish");
  const line = spanish.split("\n").find((one) => one.startsWith("LangString formerStoreKeeps "));
  assert.ok(line.includes("$\\n$\\n"));
});

test("text escaping covers dollar, quote, newline, carriage return and tab", () => {
  assert.equal(nsisText("a$b"), "a$$b");
  assert.equal(nsisText('say "hi"'), 'say $\\"hi$\\"');
  assert.equal(nsisText("a\nb"), "a$\\nb");
  assert.equal(nsisText("a\rb"), "a$\\rb");
  assert.equal(nsisText("a\tb"), "a$\\tb");
});

test("variables become installer variables and their dollar is not doubled", () => {
  assert.equal(nsisText("{{product}}"), "${PRODUCTNAME}");
  assert.equal(nsisText("{{version}}"), "${VERSION}");
  assert.equal(nsisText("{{kind}}"), "$ExistingVersionKind");
  assert.equal(nsisText("{{error}}"), "$Webview2DownloadResult");
  assert.equal(nsisText("{{code}}"), "$Webview2InstallExitCode");
  assert.equal(nsisText("$5 for {{ product }}"), "$$5 for ${PRODUCTNAME}");
});

test("an unknown variable throws and names itself", () => {
  assert.throws(() => nsisText("hello {{nope}}", "where: "), /where: \{\{nope\}\}/);
});

test("each language file starts with a comment and guards the define", () => {
  const made = render(realLocales, plistSource);
  for (const text of made.nsh.values()) {
    const lines = text.split("\n");
    assert.ok(lines[0].startsWith(";"));
    assert.deepEqual(lines.slice(1, 4), ["!ifndef COPANDA_LOCALES", "  !define COPANDA_LOCALES", "!endif"]);
  }
});

test("write puts BOM-free files and a config that points at them", () => {
  const out = path.join(temp(), "out");
  const { configPath, warnings } = write({ root: realLocales, out, plist: realPlist });
  assert.deepEqual(warnings, []);
  const config = JSON.parse(fs.readFileSync(configPath, "utf8"));
  const nsis = config.bundle.windows.nsis;
  assert.deepEqual(nsis.languages, ["English", "Spanish", "SimpChinese", "TradChinese"]);
  assert.deepEqual(Object.keys(nsis.customLanguageFiles), nsis.languages);
  for (const file of Object.values(nsis.customLanguageFiles)) {
    assert.ok(path.isAbsolute(file));
    assert.ok(fs.existsSync(file));
    const bytes = fs.readFileSync(file);
    assert.notDeepEqual([...bytes.subarray(0, 3)], [0xef, 0xbb, 0xbf]);
  }
  assert.ok(fs.existsSync(config.bundle.macOS.infoPlist));
  assert.equal(path.basename(config.bundle.macOS.infoPlist), "Info.plist");
});

test("a second write removes files left from the previous run", () => {
  const root = localesDir({ en: { a: "A" }, es: { a: "Uno" }, fr: { a: "Un" } });
  const out = path.join(temp(), "out");
  write({ root, out, plist: realPlist });
  assert.ok(fs.existsSync(path.join(out, "French.nsh")));
  fs.rmSync(path.join(root, "fr"), { recursive: true });
  write({ root, out, plist: realPlist });
  assert.ok(!fs.existsSync(path.join(out, "French.nsh")));
  assert.ok(fs.existsSync(path.join(out, "Spanish.nsh")));
});

test("a regional language takes missing texts from its parent, then from English", () => {
  const root = localesDir({
    en: { a: "en a", b: "en b", c: "en c" },
    es: { b: "es b" },
    "es-CL": { a: "cl a" },
  });
  assert.deepEqual([...textsOf(root, "es-CL")], [
    ["a", "cl a"],
    ["b", "es b"],
    ["c", "en c"],
  ]);
});

test("an empty string falls back like a missing one", () => {
  const root = localesDir({ en: { a: "en a" }, es: { a: "es a" }, "es-CL": { a: "" } });
  assert.equal(textsOf(root, "es-CL").get("a"), "es a");
});

test("a language folder without meta.json is ignored", () => {
  const root = localesDir({ en: { a: "A" } });
  fs.mkdirSync(path.join(root, "fr", "shell"), { recursive: true });
  fs.writeFileSync(path.join(root, "fr", "shell", "installer.json"), JSON.stringify({ a: "Un" }));
  const made = render(root, plistSource);
  assert.deepEqual(made.codes, ["en"]);
});

test("the fallback chain goes from the full code up to English", () => {
  assert.deepEqual(chainOf("zh-Hant-HK"), ["zh-Hant-HK", "zh-Hant", "zh", "en"]);
  assert.deepEqual(chainOf("en"), ["en"]);
});

test("a language NSIS lacks warns, is left out of the installer, and stays in the plist", () => {
  const root = localesDir({ en: { a: "A" }, xx: { a: "X" } });
  const made = render(root, plistSource);
  assert.deepEqual(names(made), ["English"]);
  assert.equal(made.warnings.length, 1);
  assert.match(made.warnings[0], /xx has no language in NSIS/);
  assert.deepEqual(strings(made.plist), ["en", "xx"]);
});

test("two codes for the same NSIS language keep the plain one and warn about the other", () => {
  const root = localesDir({ en: { a: "A" }, es: { a: "es" }, "es-CL": { a: "cl" } });
  const made = render(root, plistSource);
  assert.deepEqual(made.languages, [
    { name: "English", code: "en" },
    { name: "Spanish", code: "es" },
  ]);
  assert.equal(made.warnings.length, 1);
  assert.match(made.warnings[0], /es-CL shares Spanish with es/);
  assert.ok(nsh(made, "Spanish").includes('"es"'));
});

test("Portuguese and Brazilian Portuguese are different installer languages", () => {
  const root = localesDir({ en: { a: "A" }, pt: { a: "pt" }, "pt-BR": { a: "br" } });
  const made = render(root, plistSource);
  assert.deepEqual(names(made), ["English", "Portuguese", "PortugueseBR"]);
  assert.deepEqual(made.warnings, []);
});

test("French maps to French and English is always first", () => {
  const root = localesDir({ fr: { a: "fr" }, en: { a: "A" }, de: { a: "de" } });
  const made = render(root, plistSource);
  assert.deepEqual(names(made), ["English", "German", "French"]);
});

test("Apple language codes follow the table and fall back to underscores", () => {
  assert.deepEqual(appleOf("zh-Hans"), ["zh_CN"]);
  assert.deepEqual(appleOf("zh-Hant"), ["zh_TW", "zh_HK", "zh_MO"]);
  assert.deepEqual(appleOf("pt-BR"), ["pt_BR"]);
  assert.deepEqual(appleOf("fr"), ["fr"]);
});

test("nsisOf alone reports unknown languages and keeps the order given", () => {
  const { languages, warnings } = nsisOf(["en", "zh-Hant", "xx", "es"]);
  assert.deepEqual(languages.map((one) => one.name), ["English", "TradChinese", "Spanish"]);
  assert.equal(warnings.length, 1);
});

test("nshOf writes one LangString per English key", () => {
  const root = localesDir({ en: { a: "A", b: "B" } });
  const lines = nshOf(root, "English", "en").split("\n").filter((line) => line.startsWith("LangString"));
  assert.deepEqual(lines, ['LangString a ${LANG_ENGLISH} "A"', 'LangString b ${LANG_ENGLISH} "B"']);
});

test("render throws when there is no English folder", () => {
  const root = localesDir({ es: { a: "es" } });
  assert.throws(() => render(root, plistSource), /no en folder/);
});

test("render throws when English has no installer texts", () => {
  const root = localesDir({ en: null });
  assert.throws(() => render(root, plistSource), /installer\.json is missing/);
});

test("bundling commands get the generated config right after the subcommand", () => {
  assert.deepEqual(argsFor(["build"], "c.json"), ["build", "--config", "c.json"]);
  assert.deepEqual(argsFor(["bundle", "--debug"], "c.json"), ["bundle", "--config", "c.json", "--debug"]);
});

test("a later user config still comes after the generated one", () => {
  const args = argsFor(["build", "--config", "sign.json"], "c.json");
  assert.deepEqual(args, ["build", "--config", "c.json", "--config", "sign.json"]);
});

test("dev and other commands pass through unchanged", () => {
  assert.deepEqual(argsFor(["dev"], "c.json"), ["dev"]);
  assert.deepEqual(argsFor(["info", "--verbose"], null), ["info", "--verbose"]);
  assert.deepEqual(argsFor([], null), []);
});

test("an English key with an empty string and no other layer throws naming the file and the key", () => {
  const root = localesDir({ en: { a: "" } });
  assert.throws(() => textsOf(root, "en"), /locales\/en\/shell\/installer\.json › a has no text/);
  assert.throws(() => render(root, plistSource), /locales\/en\/shell\/installer\.json › a has no text/);
});

test("a plist read as a Buffer gives the same result as the utf8 string", () => {
  const buffer = fs.readFileSync(realPlist);
  assert.ok(Buffer.isBuffer(buffer));
  assert.equal(render(realLocales, buffer).plist, render(realLocales, plistSource).plist);
});

test("the subcommand is the first argument that does not start with a dash", () => {
  assert.deepEqual(argsFor(["-v", "build", "--bundles", "nsis"], "c.json"), ["-v", "build", "--config", "c.json", "--bundles", "nsis"]);
  assert.equal(bundles(["--verbose", "bundle"]), true);
  assert.equal(bundles(["build"]), true);
});

test("a leading flag before a non-bundling command passes through unchanged", () => {
  assert.equal(bundles(["-v", "dev"]), false);
  const args = ["-v", "dev"];
  assert.deepEqual(argsFor(args, "c.json"), args);
  assert.equal(bundles([]), false);
  assert.deepEqual(argsFor([], "c.json"), []);
});

const USAGE = [
  "NSDesktopFolderUsageDescription",
  "NSDocumentsFolderUsageDescription",
  "NSDownloadsFolderUsageDescription",
  "NSRemovableVolumesUsageDescription",
  "NSNetworkVolumesUsageDescription",
];
const englishPermissions = JSON.parse(fs.readFileSync(path.join(realLocales, "en", "shell", "macos.json"), "utf8"));
const spanishPermissions = JSON.parse(fs.readFileSync(path.join(realLocales, "es", "shell", "macos.json"), "utf8"));
const plistValueOf = (plist, key) => new RegExp(`<key>${key}</key>\\s*<string>(.*?)</string>`).exec(plist)?.[1];

test("the real locales put the five usage keys once each with the English text", () => {
  const { plist } = render(realLocales, plistSource);
  for (const key of USAGE) {
    assert.equal(plist.match(new RegExp(`<key>${key}</key>`, "g")).length, 1, key);
    assert.equal(plistValueOf(plist, key), englishPermissions[key.slice(2, -16).replace(/^./, (c) => c.toLowerCase())]);
  }
});

test("rendering twice over its own output does not repeat the usage keys", () => {
  const first = render(realLocales, plistSource);
  const second = render(realLocales, first.plist);
  assert.equal(second.plist, first.plist);
  for (const key of USAGE) assert.equal(second.plist.match(new RegExp(`<key>${key}</key>`, "g")).length, 1);
});

test("Spanish gets its own InfoPlist.strings with the Spanish text", () => {
  const { lproj } = render(realLocales, plistSource);
  const es = lproj.get("es");
  assert.ok(es.includes(`"NSDesktopFolderUsageDescription" = "${spanishPermissions.desktopFolder}";`));
  assert.ok(!lproj.has("en"));
});

test("every other language says all five usage texts in its own words", () => {
  const { codes, lproj } = render(realLocales, plistSource);
  for (const name of codes.filter((code) => code !== "en").flatMap((code) => appleOf(code))) {
    const said = lproj.get(name);
    for (const key of USAGE) {
      const text = new RegExp(`"${key}" = "(.+)";`).exec(said)?.[1];
      assert.ok(text, `${name} › ${key}`);
      assert.ok(!Object.values(englishPermissions).includes(text), `${name} › ${key} is in English`);
    }
  }
});

test("stringsOf escapes quotes, backslashes and newlines", () => {
  const text = stringsOf(new Map([["NSKey", 'say "hi"\\path\nnext']]));
  assert.equal(text, '"NSKey" = "say \\"hi\\"\\\\path\\nnext";\n');
});

test("plistKeyOf builds the Apple usage description key", () => {
  assert.equal(plistKeyOf("desktopFolder"), "NSDesktopFolderUsageDescription");
});

test("permissionsOf takes missing texts from English", () => {
  const root = localesDir({ en: null, es: null });
  fs.mkdirSync(path.join(root, "en", "shell"), { recursive: true });
  fs.writeFileSync(path.join(root, "en", "shell", "macos.json"), JSON.stringify({ desktopFolder: "En", otherFolder: "En2" }));
  fs.writeFileSync(path.join(root, "es", "shell", "macos.json"), JSON.stringify({ desktopFolder: "Es" }));
  assert.deepEqual([...permissionsOf(root, "es")], [
    ["NSDesktopFolderUsageDescription", "Es"],
    ["NSOtherFolderUsageDescription", "En2"],
  ]);
});

test("write bundles the Spanish InfoPlist.strings and points at an existing file", () => {
  const out = path.join(temp(), "out");
  const { configPath } = write({ root: realLocales, out, plist: realPlist });
  const config = JSON.parse(fs.readFileSync(configPath, "utf8"));
  const file = config.bundle.macOS.files["Resources/es.lproj/InfoPlist.strings"];
  assert.ok(file);
  assert.ok(fs.existsSync(file));
  assert.match(fs.readFileSync(file, "utf8"), /"NSDesktopFolderUsageDescription" = ".+";/);
});

test("locales without shell/macos.json add no usage keys and no lproj", () => {
  const root = localesDir({ en: { a: "A" }, es: { a: "Uno" } });
  const made = render(root, plistSource);
  assert.ok(!made.plist.includes("UsageDescription"));
  assert.equal(made.lproj.size, 0);
  const out = path.join(temp(), "out");
  const { configPath } = write({ root, out, plist: realPlist });
  assert.deepEqual(JSON.parse(fs.readFileSync(configPath, "utf8")).bundle.macOS.files, {});
});
