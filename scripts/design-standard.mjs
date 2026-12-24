import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { branches, readCss, readJsx, readObjects, readRust, readSlint, stylesIn, uncomment } from "./design-readers.mjs";

const here = dirname(fileURLToPath(import.meta.url));
export const REPO = resolve(here, "..");
export const NORM = join(here, "design-standard.json");
const PANEL = "crates/cp-panel/ui";
const THEME = `${PANEL}/theme.slint`;
const PALETTE = ["crates/cp-config/src/palette.rs", "crates/cp-config/src/look.rs"];
const WINDOW = "app/src";
const SHEET = `${WINDOW}/index.css`;

const NAMED =
  "aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue blueviolet brown burlywood cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan darkgoldenrod darkgray darkgreen darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid darkred darksalmon darkseagreen darkslateblue darkslategray darkslategrey darkturquoise darkviolet deeppink deepskyblue dimgray dimgrey dodgerblue firebrick floralwhite forestgreen fuchsia gainsboro ghostwhite gold goldenrod gray green greenyellow grey honeydew hotpink indianred indigo ivory khaki lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral lightcyan lightgoldenrodyellow lightgray lightgreen lightgrey lightpink lightsalmon lightseagreen lightskyblue lightslategray lightslategrey lightsteelblue lightyellow lime limegreen linen magenta maroon mediumaquamarine mediumblue mediumorchid mediumpurple mediumseagreen mediumslateblue mediumspringgreen mediumturquoise mediumvioletred midnightblue mintcream mistyrose moccasin navajowhite navy oldlace olive olivedrab orange orangered orchid palegoldenrod palegreen paleturquoise palevioletred papayawhip peachpuff peru pink plum powderblue purple rebeccapurple red rosybrown royalblue saddlebrown salmon sandybrown seagreen seashell sienna silver skyblue slateblue slategray slategrey snow springgreen steelblue tan teal thistle tomato turquoise violet wheat white whitesmoke yellow yellowgreen";
const INSIDE = "\\([^()]*(?:\\([^()]*\\)[^()]*)*\\)";
const COLOR = new RegExp(`#[0-9a-f]{3,8}\\b|(?<![\\w-])(?:rgba?|hsla?|hsv|hwb|oklch|oklab|lab|lch|color)${INSIDE}|\\bColors\\.\\w+`, "gi");
const NAME = new RegExp(`(?<![\\w.-])(?:${NAMED.split(" ").join("|")})(?![\\w(-])`, "gi");
const PAINTS = /^--|colou?r|background|border|outline|shadow|fill|stroke|filter|decoration|brush/i;
const TYPE = { "font-size": "size", "font-weight": "weight", "font-family": "family", "line-height": "line" };
const RADIUS = /^border-(?:(?:top|bottom)-(?:left|right)-|(?:start|end)-(?:start|end)-)?radius$/;
const FREE = new Set(["inherit", "initial", "unset", "currentColor", "currentcolor", "transparent", "none"]);

const bare = (text) => text.replace(/"(?:\\.|[^"\\])*"|url\([^)]*\)/g, (said) => `"${" ".repeat(Math.max(0, said.length - 2))}"`);
export function colorsIn(value, paints = true) {
  const text = bare(value);
  const hard = [...text.matchAll(COLOR)].map((one) => one[0]).filter((one) => !/^\w+\(\s*from\s+var\(/.test(one));
  return paints ? [...hard, ...[...text.replace(COLOR, "").matchAll(NAME)].map((one) => one[0])] : hard;
}
const squeeze = (text) => text.replace(/\s+/g, " ").trim();
const list = (one) => (one === undefined ? [] : Array.isArray(one) ? one : [one]);
const unique = (many) => [...new Set(many)];

const channels = (said) => {
  const full = /^#([0-9a-f]{6})$/i.exec(said);
  if (full) return [0, 2, 4].map((at) => Number.parseInt(full[1].slice(at, at + 2), 16)).concat(1);
  const mixed = /^rgba?\(\s*(\d+)[\s,]+(\d+)[\s,]+(\d+)\s*(?:[/,]\s*([\d.]+)\s*)?\)$/.exec(said);
  return mixed ? [Number(mixed[1]), Number(mixed[2]), Number(mixed[3]), Number(mixed[4] ?? 1)] : null;
};

export function contrast(ink, ground) {
  const light = (rgb) => {
    const [red, green, blue] = rgb.map((one) => (one / 255 <= 0.04045 ? one / 255 / 12.92 : ((one / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
  };
  const [high, low] = [light(ink), light(ground)].sort((a, b) => b - a);
  return (high + 0.05) / (low + 0.05);
}

const over = (top, under) => [0, 1, 2].map((at) => top[at] * top[3] + under[at] * (1 - top[3]));

function bound(roles, side, key) {
  const said = new Map();
  for (const [name, role] of Object.entries(roles)) {
    for (const one of role[side]?.[key] ?? []) said.set(one, [...(said.get(one) ?? []), name]);
  }
  return said;
}

const distance = (faults) => faults.reduce((sum, one) => sum + (one.property === "font-family" ? 3 : 1), 0);

const closest = (candidates, faultsOf) => candidates.map(faultsOf).sort((a, b) => distance(a) - distance(b))[0];

function panelReader(sheets) {
  const components = new Map(sheets.flatMap((one) => [...one.components]));
  const everything = sheets.flatMap((one) => one.elements);
  const theme = components.get("Theme")?.root;

  const themed = (name, seen = []) => {
    const said = theme?.props.get(name)?.value;
    const alias = /^(?:Theme\.|root\.|self\.)?(?:on-[\w-]+\.)?([a-z][\w-]*)$/.exec(said ?? "");
    return alias && !seen.includes(name) && said !== "transparent" ? themed(alias[1], [...seen, name]) : name;
  };

  const passed = (component, name) => {
    const own = component.root.declared.get(name) ?? component.root.props.get(name);
    if (!own) return [];
    const given = everything.filter((one) => one.type === component.name && one.props.has(name));
    return [
      ...(own.value ? [{ ...own, component, file: component.file }] : []),
      ...given.map((one) => ({ ...one.props.get(name), component: one.component, file: one.file })),
    ];
  };

  const resolved = (said, component, file, depth = 0) =>
    branches(said.value).flatMap((one) => {
      const name = /^root\.([\w-]+)$/.exec(one.value) ?? /^([a-z][\w-]*)$/.exec(one.value);
      const from = name && depth < 4 ? passed(component, name[1]) : [];
      if (from.length === 0) return [{ ...one, line: said.line, file }];
      return from.flatMap((next) =>
        resolved(next, next.component, next.file, depth + 1).map((deep) => ({ ...deep, when: depth === 0 ? one.when : deep.when })),
      );
    });

  const chain = (element) => {
    const said = [element];
    let type = components.get(element.type);
    while (type) {
      said.push(type.root);
      type = components.get(type.base);
    }
    return said;
  };

  const writes = (element) => chain(element).some((one) => ["Text", "TextInput", "StyledText"].includes(one.type));
  const prop = (element, name) => {
    const holder = chain(element).find((one) => one.props.has(name));
    return holder ? { said: holder.props.get(name), component: holder.component, file: holder.file } : null;
  };
  return { components, everything, themed, resolved, writes, prop };
}

const measureIn = (value) => /^Theme\.([\w-]+)$/.exec(value)?.[1] ?? null;

export function inkOf(value, themed) {
  if (/^(?:Hue|Paper)\.(?:of|on)\(/.test(value)) return "hue";
  const said = value.replace(/\.(?:with-alpha|transparentize|mix|brighter|darker)\(.*$/, "");
  if (colorsIn(said).length > 0) return null;
  const last = said.split(".").at(-1);
  return themed(last);
}

export function sourcesOf(value, component) {
  const clean = value.replace(/"(?:\\.|[^"\\])*"/g, '""');
  const names = [...clean.matchAll(/(?<![\w."-])[a-zA-Z][\w-]*(?:\.[\w-]+)*(?!\s*\()/g)].map((one) => one[0]);
  const refs = names.map((one) => {
    const path = one.replace(/^(?:root|self)\./, "");
    return path.includes(".") ? path : `${component}.${path}`;
  });
  if (refs.length > 0) return unique(refs);
  return [...value.matchAll(/"((?:\\.|[^"\\])*)"/g)].map((one) => one[1]).filter((one) => one !== "").map((one) => `"${one}"`);
}

const together = (one, other) => one.every(([asked, said]) => other.every(([also, answer]) => also !== asked || answer === said));

function combined(parts) {
  let all = [{ when: [] }];
  for (const [name, options] of Object.entries(parts)) {
    all = all.flatMap((one) =>
      options.filter((option) => together(one.when, option.when)).map((option) => ({ ...one, [name]: option, when: [...one.when, ...option.when] })),
    );
  }
  return all;
}

function checkPanel(norm, sheets, say) {
  const { components, everything, themed, resolved, writes, prop } = panelReader(sheets);
  const texts = bound(norm.roles, "panel", "texts");
  const shapes = bound(norm.corners, "panel", "shapes");
  const played = new Set();
  const reported = new Set();
  const themes = (element) => element.file === THEME && element.component.global;

  for (const element of everything.filter((one) => !themes(one) && writes(one))) {
    const source = prop(element, "text");
    if (!source && !element.parent) continue;
    const where = element.component.name;
    const spoken = source ? resolvedText(source) : [];
    const read = (name, fallback) => {
      const found = prop(element, name);
      if (!found) return [{ value: fallback, when: [], line: element.line, file: element.file, absent: true }];
      return resolved(found.said, found.component, found.file);
    };
    const faces = combined({
      text: spoken.length > 0 ? spoken : [{ value: "", when: [], line: element.line }],
      size: read("font-size", "no size"),
      weight: read("font-weight", "Theme.fw-body"),
      family: read("font-family", "Theme.font"),
    });
    for (const face of faces) {
      const named = sourcesOf(face.text.value, where);
      if (named.length === 0 && spoken.length > 0) continue;
      const known = named.filter((one) => texts.has(one));
      if (known.length === 0) {
        say({
          file: element.file,
          line: element.line,
          where,
          property: "text",
          found: named[0] ?? "a text that says nothing",
          expected: "one of the roles of scripts/design-standard.json, in its «texts»",
        });
        continue;
      }
      for (const one of known) played.add(one);
      const faults = closest(unique(known.flatMap((one) => texts.get(one))), (role) => {
        const wants = norm.roles[role].panel;
        const wrong = [];
        for (const [part, property] of [["size", "font-size"], ["weight", "font-weight"], ["family", "font-family"]]) {
          const allowed = list(wants[part]);
          const got = measureIn(face[part].value);
          if (!allowed.includes(got) && !/^free\b/.test(allowed[0])) {
            wrong.push({ ...face[part], property, found: face[part].value, expected: `${allowed.map((name) => `Theme.${name}`).join(" or ")}, as every «${role}»` });
          }
        }
        return wrong;
      });
      for (const one of faults) {
        reported.add(`${one.file}:${one.line}:${one.property}`);
        say({ file: one.file, line: one.line, where, property: one.property, found: one.found, expected: one.expected });
      }
      const inks = unique(known.flatMap((one) => texts.get(one)).flatMap((role) => norm.roles[role].panel.inks));
      for (const ink of read("color", "nothing")) {
        const worn = inkOf(ink.value, themed);
        if (worn !== null && !inks.includes(worn)) {
          say({
            file: ink.file,
            line: ink.line,
            where,
            property: "color",
            found: ink.value,
            expected: `${inks.join(" or ")}, as every «${texts.get(known[0]).join("» or «")}»`,
          });
        }
      }
    }
  }

  function resolvedText(source) {
    return branches(source.said.value).map((one) => ({ ...one, line: source.said.line }));
  }

  for (const element of everything.filter((one) => !themes(one))) {
    for (const [name, said] of element.props) {
      if (!RADIUS.test(name)) continue;
      const own = ["width", "height"].map((side) => Number.parseFloat(element.props.get(side)?.value ?? "NaN"));
      const values = resolved(said, element.component, element.file);
      if (values.every((one) => /^(?:self|parent)\.(?:width|height) \/ 2$/.test(one.value) || (/^[\d.]+px$/.test(one.value) && own.includes(2 * Number.parseFloat(one.value))) || one.value === "0px")) continue;
      const key = shapeOf(element, themed);
      const roles = shapes.get(key);
      const allowed = (roles ?? []).map((role) => norm.corners[role].panel.radius);
      if (roles) played.add(key);
      for (const one of values) {
        const got = measureIn(one.value);
        if (roles?.length && (allowed.includes("free") || (got !== null && allowed.includes(got)))) continue;
        reported.add(`${one.file}:${one.line}:${name}`);
        say({
          file: one.file,
          line: one.line,
          where: key,
          property: name,
          found: one.value,
          expected: roles
            ? `${allowed.map((radius) => `Theme.${radius}`).join(" or ")}, as every «${roles.join("» or «")}»`
            : "one of the corners of scripts/design-standard.json, in its «shapes»",
        });
      }
    }
  }

  for (const sheet of sheets) {
    for (const element of sheet.elements.filter((one) => !themes(one))) {
      for (const [name, said] of element.props) {
        if (/^(?:text|title|source|accessible-label|commands)$/.test(name)) continue;
        const holders = [components.get(element.type)?.root, element.component.root];
        const type = said.type ?? holders.map((one) => one?.declared.get(name)?.type).find(Boolean) ?? "";
        const paints = PAINTS.test(name) || /^(?:color|brush)$/.test(type);
        for (const color of unique(colorsIn(said.value, paints)).filter((one) => !element.component.root.declared.has(one))) {
          say({ file: sheet.file, line: said.line, where: shapeOf(element, themed), property: name, found: color, expected: `a colour with a name in ${THEME}` });
        }
        if (name in TYPE && element.parent && !writes(element)) {
          for (const one of branches(said.value).filter((option) => measureIn(option.value) === null && !/^root\./.test(option.value))) {
            say({ file: sheet.file, line: said.line, where: element.component.name, property: name, found: one.value, expected: `a measure with a name in ${THEME}` });
          }
        }
      }
    }
    const read = sheet.elements.flatMap((element) => [...element.props].map(([name, one]) => `${name}:${one.line}:${squeeze(one.value)}`));
    for (const one of sheet.mask.matchAll(/(?<![\w-])(font-size|font-weight|font-family|border-(?:[a-z]+-[a-z]+-)?radius)\s*:\s*([^;}]*)/g)) {
      const line = sheet.mask.slice(0, one.index).split("\n").length;
      const at = read.findIndex((said) => said.startsWith(`${one[1]}:${line}:`) && bare(said).endsWith(squeeze(one[2])));
      if (at >= 0) {
        read.splice(at, 1);
        continue;
      }
      say({ file: sheet.file, line, where: "the reader", property: one[1], found: `${one[2].trim()}, where it cannot be judged`, expected: "a plain property of its element" });
    }
    const judged = sheet.elements.flatMap((element) => [...element.props.values()].flatMap((one) => colorsIn(one.value, false)));
    const colors = [...bare(sheet.text).matchAll(COLOR)];
    if (colors.length > judged.length) {
      const hidden = colors.find((one) => {
        const at = judged.indexOf(one[0]);
        return at < 0 || (judged.splice(at, 1), false);
      });
      say({ file: sheet.file, line: sheet.text.slice(0, hidden.index).split("\n").length, where: "the reader", property: "color", found: `${hidden[0]}, where it cannot be judged`, expected: `a colour with a name in ${THEME}, in a plain property` });
    }
  }
  return played;
}

export function shapeOf(element, themed) {
  const where = element.component.name;
  if (!element.parent) return where;
  if (element.id) return `${where}.${element.id}`;
  const back = element.props.get("background")?.value;
  if (!back) return `${where}/${element.type}`;
  const inks = branches(back)
    .filter((one) => one.value !== "transparent")
    .map((one) => (/^@/.test(one.value) ? "gradient" : (inkOf(one.value, themed) ?? colorsIn(one.value)[0])));
  return `${where}/${unique(inks).join("+")}`;
}

const compoundsOf = (selector) => {
  const flat = selector.replace(/\([^()]*(?:\([^()]*\)[^()]*)*\)|\[[^\]]*\]/g, (one) => one.replace(/[\s>+~]/g, "_"));
  return flat
    .split(/\s*[\s>+~]\s*/)
    .filter((one) => one !== "")
    .map((one) => one.match(/^[a-z][\w-]*|::?[\w-]+(?:\([^\s]*\))?|\.[\w-]+|#[\w-]+|\[[^\]]*\]|\*/gi) ?? [one]);
};

const has = (wide, narrow) => wide.every((one) => narrow.includes(one));

export function covers(wide, narrow) {
  const [asked, given] = [compoundsOf(wide), compoundsOf(narrow)];
  if (!has(asked.at(-1), given.at(-1))) return false;
  if (asked.at(-1).some((one) => one.startsWith("::")) !== given.at(-1).some((one) => one.startsWith("::"))) return false;
  let at = given.length - 2;
  for (const one of asked.slice(0, -1).reverse()) {
    while (at >= 0 && !has(one, given[at])) at -= 1;
    if (at < 0) return false;
    at -= 1;
  }
  return true;
}

const weightOf = (selector) => compoundsOf(selector).flat().reduce((sum, one) => sum + (/^[a-z*]/i.test(one) ? 1 : 100), 0);

const nearest = (names, selector) =>
  names.filter((one) => one === selector || covers(one, selector)).reverse().sort((a, b) => Number(b === selector) - Number(a === selector) || weightOf(b) - weightOf(a));

const above = (selector) => {
  const at = selector.replace(/\([^()]*\)|\[[^\]]*\]/g, (one) => "_".repeat(one.length)).search(/\s*[\s>+~]\s*[^\s>+~]+$/);
  return at > 0 ? selector.slice(0, at) : null;
};

const BOLD = /(?:^|[\s>+~])(?:h[1-6]|b|strong|th)(?![\w-])[^\s>+~]*$/;

function settingsReader(sheet) {
  const plain = new Map();
  for (const rule of sheet.rules) {
    const own = facesIn(rule);
    for (const selector of rule.selectors) {
      const said = plain.get(selector) ?? {};
      plain.set(selector, rule.within.length > 0 ? { ...own, ...said } : { ...said, ...own });
    }
  }
  const effective = (selector, part) => {
    const own = nearest([...plain.keys()], selector).map((one) => plain.get(one)[part]).find((one) => one && !FREE.has(one.value));
    if (own) return own;
    if (part === "weight" && BOLD.test(selector)) return { value: "bold, the browser's own" };
    const parent = above(selector);
    return parent ? effective(parent, part) : (plain.get("body")?.[part] ?? { value: part === "weight" ? "var(--fw-body)" : "nothing" });
  };
  return { effective };
}

function facesIn(rule) {
  const said = {};
  for (const one of rule.declared) {
    if (one.name in TYPE) said[TYPE[one.name]] = one;
    if (one.name === "font" && !FREE.has(one.value)) Object.assign(said, shorthand(one));
  }
  return said;
}

function shorthand(one) {
  const said = {};
  const [, size, line, family] = /(?:^|\s)(var\(--fs[\w-]*\)|[\d.]+(?:px|em|rem))(?:\s*\/\s*(\S+))?\s+(.+)$/.exec(one.value) ?? [];
  if (size) said.size = { ...one, value: size };
  if (line) said.line = { ...one, value: line };
  if (family) said.family = { ...one, value: family };
  const weight = /^(?:var\(--fw[\w-]*\)|\d{3}|bold)(?=\s)/.exec(one.value)?.[0];
  if (weight) said.weight = { ...one, value: weight };
  return said;
}

const variable = (value) => {
  const zoomed = /^calc\((var\(--[\w-]+\)) \* var\(--zoom\)\)$/.exec(value)?.[1] ?? value;
  const chosen = /^var\(--(?:look-(?:font|mono)|m-[\w-]+(?!, var\(--(?:ui|mono|display)\))), (var\(--(?!(?:fs|fw|lh|r)-)[\w-]+\))\)$/.exec(zoomed)?.[1] ?? zoomed;
  return /^var\((--[\w-]+)\)$/.exec(chosen)?.[1] ?? null;
};
const cornerOf = (value) => {
  const inside = /^calc\(\s*var\((--[\w-]+)\)\s*-\s*[\d.]+px\s*\)$/.exec(value)?.[1];
  return inside ?? variable(value);
};
const MEASURE = /^--(?:fs|fw|lh|r)-/;
const NIGHT = "@media (prefers-color-scheme: dark)";

function themeOf(norm, rule) {
  const [name] = [...Object.entries(norm.contrast.themes), ["macos", norm.macos]].find(([, selector]) => rule.selectors.every((one) => one === selector)) ?? [];
  const system = /:not\(/.test(rule.selectors[0]);
  return name && rule.file === SHEET && rule.within.join() === (system ? NIGHT : "") ? name : null;
}

function checkSettings(norm, sheet, say) {
  const reader = settingsReader(sheet);
  const roles = bound(norm.roles, "settings", "selectors");
  const corners = bound(norm.corners, "settings", "selectors");
  const owned = new Set([...Object.values(norm.measures), ...Object.values(norm.colors)].map((one) => one.settings).filter(Boolean));
  const played = new Set();
  const settle = (map, selector) => {
    const names = nearest([...map.keys()], selector);
    const tied = map.has(selector) ? [selector] : names.filter((one) => weightOf(one) === weightOf(names[0]));
    for (const one of tied) played.add(one);
    return unique(tied.flatMap((one) => map.get(one)));
  };

  for (const rule of sheet.rules) {
    if (rule.nests) {
      say({ file: rule.file, line: rule.line, where: rule.selectors[0], property: "the rule", found: "one with others inside", expected: "each rule on its own, where the reader can see it" });
    }
    if (themeOf(norm, rule)) continue;
    for (const one of rule.declared.filter((said) => owned.has(said.name) || MEASURE.test(said.name))) {
      say({ file: rule.file, line: one.line, where: rule.selectors[0], property: one.name, found: one.value, expected: `nothing: only the themes at the top of ${SHEET} say what it is` });
    }
    if (rule.within.some((one) => /^@keyframes/.test(one))) {
      for (const one of rule.declared) {
        const measured = one.name in TYPE || RADIUS.test(one.name);
        const loose = measured && !FREE.has(one.value) && !/^(?:0|50%|999px)$/.test(one.value) && !variable(one.value) ? [one.value] : colorsIn(one.value, PAINTS.test(one.name));
        for (const found of loose) say({ file: rule.file, line: one.line, where: rule.within.at(-1), property: one.name, found, expected: "a measure or a colour with a name in :root" });
      }
      continue;
    }
    const types = rule.declared.filter((one) => (one.name in TYPE || one.name === "font") && !FREE.has(one.value));
    const inked = rule.declared.find((one) => one.name === "color");
    const face = facesIn(rule);
    for (const selector of rule.selectors) {
      const known = settle(roles, selector);
      if (types.length > 0 && known.length === 0) {
        say({ file: rule.file, line: types[0].line, where: selector, property: types[0].name, found: types[0].value, expected: "a role: add the selector to the «selectors» of one in scripts/design-standard.json" });
      }
      if (known.length === 0) continue;
      const faults = types.length === 0 ? [] : closest(known, (role) => {
        const wants = norm.roles[role].settings;
        return Object.entries(TYPE).flatMap(([property, part]) => {
          if (wants[part] === undefined) return [];
          const allowed = list(wants[part]);
          if (part === "line" && !face.line) return [];
          const got = rule.within.length > 0 && face[part] && !FREE.has(face[part].value) ? face[part] : reader.effective(selector, part);
          if (allowed.includes(variable(got.value))) return [];
          return [{ line: rule.declared.some((one) => one === got || (one.name === "font" && one.line === got.line)) ? got.line : rule.line, property, found: got.value, expected: `${allowed.map((name) => `var(${name})`).join(" or ")}, as every «${role}»` }];
        });
      });
      for (const one of faults) say({ file: rule.file, where: selector, ...one });
      const inks = unique(known.flatMap((role) => norm.roles[role].settings.inks));
      const ink = inked && variable(inked.value);
      if (ink && !inks.includes(ink)) {
        say({ file: rule.file, line: inked.line, where: selector, property: "color", found: inked.value, expected: `${inks.map((name) => `var(${name})`).join(" or ")}, as every «${known.join("» or «")}»` });
      }
    }
    for (const one of rule.declared.filter((said) => RADIUS.test(said.name))) {
      const sides = ["width", "height"].map((side) => Number.parseFloat(rule.declared.find((said) => said.name === side)?.value ?? "NaN"));
      const values = one.value.match(/calc\((?:[^()]|\([^()]*\))*\)|var\([^()]*\)|\S+/g);
      const round = (said) => said === "0" || said === "50%" || said === "999px" || FREE.has(said) || (/^[\d.]+px$/.test(said) && sides.includes(2 * Number.parseFloat(said)));
      if (values.every(round)) continue;
      for (const selector of rule.selectors) {
        const known = settle(corners, selector);
        const allowed = known.map((name) => norm.corners[name].settings.radius);
        const wrong = values.find((said) => !round(said) && !allowed.includes(cornerOf(said)));
        if (wrong) {
          say({
            file: rule.file,
            line: one.line,
            where: selector,
            property: one.name,
            found: wrong,
            expected: known.length > 0
              ? `${allowed.map((name) => `var(${name})`).join(" or ")}, as every «${known.join("» or «")}»`
              : "a corner: add the selector to the «selectors» of one in scripts/design-standard.json",
          });
        }
      }
    }
    const forced = rule.within.some((one) => /forced-colors/.test(one));
    for (const one of rule.declared) {
      for (const color of forced || owned.has(one.name) ? [] : unique(colorsIn(one.value, PAINTS.test(one.name)))) {
        say({ file: rule.file, line: one.line, where: rule.selectors[0], property: one.name, found: color, expected: "a colour with a name in :root" });
      }
      const type = TYPE[one.name];
      if (type && rule.selectors.every((selector) => !(settle(roles, selector).length > 0 && settle(roles, selector).every((role) => norm.roles[role].settings[type] !== undefined))) && !FREE.has(one.value) && !variable(one.value)) {
        say({ file: rule.file, line: one.line, where: rule.selectors[0], property: one.name, found: one.value, expected: "a measure with a name in :root" });
      }
    }
  }
  return played;
}

function checkInline(scripts, copied, say) {
  for (const { file, text } of scripts) {
    const lineOf = (at) => text.slice(0, at).split("\n").length;
    const loose = (at, found) => {
      if (!copied.has(`${file}:${at}`)) say({ file, line: lineOf(at), where: "the code", property: "color", found, expected: "a colour with a name in :root" });
    };
    for (const one of text.matchAll(/(?<![\w/])#[0-9a-fA-F]{6}\b|(?<=["'`])#[0-9a-fA-F]{3,4}(?=["'`])|\b(?:rgba?|hsla?)\([^()]*\)/gi)) loose(one.index, one[0]);
    for (const one of text.matchAll(/\b(?:fill|stroke|color|background|boxShadow|outline|border|\w+Color)\s*[:=]\s*\{?\s*(["'`])([^"'`]*)\1/g)) {
      for (const said of colorsIn(one[2]).filter((color) => /^[a-z]+$/i.test(color))) loose(one.index, said);
    }
    const judge = (at, said, property) => {
      const value = said.trim();
      if (!/\d|["'`]/.test(value) || /^["'`]var\(--[\w-]+\)["'`]$/.test(value)) return;
      say({ file, line: lineOf(at), where: "the code", property, found: value, expected: "a measure with a name in :root" });
    };
    for (const one of text.matchAll(/\b(fontSize|fontWeight|fontFamily|lineHeight|border(?:[A-Z][a-z]+)*Radius)\s*:\s*((?:"[^"]*"|'[^']*'|`[^`]*`|[^,;}\n])+)/g)) judge(one.index, one[2], one[1]);
    for (const style of stylesIn(text)) {
      for (const one of style.text.matchAll(/\b(font)\s*:\s*((?:"[^"]*"|'[^']*'|`[^`]*`|[^,;}\n])+)/g)) judge(style.at + one.index, one[2], one[1]);
    }
  }
}

function themeTable(sheet) {
  const theme = sheet?.components.get("Theme")?.root;
  const read = (name, on) => {
    const said = theme?.props.get(name);
    if (!said) return null;
    const value = branches(said.value).find((one) => one.when.every(([asked, yes]) => (on[asked.replace(/^(?:Theme|root|self)\./, "")] ?? false) === yes));
    return { value: value.value, line: said.line, file: THEME };
  };
  return { read, names: [...(theme?.props.keys() ?? [])] };
}

const themed = (roots) => Object.entries(roots).filter(([name]) => name !== "macos");

function rootsOf(norm, sheet) {
  const said = {};
  for (const name of [...Object.keys(norm.contrast.themes), "macos"]) {
    said[name] = new Map(sheet.rules.filter((one) => themeOf(norm, one) === name).flatMap((one) => one.declared.map((said) => [said.name, said])));
  }
  return said;
}

const needless = (got, property, say) =>
  say({ file: SHEET, line: got.line, where: ":root", property, found: got.value, expected: "a difference, as its «differs» says; there is none, so take it out" });

function checkMeasures(norm, theme, roots, say) {
  const worn = theme.names.filter((one) => /^(?:(?:fs|fw|radius)(?:-|$)|line(?:-|$)|two-lines$)/.test(one));
  const base = roots.light;
  const known = { panel: new Set(), settings: new Set() };
  for (const [name, one] of Object.entries(norm.measures)) {
    const systems = { windows: one.windows ?? one.value, macos: one.macos ?? one.value };
    if (one.panel) {
      known.panel.add(one.panel);
      const looks = Object.entries(systems).map(([system, wants]) => [system, wants, { apple: system === "macos" }]);
      if (one.strong) looks.push(["high contrast", one.strong, { contrast: true }]);
      for (const [system, wants, on] of looks) {
        const got = theme.read(one.panel, on);
        if (got?.value !== wants) {
          say({ file: THEME, line: got?.line ?? 1, where: system, property: one.panel, found: got?.value ?? "nothing", expected: `${wants}, the measure of «${name}»` });
        }
      }
    }
    if (one.settings) {
      known.settings.add(one.settings);
      for (const [system, wants] of Object.entries(systems)) {
        const got = (system === "macos" ? roots.macos.get(one.settings) : undefined) ?? base.get(one.settings);
        const own = one.differs?.[system];
        if (got?.value !== (own ?? wants)) {
          say({ file: SHEET, line: got?.line ?? 1, where: `:root on ${system}`, property: one.settings, found: got?.value ?? "nothing", expected: `${own ?? wants}, the measure of «${name}»` });
        } else if (own === wants) needless(got, one.settings, say);
      }
    }
  }
  for (const one of worn.filter((name) => !known.panel.has(name))) {
    say({ file: THEME, line: theme.read(one, {}).line, where: "Theme", property: one, found: theme.read(one, {}).value, expected: "a measure of scripts/design-standard.json" });
  }
  for (const [name, one] of roots.macos) {
    if (!MEASURE.test(name)) say({ file: SHEET, line: one.line, where: norm.macos, property: name, found: one.value, expected: "nothing: only a measure changes with the system" });
    else if (one.value === base.get(name)?.value) say({ file: SHEET, line: one.line, where: norm.macos, property: name, found: one.value, expected: "nothing: it is already so on every system" });
  }
  for (const [name, one] of [...base, ...roots.macos]) {
    if (MEASURE.test(name) && !known.settings.has(name)) {
      say({ file: SHEET, line: one.line, where: ":root", property: name, found: one.value, expected: "a measure of scripts/design-standard.json" });
    }
  }
  for (const [theme, own] of themed(roots).filter(([one]) => one !== "light")) {
    for (const [name, one] of [...own].filter(([one]) => MEASURE.test(one))) {
      say({ file: SHEET, line: one.line, where: norm.contrast.themes[theme], property: name, found: one.value, expected: "nothing: a measure is the same in every theme" });
    }
  }
}

function paletteOf(norm, rust, theme, slint) {
  const said = { light: new Map(), dark: new Map() };
  const table = new Map(rust.flatMap((one) => [...one.said]));
  for (const mode of ["light", "dark"]) {
    const upper = mode.toUpperCase();
    const take = (name, from) => table.has(from) && said[mode].set(name, table.get(from));
    for (const key of table.keys()) {
      const [head, last] = key.split(".");
      if (head === upper || head === `${upper}_SURFACE`) take(last.replaceAll("_", "-"), key);
      const sheet = head.startsWith(`${upper}_`) && /_(SHEET|KEY)$/.exec(head)?.[1].toLowerCase();
      if (sheet) take(`${sheet}${key.slice(head.length)}`, key);
      if (key.startsWith(`on_${mode}.Indigo.`)) take(key.split(".")[2], key);
    }
    take("danger", `${upper}_DANGER`);
    norm.hues.forEach((hue, at) => take(`hue.${hue}`, `${upper}_HUES.${at}`));
    for (const name of theme.names) {
      const got = theme.read(name, { "light-ground": mode === "light", light: mode === "light" });
      if (/^#[0-9A-Fa-f]{6}$/.test(got.value) && !said[mode].has(name)) said[mode].set(name, got);
    }
    for (const sheet of slint) {
      for (const component of sheet.components.values()) {
        if (!component.root.props.has("paper")) continue;
        for (const part of ["paper", "body", "hue", "edge"]) {
          const ink = component.root.props.get(part);
          for (const one of ink ? branches(ink.value) : []) {
            const dye = one.when.find(([, yes]) => yes)?.[0].match(/"(\w+)"/)?.[1] ?? "note";
            const name = part === "paper" ? `bubble.${dye}` : `bubble.${dye}.${part}`;
            said[mode].set(name, { value: one.value.toUpperCase(), file: sheet.file, line: ink.line });
          }
        }
      }
    }
  }
  return said;
}

const alike = (one, other) => one?.toUpperCase() === other.toUpperCase();

function checkColors(norm, palette, roots, say) {
  const known = new Set();
  for (const [name, one] of Object.entries(norm.colors)) {
    known.add(one.settings);
    for (const mode of ["light", "dark"]) {
      const got = roots[mode].get(one.settings);
      if (one.panel === undefined) {
        if (!got && !roots.light.has(one.settings)) say({ file: SHEET, line: 1, where: mode, property: one.settings, found: "nothing", expected: `a colour for «${name}»` });
        continue;
      }
      const wants = palette[mode].get(one.panel);
      const own = one.differs?.[mode];
      if (!wants) say({ file: PALETTE[0], line: 1, where: mode, property: one.panel, found: "nothing", expected: `the panel's colour for «${name}», where the reader can find it` });
      else if (!alike(got?.value, own ?? wants.value)) {
        const why = own ? `${own}, the window's own «${name}»` : `${wants.value.toLowerCase()}, as the panel's «${one.panel}» in ${wants.file}:${wants.line}`;
        say({ file: SHEET, line: got?.line ?? 1, where: norm.contrast.themes[mode], property: one.settings, found: got?.value ?? "nothing", expected: why });
      } else if (own && alike(own, wants.value)) needless(got, one.settings, say);
    }
  }
  for (const [theme, own] of themed(roots)) {
    for (const [name, one] of own) {
      if (channels(one.value) && !known.has(name)) say({ file: SHEET, line: one.line, where: norm.contrast.themes[theme], property: name, found: one.value, expected: "a colour of scripts/design-standard.json" });
    }
  }
  const [first, second] = themed(roots).map(([one]) => one).filter((one) => one !== "light");
  for (const name of new Set([...roots[first].keys(), ...roots[second].keys()])) {
    const [one, other] = [roots[first].get(name), roots[second].get(name)];
    if (one?.value !== other?.value) {
      say({ file: SHEET, line: (other ?? one).line, where: norm.contrast.themes[second], property: name, found: other?.value ?? "nothing", expected: `${one?.value ?? "nothing"}, as in ${norm.contrast.themes[first]}` });
    }
  }
}

function checkCopies(norm, palette, scripts, say) {
  const copied = new Set();
  for (const [file, paths] of Object.entries(norm.copies)) {
    const script = scripts.find((one) => one.file === file);
    const said = script ? readObjects(file, script.source).said : new Map();
    for (const [path, name] of Object.entries(paths)) {
      ["light", "dark"].forEach((mode, at) => {
        const key = path.replace("{mode}", mode).replace("{at}", at);
        const got = said.get(key);
        const wants = palette[mode].get(name);
        if (got) copied.add(`${file}:${script.source.replaceAll("\r\n", "\n").indexOf("#", got.at)}`);
        if (!got || !wants || got.value.toUpperCase() !== wants.value.toUpperCase()) {
          say({ file, line: got?.line ?? 1, where: "a copy of the panel's colours", property: key, found: got?.value ?? "nothing", expected: wants ? `${wants.value}, as «${name}» in ${wants.file}:${wants.line}` : `«${name}» in the panel, and it is not there` });
        }
      });
    }
  }
  return copied;
}

function checkContrast(norm, roots, tests, say) {
  const { least, pairs } = norm.contrast;
  for (const [theme, own] of themed(roots)) {
    const color = (name) => channels((own.get(name) ?? roots.light.get(name))?.value ?? "");
    for (const { ink, on } of pairs) {
      for (const said of on) {
        const [top, under] = said.split(" over ");
        const [front, back, base] = [color(ink), color(top), under ? color(under) : [255, 255, 255, 1]];
        const line = (own.get(ink) ?? roots.light.get(ink))?.line ?? 1;
        if (!front || !back || !base) {
          say({ file: SHEET, line, where: norm.contrast.themes[theme], property: ink, found: "no colour to measure", expected: `${ink} and ${said} as plain colours` });
          continue;
        }
        const ground = over(back, base);
        const ratio = contrast(over(front, ground), ground);
        if (ratio < least) {
          say({ file: SHEET, line, where: norm.contrast.themes[theme], property: ink, found: `${(own.get(ink) ?? roots.light.get(ink)).value}, ${(Math.floor(ratio * 100) / 100).toFixed(2)} on ${said}`, expected: `a contrast of ${least} or more` });
        }
      }
    }
  }
  for (const [file, names] of Object.entries(norm.contrast.tests)) {
    for (const name of names) {
      const at = tests[file]?.search(new RegExp(`#\\[test\\]\\s*fn ${name}\\(`)) ?? -1;
      if (at < 0) say({ file, line: 1, where: "the panel's variants", property: "test", found: "nothing", expected: `the test ${name}, which measures the panel's contrast` });
    }
  }
}

const OWN_FACE = /^(?:h[1-6]|b|strong|small|code|kbd|button)$/;
const WRITTEN_IN = /^(?:select|textarea|input)$/;
const WORDLESS = /\btype="(?:checkbox|radio|color|range|hidden)"/;
const plainly = (selector) => compoundsOf(selector).map((one) => one.filter((said) => /^[a-z.#]/i.test(said)));

export function matcherOf(components) {
  const named = new Map();
  for (const one of components) named.set(one.name, [...(named.get(one.name) ?? []), one]);
  const uses = new Map();
  for (const element of components.flatMap((one) => one.elements)) {
    if (/^[A-Z]/.test(element.tag)) uses.set(element.tag, [...(uses.get(element.tag) ?? []), element]);
  }
  const face = (element) => [element.tag, ...element.classes.map((one) => `.${one}`)];
  const around = (element, seen = new Set()) => {
    const said = [];
    let top = element;
    for (let up = element.parent; up; up = up.parent) {
      top = up;
      if (/^[A-Z]/.test(up.tag)) said.push(...(named.get(up.tag) ?? []).flatMap((one) => one.elements.map(face)));
      else said.push(face(up));
    }
    if (seen.has(element.component)) return said;
    seen.add(element.component);
    const roots = element.component.elements.filter((one) => one.parent === null);
    if (roots.length > 1) said.push(...element.component.elements.filter((one) => one !== top).map(face));
    return [...said, ...(uses.get(element.component.name) ?? []).flatMap((use) => around(use, seen))];
  };
  return (selector, element) => {
    const compounds = plainly(selector);
    if (!has(compounds.at(-1), face(element))) return false;
    if (compounds.length === 1) return true;
    const above = around(element);
    return compounds.slice(0, -1).every((one) => above.some((said) => has(one, said)));
  };
}

function checkElements(norm, components, say) {
  const matches = matcherOf(components);
  const selectors = [...bound(norm.roles, "settings", "selectors").keys()].filter((one) => !/::/.test(one));
  for (const element of components.flatMap((one) => one.elements).filter((one) => (OWN_FACE.test(one.tag) && one.speaks) || (WRITTEN_IN.test(one.tag) && !WORDLESS.test(one.attributes)))) {
    if (selectors.some((one) => matches(one, element))) continue;
    say({
      file: element.component.file,
      line: element.line,
      where: element.component.name,
      property: "element",
      found: `<${[element.tag, ...element.classes].join(".")}>`,
      expected: "an element with a role: the browser gives it a size or a weight of its own, so name it in the «selectors» of one in scripts/design-standard.json",
    });
  }
}

const DRAWN = new Set("svg path circle rect line g polyline polygon ellipse defs mask use".split(" "));

export function screensOf(slint, components) {
  const panel = slint
    .flatMap((sheet) => [...sheet.components.values()])
    .filter((one) => !one.global && !/^(?:Image|Icon)$/.test(one.base ?? ""))
    .map((one) => ({ name: one.name, file: one.file, line: one.root.line, base: one.base, props: one.root.props }));
  const written = components.map((one) => ({
    ...one,
    name: `${one.file.replace(/^.*\/|\.tsx?$/g, "")}.${one.name}`,
    tags: one.elements.map((element) => element.tag).filter(Boolean),
  }));
  const icons = new Set(DRAWN);
  for (let grown = true; grown; ) {
    const more = written.filter((one) => !icons.has(one.name.split(".")[1]) && one.tags.every((tag) => icons.has(tag)));
    for (const one of more) icons.add(one.name.split(".")[1]);
    grown = more.length > 0;
  }
  return { panel, settings: written.filter((one) => one.tags.some((tag) => !icons.has(tag))) };
}

const placed = /\bwhere === "([\w-]+)" && \(?\s*<([A-Z]\w*)/g;

function checkSections(norm, scripts, say) {
  const { file, text } = scripts.find((one) => one.file === `${WINDOW}/App.tsx`) ?? {};
  if (!text) return;
  const rail = /\bconst WHERE = \[([\s\S]*?)\] as const/.exec(text);
  const keys = [...(rail?.[1] ?? "").matchAll(/\bkey: "([\w-]+)"/g)].map((one) => ({ key: one[1], at: rail.index + rail[0].indexOf(rail[1]) + one.index }));
  const shown = [...text.matchAll(placed)].map((one) => ({ key: one[1], name: `${one[2]}.${one[2]}`, at: one.index }));
  const line = (at) => text.slice(0, at).split("\n").length;
  if (keys.length === 0 || shown.length === 0) say({ file, line: 1, where: "the reader", property: "WHERE", found: "nothing", expected: "the list of sections and what each one shows" });
  for (const one of keys.filter(({ key }) => !shown.some((other) => other.key === key))) {
    say({ file, line: line(one.at), where: one.key, property: "the section", found: "without a screen", expected: `where === "${one.key}" && a screen of the kind «section»` });
  }
  for (const one of shown.filter(({ name }) => !norm.screens.settings.section.names.includes(name))) {
    say({ file, line: line(one.at), where: one.key, property: "the section", found: one.name, expected: "a screen of the kind «section» in scripts/design-standard.json" });
  }
}

function checkScreens(norm, found, say) {
  for (const [side, screens] of Object.entries(found)) {
    const kinds = Object.entries(norm.screens[side]);
    const known = new Map(kinds.flatMap(([kind, one]) => one.names.map((name) => [name, kind])));
    for (const one of screens) {
      const kind = known.get(one.name);
      const fault = (property, said, expected) => say({ file: one.file, line: one.line, where: one.name, property, found: said, expected });
      if (!kind) {
        fault("the screen", "new", `one of the «screens» of scripts/design-standard.json: ${kinds.map(([name]) => name).join(", ")}`);
        continue;
      }
      known.set(one.name, null);
      const { holds, sets } = norm.screens[side][kind];
      if (holds && !new RegExp(`<${holds}\\b`).test(one.body)) fault("the screen", `without <${holds}>`, `one <${holds}>, as every «${kind}»`);
      for (const [name, value] of Object.entries(sets ?? {})) {
        const got = one.props.get(name)?.value;
        if (got !== value) fault(name, got ?? "nothing", `${value}, as every «${kind}»`);
      }
      if (side === "panel" && (one.base === "Window") !== (kind === "window")) fault("the screen", kind, `«window» only for what inherits Window`);
    }
    for (const [name, kind] of [...known].filter(([, left]) => left)) {
      say({ file: "scripts/design-standard.json", line: 1, where: kind, property: "names", found: name, expected: "only what exists: no screen has that name any more" });
    }
  }
}

export function faultsOf(norm, files) {
  const faults = [];
  const say = (one) => faults.push(one);
  const need = (file) => {
    if (files[file] === undefined) throw new Error(`${file} is not there, so its design cannot be checked`);
    return files[file];
  };
  const slint = Object.keys(files).filter((one) => one.startsWith(`${PANEL}/`)).map((one) => readSlint(one, files[one]));
  const theme = themeTable(slint.find((one) => one.file === THEME) ?? need(THEME));
  const rust = PALETTE.map((one) => readRust(one, need(one)));
  need(SHEET);
  const sheet = { rules: Object.keys(files).filter((one) => /^app\/src\/.*\.css$/.test(one)).flatMap((one) => readCss(one, files[one]).rules) };
  const scripts = Object.keys(files)
    .filter((one) => /^app\/src\/.*\.tsx?$/.test(one))
    .map((file) => ({ file, source: files[file], text: uncomment(files[file].replaceAll("\r\n", "\n")) }));
  const roots = rootsOf(norm, sheet);
  const palette = paletteOf(norm, rust, theme, slint);

  const played = checkPanel(norm, slint, say);
  for (const one of checkSettings(norm, sheet, say)) played.add(one);
  checkMeasures(norm, theme, roots, say);
  checkColors(norm, palette, roots, say);
  checkInline(scripts, checkCopies(norm, palette, scripts, say), say);
  checkContrast(norm, roots, files, say);
  const components = scripts.filter((one) => one.file.endsWith(".tsx")).flatMap((one) => {
    const read = readJsx(one.file, one.source);
    if (read.outside) say({ file: one.file, line: read.outside.line, where: "the reader", property: "markup", found: `<${read.outside.tag}> outside a named component`, expected: "every element inside a component with a name" });
    return read;
  });
  checkElements(norm, components, say);
  checkSections(norm, scripts, say);
  checkScreens(norm, screensOf(slint, components), say);

  const kept = new Set();
  const left = faults.filter((one) => {
    const pardon = norm.exceptions.findIndex((other) => ["file", "where", "property", "found"].every((key) => other[key] === one[key]));
    if (pardon >= 0) kept.add(pardon);
    return pardon < 0;
  });
  const reasoned = [
    ...["measures", "colors"].flatMap((key) => Object.entries(norm[key]).filter(([, one]) => one.differs).map(([name, one]) => [name, "differs", one.differs.why])),
    ...["roles", "corners"].flatMap((key) => Object.entries(norm[key]).filter(([, one]) => [one.panel?.size, one.panel?.radius].includes("free")).map(([name, one]) => [name, "free", one.why])),
  ];
  for (const [key, whens] of [["measures", ["windows", "macos"]], ["colors", ["light", "dark"]]]) {
    for (const [name, one] of Object.entries(norm[key])) {
      for (const when of Object.keys(one.differs ?? {}).filter((said) => said !== "why" && !whens.includes(said))) {
        left.push({ file: "scripts/design-standard.json", line: 1, where: name, property: "differs", found: `for «${when}»`, expected: `one of ${whens.join(" or ")}: nobody reads the rest` });
      }
    }
  }
  for (const [name, property] of reasoned.filter(([, , why]) => !why)) {
    left.push({ file: "scripts/design-standard.json", line: 1, where: name, property, found: "without its «why»", expected: "a reason" });
  }
  norm.exceptions.forEach((one, at) => {
    if (!kept.has(at)) left.push({ file: "scripts/design-standard.json", line: 1, where: one.where, property: one.property, found: `an exception for ${one.found} in ${one.file}`, expected: "no exception: nothing needs it any more" });
    if (!one.why) left.push({ file: "scripts/design-standard.json", line: 1, where: one.where, property: one.property, found: "an exception without its «why»", expected: "a reason" });
  });
  for (const [group, side, key] of [["roles", "panel", "texts"], ["roles", "settings", "selectors"], ["corners", "panel", "shapes"], ["corners", "settings", "selectors"]]) {
    for (const [one, names] of bound(norm[group], side, key)) {
      if (!played.has(one)) left.push({ file: "scripts/design-standard.json", line: 1, where: names.join(", "), property: key, found: one, expected: "only what exists: nothing on screen has it any more" });
    }
  }
  const seen = new Set();
  return left
    .filter((one) => {
      const key = [one.file, one.line, one.property, one.found, one.file.endsWith(".json") || one.line === 1 ? one.where : ""].join("|");
      return !seen.has(key) && seen.add(key);
    })
    .sort((a, b) => (a.file === b.file ? a.line - b.line : a.file < b.file ? -1 : 1));
}

export const said = (one) => `${one.file}:${one.line} · ${one.where} · ${one.property} is ${one.found}; expected ${one.expected}`;

export function filesIn(root) {
  const files = {};
  const take = (folder, wanted) => {
    if (!existsSync(join(root, folder))) return;
    for (const one of readdirSync(join(root, folder), { recursive: true, withFileTypes: true })) {
      const path = relative(root, join(one.parentPath ?? one.path, one.name)).replaceAll("\\", "/");
      if (one.isFile() && wanted.test(path)) files[path] = readFileSync(join(root, path), "utf8");
    }
  };
  take(PANEL, /\.slint$/);
  take("crates/cp-config/src", /\/(?:palette|look)(?:_test)?\.rs$/);
  take(WINDOW, /^app\/src\/(?!tests\/).*\.(?:tsx?|css)$/);
  return files;
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const asked = process.argv.indexOf("--root");
  const root = asked > 0 ? resolve(process.argv[asked + 1]) : REPO;
  const faults = faultsOf(JSON.parse(readFileSync(NORM, "utf8")), filesIn(root));
  for (const one of faults) console.log(said(one));
  if (faults.length > 0) {
    console.error(`\n${faults.length} against the design standard of scripts/design-standard.json.`);
    process.exitCode = 1;
  } else console.log("The panel and Settings follow the design standard.");
}
