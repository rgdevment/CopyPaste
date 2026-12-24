import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { branches, readCss, readJsx, readObjects, readRust, readSlint } from "./design-readers.mjs";
import { NORM, REPO, colorsIn, contrast, covers, faultsOf, said, shapeOf, sourcesOf } from "./design-standard.mjs";

const THEME = "crates/cp-panel/ui/theme.slint";
const VIEW = "crates/cp-panel/ui/view.slint";
const PALETTE = "crates/cp-config/src/palette.rs";
const LOOK = "crates/cp-config/src/look.rs";
const TESTS = "crates/cp-config/src/palette_test.rs";
const SHEET = "app/src/index.css";
const TOKENS = "app/src/tokens.ts";
const SCREEN = "app/src/ui/Screen.tsx";

const norm = () => ({
  macos: ':root[data-system="mac"]',
  measures: {
    text: { panel: "fs-body", settings: "--fs-body", windows: "14px", macos: "13px", differs: { windows: "13px", why: "the window has one scale for both" } },
    title: { panel: "fs-title", settings: "--fs-title", value: "20px" },
    "plain weight": { panel: "fw-body", settings: "--fw-body", value: "400", strong: "500" },
    "title weight": { panel: "fw-title", settings: "--fw-title", value: "600", strong: "700" },
    line: { settings: "--lh-text", value: "1.45" },
    card: { panel: "radius-card", settings: "--r-card", windows: "4px", macos: "10px", differs: { windows: "10px", why: "the window has one shape for both" } },
    inset: { panel: "radius-inset", settings: "--r-inset", value: "4px" },
  },
  colors: {
    background: { panel: "background", settings: "--panel" },
    text: { panel: "text", settings: "--ink" },
    muted: { panel: "muted", settings: "--muted" },
    good: { panel: "hue.code", settings: "--good" },
    veil: { settings: "--veil" },
  },
  hues: ["text", "code"],
  copies: { [TOKENS]: { "PLAIN.{mode}.text": "text", "HUES.code.{at}": "hue.code" } },
  roles: {
    title: {
      panel: { size: "fs-title", weight: "fw-title", family: "font", inks: ["body"], texts: ["View.heading"] },
      settings: { size: "--fs-title", weight: "--fw-title", family: "--ui", line: "--lh-text", inks: ["--ink"], selectors: ["h1", ".sheet-title"] },
    },
    text: {
      panel: { size: "fs-body", weight: ["fw-body", "fw-title"], family: "font", inks: ["body", "muted"], texts: ["card.said"] },
      settings: { size: "--fs-body", weight: "--fw-body", family: "--ui", inks: ["--ink", "--muted"], selectors: ["body", ".note"] },
    },
    code: { panel: { size: "fs-body", weight: "fw-body", family: "mono-font", inks: ["body"], texts: ["card.said"] } },
  },
  corners: {
    card: { panel: { radius: "radius-card", shapes: ["View"] }, settings: { radius: "--r-card", selectors: [".card"] } },
    inset: { panel: { radius: "radius-inset", shapes: ["View/tile"] } },
  },
  screens: {
    panel: { window: { sets: { "default-font-family": "Theme.font" }, names: [] }, view: { names: ["View", "Line"] } },
    settings: { section: { holds: "h1", names: ["Screen.Screen"] }, piece: { names: [] } },
  },
  contrast: {
    least: 4.5,
    themes: { light: ":root", dark: ':root[data-theme="dark"]', "dark from the system": ':root:not([data-theme="light"])' },
    pairs: [{ ink: "--ink", on: ["--panel", "--veil over --panel"] }],
    tests: { [TESTS]: ["every_text_reads"] },
  },
  exceptions: [{ file: SCREEN, where: "the code", property: "color", found: "#0078d4", why: "a brand" }],
});

const view = ({ title = "Theme.fs-title", weight = "Theme.fw-title", ink = "Theme.body", card = "Theme.radius-card", extra = "" } = {}) => `
import { Theme } from "theme.slint";
component Line inherits Text {
    font-size: Theme.fs-body;
}
export component View inherits Rectangle {
    in property <Card> card;
    in property <string> heading;
    in property <length> corner: Theme.radius-inset;
    property <bool> mono;
    border-radius: ${card};
    background: transparent;
    Text { text: root.heading; color: ${ink}; font-size: ${title}; font-weight: ${weight}; }
    if card.said != "" : Line { text: "· " + card.said; color: mono ? Theme.body : Theme.on-lit.muted; }
    Text {
        text: card.said; // the same words in code
        color: Theme.body;
        font-size: Theme.fs-body;
        font-family: root.mono ? Theme.mono-font : Theme.font;
        font-weight: root.mono ? Theme.fw-body : Theme.fw-title;
    }
    dot := Rectangle { width: 6px; height: 6px; border-radius: 3px; }
    Rectangle { border-radius: root.corner; background: Theme.tile; }
    touch := TouchArea { clicked => { root.done({ a: 1 }); } }
    ${extra}
}
`;

const files = (over = {}) => ({
  [THEME]: `export global Theme {
    out property <bool> apple: Platform.os == OperatingSystemType.macos;
    in-out property <bool> contrast;
    in-out property <string> font: "Segoe UI";
    out property <color> body: on-card.body;
    out property <color> alert: light-ground ? #7A4E07 : #FCD34D;
    out property <length> fs-body: apple ? 13px : 14px;
    out property <length> fs-title: 20px;
    out property <int> fw-body: contrast ? 500 : 400;
    out property <int> fw-title: contrast ? 700 : 600;
    out property <length> radius-card: apple ? 10px : 4px;
    out property <length> radius-inset: 4px;
}`,
  [VIEW]: view(),
  [PALETTE]: `const LIGHT: Standard = Standard {
    muted: 0x5A5C69,
};
const DARK: Standard = Standard {
    muted: 0xA9ABBA,
};
const LIGHT_HUES: [u32; HUES] = [0x4F46E5, 0x0369A1];
const DARK_HUES: [u32; HUES] = [0xA5B4FC, 0x7DD3FC];
`,
  [LOOK]: `const LIGHT_SURFACE: Surface = Surface { background: 0xF1F2F8, text: 0x2C2E3A };
const DARK_SURFACE: Surface = Surface { background: 0x171925, text: 0xE3E4E8 };
`,
  [TESTS]: "#[test]\nfn every_text_reads() {}\n",
  [SHEET]: sheet(),
  [TOKENS]: `const PLAIN: Record<string, { text: string }> = {
  light: { text: "#2C2E3A" },
  dark: { text: "#E3E4E8" },
};
const HUES = { code: ["#0369A1", "#7DD3FC"] };
`,
  [SCREEN]: 'export const Screen = () => <main><h1>One</h1><h2 id="two" className="sheet-title">Two</h2><i style={{ fill: "#0078d4", fontSize: "var(--fs-body)" }} /></main>;\n',
  ...over,
});

function sheet({ root = "", dark = "", system = dark, rules = "" } = {}) {
  const night = (more) => `--panel: #171925; --ink: #e3e4e8; --muted: #a9abba; --good: #7dd3fc; --veil: rgb(0 0 0 / 0.5); ${more}`;
  return `:root {
  --panel: #f1f2f8; --ink: #2c2e3a; --muted: #5a5c69; --good: #0369a1; --veil: rgb(0 0 0 / 0.05);
  --ui: "Segoe UI", sans-serif;
  --fs-body: 13px; --fs-title: 20px; --fw-body: 400; --fw-title: 600; --lh-text: 1.45; --r-card: 10px; --r-inset: 4px;
  ${root}
}
@media (prefers-color-scheme: dark) { :root:not([data-theme="light"]) { ${night(system)} } }
:root[data-theme="dark"] { ${night(dark)} }
body { font-family: var(--ui); font-size: var(--fs-body); line-height: var(--lh-text); color: var(--ink); }
h1, .sheet-title { font-size: var(--fs-title); font-weight: var(--fw-title); }
.card { border-radius: var(--r-card); background: var(--panel); }
.card > .note:first-child { color: var(--muted); font: inherit; }
.dot { width: 6px; height: 6px; border-radius: 50%; }
${rules}
`;
}

const saidBy = (over, change = (one) => one) => faultsOf(change(norm()), files(over)).map(said);
const only = (found, ...parts) => {
  assert.equal(found.length, 1, found.join("\n"));
  for (const one of parts) assert.ok(found[0].includes(one), `${found[0]}\nshould say ${one}`);
};

test("a panel and a window that keep to the standard pass", () => {
  assert.deepEqual(saidBy(), []);
  const windows = Object.fromEntries(Object.entries(files()).map(([name, text]) => [name, text.replaceAll("\n", "\r\n")]));
  assert.deepEqual(faultsOf(norm(), windows), []);
});

test("a title of the panel with another size fails, loose or with a name", () => {
  only(saidBy({ [VIEW]: view({ title: "16px" }) }), `${VIEW}:13`, "font-size is 16px", "expected Theme.fs-title", "«title»");
  only(saidBy({ [VIEW]: view({ title: "Theme.fs-body" }) }), "font-size is Theme.fs-body", "expected Theme.fs-title");
  only(saidBy({ [VIEW]: view({ weight: "Theme.fw-body" }) }), "font-weight is Theme.fw-body", "expected Theme.fw-title");
  only(saidBy({ [VIEW]: view({ ink: "Theme.on-panel.muted" }) }), "color is Theme.on-panel.muted", "expected body");
});

test("a title in only one of its states fails too", () => {
  only(saidBy({ [VIEW]: view({ title: "root.mono ? Theme.fs-title : Theme.fs-body" }) }), "font-size is Theme.fs-body");
});

test("a size handed down to a component is judged where it was written", () => {
  const extra = `Named { size: 11px; }
}
component Named inherits Rectangle {
    in property <length> size: Theme.fs-title;
    Text { text: Words.title; color: Theme.body; font-weight: Theme.fw-title; font-size: root.size; }`;
  const titled = (one) => {
    one.roles.title.panel.texts.push("Words.title");
    one.screens.panel.view.names.push("Named");
    return one;
  };
  only(saidBy({ [VIEW]: view({ extra }) }, titled), `${VIEW}:25`, "11px", "Theme.fs-title");
});

test("a text of the panel that nobody gave a role fails", () => {
  only(saidBy({ [VIEW]: view({ extra: "Text { text: card.other; color: Theme.body; font-size: Theme.fs-title; }" }) }), "text is card.other", "«texts»");
});

test("a title of Settings with another size fails, on any screen", () => {
  only(saidBy({ [SHEET]: sheet({ rules: ".other h1 { font-size: 16px; }" }) }), ".other h1", "font-size is 16px", "expected var(--fs-title)");
  only(saidBy({ [SHEET]: sheet({ rules: ".other h1 { font-size: var(--fs-body); }" }) }), "var(--fs-body)", "expected var(--fs-title)");
  only(saidBy({ [SHEET]: sheet({ rules: "@media (max-width: 9px) { h1 { font-size: var(--fs-body); } }" }) }), "h1", "var(--fs-body)");
  only(saidBy({ [SHEET]: sheet({ rules: ".other h1 { color: var(--muted); }" }) }), "color is var(--muted)");
});

test("a style of Settings that nobody gave a role fails", () => {
  only(saidBy({ [SHEET]: sheet({ rules: ".new-title { font-size: var(--fs-title); }" }) }), ".new-title", "a role");
  only(saidBy({ [SCREEN]: files()[SCREEN].replace(' className="sheet-title"', "") }), `${SCREEN}:1`, "<h2>", "an element with a role");
  only(saidBy({ [SCREEN]: files()[SCREEN].replace("<i ", "<strong>Now</strong><i ") }), "<strong>", "a size or a weight of its own");
  const inside = (one) => {
    one.roles.text.settings.selectors.push(".card b");
    return one;
  };
  const bold = sheet({ rules: ".card b { font-weight: var(--fw-body); }" });
  const shows = (markup) => ({ [SHEET]: bold, [SCREEN]: files()[SCREEN].replace("<i ", `${markup}<i `) });
  assert.deepEqual(saidBy(shows('<div className="card"><p><b>In</b></p></div>'), inside), []);
  assert.deepEqual(saidBy(shows('<button className="shut"><svg /></button>'), inside), []);
  only(saidBy(shows("<div><b>Out</b></div>"), inside), "<b>", "an element with a role");
  only(saidBy(shows("<button>{words}</button>"), inside), "<button>");
});

test("the weight a browser gives on its own is not a measure", () => {
  const bold = (one) => {
    one.roles.text.settings.selectors.push(".note b");
    return one;
  };
  only(saidBy({ [SHEET]: sheet({ rules: ".note b { font-size: var(--fs-body); }" }) }, bold), "bold, the browser's own", "var(--fw-body)");
});

test("a loose colour fails wherever it is written", () => {
  only(saidBy({ [VIEW]: view({ extra: "Rectangle { background: #123456; }" }) }), "#123456", THEME);
  only(saidBy({ [VIEW]: view({ extra: "Rectangle { background: Colors.red; }" }) }), "background is Colors.red");
  only(saidBy({ [VIEW]: view({ extra: "Rectangle { border-color: red; }" }) }), "border-color is red");
  only(saidBy({ [THEME]: `${files()[THEME]}\ncomponent Line inherits Rectangle { background: #654321; }` }).filter((one) => one.startsWith(THEME)), "#654321");
  for (const one of ['fill="white"', 'style={{ color: "#fff" }}', "style={{ borderColor: 'rgb(1, 2, 3)' }}"]) {
    only(saidBy({ [SCREEN]: `${files()[SCREEN]}const Icon = () => <path ${one} />;\n` }), `${SCREEN}:2`, "a colour with a name");
  }
  only(saidBy({ [SHEET]: sheet({ rules: ".veil { box-shadow: 0 0 2px rgb(0 0 0 / 0.2); }" }) }), "rgb(0 0 0 / 0.2)");
  only(saidBy({ [SHEET]: sheet({ rules: ".veil { background: white; }" }) }), "background is white");
  only(saidBy({ [SCREEN]: `${files()[SCREEN]}const loose = "#ABCDEF";\n` }), `${SCREEN}:2`, "#ABCDEF");
});

test("the colours of the system's own contrast mode are left to it", () => {
  assert.deepEqual(saidBy({ [SHEET]: sheet({ rules: "@media (forced-colors: active) { .veil { background: white; } }" }) }), []);
});

test("a loose measure in an inline style fails", () => {
  only(saidBy({ [SCREEN]: `${files()[SCREEN]}const loose = { fontSize: 15 };\n` }), "fontSize is 15");
});

test("a colour in another spelling fails just the same", () => {
  for (const one of ["Tomato", "RGB(255 0 0)", "rgb(255 0 0 / var(--a))", "color(display-p3 1 0 0)"]) {
    only(saidBy({ [SHEET]: sheet({ rules: `.veil { background: ${one}; }` }) }), `background is ${one}`);
  }
  assert.deepEqual(saidBy({ [SHEET]: sheet({ rules: ".veil { background: rgb(from var(--ink) r g b / 0.2); }" }) }), []);
});

test("a word that is also a colour is not one where nothing is painted", () => {
  assert.deepEqual(saidBy({ [SHEET]: sheet({ rules: ".veil { grid-area: tan; animation: gold 1s; }" }) }), []);
  assert.deepEqual(saidBy({ [VIEW]: view({ extra: "property <bool> gold: true; Rectangle { visible: root.gold; }" }) }), []);
});

test("an inline measure fails in any spelling, and a comment or an address does not", () => {
  const wears = (style) => ({ [SCREEN]: `${files()[SCREEN]}const Icon = () => <path style={{ ${style} }} />;\n` });
  only(saidBy(wears("fontSize: '15px'")), `${SCREEN}:2`, "fontSize is '15px'");
  only(saidBy(wears("fontSize: big ? 15 : 13")), "fontSize is big ? 15 : 13");
  only(saidBy(wears("borderTopLeftRadius: 7")), "borderTopLeftRadius is 7");
  only(saidBy(wears('font: "15px serif"')), 'font is "15px serif"');
  const quiet = '// color #ff0000 fontSize: 3 {\nconst Icon = () => <path data-to="https://example.org/x#abcdef">{/* #ff0000 { fontSize: 15 } */}</path>;\n';
  assert.deepEqual(saidBy({ [SCREEN]: files()[SCREEN] + quiet }), []);
});

test("a value on the next line reads the same", () => {
  assert.deepEqual(saidBy({ [SHEET]: sheet({ rules: ".extra h1 { font-size: var(\n  --fs-title\n); }" }) }), []);
  const { said: rust } = readRust(LOOK, "struct Swatch { accent: u32, lit: u32 }\nconst DARK_DANGER: u32 =\n    0xF28B82;\nfn on_dark(self) -> Swatch {\n        Self::Indigo => {\n            swatch(0xA5B4FC, 0x30365A)\n        }\n    }\n");
  assert.equal(rust.get("DARK_DANGER").value, "#F28B82");
  assert.equal(rust.get("on_dark.Indigo.lit").value, "#30365A");
});

test("the shades of a card are read one by one, its rim too", () => {
  const { said } = readRust(PALETTE, "const DARK_SHEET: Sheet = Sheet {\n    top: 0x22273B,\n    rim: [0x3A4057, 0x292E43, 0x212639],\n};\n");
  assert.deepEqual(
    [...said].map(([name, one]) => [name, one.value]),
    [["DARK_SHEET.top", "#22273B"], ["DARK_SHEET.rim.0", "#3A4057"], ["DARK_SHEET.rim.1", "#292E43"], ["DARK_SHEET.rim.2", "#212639"]],
  );
});

test("the steps of an animation need a name, not a role", () => {
  assert.deepEqual(saidBy({ [SHEET]: sheet({ rules: "@keyframes x { 50% { border-radius: var(--r-card); } }" }) }), []);
  only(saidBy({ [SHEET]: sheet({ rules: "@keyframes x { 50% { border-radius: 7px; } }" }) }), "@keyframes x", "7px");
  only(saidBy({ [SHEET]: sheet({ rules: "@keyframes x { to { background: red; } }" }) }), "@keyframes x", "red");
});

test("a corner fails when it is loose, of another role or of none, and a circle passes", () => {
  only(saidBy({ [VIEW]: view({ card: "5px" }) }), "View · border-radius is 5px", "Theme.radius-card");
  only(saidBy({ [VIEW]: view({ card: "Theme.radius-inset" }) }), "border-radius is Theme.radius-inset", "«card»");
  only(saidBy({ [VIEW]: view({ extra: "box := Rectangle { border-radius: Theme.radius-card; }" }) }), "View.box", "«shapes»");
  only(saidBy({ [SHEET]: sheet({ rules: ".card.wide { border-radius: 9px; }" }) }), "9px", "var(--r-card)");
  only(saidBy({ [SHEET]: sheet({ rules: ".chip { border-radius: var(--r-inset); }" }) }), ".chip", "a corner");
  assert.deepEqual(saidBy({ [SHEET]: sheet({ rules: ".card.in { border-radius: calc(var(--r-card) - 1px) 0; }" }) }), []);
});

test("a measure that differs between the panel and Settings fails", () => {
  only(saidBy({ [SHEET]: sheet().replace("--fs-title: 20px", "--fs-title: 22px") }), `${SHEET}:4`, "--fs-title is 22px", "20px");
  only(saidBy({ [THEME]: files()[THEME].replace("fs-title: 20px", "fs-title: 22px") }).slice(0, 1), "fs-title is 22px", "20px");
  only(saidBy({ [THEME]: files()[THEME].replace("500 : 400", "450 : 400") }), "high contrast", "fw-body is 450", "500");
  only(saidBy({ [SHEET]: sheet({ root: "--fs-new: 17px;" }) }), "--fs-new is 17px");
});

test("only the themes say what a measure or a colour is", () => {
  only(saidBy({ [SHEET]: sheet({ rules: ".other { --fs-title: 16px; }" }) }), ".other", "--fs-title is 16px", "only the themes");
  only(saidBy({ [SHEET]: sheet({ rules: ".other { --ink: #000000; }" }) }), ".other", "--ink is #000000");
  only(saidBy({ [SHEET]: sheet({ rules: "@media (max-width: 9px) { :root { --muted: #000000; } }" }) }), "--muted is #000000");
  const night = saidBy({ [SHEET]: sheet({ dark: "--fs-title: 22px;" }) });
  assert.equal(night.length, 2, night.join("\n"));
  assert.ok(night.every((one) => one.includes("the same in every theme")));
});

test("every style sheet of the window is read", () => {
  only(saidBy({ "app/src/ui/extra.css": ".extra h1 { font-size: 16px; }" }), "app/src/ui/extra.css:1", "font-size is 16px");
  only(saidBy({ [SHEET]: sheet({ rules: ".note { &:hover { font-size: 30px; } }" }) }).slice(0, 1), "one with others inside");
  assert.deepEqual(saidBy({ [SHEET]: sheet({ rules: '@font-face { font-family: "Own"; } h1 { font-size: var(--fs-title) !important; }' }) }), []);
});

test("of two rules that weigh the same the last one counts", () => {
  const both = ".note h1 { font-size: var(--fs-body); } .card h1 { font-size: var(--fs-title); } .note.card h1 { font-weight: var(--fw-title); }";
  only(saidBy({ [SHEET]: sheet({ rules: both }) }), ".note h1");
});

test("a size that a derived component hands down is judged", () => {
  const extra = `Small { }
}
component Named inherits Rectangle {
    in property <length> size: Theme.fs-title;
    Text { text: Words.title; color: Theme.body; font-weight: Theme.fw-title; font-size: root.size; }
}
component Small inherits Named {
    size: 9px;`;
  const titled = (one) => {
    one.roles.title.panel.texts.push("Words.title");
    one.screens.panel.view.names.push("Named", "Small");
    return one;
  };
  only(saidBy({ [VIEW]: view({ extra }) }, titled), "font-size is 9px");
});

test("a measure may change with the system, and only a measure", () => {
  const apart = (one) => {
    delete one.measures.text.differs;
    return one;
  };
  const both = (mac) => ({ [SHEET]: sheet({ rules: `:root[data-system="mac"] { ${mac} }` }).replace("--fs-body: 13px", "--fs-body: 14px") });
  assert.deepEqual(saidBy(both("--fs-body: 13px;"), apart), []);
  only(saidBy(both("--fs-body: 12px;"), apart), ":root on macos", "--fs-body is 12px", "13px");
  only(saidBy(both("--fs-body: 13px; --ink: #000000;"), apart), "--ink is #000000", "only a measure");
  only(saidBy(both("--fs-body: 13px; --fs-title: 20px;"), apart), "--fs-title is 20px", "already so");
});

test("the drawing of the panel is judged by the measure it enlarges", () => {
  const drawn = (value) => ({ [SHEET]: sheet({ rules: `.drawn h1 { font-size: ${value}; font-family: var(--look-font, var(--ui)); }` }) });
  assert.deepEqual(saidBy(drawn("calc(var(--fs-title) * var(--zoom))")), []);
  only(saidBy(drawn("calc(20px * var(--zoom))")), "calc(20px * var(--zoom))", "var(--fs-title)");
  only(saidBy(drawn("calc(var(--fs-body) * var(--zoom))")), "expected var(--fs-title)");
});

test("a size does not pass behind a variable that nobody judges", () => {
  const behind = (value) => ({ [SHEET]: sheet({ rules: `.drawn h1 { --m-size: 9px; font-size: ${value}; }` }) });
  only(saidBy(behind("var(--m-size, var(--fs-title))")), "var(--m-size, var(--fs-title))", "expected var(--fs-title)");
  only(saidBy(behind("var(--look-size, var(--fs-title))")), "var(--look-size, var(--fs-title))", "expected var(--fs-title)");
});

test("only the fonts the person chooses may stand before a font with a name", () => {
  const worn = (value) => ({ [SHEET]: sheet({ rules: `.drawn h1 { --m-face: "Comic Sans MS"; font-family: ${value}; }` }) });
  only(saidBy(worn("var(--m-face, var(--ui))")), "var(--m-face, var(--ui))", "expected var(--ui)");
  assert.deepEqual(saidBy(worn("var(--look-font, var(--ui))")), []);
});

test("a line height of the panel is a measure like the rest", () => {
  const lines = saidBy({ [THEME]: files()[THEME].replace(/(out property <length> fs-body)/, "out property <length> line-keys: 17px;\n    $1") });
  only(lines, "line-keys is 17px", "a measure of");
  for (const name of ["line", "two-lines"]) {
    only(saidBy({ [THEME]: files()[THEME].replace(/(out property <length> fs-body)/, `out property <length> ${name}: 40px;\n    $1`) }), `${name} is 40px`, "a measure of");
  }
});

test("a difference for a system or a theme that does not exist fails", () => {
  const stale = (one) => {
    one.measures.title.differs = { settings: "20px", why: "for no reason" };
    return one;
  };
  only(saidBy({}, stale), "title", "differs is for «settings»", "windows or macos");
  const misspelt = (one) => {
    one.colors.text.differs = { night: "#000000", why: "for no reason" };
    return one;
  };
  only(saidBy({}, misspelt), "text", "differs is for «night»", "light or dark");
});

test("a difference declared is accepted only while it is one", () => {
  const undeclared = (one) => {
    delete one.measures.text.differs;
    return one;
  };
  only(saidBy({}, undeclared), ":root on windows", "--fs-body is 13px", "14px");
  const needless = (one) => {
    one.measures.title.differs = { macos: "20px", why: "for no reason" };
    return one;
  };
  only(saidBy({}, needless), "--fs-title", "there is none, so take it out");
  only(saidBy({ [SHEET]: sheet().replace("--fs-body: 13px", "--fs-body: 99px") }), "--fs-body is 99px", "13px");
  const apart = (one) => {
    one.colors.good.differs = { light: "#0369a2", dark: "#7dd3f0", why: "on purpose" };
    return one;
  };
  const green = sheet().replaceAll("#0369a1", "#0369a2").replaceAll("#7dd3fc", "#7dd3f0");
  assert.deepEqual(saidBy({ [SHEET]: green }, apart), []);
  only(saidBy({ [SHEET]: green.replace("#0369a2", "#0369a3") }, apart), "--good is #0369a3", "#0369a2");
});

test("a colour that differs from the panel fails, in the sheet and in its copies", () => {
  only(saidBy({ [SHEET]: sheet().replaceAll("--good: #0369a1", "--good: #0369a2") }), "--good is #0369a2", `#0369a1, as the panel's «hue.code» in ${PALETTE}:7`);
  only(saidBy({ [TOKENS]: files()[TOKENS].replace("#7DD3FC", "#7DD3FD") }), `${TOKENS}:5`, "HUES.code.1 is #7DD3FD", "#7DD3FC");
  only(saidBy({ [SHEET]: sheet({ root: "--extra: #111111;" }) }), "--extra is #111111");
});

test("a bubble ink that differs from the panel's fails", () => {
  const balloon = `export global Balloon {
    in-out property <string> dye: "panel";
    out property <color> paper: root.dye == "panel" ? #242840 : #FDE9B5;
    out property <color> hue: root.dye == "panel" ? #A5B4FC : #7A4E07;
    out property <color> edge: root.dye == "panel" ? #4A5085 : #F5D07A;
}`;
  const core = `export const BUBBLE_INKS = { panel: { hue: "#A5B4FC", edge: "#4A5085" } };\n`;
  const inked = (one) => {
    one.copies["app/src/core.ts"] = {
      "BUBBLE_INKS.panel.hue": "bubble.panel.hue",
      "BUBBLE_INKS.panel.edge": "bubble.panel.edge",
    };
    return one;
  };
  const over = (text) => ({ [THEME]: `${files()[THEME]}\n${balloon}`, "app/src/core.ts": text });
  assert.deepEqual(saidBy(over(core), inked), []);
  only(saidBy(over(core.replace("#4A5085", "#4A5086")), inked), "BUBBLE_INKS.panel.edge is #4A5086", "#4A5085");
  only(saidBy(over(core.replace("#A5B4FC", "#A5B4FD")), inked), "BUBBLE_INKS.panel.hue is #A5B4FD", "#A5B4FC");
});

test("the two dark themes say the same", () => {
  const apart = sheet({ dark: "--extra: none;", system: "" });
  only(saidBy({ [SHEET]: apart }), "--extra is nothing");
});

test("a text that reads badly fails in the theme where it does", () => {
  const pale = (one) => {
    one.colors.text = { settings: "--ink" };
    return one;
  };
  const found = saidBy({ [SHEET]: sheet().replace("--ink: #2c2e3a", "--ink: #8a8c99") }, pale);
  assert.equal(found.length, 2, found.join("\n"));
  assert.match(found[0], /:root · --ink is #8a8c99, 2\.98 on --panel; expected a contrast of 4\.5 or more/);
  assert.match(found[1], /2\.67 on --veil over --panel/);
  only(saidBy({ [TESTS]: "" }), "every_text_reads", "the panel's contrast");
});

test("an exception nobody needs fails, and so does one without a reason", () => {
  only(saidBy({ [SCREEN]: files()[SCREEN].replace("#0078d4", "var(--ink)") }), "an exception for #0078d4", "nothing needs it any more");
  const silent = (one) => {
    delete one.exceptions[0].why;
    return one;
  };
  only(saidBy({}, silent), "without its «why»");
});

test("a role or a corner of something that is gone fails", () => {
  const gone = (one) => {
    one.roles.title.panel.texts.push("Old.heading");
    one.corners.card.settings.selectors.push(".old");
    return one;
  };
  const found = saidBy({}, gone);
  assert.equal(found.length, 2, found.join("\n"));
  assert.ok(found.every((one) => /Old\.heading|\.old/.test(one)));
});

test("what the reader cannot see fails instead of passing", () => {
  const hidden = "states [ wide when mono: { heading-text.font-size: 30px; } ]";
  only(saidBy({ [VIEW]: view({ extra: hidden }) }), `${VIEW}:25`, "the reader", "font-size is 30px");
  only(saidBy({ [VIEW]: view({ extra: "changed mono => { self.background = #123456; }" }) }), `${VIEW}:25`, "the reader", "#123456");
  const { [SHEET]: _, ...left } = files();
  assert.throws(() => faultsOf(norm(), left), /index\.css is not there/);
});

test("a field without a style fails, and one without words does not", () => {
  const holds = (markup) => ({ [SCREEN]: files()[SCREEN].replace("<i ", `${markup}<i `) });
  only(saidBy(holds("<input />")), "<input>", "an element with a role");
  only(saidBy(holds('<input type="search" title="{" />')), "<input>");
  assert.deepEqual(saidBy(holds('<input type="checkbox" />')), []);
});

test("markup outside a named component fails", () => {
  only(saidBy({ "app/src/ui/Extra.tsx": "export default () => <b>Title</b>;\n" }), "app/src/ui/Extra.tsx:1", "the reader", "<b> outside a named component");
});

test("a comment mark inside a string hides nothing", () => {
  only(saidBy({ [SCREEN]: `${files()[SCREEN]}const a = \`/*\`; const c = "#ff0000"; const d = '*/';\n` }), "#ff0000");
  only(saidBy({ [SCREEN]: `${files()[SCREEN]}const a = '/*'; const c = "#ff0000"; const d = '*/';\n` }), "#ff0000");
});

test("one plain size does not excuse a hidden one on its line", () => {
  const extra = "Text { text: card.said; color: Theme.body; font-size: Theme.fs-body; states [ on when mono: { t.font-size: 30px; } ] }";
  only(saidBy({ [VIEW]: view({ extra }) }), "the reader", "30px");
});

test("a colour by name fails in a property that another component declares as one", () => {
  const extra = `Named { tint: red; }
}
component Named inherits Rectangle {
    in property <color> tint: Theme.body;`;
  const listed = (one) => {
    one.screens.panel.view.names.push("Named");
    return one;
  };
  only(saidBy({ [VIEW]: view({ extra }) }, listed), "tint is red");
});

test("a difference or a free role without a reason fails", () => {
  const mute = (one) => {
    delete one.measures.text.differs.why;
    one.corners.inset.panel.radius = "free";
    return one;
  };
  const found = saidBy({}, mute);
  assert.equal(found.length, 2, found.join("\n"));
  assert.ok(found.every((one) => one.includes("without its «why»")));
});

test("a screen nobody classified fails, on both sides", () => {
  only(saidBy({ "crates/cp-panel/ui/new.slint": "export component Settled inherits Rectangle { }" }), "new.slint:1", "Settled", "one of the «screens»", "window, view");
  for (const one of ["function Extra() {\n  return <p>Hello</p>;\n}", "export const Extra = memo(() => <p>Hello</p>);", "export default function Extra() { return <Screen />; }"]) {
    only(saidBy({ "app/src/ui/Extra.tsx": `${one}\n` }), "app/src/ui/Extra.tsx:1", "Extra.Extra", "section, piece");
  }
  assert.deepEqual(saidBy({ "app/src/ui/Icons.tsx": "function Stroke() { return <svg />; }\nexport function Gear() { return <Stroke><path /></Stroke>; }\n" }), []);
});

test("a section of the rail is a screen of its kind, and has one", () => {
  const app = (rail, shown) => ({ "app/src/App.tsx": `const WHERE = [${rail}] as const;\nexport default function App() {\n  return <main>${shown}</main>;\n}\n` });
  const framed = (one) => {
    one.screens.settings.piece.names.push("App.App");
    return one;
  };
  const one = '{ key: "one", says: "one" }';
  const first = '{where === "one" && <Screen />}';
  assert.deepEqual(saidBy(app(one, first), framed), []);
  only(saidBy(app(`${one}, { key: "two", says: "two" }`, first), framed), "app/src/App.tsx:1", "two", "without a screen");
  only(saidBy(app(one, `${first}{where === "new" && <App />}`), framed), "App.App", "«section»");
  only(saidBy(app("", ""), framed), "the reader", "WHERE");
});

test("the markup of a window is read with who holds it", () => {
  const [one] = readJsx("x.tsx", 'function One() {\n  const [a] = useState<string>("");\n  return <A more={a > 1 ? <p className={`x ${a ? "y" : ""}`}>t</p> : null}><b /></A>;\n}');
  assert.deepEqual(one.elements.map((said) => [said.tag, said.classes, said.parent?.tag, said.speaks]), [["A", [], undefined, false], ["p", ["y", "x"], "A", true], ["b", [], "A", false]]);
});

test("a screen keeps what its kind asks for, and a kind only what exists", () => {
  only(saidBy({ [SCREEN]: files()[SCREEN].replace("<h1>One</h1>", "") }), "Screen.Screen", "without <h1>", "«section»");
  const windowed = (one) => {
    one.screens.panel.window.names.push("Shell");
    return one;
  };
  const shell = (font) => ({ "crates/cp-panel/ui/shell.slint": `export component Shell inherits Window { ${font} }` });
  assert.deepEqual(saidBy(shell("default-font-family: Theme.font;"), windowed), []);
  only(saidBy(shell(""), windowed), "default-font-family is nothing", "Theme.font");
  only(saidBy({}, windowed), "Shell", "no screen has that name any more");
});

test("the readers tell the pieces apart", () => {
  const { elements } = readSlint("x.slint", 'component A inherits Rectangle { for one[at] in root.all : Text { text: "a; { b"; } if x ? y : z : b := Image { } }');
  assert.deepEqual(elements.map((one) => [one.type, one.id]), [["Rectangle", undefined], ["Text", undefined], ["Image", "b"]]);
  assert.equal(elements[1].props.get("text").value, '"a; { b"');
  assert.deepEqual(branches("a ? (b ? 1px : 2px) : c").map((one) => one.value), ["1px", "2px", "c"]);
  assert.deepEqual(readCss("x.css", '.a[b="{"], .c:is(.d, .e) { color: red; background: url("a;b") }').rules[0].selectors, ['.a[b="{"]', ".c:is(.d, .e)"]);
  assert.equal(readObjects("x.ts", 'const A: { b: string; c: number }[] = [{ b: "x" }, { b: "y" }];').said.get("A.1.b").value, "y");
  assert.deepEqual(sourcesOf('(a ? "" : "· ") + root.card.name', "View"), ["View.a", "card.name"]);
  assert.deepEqual(sourcesOf('"⏎"', "View"), ['"⏎"']);
  assert.deepEqual(colorsIn('url("#fff") #ABC tan(1) var(--red) dark-red red'), ["#ABC", "red"]);
  assert.equal(Math.round(contrast([0, 0, 0], [255, 255, 255])), 21);
});

test("a selector covers the ones that narrow it", () => {
  assert.ok(covers("h1", ".welcome h1"));
  assert.ok(covers(".line .what b", ".line.newer .what > b"));
  assert.ok(covers(".rail button", '.rail button[aria-current="true"]'));
  assert.ok(!covers(".welcome h1", "h1"));
  assert.ok(!covers(".knob", ".knob::after"));
  assert.ok(!covers("h1", ".h1"));
});

test("the script answers with the exit code and one line each", () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "design-standard-"));
  for (const [name, text] of Object.entries(files())) {
    fs.mkdirSync(path.dirname(path.join(root, name)), { recursive: true });
    fs.writeFileSync(path.join(root, name), text);
  }
  const ran = spawnSync(process.execPath, [path.join(REPO, "scripts", "design-standard.mjs"), "--root", root], { encoding: "utf8" });
  fs.rmSync(root, { recursive: true });
  assert.equal(ran.status, 1);
  assert.match(ran.stderr, /against the design standard/);
  assert.match(ran.stdout, /^app\/src\/index\.css:\d+ · /m);
});

test("the norm gives a reason for each exception and each difference", () => {
  const real = JSON.parse(fs.readFileSync(NORM, "utf8"));
  assert.ok(real.exceptions.every((one) => one.why));
  assert.equal(real.contrast.least, 4.5);
  assert.equal(shapeOf({ component: { name: "View" }, parent: {}, id: "box", props: new Map() }, (one) => one), "View.box");
});
